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
