//! Random circuits through the optimizer. The driver throws away a rewrite that
//! changes the behaviour, which would hide a wrong rule: here none may happen.

use aonix::circuit_model::{
    Circuit, CircuitBuilder, Gate, GateIdentifier, GateKind, Port, PortIdentifier, PortRole,
    Signal, SignalIdentifier, SignalReference,
};
use aonix::eval::{DEFAULT_RANKING, evaluate, is_strictly_better};
use aonix::opt::{StepOutcome, optimize};
use aonix::simulation::simulate_exhaustive;
use aonix::testing::SplitMix64;

/// Few inputs and many gates over recent signals: repeats, negations of
/// negations and shared operands come up often.
fn random_circuit(random: &mut SplitMix64) -> Circuit {
    let mut below = |limit: usize| (random.next_u64() % limit as u64) as usize;
    let inputs = 2 + below(3);
    let gates = 1 + below(30);
    let mut builder = CircuitBuilder::new();
    let mut sources = Vec::new();
    for n in 0..inputs {
        let name = PortIdentifier::new(format!("in{n}")).unwrap();
        sources.push(SignalReference::Port(name.clone()));
        builder
            .add_input_port(Port::new(name, PortRole::Input, None, None, None))
            .unwrap();
    }
    for n in 0..gates {
        let signal = SignalIdentifier::new(format!("s{n}")).unwrap();
        builder
            .add_signal(Signal::new(signal.clone(), None, None))
            .unwrap();
        let kind = [GateKind::And, GateKind::Or, GateKind::Not][below(3)];
        let mut pick = || {
            let recent = sources.len().min(6);
            sources[sources.len() - 1 - below(recent)].clone()
        };
        let operands = match kind {
            GateKind::Not => vec![pick()],
            _ => vec![pick(), pick()],
        };
        let id = GateIdentifier::new(format!("g{n}")).unwrap();
        builder
            .add_gate(Gate::new(id, kind, operands, signal.clone()).unwrap())
            .unwrap();
        sources.push(SignalReference::InternalSignal(signal));
    }
    for n in 0..1 + below(3) {
        let name = PortIdentifier::new(format!("out{n}")).unwrap();
        builder
            .add_output_port(Port::new(name.clone(), PortRole::Output, None, None, None))
            .unwrap();
        let recent = sources.len().min(5);
        let source = sources[sources.len() - 1 - below(recent)].clone();
        builder.assign_output(name, source).unwrap();
    }
    builder.finish().unwrap()
}

#[test]
fn every_rewrite_of_a_random_circuit_keeps_its_behaviour() {
    let mut random = SplitMix64::new(14);
    let mut applied = std::collections::BTreeSet::new();
    for case in 0..600 {
        let original = random_circuit(&mut random);
        let report = optimize(&original).unwrap();
        for step in &report.log {
            if step.outcome == StepOutcome::Accepted {
                applied.insert(step.transform.canonical_id());
            }
            assert!(
                !matches!(step.outcome, StepOutcome::RejectedRegression { .. }),
                "case {case}: {} changed the behaviour",
                step.transform.canonical_id()
            );
        }
        assert_eq!(
            simulate_exhaustive(&report.circuit).unwrap(),
            simulate_exhaustive(&original).unwrap(),
            "case {case}"
        );
        assert!(
            !is_strictly_better(&evaluate(&original), &report.metrics_final, DEFAULT_RANKING),
            "case {case}: it got worse"
        );
        // A fixpoint: there is nothing left to do.
        let again = optimize(&report.circuit).unwrap();
        assert!(!again.improved, "case {case}");
    }
    // The circuits are varied enough to reach the rules that add gates.
    for rule in [
        "A.1", "A.2", "A.3", "B.1", "C.2", "D.2", "D.4", "E.1", "F.1",
    ] {
        assert!(applied.contains(rule), "{rule} never applied: {applied:?}");
    }
}
