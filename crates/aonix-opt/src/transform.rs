//! The closed catalog of behaviour-preserving transformations (Phase-6 MVP).
//!
//! Each [`Transform`] is a pure detector+rewriter over an immutable
//! [`Circuit`]: [`Transform::apply`] takes the `skip`-th opportunity, applies
//! the algebraically-sound rewrite, and returns the rebuilt circuit (or
//! `None`). It never decides whether the rewrite is *worth* it — that, and the
//! mandatory re-verification, is the [`optimize`](crate::optimize()) driver's job.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use aonix_core::circuit_model::{
    Circuit, CircuitBuilder, Gate, GateIdentifier, GateKind, Signal, SignalIdentifier,
    SignalReference,
};
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::{eval_nodes, exhaustive_blocks};

use crate::error::OptError;

/// Widest circuit whose truth tables are compared signal by signal: 2^16 rows.
const TABLE_INPUTS: usize = 16;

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
    /// A.2 — reuse an earlier signal with the same truth table. Covers
    /// absorption, identity, annihilation and constant subgraphs (B.2–B.4, G.1).
    RedundantGateElimination,
    /// C.2 — `OR(NOT a, NOT b) → NOT(AND(a, b))` and its dual.
    DeMorganPull,
    /// D.2 — `OR(AND(x, y), AND(x, z)) → AND(x, OR(y, z))`.
    FactorAndOutOfOr,
    /// D.4 — `AND(OR(x, y), OR(x, z)) → OR(x, AND(y, z))`.
    FactorOrOutOfAnd,
    /// F.1 — `(x·y)·z → x·(y·z)` when `x` is the deepest of the three.
    Reassociation,
}

