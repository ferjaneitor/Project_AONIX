//! Deterministic bit-parallel simulator for [`Circuit`]s.
//!
//! There is a single evaluation routine, [`eval_block`]: it walks a compiled
//! [`Netlist`] once and computes 64 input vectors at the same time, one per bit
//! of a `u64`. AND, OR and NOT are `&`, `|` and `!` over whole words.
//! [`simulate`], [`simulate_batch`] and [`simulate_exhaustive`] only pack
//! vectors into words and unpack the results.
//!
//! The match on [`GateKind`] is exhaustive, so it is **impossible** to evaluate
//! a kind outside `{And, Or, Not}`, and no constant can sneak in.
//!
//! [`Circuit`]: aonix_core::circuit_model::Circuit
//! [`GateKind`]: aonix_core::circuit_model::GateKind

use aonix_core::circuit_model::{
    AonixError, AonixResult, Bit, Circuit, GateKind, InputVector, OutputVector,
};
use aonix_core::netlist::Netlist;

/// Evaluates 64 input vectors at once. Bit `lane` of `inputs[i]` is the value of
/// input port `i` in vector `lane`; the result holds one word per output port,
/// laid out the same way.
///
/// # Panics
///
/// If `inputs` does not hold one word per input port.
pub fn eval_block(netlist: &Netlist, inputs: &[u64]) -> Vec<u64> {
    let nodes = eval_nodes(netlist, inputs);
    netlist.outputs().iter().map(|&node| nodes[node]).collect()
}

/// [`eval_block`] keeping every node (the inputs, then each gate): what is
/// needed to explain an output, not only to read it.
///
/// # Panics
///
/// If `inputs` does not hold one word per input port.
pub fn eval_nodes(netlist: &Netlist, inputs: &[u64]) -> Vec<u64> {
    assert_eq!(
        inputs.len(),
        netlist.input_count(),
        "one word per input port"
    );
    let mut nodes = Vec::with_capacity(netlist.node_count());
    nodes.extend_from_slice(inputs);
    for gate in netlist.gates() {
        let (a, b) = (nodes[gate.a], nodes[gate.b]);
        nodes.push(match gate.kind {
            GateKind::And => a & b,
            GateKind::Or => a | b,
            GateKind::Not => !a,
        });
    }
    nodes
}

/// Every input combination of `input_count` ports, 64 at a time and in ascending
/// order: each item is the input words and how many of its lanes are
/// meaningful. Input `i` takes bit `i` of the combination number (LSB first,
/// `docs/24` §U.7). With fewer than six inputs the combinations repeat within
/// the single block.
///
/// `input_count` must be below 64; callers cap it at
/// [`MAX_EXHAUSTIVE_INPUT_BITS`].
pub fn exhaustive_blocks(input_count: usize) -> impl Iterator<Item = (Vec<u64>, usize)> {
    /// Bit `i` of the lane number, for the 64 lanes of a word.
    const LANE_BITS: [u64; 6] = [
        0xAAAA_AAAA_AAAA_AAAA,
        0xCCCC_CCCC_CCCC_CCCC,
        0xF0F0_F0F0_F0F0_F0F0,
        0xFF00_FF00_FF00_FF00,
        0xFFFF_0000_FFFF_0000,
        0xFFFF_FFFF_0000_0000,
    ];
    let total = 1u64 << input_count;
    (0..total.div_ceil(64)).map(move |block| {
        let words = (0..input_count)
            .map(|input| match LANE_BITS.get(input) {
                Some(&pattern) => pattern,
                // Inputs from the seventh on are constant within a block.
                None if (block >> (input - 6)) & 1 == 1 => u64::MAX,
                None => 0,
            })
            .collect();
        (words, total.min(64) as usize)
    })
}

/// The bits of one lane, one per word.
pub fn lane_bits(words: &[u64], lane: usize) -> impl Iterator<Item = bool> + '_ {
    words.iter().map(move |word| (word >> lane) & 1 == 1)
}

/// Simulates `circuit` on `input` and returns the [`OutputVector`].
///
/// The order of bits in the input vector follows the declaration order of
/// `[[ports.inputs]]`; the order of bits in the output vector follows the
/// declaration order of `[[ports.outputs]]`. Same circuit + same input ⇒ same
/// output, every time.
///
/// To simulate many vectors use [`simulate_batch`]: it compiles the circuit
/// only once.
///
/// # Errors
///
/// [`AonixError::InputVectorLengthMismatch`] if `input.len()` differs from the
/// number of declared input ports.
pub fn simulate(circuit: &Circuit, input: &InputVector) -> AonixResult<OutputVector> {
    let mut outputs = simulate_batch(circuit, std::slice::from_ref(input))?;
    Ok(outputs.remove(0))
}

