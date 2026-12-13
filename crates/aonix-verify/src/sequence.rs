//! Temporal verification: a sequential circuit against a reference state
//! machine, over **every** sequence of inputs, by walking every pair of states
//! the two can reach together.

use std::collections::{HashSet, VecDeque};

use aonix_core::circuit_model::Circuit;
use aonix_sim::simulation::{Sequential, TemporalError};

/// One step of a reference: updates its state and returns the expected values
/// of the first outputs, or `None` for an input the definition forbids.
pub type MachineStep = fn(&mut u64, &[bool]) -> Option<Vec<bool>>;

/// Pairs of states explored before giving up on covering every sequence.
const MOST_PAIRS: usize = 100_000;
/// Every combination of this many external inputs is tried at each state.
const MOST_EXTERNAL: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SequenceOutcome {
    /// No sequence told them apart. `complete` is false if the limit of pairs
    /// stopped the walk, which then proves nothing.
    Equivalent { pairs: usize, complete: bool },
    /// The shortest sequence of external inputs whose last step goes wrong.
    Differs {
        sequence: Vec<Vec<bool>>,
        expected: Vec<bool>,
        produced: Vec<bool>,
    },
    /// The last step of this sequence leaves a loop with no stable value.
    DoesNotSettle { sequence: Vec<Vec<bool>> },
}

/// Starts both at state zero and compares them on every sequence.
///
/// # Errors
///
/// Wires that do not fit the circuit, or too many external inputs.
pub fn verify_sequence(
    circuit: &Circuit,
    wires: &[(&str, &str)],
    machine: MachineStep,
) -> Result<SequenceOutcome, TemporalError> {
    let mut running = Sequential::new(circuit, wires)?;
    let width = running.external_inputs();
    if width > MOST_EXTERNAL {
        return Err(TemporalError::TooWide);
    }
    let start = (running.core_state(), 0u64);
    let mut seen = HashSet::from([start.clone()]);
    // Each pair with the node of `history` that reached it.
    let mut pending = VecDeque::from([(start, None)]);
    let mut history: Vec<(Option<usize>, usize)> = Vec::new();
    let vector = |row: usize| {
        (0..width)
            .map(|bit| (row >> bit) & 1 == 1)
            .collect::<Vec<_>>()
    };
    let mut complete = true;

    while let Some(((state, reference), reached)) = pending.pop_front() {
        for row in 0..1usize << width {
            let input = vector(row);
            let mut next = reference;
            let Some(expected) = machine(&mut next, &input) else {
                continue;
            };
            let path = |history: &[(Option<usize>, usize)]| {
                let mut rows = vec![row];
                let mut at = reached;
                while let Some(node) = at {
                    let (before, row): (Option<usize>, usize) = history[node];
                    rows.push(row);
                    at = before;
                }
                rows.into_iter().rev().map(vector).collect()
            };
            running.restore(&state, &input);
            let outputs = match running.step(&input) {
                Ok(outputs) => outputs,
                Err(TemporalError::DoesNotSettle) => {
                    return Ok(SequenceOutcome::DoesNotSettle {
                        sequence: path(&history),
                    });
                }
                Err(error) => return Err(error),
            };
            let produced = outputs[..expected.len()].to_vec();
            if produced != expected {
                return Ok(SequenceOutcome::Differs {
                    sequence: path(&history),
                    expected,
                    produced,
                });
            }
            let pair = (running.core_state(), next);
            if seen.contains(&pair) {
                continue;
            }
            if seen.len() >= MOST_PAIRS {
                complete = false;
                continue;
            }
            seen.insert(pair.clone());
            history.push((reached, row));
            pending.push_back((pair, Some(history.len() - 1)));
        }
    }
    Ok(SequenceOutcome::Equivalent {
        pairs: seen.len(),
        complete,
    })
}
