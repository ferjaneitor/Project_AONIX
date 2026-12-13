//! Phase 13: circuits closed by feedback wires, checked over every sequence.

use aonix::circuit_model::Circuit;
use aonix::format::aoncir::{parse_document, write_document};
use aonix::simulation::{Sequential, TemporalError};
use aonix::verify::{SequenceOutcome, verify_sequence};

/// A document with one gate per line of `gates`: `KIND output inputs…`.
fn document(inputs: &[&str], outputs: &[(&str, &str)], gates: &[&str], wires: &str) -> String {
    let mut text = String::from(
        "[format]\nformat_version = \"1.0.0\"\nencoding = \"utf-8\"\n\n[meta]\nname = \"t\"\n\
         version = \"1.0.0\"\nparameters = {}\nlevel = 11\ntask_id = \"t\"\npredecessor = \"\"\n\
         author = \"test\"\ncreated_at = \"2026-12-12T00:00:00Z\"\nstatus = \"experimental\"\n",
    );
    for name in inputs {
        text += &format!("\n[[ports.inputs]]\nname = \"{name}\"\n");
    }
    for (name, _) in outputs {
        text += &format!("\n[[ports.outputs]]\nname = \"{name}\"\n");
    }
    for gate in gates {
        text += &format!(
            "\n[[signals]]\nid = \"{}\"\n",
            gate.split(' ').nth(1).unwrap()
        );
    }
    for (number, gate) in gates.iter().enumerate() {
        let words: Vec<&str> = gate.split(' ').collect();
        let operands: Vec<String> = words[2..]
            .iter()
            .map(|word| format!("\"{word}\""))
            .collect();
        text += &format!(
            "\n[[gates]]\nid = \"g{number}\"\nkind = \"{}\"\ninputs = [{}]\noutput = \"{}\"\n",
            words[0],
            operands.join(", "),
            words[1]
        );
    }
    for (port, source) in outputs {
        text += &format!("\n[[outputs]]\nport = \"{port}\"\nsource = \"{source}\"\n");
    }
    if !wires.is_empty() {
        text += &format!("\n[temporal]\nfeedback = [{wires}]\n");
    }
    text
}

/// q = (s OR q_previous) AND NOT r
fn sr_latch() -> String {
    document(
        &["s", "r", "q_previous"],
        &[("q", "kept")],
        &["OR held s q_previous", "NOT not_r r", "AND kept held not_r"],
        "{ from = \"q\", to = \"q_previous\" }",
    )
}

fn latch_machine(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let (set, reset) = (input[0], input[1]);
    if set && reset {
        return None;
    }
    *state = u64::from((*state == 1 || set) && !reset);
    Some(vec![*state == 1])
}

fn circuit_of(text: &str) -> Circuit {
    parse_document(text).unwrap().circuit
}

const WIRES: [(&str, &str); 1] = [("q", "q_previous")];

#[test]
fn a_latch_remembers_across_steps() {
    let latch = circuit_of(&sr_latch());
    let mut running = Sequential::new(&latch, &WIRES).unwrap();
    assert_eq!(running.external_inputs(), 2);
    let mut seen = Vec::new();
    for input in [
        [false, false],
        [true, false],
        [false, false],
        [false, true],
        [false, false],
    ] {
        seen.push(running.step(&input).unwrap()[0]);
    }
    assert_eq!(seen, [false, true, true, false, false]);
}

#[test]
fn a_loop_with_no_stable_value_is_an_error_not_a_guess() {
    // q = NOT q_previous
    let ring = circuit_of(&document(
        &["q_previous"],
        &[("q", "n")],
        &["NOT n q_previous"],
        "{ from = \"q\", to = \"q_previous\" }",
    ));
    // It never settles after power-on, so it never gets to a first step.
    assert_eq!(
        Sequential::new(&ring, &WIRES).err(),
        Some(TemporalError::DoesNotSettle)
    );
}

/// A master-slave flip-flop with the consensus terms that keep its muxes from
/// glitching when the clock moves: master open while clock is 0, slave while 1.
fn flip_flop() -> String {
    document(
        &["d", "clock", "m_previous", "q_previous"],
        &[("q", "q_now"), ("m", "m_now")],
        &[
            "NOT nc clock",
            "AND m_take d nc",
            "AND m_keep m_previous clock",
            "AND m_both d m_previous",
            "OR m_any m_take m_keep",
            "OR m_now m_any m_both",
            "AND q_take m_now clock",
            "AND q_keep q_previous nc",
            "AND q_both m_now q_previous",
            "OR q_any q_take q_keep",
            "OR q_now q_any q_both",
        ],
        "{ from = \"m\", to = \"m_previous\" }, { from = \"q\", to = \"q_previous\" }",
    )
    .replace(
        "[[ports.inputs]]\nname = \"clock\"\n",
        "[[ports.inputs]]\nname = \"clock\"\nsemantic_tag = \"clock\"\n",
    )
}

