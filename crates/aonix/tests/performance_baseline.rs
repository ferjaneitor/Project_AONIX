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

/// `suma` of 32 bytes on a computer with `memory` bytes: what the level pays
/// per input.
fn time_suma(name: &str, computer: &aonix::format::aoncir::CircuitDocument) {
    use aonix::verify::{Limits, run};
    use aonix_reference::programs;

    let limits = Limits {
        boot_ticks: u64::MAX / 4,
        run_ticks: u64::MAX / 4,
        program_bytes: usize::MAX,
        gates: usize::MAX,
    };
    let mut input = vec![32u8];
    input.extend(1..=32u8);
    let start = Instant::now();
    let ran = run(computer, &programs::suma(), &input, &limits).expect("runs");
    let wall = start.elapsed();
    assert_eq!(ran.output, [(1..=32u32).sum::<u32>() as u8]);
    println!(
        "{name}, {} gates: suma of 32 bytes in {} units, {} changes, {wall:.2?} \
         (boot included), {:.0} units per second",
        computer.circuit.gate_count(),
        ran.time,
        ran.energy,
        ran.time as f64 / wall.as_secs_f64()
    );
}

#[test]
#[ignore = "measurement"]
fn reference_computer_speed() {
    let saved = format!(
        "{}/../aonix-curriculum/reference/level-13/computer.aoncir",
        env!("CARGO_MANIFEST_DIR")
    );
    let computer =
        aonix::format::aoncir::parse_document(&std::fs::read_to_string(saved).unwrap()).unwrap();
    time_suma("reference, 32 bytes of memory", &computer);
}

#[test]
#[ignore = "measurement"]
fn reading_a_large_computer() {
    use aonix::format::aoncir::{parse_document, write_document};

    for memory in [256, 1024] {
        let start = Instant::now();
        let computer = aonix_reference::acc8::computer(memory);
        let built = start.elapsed();
        let text = write_document(&computer);
        let start = Instant::now();
        let read = parse_document(&text).unwrap();
        println!(
            "{memory} bytes of memory: {} gates, {} KB of text, built in {built:.2?}, read in {:.2?}",
            read.circuit.gate_count(),
            text.len() / 1000,
            start.elapsed()
        );
        time_suma(&format!("reference, {memory} bytes of memory"), &read);
    }
}
