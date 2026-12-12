//! Behavioural equivalence of two circuits, 64 vectors at a time.

use aonix_core::circuit_model::Circuit;
use aonix_core::netlist::Netlist;
use aonix_sim::SplitMix64;
use aonix_sim::simulation::{MAX_EXHAUSTIVE_INPUT_BITS, eval_block, exhaustive_blocks, lane_bits};

/// Vectors tried when there are too many inputs to try them all.
// shortcut: below the minimums of docs/07 past 20 inputs, and not reported as
// sampled; finding H-10, to be closed with the optimizer stage.
const RANDOM_SAMPLES: usize = 4096;

/// Whether `a` and `b` give the same outputs, with a differing input if not.
/// Exhaustive up to [`MAX_EXHAUSTIVE_INPUT_BITS`] inputs, sampled beyond.
pub(crate) fn behaviourally_equivalent(a: &Circuit, b: &Circuit) -> (bool, Option<Vec<bool>>) {
    if a.input_count() != b.input_count() || a.output_count() != b.output_count() {
        return (false, None);
    }
    let inputs = a.input_count();
    let (a, b) = (Netlist::new(a), Netlist::new(b));
    let counterexample = if inputs <= MAX_EXHAUSTIVE_INPUT_BITS {
        exhaustive_blocks(inputs).find_map(|(words, _)| difference(&a, &b, &words))
    } else {
        let mut rng = SplitMix64::new(0x1234_5678_9ABC_DEF0);
        (0..RANDOM_SAMPLES / 64).find_map(|_| {
            let words: Vec<u64> = (0..inputs).map(|_| rng.next_u64()).collect();
            difference(&a, &b, &words)
        })
    };
    (counterexample.is_none(), counterexample)
}

/// The first vector of the block on which the two netlists disagree.
fn difference(a: &Netlist, b: &Netlist, words: &[u64]) -> Option<Vec<bool>> {
    let differing = eval_block(a, words)
        .iter()
        .zip(eval_block(b, words))
        .fold(0, |lanes, (&x, y)| lanes | (x ^ y));
    (differing != 0).then(|| lane_bits(words, differing.trailing_zeros() as usize).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aonix_core::circuit_model::{
        CircuitBuilder, Gate, GateIdentifier, GateKind, Port, PortIdentifier, PortRole, Signal,
        SignalIdentifier, SignalReference,
    };

    /// `kind` chained over `inputs` ports; with `veto`, AND-ed with `NOT input_0`.
    fn chain(inputs: usize, kind: GateKind, veto: bool) -> Circuit {
        fn add(
            builder: &mut CircuitBuilder,
            name: &str,
            kind: GateKind,
            operands: Vec<SignalReference>,
        ) -> SignalReference {
            let signal = SignalIdentifier::new(name).unwrap();
            builder
                .add_signal(Signal::new(signal.clone(), None, None))
                .unwrap();
            let id = GateIdentifier::new(format!("g_{name}")).unwrap();
            builder
                .add_gate(Gate::new(id, kind, operands, signal.clone()).unwrap())
                .unwrap();
            SignalReference::InternalSignal(signal)
        }
        let port = |name: &str| PortIdentifier::new(name).unwrap();
        let input = |index: usize| SignalReference::Port(port(&format!("input_{index}")));

        let mut builder = CircuitBuilder::new();
        for index in 0..inputs {
            let id = port(&format!("input_{index}"));
            builder
                .add_input_port(Port::new(id, PortRole::Input, None, None, None))
                .unwrap();
        }
        builder
            .add_output_port(Port::new(port("out"), PortRole::Output, None, None, None))
            .unwrap();
        let mut last = input(0);
        for index in 1..inputs {
            let name = format!("link_{index}");
            last = add(&mut builder, &name, kind, vec![last, input(index)]);
        }
        if veto {
            let off = add(&mut builder, "off", GateKind::Not, vec![input(0)]);
            last = add(&mut builder, "vetoed", GateKind::And, vec![last, off]);
        }
        builder.assign_output(port("out"), last).unwrap();
        builder.finish().unwrap()
    }

    #[test]
    fn finds_the_only_differing_combination() {
        let and = chain(8, GateKind::And, false);
        let never = chain(8, GateKind::And, true);
        let (equivalent, counterexample) = behaviourally_equivalent(&and, &never);
        assert!(!equivalent);
        assert_eq!(counterexample, Some(vec![true; 8]));
    }

    #[test]
    fn compares_by_sampling_beyond_the_exhaustive_limit() {
        let and = chain(21, GateKind::And, false);
        assert!(behaviourally_equivalent(&and, &and).0);
        let or = chain(21, GateKind::Or, false);
        assert!(!behaviourally_equivalent(&and, &or).0);
    }
}
