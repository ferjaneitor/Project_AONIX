//! The physics of `docs/proyecto/diseno-computadora.md` §6: every gate answers
//! one unit after its inputs, wires copy at once, everything starts at 0.

use aonix::circuit_model::Circuit;
use aonix::format::aoncir::parse_document;
use aonix::simulation::{TemporalError, Timed};

/// A circuit with one gate per line of `gates` (`KIND output inputs…`); each
/// output is `(port, source)`, each wire `(from, to)`.
fn circuit(
    inputs: &[&str],
    outputs: &[(&str, &str)],
    gates: &[&str],
    wires: &[(&str, &str)],
) -> Circuit {
    let mut text = String::from(
        "[format]\nformat_version = \"1.0.0\"\n\n[meta]\nname = \"t\"\nversion = \"1.0.0\"\n\
         level = 11\n",
    );
    for name in inputs {
        text += &format!("\n[[ports.inputs]]\nname = \"{name}\"\n");
    }
    for (name, _) in outputs {
        text += &format!("\n[[ports.outputs]]\nname = \"{name}\"\n");
    }
    for (number, gate) in gates.iter().enumerate() {
        let words: Vec<&str> = gate.split(' ').collect();
        let operands: Vec<String> = words[2..].iter().map(|w| format!("\"{w}\"")).collect();
        text += &format!(
            "\n[[signals]]\nid = \"{}\"\n\n[[gates]]\nid = \"g{number}\"\nkind = \"{}\"\n\
             inputs = [{}]\noutput = \"{}\"\n",
            words[1],
            words[0],
            operands.join(", "),
            words[1]
        );
    }
    for (port, source) in outputs {
        text += &format!("\n[[outputs]]\nport = \"{port}\"\nsource = \"{source}\"\n");
    }
    if !wires.is_empty() {
        let listed: Vec<String> = wires
            .iter()
            .map(|(from, to)| format!("{{ from = \"{from}\", to = \"{to}\" }}"))
            .collect();
        text += &format!("\n[temporal]\nfeedback = [{}]\n", listed.join(", "));
    }
    parse_document(&text).unwrap().circuit
}

fn three_nots() -> Circuit {
    circuit(
        &["a"],
        &[("y", "n3")],
        &["NOT n1 a", "NOT n2 n1", "NOT n3 n2"],
        &[],
    )
}

/// y = x AND NOT x: 0 when calm, but not while NOT x catches up.
fn hazard() -> Circuit {
    circuit(&["x"], &[("y", "p")], &["NOT nx x", "AND p x nx"], &[])
}

#[test]
fn a_gate_answers_one_unit_after_its_input() {
    let mut chain = Timed::new(&three_nots(), &[]).unwrap();
    chain.settle(100).unwrap();
    let before = chain.output(0);
    chain.set_input(0, true);
    for _ in 0..2 {
        chain.tick();
        assert_eq!(chain.output(0), before);
    }
    chain.tick();
    assert_ne!(chain.output(0), before);
}

#[test]
fn settling_from_power_on_takes_the_length_of_the_chain() {
    let mut chain = Timed::new(&three_nots(), &[]).unwrap();
    assert_eq!(chain.settle(100), Ok(3));
    assert_eq!(chain.settle(100), Ok(0));
}

#[test]
fn at_power_on_everything_is_zero_and_a_not_rises_at_one() {
    let not = circuit(&["a"], &[("y", "n")], &["NOT n a"], &[]);
    let mut running = Timed::new(&not, &[]).unwrap();
    assert_eq!((running.time(), running.energy()), (0, 0));
    assert!(!running.output(0));
    assert_eq!(running.tick(), 1);
    assert!(running.output(0));
    assert_eq!((running.time(), running.energy()), (1, 1));
}

#[test]
fn a_not_that_reads_itself_oscillates_with_period_two() {
    let ring = circuit(
        &["x_previous"],
        &[("x", "n")],
        &["NOT n x_previous"],
        &[("x", "x_previous")],
    );
    let mut running = Timed::new(&ring, &[("x", "x_previous")]).unwrap();
    let mut seen = Vec::new();
    for _ in 0..4 {
        running.tick();
        seen.push(running.output(0));
    }
    assert_eq!(seen, [true, false, true, false]);
    assert_eq!(running.settle(100), Err(TemporalError::DoesNotSettle));
}

#[test]
fn a_and_of_x_and_not_x_glitches_for_one_unit() {
    let mut running = Timed::new(&hazard(), &[]).unwrap();
    running.settle(100).unwrap();
    assert!(!running.output(0));
    running.set_input(0, true);
    running.tick();
    assert!(running.output(0), "the pulse");
    running.tick();
    assert!(!running.output(0));
    assert_eq!(running.settle(100), Ok(0));
}

#[test]
fn energy_counts_every_change_of_a_gate() {
    let mut running = Timed::new(&hazard(), &[]).unwrap();
    running.settle(100).unwrap();
    let before = running.energy();
    running.set_input(0, true);
    running.settle(100).unwrap();
    // NOT x falls once; the AND rises and falls.
    assert_eq!(running.energy() - before, 3);
}

#[test]
fn a_loop_without_any_gate_is_refused() {
    let wires = [("b", "b_previous")];
    let pass = circuit(&["a", "b_previous"], &[("b", "b_previous")], &[], &wires);
    assert_eq!(
        Timed::new(&pass, &wires).err(),
        Some(TemporalError::LoopWithoutGate("b".to_string()))
    );
}

#[test]
fn the_same_inputs_give_the_same_time_and_energy() {
    let run = || {
        let mut running = Timed::new(&hazard(), &[]).unwrap();
        for value in [true, false, true, true, false] {
            running.set_input(0, value);
            running.settle(100).unwrap();
        }
        (running.time(), running.energy())
    };
    assert_eq!(run(), run());
}

#[test]
fn recompute_reaches_the_calm_values_without_time() {
    let mut settled = Timed::new(&three_nots(), &[]).unwrap();
    settled.settle(100).unwrap();
    let mut computed = Timed::new(&three_nots(), &[]).unwrap();
    computed.recompute();
    assert_eq!(computed.outputs(), settled.outputs());
    assert_eq!((computed.time(), computed.energy()), (0, 0));
    assert_eq!(computed.settle(100), Ok(0));
}