const FLIP_FLOP_WIRES: [(&str, &str); 2] = [("m", "m_previous"), ("q", "q_previous")];

#[test]
fn data_settles_before_the_clock_moves() {
    let flip_flop = circuit_of(&flip_flop());
    let mut running = Sequential::new(&flip_flop, &FLIP_FLOP_WIRES).unwrap();
    assert!(!running.step(&[false, false]).unwrap()[0]);
    // d and the clock go up in the same step: the data is in place first.
    assert!(running.step(&[true, true]).unwrap()[0]);
    // While the clock stays up, d no longer reaches q.
    assert!(running.step(&[false, true]).unwrap()[0]);
}

#[test]
fn the_state_remembers_the_last_clock() {
    let flip_flop = circuit_of(&flip_flop());
    let mut running = Sequential::new(&flip_flop, &FLIP_FLOP_WIRES).unwrap();
    running.step(&[true, true]).unwrap();
    let state = running.state();
    assert_eq!(state.len(), 2 + 2, "the wires, then d and clock");
    let ahead = running.step(&[false, true]).unwrap();
    running.step(&[false, false]).unwrap();
    running.set_state(&state);
    assert_eq!(running.step(&[false, true]).unwrap(), ahead);
}

#[test]
fn wires_that_name_no_port_or_fill_one_twice_are_refused() {
    let latch = circuit_of(&sr_latch());
    for wires in [
        vec![("nothing", "q_previous")],
        vec![("q", "nothing")],
        vec![("q", "q_previous"), ("q", "q_previous")],
    ] {
        assert!(Sequential::new(&latch, &wires).is_err(), "{wires:?}");
    }
    assert!(parse_document(&sr_latch().replace("to = \"q_previous\"", "to = \"q\"")).is_err());
}

#[test]
fn every_sequence_is_checked_and_the_shortest_wrong_one_is_shown() {
    let latch = circuit_of(&sr_latch());
    let outcome = verify_sequence(&latch, &WIRES, latch_machine).unwrap();
    assert!(
        matches!(outcome, SequenceOutcome::Equivalent { complete: true, .. }),
        "{outcome:?}"
    );

    // Reset is ignored: wrong only after having been set.
    let stuck = circuit_of(&document(
        &["s", "r", "q_previous"],
        &[("q", "held")],
        &["OR held s q_previous"],
        "",
    ));
    let SequenceOutcome::Differs {
        sequence,
        expected,
        produced,
    } = verify_sequence(&stuck, &WIRES, latch_machine).unwrap()
    else {
        panic!("a latch without reset is not a latch");
    };
    assert_eq!(sequence, [vec![true, false], vec![false, true]]);
    assert_eq!((expected, produced), (vec![false], vec![true]));
}

#[test]
fn the_feedback_travels_with_the_file() {
    let text = sr_latch();
    let read = parse_document(&text).unwrap();
    let wires = read.temporal.as_ref().unwrap();
    assert_eq!(wires.wires(), WIRES);
    let again = parse_document(&write_document(&read)).unwrap();
    assert_eq!(again, read);
}

#[test]
fn the_minimal_cpu_runs_its_program() {
    let path = format!(
        "{}/tests/data/temporal/minimal_cpu.aoncir",
        env!("CARGO_MANIFEST_DIR")
    );
    let cpu = parse_document(&std::fs::read_to_string(path).unwrap()).unwrap();
    let wires = cpu.temporal.as_ref().unwrap().wires();
    let mut running = Sequential::new(&cpu.circuit, &wires).unwrap();
    // One instruction is a clock going up: the external inputs are clock, reset.
    let mut tick = |reset: bool| {
        running.step(&[false, reset]).unwrap();
        let outputs = running.step(&[true, reset]).unwrap();
        let number = |bits: &[bool]| bits.iter().rev().fold(0, |n, &b| n * 2 + u32::from(b));
        (number(&outputs[0..4]), number(&outputs[4..6]))
    };
    assert_eq!(tick(true), (0, 0));
    // LDI 5, ADD 3, SUB 2, NOP, and around again.
    let seen: Vec<(u32, u32)> = (0..5).map(|_| tick(false)).collect();
    assert_eq!(seen, [(5, 1), (8, 2), (6, 3), (6, 0), (5, 1)]);
}
