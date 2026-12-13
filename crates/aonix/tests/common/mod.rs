//! Test-only helpers shared by the integration tests.
#![allow(dead_code)]

use aonix::circuit_model::{
    Circuit, CircuitBuilder, Gate, GateIdentifier, GateKind, GroupIdentifier, Port, PortIdentifier,
    PortRole, SemanticGroup, SemanticGroupIdentifier, SemanticGroupKind, SemanticGroupMember,
    SemanticTag, Signal, SignalIdentifier, SignalReference,
};
use aonix::format::aoncir::{CircuitDocument, parse_document};
use aonix::testing::SplitMix64;

/// Ripple-carry adder of `bits` bits built only from AND/OR/NOT, 13 gates per
/// bit, mirroring `data/one_bit_full_adder.aoncir`.
///
/// Inputs: `operand_a_bit_*`, `operand_b_bit_*` (LSB first), `carry_input`.
/// Outputs: `sum_bit_*` (LSB first), `carry_output`.
pub fn ripple_carry_adder(bits: usize) -> Circuit {
    let mut builder = CircuitBuilder::new();
    for operand in ["operand_a", "operand_b"] {
        for bit in 0..bits {
            let port = bus_port(operand, bit, PortRole::Input, SemanticTag::OperandBit);
            builder.add_input_port(port).unwrap();
        }
    }
    let carry_input = plain_port("carry_input", PortRole::Input, Some(SemanticTag::Carry));
    builder.add_input_port(carry_input).unwrap();
    for bit in 0..bits {
        let port = bus_port("sum", bit, PortRole::Output, SemanticTag::SumBit);
        builder.add_output_port(port).unwrap();
    }
    let carry_output = plain_port("carry_output", PortRole::Output, Some(SemanticTag::Carry));
    builder.add_output_port(carry_output).unwrap();

    let mut carry = port_reference("carry_input");
    for bit in 0..bits {
        let a = port_reference(&format!("operand_a_bit_{bit}"));
        let b = port_reference(&format!("operand_b_bit_{bit}"));
        let mut gate = |name: &str, kind, inputs: &[&SignalReference]| {
            add_gate(&mut builder, &format!("{name}_{bit}"), kind, inputs)
        };
        let not_a = gate("a_negated", GateKind::Not, &[&a]);
        let not_b = gate("b_negated", GateKind::Not, &[&b]);
        let a_only = gate("a_and_not_b", GateKind::And, &[&a, &not_b]);
        let b_only = gate("not_a_and_b", GateKind::And, &[&not_a, &b]);
        let half = gate("half_sum", GateKind::Or, &[&a_only, &b_only]);
        let not_carry = gate("carry_negated", GateKind::Not, &[&carry]);
        let half_only = gate("half_and_not_carry", GateKind::And, &[&half, &not_carry]);
        let not_half = gate("half_negated", GateKind::Not, &[&half]);
        let carry_only = gate("not_half_and_carry", GateKind::And, &[&not_half, &carry]);
        let sum = gate("sum_internal", GateKind::Or, &[&half_only, &carry_only]);
        let a_and_b = gate("a_and_b", GateKind::And, &[&a, &b]);
        let half_and_carry = gate("half_and_carry", GateKind::And, &[&half, &carry]);
        carry = gate("carry_internal", GateKind::Or, &[&a_and_b, &half_and_carry]);
        builder
            .assign_output(port_id(&format!("sum_bit_{bit}")), sum)
            .unwrap();
    }
    builder
        .assign_output(port_id("carry_output"), carry)
        .unwrap();

    for (group, kind) in [
        ("operand_a", SemanticGroupKind::Operand),
        ("operand_b", SemanticGroupKind::Operand),
        ("sum", SemanticGroupKind::Bus),
    ] {
        let members = (0..bits)
            .map(|bit| SemanticGroupMember::new(format!("{group}_bit_{bit}")).unwrap())
            .collect();
        builder.add_semantic_group(SemanticGroup::new(
            SemanticGroupIdentifier::new(group).unwrap(),
            kind,
            members,
            bits as u32,
        ));
    }
    builder.finish().expect("generated adder is valid")
}

/// Alternating OR/AND chain over `inputs` inputs (`inputs - 1` gates), with an
/// optional `NOT(NOT x)` before the output so the optimizer has work to do.
/// Same shape as the measurements of finding H-13.
pub fn gate_chain(inputs: usize, double_negation: bool) -> Circuit {
    let mut builder = CircuitBuilder::new();
    for index in 0..inputs {
        let port = plain_port(&format!("input_{index}"), PortRole::Input, None);
        builder.add_input_port(port).unwrap();
    }
    let output = plain_port("chain_output", PortRole::Output, None);
    builder.add_output_port(output).unwrap();

    let mut last = port_reference("input_0");
    for index in 1..inputs {
        let kind = if index % 2 == 0 {
            GateKind::And
        } else {
            GateKind::Or
        };
        let next = port_reference(&format!("input_{index}"));
        last = add_gate(
            &mut builder,
            &format!("link_{index}"),
            kind,
            &[&last, &next],
        );
    }
    if double_negation {
        let once = add_gate(&mut builder, "negated_once", GateKind::Not, &[&last]);
        last = add_gate(&mut builder, "negated_twice", GateKind::Not, &[&once]);
    }
    builder
        .assign_output(port_id("chain_output"), last)
        .unwrap();
    builder.finish().expect("generated chain is valid")
}