impl TransformId {
    /// The catalog id from `docs/23` (e.g. `"A.1"`).
    pub fn canonical_id(self) -> &'static str {
        match self {
            TransformId::DeadSignalElimination => "A.1",
            TransformId::DoubleNegationElimination => "A.3",
            TransformId::Idempotence => "B.1",
            TransformId::CommonSubexpressionElimination => "E.1",
            TransformId::RedundantGateElimination => "A.2",
            TransformId::DeMorganPull => "C.2",
            TransformId::FactorAndOutOfOr => "D.2",
            TransformId::FactorOrOutOfAnd => "D.4",
            TransformId::Reassociation => "F.1",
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

/// The implemented transforms, in the order the driver tries them.
pub fn mvp_transforms() -> Vec<Box<dyn Transform>> {
    vec![
        Box::new(DoubleNegationElimination),
        Box::new(Idempotence),
        Box::new(CommonSubexpressionElimination),
        Box::new(RedundantGateElimination),
        Box::new(DeMorganPull),
        Box::new(Factoring {
            outer: GateKind::Or,
        }),
        Box::new(Factoring {
            outer: GateKind::And,
        }),
        Box::new(Reassociation),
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

/// `circuit` without what reaches no output and no group.
fn prune(circuit: Circuit) -> Result<Circuit, OptError> {
    Ok(DeadSignalElimination.apply(&circuit, 0)?.unwrap_or(circuit))
}

/// A.2: a gate computing what an earlier signal or input already computes is
/// replaced by it.
pub struct RedundantGateElimination;

impl Transform for RedundantGateElimination {
    fn id(&self) -> TransformId {
        TransformId::RedundantGateElimination
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let netlist = Netlist::new(circuit);
        let inputs = netlist.input_count();
        // shortcut: by exhaustive tables only; wider circuits keep what the
        // structural rules cannot see. Sampled signatures plus verification
        // would reach them when it matters.
        if inputs > TABLE_INPUTS {
            return Ok(None);
        }
        let mut tables = vec![Vec::new(); netlist.node_count()];
        for (words, _) in exhaustive_blocks(inputs) {
            for (table, word) in tables.iter_mut().zip(eval_nodes(&netlist, &words)) {
                table.push(word);
            }
        }
        let gate = |node: usize| {
            circuit
                .gate(&netlist.gate_ids()[node - inputs])
                .expect("gate of this circuit")
        };
        let reference = |node: usize| match circuit.inputs_in_order().get(node) {
            Some(port) => SignalReference::Port(port.identifier.clone()),
            None => SignalReference::InternalSignal(gate(node).output().clone()),
        };
        // Nodes are in topological order, so an earlier one never depends on a
        // later one: reading it closes no cycle.
        let mut first: HashMap<&[u64], usize> = HashMap::new();
        let opportunity = tables
            .iter()
            .enumerate()
            .filter_map(|(node, table)| {
                let earlier = *first.entry(table).or_insert(node);
                if earlier == node || node < inputs {
                    return None;
                }
                let (twin, by) = (gate(node), reference(earlier));
                may_replace(circuit, twin.output(), &by).then_some((twin, by))
            })
            .nth(skip);
        let Some((twin, by)) = opportunity else {
            return Ok(None);
        };
        replace(circuit, twin, &by)?.map(prune).transpose()
    }
}

/// Who drives each signal and how many gate inputs and ports read it, indexed
/// once: asking the circuit each time is quadratic.
struct Wiring<'a> {
    circuit: &'a Circuit,
    producers: HashMap<&'a SignalIdentifier, &'a Gate>,
    reads: HashMap<&'a SignalIdentifier, usize>,
}

impl<'a> Wiring<'a> {
    fn new(circuit: &'a Circuit) -> Self {
        let assigned = circuit
            .outputs_in_order()
            .iter()
            .filter_map(|port| circuit.output_assignment(&port.identifier));
        let mut reads = HashMap::new();
        for read in circuit.gates().flat_map(Gate::inputs).chain(assigned) {
            if let SignalReference::InternalSignal(signal) = read {
                *reads.entry(signal).or_default() += 1;
            }
        }
        Self {
            circuit,
            producers: circuit.gates().map(|gate| (gate.output(), gate)).collect(),
            reads,
        }
    }

    /// The gate behind `reference`, when one gate input is all that reads it
    /// and dropping its signal loses no tag and no group.
    fn private_producer(&self, reference: &SignalReference) -> Option<&'a Gate> {
        let SignalReference::InternalSignal(signal) = reference else {
            return None;
        };
        let tagged = self
            .circuit
            .signal(signal)
            .is_some_and(|declared| declared.semantic_tag.is_some());
        // The one reader is the gate asking: a port never asks.
        if self.reads.get(signal) != Some(&1) || tagged || is_grouped(self.circuit, signal) {
            return None;
        }
        self.producers.get(signal).copied()
    }

    /// The two gates feeding `gate`, both private to it.
    fn private_operands(&self, gate: &Gate) -> Option<(&'a Gate, &'a Gate)> {
        match gate.inputs() {
            [first, second] => Some((
                self.private_producer(first)?,
                self.private_producer(second)?,
            )),
            _ => None,
        }
    }
}

/// F.1: `(x·y)·z` becomes `x·(y·z)` when `x` is deeper than `y` and `z`: the
/// same gates, one level less under the outer one.
pub struct Reassociation;

impl Transform for Reassociation {
    fn id(&self) -> TransformId {
        TransformId::Reassociation
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let netlist = Netlist::new(circuit);
        let depths: HashMap<&str, usize> = netlist
            .gate_ids()
            .iter()
            .zip(&netlist.levels()[netlist.input_count()..])
            .map(|(id, &depth)| {
                let gate = circuit.gate(id).expect("gate of this circuit");
                (gate.output().as_str(), depth)
            })
            .collect();
        let depth = |reference: &SignalReference| match reference {
            SignalReference::Port(_) => 0,
            SignalReference::InternalSignal(signal) => depths[signal.as_str()],
        };
        let wiring = Wiring::new(circuit);
        let opportunity = circuit
            .gates()
            .filter(|gate| gate.kind() != GateKind::Not)
            .flat_map(|gate| (0..2).map(move |side| (gate, side)))
            .filter_map(|(gate, side)| {
                let inner = wiring.private_producer(&gate.inputs()[side])?;
                if inner.kind() != gate.kind() {
                    return None;
                }
                let [first, second] = inner.inputs() else {
                    return None;
                };
                let (x, y) = if depth(first) >= depth(second) {
                    (first, second)
                } else {
                    (second, first)
                };
                let z = &gate.inputs()[1 - side];
                (depth(y).max(depth(z)) < depth(x)).then_some((gate, x, y, z))
            })
            .nth(skip);
        let Some((gate, x, y, z)) = opportunity else {
            return Ok(None);
        };
        rewrite(
            circuit,
            gate,
            gate.kind(),
            &[Some(x), None],
            (gate.kind(), vec![y.clone(), z.clone()]),
        )
        .map(Some)
    }
}

fn dual(kind: GateKind) -> GateKind {
    match kind {
        GateKind::And => GateKind::Or,
        GateKind::Or => GateKind::And,
        GateKind::Not => GateKind::Not,
    }
}

/// `circuit` with `outer` turned into `kind` over `operands`, one of which may
/// be `None`: a new gate `inner` whose output takes that place.
fn rewrite(
    circuit: &Circuit,
    outer: &Gate,
    kind: GateKind,
    operands: &[Option<&SignalReference>],
    inner: (GateKind, Vec<SignalReference>),
) -> Result<Circuit, OptError> {
    let taken: BTreeSet<&str> = circuit
        .inputs_in_order()
        .iter()
        .chain(circuit.outputs_in_order())
        .map(|port| port.identifier.as_str())
        .chain(circuit.signals().map(|signal| signal.identifier.as_str()))
        .chain(circuit.gates().map(|gate| gate.identifier().as_str()))
        .collect();
    let fresh = |prefix: &str| {
        (0..)
            .map(|number| format!("{prefix}{number}"))
            .find(|name| !taken.contains(name.as_str()))
            .expect("there is always a free number")
    };
    let signal = SignalIdentifier::new(fresh("opt_s"))?;
    let mut builder = CircuitBuilder::from_circuit(circuit);
    builder.add_signal(Signal::new(signal.clone(), None, None))?;
    builder.add_gate(Gate::new(
        GateIdentifier::new(fresh("opt_g"))?,
        inner.0,
        inner.1,
        signal.clone(),
    )?)?;
    let new = SignalReference::InternalSignal(signal);
    let inputs = operands
        .iter()
        .map(|operand| operand.unwrap_or(&new).clone())
        .collect();
    builder.remove_gate(outer.identifier());
    builder.add_gate(Gate::new(
        outer.identifier().clone(),
        kind,
        inputs,
        outer.output().clone(),
    )?)?;
    prune(builder.finish()?)
}

/// C.2: `OR(NOT a, NOT b)` becomes `NOT(AND(a, b))`, and the dual, when
/// nothing else reads the two negations: three gates become two.
pub struct DeMorganPull;

impl Transform for DeMorganPull {
    fn id(&self) -> TransformId {
        TransformId::DeMorganPull
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let wiring = Wiring::new(circuit);
        let opportunity = circuit
            .gates()
            .filter_map(|gate| {
                let (first, second) = wiring.private_operands(gate)?;
                (first.kind() == GateKind::Not && second.kind() == GateKind::Not)
                    .then_some((gate, first, second))
            })
            .nth(skip);
        let Some((gate, first, second)) = opportunity else {
            return Ok(None);
        };
        let inner = vec![first.inputs()[0].clone(), second.inputs()[0].clone()];
        rewrite(
            circuit,
            gate,
            GateKind::Not,
            &[None],
            (dual(gate.kind()), inner),
        )
        .map(Some)
    }
}

/// D.2 and D.4: `OR(AND(x, y), AND(x, z))` becomes `AND(x, OR(y, z))`, and the
/// dual, when nothing else reads the two inner gates.
pub struct Factoring {
    /// The kind of the outer gate: OR for D.2, AND for D.4.
    pub outer: GateKind,
}

impl Transform for Factoring {
    fn id(&self) -> TransformId {
        match self.outer {
            GateKind::And => TransformId::FactorOrOutOfAnd,
            _ => TransformId::FactorAndOutOfOr,
        }
    }

    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        let shared = dual(self.outer);
        let wiring = Wiring::new(circuit);
        let opportunity = circuit
            .gates()
            .filter(|gate| gate.kind() == self.outer)
            .filter_map(|gate| {
                let (first, second) = wiring.private_operands(gate)?;
                if first.kind() != shared || second.kind() != shared {
                    return None;
                }
                let (left, right) = (first.inputs(), second.inputs());
                let (at, other) = (0..2)
                    .flat_map(|at| (0..2).map(move |other| (at, other)))
                    .find(|&(at, other)| left[at] == right[other])?;
                Some((gate, &left[at], &left[1 - at], &right[1 - other]))
            })
            .nth(skip);
        let Some((gate, common, y, z)) = opportunity else {
            return Ok(None);
        };
        rewrite(
            circuit,
            gate,
            shared,
            &[Some(common), None],
            (self.outer, vec![y.clone(), z.clone()]),
        )
        .map(Some)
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
