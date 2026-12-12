//! Timing baseline for finding H-13. Ignored by default; run with:
//! `cargo test --release -p aonix --test performance_baseline -- --ignored --nocapture --test-threads=1`
//!
//! Only correctness is asserted: timings are printed, not checked, so the test
//! cannot turn flaky on a slower machine.

mod common;

use std::time::Instant;

use aonix::opt::optimize;
use aonix::simulation::simulate_exhaustive;
use common::gate_chain;

#[test]
#[ignore = "timing baseline, run in --release"]
fn exhaustive_truth_table() {
    for inputs in [16, 20] {
        let circuit = gate_chain(inputs, false);
        let start = Instant::now();
        let table = simulate_exhaustive(&circuit).expect("within the exhaustive limit");
        println!("truth table, {inputs} inputs: {:.2?}", start.elapsed());
        assert_eq!(table.len(), 1 << inputs);
    }
}

#[test]
#[ignore = "timing baseline, run in --release"]
fn optimizer_with_exhaustive_equivalence() {
    let circuit = gate_chain(16, true);
    let start = Instant::now();
    let report = optimize(&circuit).expect("optimizes");
    println!("optimize, 16 inputs: {:.2?}", start.elapsed());
    assert_eq!(report.metrics_final.gate_count_total, 15);
}

#[test]
#[ignore = "measurement"]
fn building_and_listing_actions_on_a_long_chain() {
    use aonix::circuit_model::{Port, PortIdentifier, PortRole};
    use aonix::validate::{Action, BuildState};

    let port =
        |name: &str, role| Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None);
    let mut state = BuildState::new(
        vec![port("a", PortRole::Input)],
        vec![port("y", PortRole::Output)],
    );
    let start = Instant::now();
    for n in 0..5_000 {
        let from = if n == 0 {
            "a".to_string()
        } else {
            format!("s{}", n - 1)
        };
        let declare = Action::DeclareSignal {
            id: format!("s{n}"),
            semantic_tag: None,
            group: None,
        };
        state.apply(&declare).unwrap();
        let gate =
            Action::create_gate(format!("g{n}"), "NOT", vec![from], format!("s{n}")).unwrap();
        state.apply(&gate).unwrap();
    }
    println!("build 5000 gates action by action: {:.2?}", start.elapsed());
    state
        .apply(&Action::DeclareSignal {
            id: "free".to_string(),
            semantic_tag: None,
            group: None,
        })
        .unwrap();
    let start = Instant::now();
    let legal = state.legal_actions().len();
    println!("list {legal} legal actions: {:.2?}", start.elapsed());
}

#[test]
#[ignore = "measurement"]
fn temporal_verification_over_every_sequence() {
    use aonix::verify::verify_sequence;

    // Eight wires and four external inputs: a 4-bit register that always loads.
    let path = format!(
        "{}/tests/data/temporal/minimal_cpu.aoncir",
        env!("CARGO_MANIFEST_DIR")
    );
    let cpu =
        aonix::format::aoncir::parse_document(&std::fs::read_to_string(path).unwrap()).unwrap();
    let wires = cpu.temporal.as_ref().unwrap().wires();
    // The reference only counts the states reached; every output is ignored.
    fn anything(_state: &mut u64, _input: &[bool]) -> Option<Vec<bool>> {
        Some(Vec::new())
    }
    let start = Instant::now();
    let outcome = verify_sequence(&cpu.circuit, &wires, anything).unwrap();
    println!("walk the example CPU, {outcome:?}: {:.2?}", start.elapsed());
}