/// Arithmetic truth for [`ripple_carry_adder`] with `N` bits.
pub fn adder_reference<const N: usize>(input: &[bool]) -> Vec<bool> {
    let number = |bits: &[bool]| {
        bits.iter()
            .rev()
            .fold(0u64, |value, &bit| value << 1 | u64::from(bit))
    };
    let total = number(&input[..N]) + number(&input[N..2 * N]) + u64::from(input[2 * N]);
    (0..=N).map(|bit| total >> bit & 1 == 1).collect()
}

fn port_id(name: &str) -> PortIdentifier {
    PortIdentifier::new(name).unwrap()
}

fn port_reference(name: &str) -> SignalReference {
    SignalReference::Port(port_id(name))
}

fn plain_port(name: &str, role: PortRole, tag: Option<SemanticTag>) -> Port {
    Port::new(port_id(name), role, tag, None, None)
}

fn bus_port(group: &str, bit: usize, role: PortRole, tag: SemanticTag) -> Port {
    Port::new(
        port_id(&format!("{group}_bit_{bit}")),
        role,
        Some(tag),
        Some(GroupIdentifier::new(group).unwrap()),
        Some(bit as u32),
    )
}

/// Adds gate `g_<name>` driving the new signal `<name>`.
fn add_gate(
    builder: &mut CircuitBuilder,
    name: &str,
    kind: GateKind,
    inputs: &[&SignalReference],
) -> SignalReference {
    let signal = SignalIdentifier::new(name).unwrap();
    builder
        .add_signal(Signal::new(signal.clone(), None, None))
        .unwrap();
    let inputs = inputs.iter().map(|&input| input.clone()).collect();
    let id = GateIdentifier::new(format!("g_{name}")).unwrap();
    builder
        .add_gate(Gate::new(id, kind, inputs, signal.clone()).unwrap())
        .unwrap();
    SignalReference::InternalSignal(signal)
}

/// Random acyclic circuit: 1 to 9 inputs, up to 39 gates, 1 to 4 outputs. Gate
/// ids are random so that their order says nothing about the topology.
pub fn random_circuit(seed: u64) -> Circuit {
    let mut rng = SplitMix64::new(seed);
    let mut below = |limit: usize| (rng.next_u64() % limit as u64) as usize;
    let mut builder = CircuitBuilder::new();
    let mut sources = Vec::new();
    for index in 0..1 + below(9) {
        let name = format!("input_{index}");
        builder
            .add_input_port(plain_port(&name, PortRole::Input, None))
            .unwrap();
        sources.push(port_reference(&name));
    }
    for index in 0..below(40) {
        let kind = [GateKind::And, GateKind::Or, GateKind::Not][below(3)];
        let inputs = match kind {
            GateKind::Not => vec![sources[below(sources.len())].clone()],
            _ => vec![
                sources[below(sources.len())].clone(),
                sources[below(sources.len())].clone(),
            ],
        };
        let signal = SignalIdentifier::new(format!("signal_{index}")).unwrap();
        builder
            .add_signal(Signal::new(signal.clone(), None, None))
            .unwrap();
        let id = format!("g_{}_{index}", below(1_000_000));
        let id = GateIdentifier::new(id).unwrap();
        builder
            .add_gate(Gate::new(id, kind, inputs, signal.clone()).unwrap())
            .unwrap();
        sources.push(SignalReference::InternalSignal(signal));
    }
    for index in 0..1 + below(4) {
        let name = format!("output_{index}");
        builder
            .add_output_port(plain_port(&name, PortRole::Output, None))
            .unwrap();
        let source = sources[below(sources.len())].clone();
        builder.assign_output(port_id(&name), source).unwrap();
    }
    builder.finish().expect("random circuit is valid")
}

pub const COMPUTER_INPUTS: [&str; 10] = [
    "in_data_0",
    "in_data_1",
    "in_data_2",
    "in_data_3",
    "in_data_4",
    "in_data_5",
    "in_data_6",
    "in_data_7",
    "in_valid",
    "out_ack",
];

/// A computer for the tests of the world (`aonix::verify::run`): the interface inputs plus `extra`, one gate per line of
/// `gates` (`KIND output inputs…`), the outputs as `(port, source)`.
pub fn computer(
    extra: &[&str],
    gates: &[&str],
    outputs: &[(&str, &str)],
    wires: &[(&str, &str)],
) -> CircuitDocument {
    let mut text = String::from(
        "[format]\nformat_version = \"1.0.0\"\n\n[meta]\nname = \"c\"\nversion = \"1.0.0\"\n\
         level = 13\n",
    );
    for name in COMPUTER_INPUTS.iter().chain(extra) {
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
    parse_document(&text).unwrap()
}

/// A signal that is 0 forever: it reads itself through a wire.
pub const ZERO: &str = "AND zero zero_previous zero_previous";
pub const ZERO_WIRE: (&str, &str) = ("zero_out", "zero_previous");

/// Everything the world sees comes straight back; `done` is 0. `changed`
/// gives other sources to some outputs, or drops one with an empty source.
pub fn echo_with(changed: &[(&str, &str)], extra_gates: &[&str]) -> CircuitDocument {
    let mut gates = vec![ZERO];
    gates.extend_from_slice(extra_gates);
    let data: Vec<(String, String)> = (0..8)
        .map(|bit| (format!("out_data_{bit}"), format!("in_data_{bit}")))
        .collect();
    let mut outputs: Vec<(&str, &str)> =
        data.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    outputs.extend([
        ("in_ack", "out_ack"),
        ("out_valid", "in_valid"),
        ("done", "zero"),
        ("zero_out", "zero"),
    ]);
    for (port, source) in changed {
        let at = outputs.iter().position(|(name, _)| name == port).unwrap();
        outputs[at].1 = source;
    }
    outputs.retain(|(_, source)| !source.is_empty());
    computer(&["zero_previous"], &gates, &outputs, &[ZERO_WIRE])
}
