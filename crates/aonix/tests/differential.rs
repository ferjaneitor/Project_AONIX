//! The simulator against a deliberately naive evaluator, on random circuits.
//! The oracle shares no code with the simulator: it follows signal references
//! recursively, one input vector at a time.

mod common;

use std::collections::HashMap;

use aonix::circuit_model::{
    Bit, Circuit, CircuitBuilder, Gate, GateKind, InputVector, SignalReference,
};
use aonix::simulation::{simulate, simulate_batch, simulate_exhaustive};
use aonix::verify::{ReferenceFunction, Specification, verify};
use common::{gate_chain, random_circuit};

const CIRCUITS: u64 = 300;

fn oracle(circuit: &Circuit, input: &[bool]) -> Vec<bool> {
    fn value(
        reference: &SignalReference,
        inputs: &HashMap<&str, bool>,
        producers: &HashMap<&str, &Gate>,
        known: &mut HashMap<String, bool>,
    ) -> bool {
        let signal = match reference {
            SignalReference::Port(port) => return inputs[port.as_str()],
            SignalReference::InternalSignal(signal) => signal.as_str(),
        };
        if let Some(&bit) = known.get(signal) {
            return bit;
        }
        let gate = producers[signal];
        let operands: Vec<bool> = gate
            .inputs()
            .iter()
            .map(|operand| value(operand, inputs, producers, known))
            .collect();
        let bit = match gate.kind() {
            GateKind::And => operands[0] && operands[1],
            GateKind::Or => operands[0] || operands[1],
            GateKind::Not => !operands[0],
        };
        known.insert(signal.to_string(), bit);
        bit
    }

    let inputs: HashMap<&str, bool> = circuit
        .inputs_in_order()
        .iter()
        .zip(input)
        .map(|(port, &bit)| (port.identifier.as_str(), bit))
        .collect();
    let producers: HashMap<&str, &Gate> = circuit
        .gates()
        .map(|gate| (gate.output().as_str(), gate))
        .collect();
    let mut known = HashMap::new();
    circuit
        .outputs_in_order()
        .iter()
        .map(|port| {
            let source = circuit.output_assignment(&port.identifier).unwrap();
            value(source, &inputs, &producers, &mut known)
        })
        .collect()
}

fn bools(bits: &[Bit]) -> Vec<bool> {
    bits.iter().map(|bit| bit.is_one()).collect()
}

/// Input `i` takes bit `i` of `combination` (LSB first), wrapping around.
fn vector(width: usize, combination: u64) -> InputVector {
    InputVector::new(
        (0..width)
            .map(|index| Bit((combination >> index) & 1 == 1))
            .collect(),
    )
}

#[test]
fn exhaustive_tables_match_the_oracle_row_by_row() {
    for seed in 0..CIRCUITS {
        let circuit = random_circuit(seed);
        let table = simulate_exhaustive(&circuit).unwrap();
        assert_eq!(table.len(), 1 << circuit.input_count(), "seed {seed}");
        for (combination, (input, output)) in table.iter().enumerate() {
            let expected = vector(circuit.input_count(), combination as u64);
            assert_eq!(input, &expected, "seed {seed}");
            let truth = oracle(&circuit, &bools(input.as_slice()));
            assert_eq!(bools(output.as_slice()), truth, "seed {seed}");
        }
    }
}

#[test]
fn batches_and_single_vectors_match_the_oracle() {
    for seed in 0..CIRCUITS {
        let circuit = random_circuit(seed);
        // 130 vectors: more than two full words, with a partial last one.
        let inputs: Vec<InputVector> = (0..130)
            .map(|index| vector(circuit.input_count(), index * 7 + seed))
            .collect();
        let outputs = simulate_batch(&circuit, &inputs).unwrap();
        assert_eq!(outputs.len(), inputs.len(), "seed {seed}");
        for (input, output) in inputs.iter().zip(&outputs) {
            let truth = oracle(&circuit, &bools(input.as_slice()));
            assert_eq!(bools(output.as_slice()), truth, "seed {seed}");
        }
        let single = simulate(&circuit, &inputs[0]).unwrap();
        assert_eq!(single, outputs[0], "seed {seed}");
    }
}

#[test]
fn a_batch_with_a_wrong_length_vector_is_rejected() {
    let circuit = random_circuit(1);
    let good = vector(circuit.input_count(), 0);
    let bad = vector(circuit.input_count() + 1, 0);
    assert!(simulate_batch(&circuit, &[good, bad]).is_err());
}

/// The function of `gate_chain(8, false)`, deliberately wrong at combinations
/// 70 and 200 (both beyond the first block of 64).
fn chain_wrong_at_70_and_200(input: &[bool]) -> Vec<bool> {
    let value = (1..input.len()).fold(input[0], |value, index| {
        if index % 2 == 0 {
            value && input[index]
        } else {
            value || input[index]
        }
    });
    vec![value != matches!(number(input), 70 | 200)]
}

fn number(bits: &[bool]) -> u64 {
    bits.iter()
        .rev()
        .fold(0, |value, &bit| value << 1 | u64::from(bit))
}

#[test]
fn the_verifier_reports_the_failing_combinations_in_order() {
    let specification =
        Specification::ReferenceFunction(ReferenceFunction::new(8, 1, chain_wrong_at_70_and_200));
    let report = verify(&gate_chain(8, false), &specification).unwrap();
    assert_eq!(report.cases_evaluated, 256);
    let failing: Vec<u64> = report
        .failing_cases
        .iter()
        .map(|case| number(&case.input))
        .collect();
    assert_eq!(failing, [70, 200]);
}

#[test]
fn a_circuit_taken_into_a_builder_comes_out_the_same() {
    for seed in 0..CIRCUITS {
        let circuit = random_circuit(seed);
        let rebuilt = CircuitBuilder::from_circuit(&circuit).finish().unwrap();
        assert_eq!(rebuilt, circuit, "seed {seed}");
    }
}
