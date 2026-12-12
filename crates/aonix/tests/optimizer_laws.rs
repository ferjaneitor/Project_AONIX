//! The boolean laws of `docs/23` the optimizer applies: each one, on the
//! smallest circuit that shows it.

use aonix::circuit_model::Circuit;
use aonix::format::aoncir::parse;
use aonix::opt::{OptReport, StepOutcome, TransformId, optimize};
use aonix::simulation::simulate_exhaustive;

/// A circuit over `a`, `b`, `c`, `d` from lines `output kind operand [operand]`;
/// `outputs` names the signal behind `y`, `z`, …
fn circuit(gates: &[&str], outputs: &[&str]) -> Circuit {
    let mut text = String::from(
        "[format]\nformat_version = \"1.0.0\"\n\
         [meta]\nname = \"law\"\nversion = \"1.0.0\"\nlevel = 1\n",
    );
    for input in ["a", "b", "c", "d"] {
        text += &format!("[[ports.inputs]]\nname = \"{input}\"\n");
    }
    for port in &["y", "z"][..outputs.len()] {
        text += &format!("[[ports.outputs]]\nname = \"{port}\"\n");
    }
    for (number, line) in gates.iter().enumerate() {
        let mut words = line.split(' ');
        let (output, kind) = (words.next().unwrap(), words.next().unwrap());
        let inputs: Vec<String> = words.map(|word| format!("\"{word}\"")).collect();
        text += &format!(
            "[[signals]]\nid = \"{output}\"\n[[gates]]\nid = \"g{number}\"\nkind = \"{kind}\"\n\
             inputs = [{}]\noutput = \"{output}\"\n",
            inputs.join(", ")
        );
    }
    for (port, source) in ["y", "z"].iter().zip(outputs) {
        text += &format!("[[outputs]]\nport = \"{port}\"\nsource = \"{source}\"\n");
    }
    parse(&text).unwrap()
}

/// Optimizes, checks the behaviour is the same and the size is `gates`.
fn optimized(original: &Circuit, gates: usize) -> OptReport {
    let report = optimize(original).unwrap();
    assert_eq!(
        simulate_exhaustive(&report.circuit).unwrap(),
        simulate_exhaustive(original).unwrap()
    );
    assert_eq!(report.circuit.gate_count(), gates);
    report
}

fn used(report: &OptReport, transform: TransformId) -> bool {
    report
        .log
        .iter()
        .any(|step| step.transform == transform && step.outcome == StepOutcome::Accepted)
}

#[test]
fn absorption_identity_and_annihilation_need_no_gates() {
    // a AND (a OR b) = a
    let absorption = circuit(&["o OR a b", "p AND a o"], &["p"]);
    let report = optimized(&absorption, 0);
    assert!(used(&report, TransformId::RedundantGateElimination));
    // b AND (a OR NOT a) = b
    optimized(&circuit(&["n NOT a", "o OR a n", "p AND b o"], &["p"]), 0);
    // b AND (a AND NOT a) is as constant as a AND NOT a.
    optimized(&circuit(&["n NOT a", "o AND a n", "p AND b o"], &["p"]), 2);
}

#[test]
fn two_negations_of_an_and_or_an_or_become_one() {
    let report = optimized(&circuit(&["m NOT a", "n NOT b", "p AND m n"], &["p"]), 2);
    assert!(used(&report, TransformId::DeMorganPull));
    optimized(&circuit(&["m NOT a", "n NOT b", "p OR m n"], &["p"]), 2);
    // With one more negation on top nothing but the dual gate is left.
    optimized(
        &circuit(&["m NOT a", "n NOT b", "p AND m n", "q NOT p"], &["q"]),
        1,
    );
}

#[test]
fn a_shared_operand_is_factored_out() {
    // (a AND b) OR (a AND c) = a AND (b OR c)
    let and_out = circuit(&["p AND a b", "q AND c a", "r OR p q"], &["r"]);
    let report = optimized(&and_out, 2);
    assert!(used(&report, TransformId::FactorAndOutOfOr));
    // (a OR b) AND (a OR c) = a OR (b AND c)
    let or_out = circuit(&["p OR a b", "q OR a c", "r AND p q"], &["r"]);
    let report = optimized(&or_out, 2);
    assert!(used(&report, TransformId::FactorOrOutOfAnd));
}

#[test]
fn a_gate_something_else_reads_is_left_in_place() {
    // Factoring would have to keep it, so it would save nothing.
    let shared = circuit(&["p AND a b", "q AND a c", "r OR p q"], &["r", "p"]);
    optimized(&shared, 3);
    let negated = circuit(&["m NOT a", "n NOT b", "p AND m n"], &["p", "m"]);
    optimized(&negated, 3);
}

#[test]
fn a_chain_is_rebalanced_to_be_shallower() {
    // ((a AND b) AND c) AND d, three levels, becomes (a AND b) AND (c AND d).
    for kind in ["AND", "OR"] {
        let lines = [
            format!("p {kind} a b"),
            format!("q {kind} p c"),
            format!("r {kind} q d"),
        ];
        let chain = circuit(&lines.each_ref().map(String::as_str), &["r"]);
        let report = optimized(&chain, 3);
        assert!(used(&report, TransformId::Reassociation));
        assert_eq!(
            (report.metrics_initial.depth, report.metrics_final.depth),
            (3, 2)
        );
    }
}
