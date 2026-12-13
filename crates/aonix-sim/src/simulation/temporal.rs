//! Sequential circuits: an acyclic circuit closed by **feedback wires**, each
//! from an output port to an input port (`docs/subsistemas/simulador/temporal.md`).
//! There is no memory element: latches and flip-flops come out of the gates.
//!
//! Time is that of [`Timed`]: one unit per gate. A step applies its inputs in
//! two phases so that data is in place before what latches it moves.

use aonix_core::circuit_model::{Circuit, SemanticTag};
use thiserror::Error;

use super::Timed;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TemporalError {
    #[error("there is no {kind} port {name:?}")]
    UnknownPort { kind: &'static str, name: String },
    #[error("two wires drive input port {0:?}")]
    WiredTwice(String),
    #[error("expected {expected} external input(s), got {given}")]
    Arity { expected: usize, given: usize },
    #[error("the circuit does not settle: its loop has no stable value")]
    DoesNotSettle,
    #[error("too many external inputs to try every one")]
    TooWide,
    #[error("the loop through output {0:?} goes through no gate")]
    LoopWithoutGate(String),
}

/// A circuit running through time, one step after another. It starts powered
/// on and calm.
#[derive(Debug, Clone)]
pub struct Sequential {
    timed: Timed,
    /// External inputs tagged `clock` or `enable`: they move second.
    second: Vec<bool>,
}

/// Units a circuit may take to calm down after a change.
fn settle_limit(timed: &Timed) -> u64 {
    4 * timed.node_count() as u64 + 64
}

impl Sequential {
    /// # Errors
    ///
    /// A wire that names a port the circuit does not have, two wires into the
    /// same input, a loop through no gate, or a circuit that does not calm down
    /// after power-on.
    pub fn new(circuit: &Circuit, wires: &[(&str, &str)]) -> Result<Self, TemporalError> {
        let mut timed = Timed::new(circuit, wires)?;
        let second = timed
            .external_ports()
            .iter()
            .map(|&input| {
                matches!(
                    circuit.inputs_in_order()[input].semantic_tag,
                    Some(SemanticTag::Clock | SemanticTag::Enable)
                )
            })
            .collect();
        let limit = settle_limit(&timed);
        timed.settle(limit)?;
        Ok(Self { timed, second })
    }

    /// How many inputs the caller provides at each step.
    pub fn external_inputs(&self) -> usize {
        self.timed.external_ports().len()
    }

    /// Positions, among the input ports, of the external ones.
    pub fn external_ports(&self) -> &[usize] {
        self.timed.external_ports()
    }

    /// The values held by the wires, then those of the external inputs: what
    /// the next step depends on.
    pub fn state(&self) -> Vec<bool> {
        let timed = &self.timed;
        timed
            .wired_inputs()
            .iter()
            .chain(timed.external_ports())
            .map(|&input| timed.input(input))
            .collect()
    }

    /// Goes back to a state returned by [`Sequential::state`].
    ///
    /// # Panics
    ///
    /// If `state` does not hold one value per wire and per external input.
    pub fn set_state(&mut self, state: &[bool]) {
        let ports: Vec<usize> = (self.timed.wired_inputs().iter())
            .chain(self.timed.external_ports())
            .copied()
            .collect();
        assert_eq!(state.len(), ports.len(), "one value per wire and input");
        self.timed.load(&ports, state);
    }

    /// What a step depends on once its data is in place: the wires and the
    /// inputs tagged `clock` or `enable`. The data of the step before does not
    /// count: it is replaced while nothing that holds a value moves.
    pub fn core_state(&self) -> Vec<bool> {
        let timed = &self.timed;
        let second = (timed.external_ports().iter().zip(&self.second))
            .filter(|&(_, &second)| second)
            .map(|(&input, _)| input);
        timed
            .wired_inputs()
            .iter()
            .copied()
            .chain(second)
            .map(|input| timed.input(input))
            .collect()
    }

    /// Goes back to a state from [`Sequential::core_state`] with the data
    /// inputs already holding those of `external`, calm: the next
    /// [`Sequential::step`] with `external` moves only the clock or enable.
    ///
    /// # Panics
    ///
    /// If `core` or `external` has the wrong length.
    pub fn restore(&mut self, core: &[bool], external: &[bool]) {
        let ports = self.timed.external_ports().to_vec();
        assert_eq!(external.len(), ports.len(), "one value per external input");
        let mut targets: Vec<usize> = self.timed.wired_inputs().to_vec();
        targets.extend(
            (ports.iter().zip(&self.second))
                .filter(|&(_, &second)| second)
                .map(|(&input, _)| input),
        );
        assert_eq!(core.len(), targets.len(), "one value per wire and clock");
        let mut values = core.to_vec();
        for ((&input, &value), &second) in ports.iter().zip(external).zip(&self.second) {
            if !second {
                targets.push(input);
                values.push(value);
            }
        }
        self.timed.load(&targets, &values);
    }

    /// Applies the external inputs in two phases, each until calm: first the
    /// data, then those tagged `clock` or `enable`. Returns every output.
    ///
    /// # Errors
    ///
    /// The wrong number of inputs, or a circuit that does not calm down.
    pub fn step(&mut self, external: &[bool]) -> Result<Vec<bool>, TemporalError> {
        let ports = self.timed.external_ports().to_vec();
        if external.len() != ports.len() {
            return Err(TemporalError::Arity {
                expected: ports.len(),
                given: external.len(),
            });
        }
        let limit = settle_limit(&self.timed);
        for phase in [false, true] {
            for ((&input, &value), &second) in ports.iter().zip(external).zip(&self.second) {
                if second == phase {
                    self.timed.set_input(input, value);
                }
            }
            self.timed.settle(limit)?;
        }
        Ok(self.timed.outputs())
    }
}