/// Simulates `circuit` over every input vector in `inputs`, returning one
/// [`OutputVector`] per input in the same order.
///
/// # Errors
///
/// [`AonixError::InputVectorLengthMismatch`] for the first vector of the wrong
/// length; nothing is simulated in that case.
pub fn simulate_batch(circuit: &Circuit, inputs: &[InputVector]) -> AonixResult<Vec<OutputVector>> {
    let expected = circuit.input_count();
    if let Some(wrong) = inputs.iter().find(|input| input.len() != expected) {
        return Err(AonixError::InputVectorLengthMismatch {
            expected,
            given: wrong.len(),
        });
    }

    let netlist = Netlist::new(circuit);
    let mut outputs = Vec::with_capacity(inputs.len());
    for chunk in inputs.chunks(64) {
        let mut words = vec![0u64; expected];
        for (lane, input) in chunk.iter().enumerate() {
            for (word, bit) in words.iter_mut().zip(input.as_slice()) {
                *word |= u64::from(bit.is_one()) << lane;
            }
        }
        let results = eval_block(&netlist, &words);
        outputs.extend((0..chunk.len()).map(|lane| output_vector(&results, lane)));
    }
    Ok(outputs)
}

/// Upper bound on the number of input ports for which every combination is
/// enumerated, here and everywhere in the workspace. Beyond this, targeted or
/// random testing takes over.
pub const MAX_EXHAUSTIVE_INPUT_BITS: usize = 20;

/// Computes the **full truth table** of `circuit`: each of the 2^n input
/// combinations (n = number of input ports) paired with its output vector, in
/// the order of [`exhaustive_blocks`].
///
/// # Errors
///
/// [`AonixError::ExhaustiveInputTooLarge`] when the circuit has more than
/// [`MAX_EXHAUSTIVE_INPUT_BITS`] input ports.
pub fn simulate_exhaustive(circuit: &Circuit) -> AonixResult<Vec<(InputVector, OutputVector)>> {
    let input_count = circuit.input_count();
    if input_count > MAX_EXHAUSTIVE_INPUT_BITS {
        return Err(AonixError::ExhaustiveInputTooLarge {
            inputs: input_count,
            max: MAX_EXHAUSTIVE_INPUT_BITS,
        });
    }

    let netlist = Netlist::new(circuit);
    let mut table = Vec::with_capacity(1 << input_count);
    for (words, lanes) in exhaustive_blocks(input_count) {
        let results = eval_block(&netlist, &words);
        table.extend((0..lanes).map(|lane| {
            let input = InputVector::new(lane_bits(&words, lane).map(Bit).collect());
            (input, output_vector(&results, lane))
        }));
    }
    Ok(table)
}

fn output_vector(words: &[u64], lane: usize) -> OutputVector {
    OutputVector::new(lane_bits(words, lane).map(Bit).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aonix_core::circuit_model::{
        CircuitBuilder, Gate, GateIdentifier, Port, PortIdentifier, PortRole, Signal,
        SignalIdentifier, SignalReference,
    };

    /// Outputs `a AND b`, `a OR b` and `NOT a`.
    fn one_of_each_primitive() -> Netlist {
        let port = |name: &str, role| {
            Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None)
        };
        let a = SignalReference::Port(PortIdentifier::new("a").unwrap());
        let b = SignalReference::Port(PortIdentifier::new("b").unwrap());
        let mut builder = CircuitBuilder::new();
        builder.add_input_port(port("a", PortRole::Input)).unwrap();
        builder.add_input_port(port("b", PortRole::Input)).unwrap();
        for (name, kind, inputs) in [
            ("both", GateKind::And, vec![a.clone(), b.clone()]),
            ("either", GateKind::Or, vec![a.clone(), b.clone()]),
            ("neither_a", GateKind::Not, vec![a.clone()]),
        ] {
            let output = PortIdentifier::new(format!("out_{name}")).unwrap();
            let signal = SignalIdentifier::new(name).unwrap();
            builder
                .add_output_port(port(output.as_str(), PortRole::Output))
                .unwrap();
            builder
                .add_signal(Signal::new(signal.clone(), None, None))
                .unwrap();
            let id = GateIdentifier::new(format!("g_{name}")).unwrap();
            builder
                .add_gate(Gate::new(id, kind, inputs, signal.clone()).unwrap())
                .unwrap();
            builder
                .assign_output(output, SignalReference::InternalSignal(signal))
                .unwrap();
        }
        Netlist::new(&builder.finish().unwrap())
    }

    #[test]
    fn each_primitive_evaluates_every_lane() {
        let a = 0b1100;
        let b = 0b1010;
        let outputs = eval_block(&one_of_each_primitive(), &[a, b]);
        assert_eq!(outputs, [0b1000, 0b1110, !a]);
    }

    #[test]
    fn exhaustive_blocks_enumerate_every_combination_in_order() {
        for input_count in [1, 3, 6, 8] {
            let mut combinations = Vec::new();
            for (words, lanes) in exhaustive_blocks(input_count) {
                for lane in 0..lanes {
                    let number = lane_bits(&words, lane)
                        .enumerate()
                        .fold(0u64, |value, (index, bit)| value | u64::from(bit) << index);
                    combinations.push(number);
                }
            }
            let expected: Vec<u64> = (0..1u64 << input_count).collect();
            assert_eq!(combinations, expected, "{input_count} inputs");
        }
    }
}
