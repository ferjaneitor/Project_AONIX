//! The world a computer runs in (`docs/proyecto/diseno-computadora.md` §8):
//! bytes in and out through a four-phase handshake, and `done`.

mod common;

use aonix::format::aoncir::CircuitDocument;
use aonix::verify::{Limits, RunError, run};
use common::{computer, echo_with};

fn echo(done: &str, extra_gates: &[&str]) -> CircuitDocument {
    echo_with(&[("done", done)], extra_gates)
}

fn limits() -> Limits {
    Limits {
        boot_ticks: 200,
        run_ticks: 200,
        program_bytes: 64,
        gates: 1_000,
    }
}

#[test]
fn a_wired_echo_returns_every_byte_and_times_out_without_done() {
    let outcome = run(&echo("zero", &[]), &[7, 8], &[1, 2, 255], &limits());
    assert_eq!(
        outcome,
        Err(RunError::RunTimeout {
            limit: 200,
            output: vec![7, 8, 1, 2, 255]
        })
    );
}

#[test]
fn a_computer_missing_a_port_is_refused() {
    let missing = echo_with(&[("done", "")], &[]);
    let Err(RunError::Interface(why)) = run(&missing, &[], &[1], &limits()) else {
        panic!("a computer without done");
    };
    assert!(why.contains("done"), "{why}");
}

#[test]
fn an_extra_input_without_a_wire_is_refused() {
    let data: Vec<(String, String)> = (0..8)
        .map(|bit| (format!("out_data_{bit}"), format!("in_data_{bit}")))
        .collect();
    let mut outputs: Vec<(&str, &str)> =
        data.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    outputs.extend([
        ("in_ack", "out_ack"),
        ("out_valid", "in_valid"),
        ("done", "spare"),
    ]);
    let loose = computer(&["spare"], &[], &outputs, &[]);
    let Err(RunError::Interface(why)) = run(&loose, &[], &[1], &limits()) else {
        panic!("an input nobody drives");
    };
    assert!(why.contains("spare"), "{why}");
}

#[test]
fn done_before_the_problem_is_an_error() {
    let early = echo("one", &["NOT one zero"]);
    assert_eq!(
        run(&early, &[1, 2, 3], &[4], &limits()),
        Err(RunError::DoneDuringBoot)
    );
}

#[test]
fn a_computer_that_never_takes_the_program_times_out_in_boot() {
    let deaf = echo_with(&[("in_ack", "zero")], &[]);
    assert_eq!(
        run(&deaf, &[9], &[1], &limits()),
        Err(RunError::BootTimeout(200))
    );
}

#[test]
fn a_byte_held_forever_is_counted_once() {
    let stuck = echo_with(&[("out_valid", "one")], &["NOT one zero"]);
    let Err(RunError::RunTimeout { output, .. }) = run(&stuck, &[], &[1, 2], &limits()) else {
        panic!("it never finishes");
    };
    assert_eq!(output.len(), 1, "{output:?}");
}

#[test]
fn too_big_a_program_or_circuit_is_refused_before_running() {
    let small = Limits {
        program_bytes: 2,
        ..limits()
    };
    assert_eq!(
        run(&echo("zero", &[]), &[1, 2, 3], &[1], &small),
        Err(RunError::ProgramTooLarge { given: 3, most: 2 })
    );
    let tiny = Limits {
        gates: 1,
        ..limits()
    };
    assert_eq!(
        run(&echo("zero", &["NOT one zero"]), &[], &[1], &tiny),
        Err(RunError::TooManyGates { given: 2, most: 1 })
    );
}
