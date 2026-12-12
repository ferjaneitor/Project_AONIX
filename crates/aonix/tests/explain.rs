//! Phase 8: what a circuit does and why, checked against the simulator.

mod common;

use aonix::circuit_model::{Circuit, InputVector};
use aonix::explain::{
    Behaviour, behaviour, describe, explain_failure, explain_optimization, explain_replacement, why,
};
use aonix::format::aoncir::parse;
use aonix::opt::optimize;
use aonix::simulation::simulate;
use aonix::verify::FailingCase;
use common::{random_circuit, ripple_carry_adder};

fn fixture(name: &str) -> Circuit {
    let path = format!("{}/tests/data/{name}.aoncir", env!("CARGO_MANIFEST_DIR"));
    parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn rows(inputs: usize) -> impl Iterator<Item = Vec<bool>> {
    (0..1usize << inputs).map(move |row| (0..inputs).map(|bit| (row >> bit) & 1 == 1).collect())
}

fn outputs(circuit: &Circuit, input: &[bool]) -> Vec<bool> {
    let vector = InputVector::new(input.iter().map(|&bit| bit.into()).collect());
    let output = simulate(circuit, &vector).unwrap();
    output.as_slice().iter().map(|bit| bit.is_one()).collect()
}

#[test]
fn every_description_of_an_output_agrees_with_the_simulator() {
    for seed in 0..300 {
        let circuit = random_circuit(seed);
        let table: Vec<Vec<bool>> = rows(circuit.input_count())
            .map(|row| outputs(&circuit, &row))
            .collect();
        for output in 0..circuit.output_count() {
            let described = behaviour(&circuit, output);
            for (input, row) in rows(circuit.input_count()).zip(&table) {
                assert_eq!(
                    described.value(&input),
                    Some(row[output]),
                    "seed {seed}, output {output}, input {input:?}: {described:?}"
                );
            }
        }
    }
}

#[test]
fn well_known_behaviours_are_named() {
    let adder = fixture("one_bit_full_adder");
    let inputs = vec![0, 1, 2];
    assert_eq!(
        behaviour(&adder, 0),
        Behaviour::Parity {
            inputs: inputs.clone(),
            negated: false
        }
    );
    assert_eq!(behaviour(&adder, 1), Behaviour::Majority { inputs });
    assert_eq!(
        behaviour(&fixture("inverter"), 0),
        Behaviour::Literal {
            input: 0,
            negated: true
        }
    );
    assert_eq!(
        behaviour(&fixture("two_input_and"), 0),
        Behaviour::All {
            inputs: vec![0, 1],
            negated: false
        }
    );
    assert!(matches!(
        behaviour(&fixture("multiplexer_2_to_1"), 0),
        Behaviour::SumOfProducts(_)
    ));
}

#[test]
fn a_circuit_is_described_in_a_paragraph() {
    let text = describe(&fixture("one_bit_full_adder"));
    for part in [
        "3 inputs",
        "2 outputs",
        "odd number",
        "at least 2 of",
        "gates",
        "longest path",
    ] {
        assert!(text.contains(part), "missing {part:?}: {text}");
    }
    // Too wide to tabulate: it still says what each output depends on.
    let wide = describe(&ripple_carry_adder(8));
    assert!(
        wide.contains("17 inputs") && wide.contains("depends on"),
        "{wide}"
    );
}

#[test]
fn the_cited_inputs_are_enough_to_force_the_value() {
    for seed in 0..100 {
        let circuit = random_circuit(seed);
        let inputs = circuit.input_count();
        let all: Vec<Vec<bool>> = rows(inputs).collect();
        let table: Vec<Vec<bool>> = all.iter().map(|row| outputs(&circuit, row)).collect();
        for (at, input) in all.iter().enumerate().take(16) {
            for output in 0..circuit.output_count() {
                let reason = why(&circuit, input, output);
                assert_eq!(reason.value, table[at][output], "seed {seed}");
                for (other, row) in all.iter().zip(&table) {
                    if reason
                        .inputs
                        .iter()
                        .all(|&cited| other[cited] == input[cited])
                    {
                        assert_eq!(
                            row[output], reason.value,
                            "seed {seed}: {input:?} cites {:?}, but {other:?} differs",
                            reason.inputs
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_failing_case_names_the_path_and_the_suspect_gates() {
    let adder = fixture("one_bit_full_adder");
    let input = vec![true, true, false];
    let produced = outputs(&adder, &input);
    let expected = vec![!produced[0], produced[1]];
    let case = FailingCase {
        input,
        expected,
        produced,
    };
    let text = explain_failure(&adder, &case);
    assert!(
        text.contains("expected") && text.contains("because"),
        "{text}"
    );
    assert!(text.contains("only feed"), "{text}");
}

#[test]
fn an_optimization_and_a_replacement_are_explained() {
    let redundant = fixture("one_bit_full_adder_redundant");
    let report = optimize(&redundant).unwrap();
    let text = explain_optimization(&report);
    assert!(report.improved);
    assert!(
        text.contains("gates") && text.contains("every input"),
        "{text}"
    );

    let text = explain_replacement(&redundant, &report.circuit);
    assert!(
        text.contains("gate count") && text.contains("same behaviour"),
        "{text}"
    );
    let text = explain_replacement(&report.circuit, &report.circuit);
    assert!(text.contains("no criterion"), "{text}");
}
