//! The closed catalog of behaviour-preserving transformations (Phase-6 MVP).
//!
//! Each [`Transform`] is a pure detector+rewriter over an immutable
//! [`Circuit`]: [`Transform::apply`] takes the `skip`-th opportunity, applies
//! the algebraically-sound rewrite, and returns the rebuilt circuit (or
//! `None`). It never decides whether the rewrite is *worth* it — that, and the
//! mandatory re-verification, is the [`optimize`](crate::optimize()) driver's job.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use aonix_core::circuit_model::{
    Circuit, CircuitBuilder, Gate, GateIdentifier, GateKind, SignalIdentifier, SignalReference,
};
use aonix_core::netlist::Netlist;

use crate::error::OptError;

/// Closed identity of each implemented transformation, mirroring `docs/23`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformId {
    /// A.1 — remove signals/gates unreachable from any output.
    DeadSignalElimination,
    /// A.3 — `NOT(NOT(x)) → x`.
    DoubleNegationElimination,
    /// B.1 — `AND(x, x) → x`, `OR(x, x) → x`.
    Idempotence,
    /// E.1 — merge two gates computing the same function.
    CommonSubexpressionElimination,
}

impl TransformId {
    /// The catalog id from `docs/23` (e.g. `"A.1"`).
    pub fn canonical_id(self) -> &'static str {
        match self {
            TransformId::DeadSignalElimination => "A.1",
            TransformId::DoubleNegationElimination => "A.3",
            TransformId::Idempotence => "B.1",
            TransformId::CommonSubexpressionElimination => "E.1",
        }
    }
}

/// A behaviour-preserving rewrite. It only proposes: the driver compares every
/// candidate with the original before accepting it.
pub trait Transform {
    fn id(&self) -> TransformId;

    /// `circuit` rewritten at the `skip`-th place (from 0) where this transform
    /// applies, or `None` when there are no more.
    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError>;
}

/// The transforms of the MVP, in the order the driver tries them.
pub fn mvp_transforms() -> Vec<Box<dyn Transform>> {
    vec![
        Box::new(DoubleNegationElimination),
        Box::new(Idempotence),
        Box::new(CommonSubexpressionElimination),
        Box::new(DeadSignalElimination),
    ]
}

/// Whether `signal` belongs to a semantic group.
fn is_grouped(circuit: &Circuit, signal: &SignalIdentifier) -> bool {
    circuit
        .semantic_groups()
        .iter()
        .flat_map(|group| &group.members)
        .any(|member| member.as_str() == signal.as_str())
}

/// Whether `removed` may be dropped in favour of `by` without losing meaning: it
/// belongs to no group (whose member must keep its driver) and its tag, if it
/// has one, is also on `by` (`docs/24` §U.3).
fn may_replace(circuit: &Circuit, removed: &SignalIdentifier, by: &SignalReference) -> bool {
    let tag = circuit
        .signal(removed)
        .and_then(|signal| signal.semantic_tag);
    let replacement_tag = match by {
        SignalReference::Port(port) => circuit
            .inputs_in_order()
            .iter()
            .find(|input| &input.identifier == port)
            .and_then(|input| input.semantic_tag),
        SignalReference::InternalSignal(signal) => circuit
            .signal(signal)
            .and_then(|signal| signal.semantic_tag),
    };
    !is_grouped(circuit, removed) && (tag.is_none() || tag == replacement_tag)
}

/// `circuit` without `gate`, with whatever read its output reading `by`.
fn replace(
    circuit: &Circuit,
    gate: &Gate,
    by: &SignalReference,
) -> Result<Option<Circuit>, OptError> {
    let mut builder = CircuitBuilder::from_circuit(circuit);
    builder.redirect(gate.output(), by);
    builder.remove_gate(gate.identifier());
    Ok(Some(builder.finish()?))
}

/// A.1: removes gates and signals that reach no output and no group.
pub struct DeadSignalElimination;

impl Transform for DeadSignalElimination {
    fn id(&self) -> TransformId {
        TransformId::DeadSignalElimination
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        // All the dead parts go at once: there is a single place to apply.
        if skip > 0 {
            return Ok(None);
        }
        let netlist = Netlist::new(circuit);
        let inputs = netlist.input_count();
        let driver = |id: &GateIdentifier| circuit.gate(id).expect("gate of this circuit").output();
        let grouped_nodes = netlist
            .gate_ids()
            .iter()
            .enumerate()
            .filter(|(_, id)| is_grouped(circuit, driver(id)))
            .map(|(position, _)| inputs + position);
        let live = netlist.cone(netlist.outputs().iter().copied().chain(grouped_nodes));

        let mut builder = CircuitBuilder::from_circuit(circuit);
        let mut driven = BTreeSet::new();
        for (position, id) in netlist.gate_ids().iter().enumerate() {
            if live[inputs + position] {
                driven.insert(driver(id));
            } else {
                builder.remove_gate(id);
            }
        }
        let mut removed = driven.len() < circuit.gate_count();
        for signal in circuit.signals() {
            if !driven.contains(&signal.identifier) && !is_grouped(circuit, &signal.identifier) {
                builder.remove_signal(&signal.identifier);
                removed = true;
            }
        }
        if !removed {
            return Ok(None);
        }
        Ok(Some(builder.finish()?))
    }
}

/// A.3: `NOT(NOT x)` becomes `x`.
pub struct DoubleNegationElimination;

impl Transform for DoubleNegationElimination {
    fn id(&self) -> TransformId {
        TransformId::DoubleNegationElimination
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let producers: BTreeMap<&SignalIdentifier, &Gate> =
            circuit.gates().map(|gate| (gate.output(), gate)).collect();
        let opportunity = circuit
            .gates()
            .filter_map(|outer| {
                let SignalReference::InternalSignal(inner_signal) = &outer.inputs()[0] else {
                    return None;
                };
                let inner = producers.get(inner_signal)?;
                let source = &inner.inputs()[0];
                (outer.kind() == GateKind::Not
                    && inner.kind() == GateKind::Not
                    && may_replace(circuit, outer.output(), source))
                .then_some((outer, source))
            })
            .nth(skip);
        match opportunity {
            Some((outer, source)) => replace(circuit, outer, source),
            None => Ok(None),
        }
    }
}

/// B.1: `AND(x, x)` and `OR(x, x)` become `x`.
pub struct Idempotence;

impl Transform for Idempotence {
    fn id(&self) -> TransformId {
        TransformId::Idempotence
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let opportunity = circuit
            .gates()
            .filter(|gate| {
                matches!(gate.kind(), GateKind::And | GateKind::Or)
                    && gate.inputs()[0] == gate.inputs()[1]
                    && may_replace(circuit, gate.output(), &gate.inputs()[0])
            })
            .nth(skip);
        match opportunity {
            Some(gate) => replace(circuit, gate, &gate.inputs()[0]),
            None => Ok(None),
        }
    }
}

/// E.1: two gates of the same kind over the same operands become one.
pub struct CommonSubexpressionElimination;

impl Transform for CommonSubexpressionElimination {
    fn id(&self) -> TransformId {
        TransformId::CommonSubexpressionElimination
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let mut first_seen: HashMap<(GateKind, Vec<String>), &SignalIdentifier> = HashMap::new();
        let opportunity = circuit
            .gates()
            .filter_map(|gate| {
                let key = (gate.kind(), normalized_inputs(gate));
                let Some(&keeper) = first_seen.get(&key) else {
                    first_seen.insert(key, gate.output());
                    return None;
                };
                let by = SignalReference::InternalSignal(keeper.clone());
                // shortcut: only the later twin is removed, so one that must
                // stay is kept even if the earlier one could go instead.
                may_replace(circuit, gate.output(), &by).then_some((gate, by))
            })
            .nth(skip);
        match opportunity {
            Some((gate, by)) => replace(circuit, gate, &by),
            None => Ok(None),
        }
    }
}

fn reference_key(reference: &SignalReference) -> String {
    match reference {
        SignalReference::Port(port) => format!("p:{}", port.as_str()),
        SignalReference::InternalSignal(signal) => format!("s:{}", signal.as_str()),
    }
}

/// Inputs as a sorted key, so `AND(a, b)` and `AND(b, a)` match (AND/OR are
/// commutative; NOT has a single input so order is irrelevant).
fn normalized_inputs(gate: &Gate) -> Vec<String> {
    let mut keys: Vec<String> = gate.inputs().iter().map(reference_key).collect();
    keys.sort();
    keys
}
