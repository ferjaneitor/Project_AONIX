//! Compiled form of a [`Circuit`]: dense node indices in topological order.
//!
//! A circuit is the readable truth; a netlist is what graph algorithms walk.
//! Node `i < input_count` is input port `i`; node `input_count + g` is the
//! output of gate `g`. A gate is stored after everything it reads, so one
//! forward pass over [`Netlist::gates`] evaluates the whole circuit.

use std::collections::{BTreeMap, BTreeSet};

use crate::circuit_model::{Circuit, GateIdentifier, GateKind, SignalReference};

/// A gate reduced to what evaluation needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetlistGate {
    pub kind: GateKind,
    /// Node read by the gate.
    pub a: usize,
    /// Second operand; equal to `a` for NOT.
    pub b: usize,
}

/// Read-only compiled circuit. Build it once and walk it many times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Netlist {
    input_count: usize,
    gates: Vec<NetlistGate>,
    gate_ids: Vec<GateIdentifier>,
    outputs: Vec<usize>,
    levels: Vec<usize>,
    fan_out: Vec<usize>,
    live: Vec<bool>,
}

impl Netlist {
    /// Compiles `circuit`. It cannot fail: a [`Circuit`] is acyclic and every
    /// signal it reads has exactly one producer.
    pub fn new(circuit: &Circuit) -> Self {
        // Kahn's algorithm. The ready set is sorted, so the order depends only
        // on the circuit.
        let producers: BTreeMap<&str, &GateIdentifier> = circuit
            .gates()
            .map(|gate| (gate.output().as_str(), gate.identifier()))
            .collect();
        let mut pending: BTreeMap<&GateIdentifier, usize> = BTreeMap::new();
        let mut readers: BTreeMap<&GateIdentifier, Vec<&GateIdentifier>> = BTreeMap::new();
        for gate in circuit.gates() {
            let waiting = pending.entry(gate.identifier()).or_default();
            for input in gate.inputs() {
                if let SignalReference::InternalSignal(signal) = input {
                    *waiting += 1;
                    let producer = producers[signal.as_str()];
                    readers.entry(producer).or_default().push(gate.identifier());
                }
            }
        }
        let mut ready: BTreeSet<&GateIdentifier> = pending
            .iter()
            .filter(|&(_, &waiting)| waiting == 0)
            .map(|(&id, _)| id)
            .collect();

        // Port and signal names share one namespace, so one map resolves both.
        let mut node_of: BTreeMap<&str, usize> = circuit
            .inputs_in_order()
            .iter()
            .enumerate()
            .map(|(node, port)| (port.identifier.as_str(), node))
            .collect();
        let node = |reference: &SignalReference, node_of: &BTreeMap<&str, usize>| match reference {
            SignalReference::Port(port) => node_of[port.as_str()],
            SignalReference::InternalSignal(signal) => node_of[signal.as_str()],
        };

        let input_count = circuit.input_count();
        let mut gates = Vec::with_capacity(circuit.gate_count());
        let mut gate_ids = Vec::with_capacity(circuit.gate_count());
        let mut levels = vec![0; input_count];
        while let Some(id) = ready.pop_first() {
            let gate = circuit.gate(id).expect("id comes from the circuit");
            let a = node(&gate.inputs()[0], &node_of);
            let b = match gate.kind() {
                GateKind::Not => a,
                GateKind::And | GateKind::Or => node(&gate.inputs()[1], &node_of),
            };
            node_of.insert(gate.output().as_str(), input_count + gates.len());
            levels.push(1 + levels[a].max(levels[b]));
            gates.push(NetlistGate {
                kind: gate.kind(),
                a,
                b,
            });
            gate_ids.push(id.clone());
            for &reader in readers.get(id).into_iter().flatten() {
                let waiting = pending.get_mut(reader).expect("reader is a gate");
                *waiting -= 1;
                if *waiting == 0 {
                    ready.insert(reader);
                }
            }
        }
        assert_eq!(gates.len(), circuit.gate_count(), "a circuit is acyclic");

        let outputs: Vec<usize> = circuit
            .outputs_in_order()
            .iter()
            .map(|port| {
                let source = circuit
                    .output_assignment(&port.identifier)
                    .expect("every output port is assigned");
                node(source, &node_of)
            })
            .collect();

        let mut fan_out = vec![0; levels.len()];
        for gate in &gates {
            fan_out[gate.a] += 1;
            if gate.kind != GateKind::Not {
                fan_out[gate.b] += 1;
            }
        }
        for &output in &outputs {
            fan_out[output] += 1;
        }

        let mut netlist = Self {
            input_count,
            gates,
            gate_ids,
            outputs,
            levels,
            fan_out,
            live: Vec::new(),
        };
        netlist.live = netlist.cone(netlist.outputs.iter().copied());
        netlist
    }

    /// Which nodes the `roots` depend on, the roots included.
    pub fn cone(&self, roots: impl IntoIterator<Item = usize>) -> Vec<bool> {
        let mut inside = vec![false; self.node_count()];
        for root in roots {
            inside[root] = true;
        }
        // Readers come after what they read, so one backward pass is enough.
        for (position, gate) in self.gates.iter().enumerate().rev() {
            if inside[self.input_count + position] {
                inside[gate.a] = true;
                inside[gate.b] = true;
            }
        }
        inside
    }

    pub fn input_count(&self) -> usize {
        self.input_count
    }

    /// Number of nodes: inputs plus gates.
    pub fn node_count(&self) -> usize {
        self.input_count + self.gates.len()
    }

    /// Gates in topological order; ties are broken by gate identifier.
    pub fn gates(&self) -> &[NetlistGate] {
        &self.gates
    }

    /// Identifier of each gate, in the order of [`Netlist::gates`].
    pub fn gate_ids(&self) -> &[GateIdentifier] {
        &self.gate_ids
    }

    /// Node feeding each output port, in declared order.
    pub fn outputs(&self) -> &[usize] {
        &self.outputs
    }

    /// Logic depth of each node: inputs are 0, a gate is one more than its
    /// deepest operand.
    pub fn levels(&self) -> &[usize] {
        &self.levels
    }

    /// How many gate inputs and output ports read each node.
    pub fn fan_out(&self) -> &[usize] {
        &self.fan_out
    }

    /// Whether each node can reach an output port.
    pub fn live(&self) -> &[bool] {
        &self.live
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit_model::{
        CircuitBuilder, Gate, Port, PortIdentifier, PortRole, Signal, SignalIdentifier,
    };

    /// `gates` are `(id, kind, operands, output)`; a name starting with `s` is a
    /// signal, anything else an input port.
    fn circuit(
        inputs: &[&str],
        gates: &[(&str, GateKind, &[&str], &str)],
        outputs: &[(&str, &str)],
    ) -> Circuit {
        let port = |name: &str, role| {
            Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None)
        };
        let reference = |name: &str| {
            if name.starts_with('s') {
                SignalReference::InternalSignal(SignalIdentifier::new(name).unwrap())
            } else {
                SignalReference::Port(PortIdentifier::new(name).unwrap())
            }
        };
        let mut builder = CircuitBuilder::new();
        for &name in inputs {
            builder.add_input_port(port(name, PortRole::Input)).unwrap();
        }
        for &(name, _) in outputs {
            builder
                .add_output_port(port(name, PortRole::Output))
                .unwrap();
        }
        for &(id, kind, operands, output) in gates {
            let signal = SignalIdentifier::new(output).unwrap();
            builder
                .add_signal(Signal::new(signal.clone(), None, None))
                .unwrap();
            let operands = operands.iter().map(|&name| reference(name)).collect();
            let id = GateIdentifier::new(id).unwrap();
            builder
                .add_gate(Gate::new(id, kind, operands, signal).unwrap())
                .unwrap();
        }
        for &(name, source) in outputs {
            builder
                .assign_output(PortIdentifier::new(name).unwrap(), reference(source))
                .unwrap();
        }
        builder.finish().unwrap()
    }

    fn ids(netlist: &Netlist) -> Vec<&str> {
        netlist.gate_ids().iter().map(|id| id.as_str()).collect()
    }

    #[test]
    fn a_gate_comes_after_what_it_reads_even_if_its_id_sorts_first() {
        let netlist = Netlist::new(&circuit(
            &["a"],
            &[
                ("g_a", GateKind::Not, &["s_first"], "s_second"),
                ("g_z", GateKind::Not, &["a"], "s_first"),
            ],
            &[("y", "s_second")],
        ));
        assert_eq!(ids(&netlist), ["g_z", "g_a"]);
        assert_eq!(netlist.gates()[1].a, 1, "g_a reads the node of g_z");
    }

    #[test]
    fn independent_gates_are_ordered_by_identifier() {
        let netlist = Netlist::new(&circuit(
            &["a", "b", "c"],
            &[
                ("g_gamma", GateKind::Not, &["c"], "s_c"),
                ("g_alpha", GateKind::Not, &["a"], "s_a"),
                ("g_beta", GateKind::Not, &["b"], "s_b"),
            ],
            &[("x", "s_a"), ("y", "s_b"), ("z", "s_c")],
        ));
        assert_eq!(ids(&netlist), ["g_alpha", "g_beta", "g_gamma"]);
    }

    #[test]
    fn a_wire_needs_no_gate() {
        let netlist = Netlist::new(&circuit(&["a"], &[], &[("y", "a")]));
        assert_eq!(netlist.node_count(), 1);
        assert_eq!(netlist.outputs(), [0]);
        assert_eq!(netlist.fan_out(), [1]);
        assert_eq!(netlist.live(), [true]);
    }

    #[test]
    fn levels_fan_out_and_liveness() {
        let netlist = Netlist::new(&circuit(
            &["a", "b"],
            &[
                ("g_and", GateKind::And, &["a", "a"], "s_and"),
                ("g_dead", GateKind::Or, &["a", "b"], "s_dead"),
                ("g_not", GateKind::Not, &["s_and"], "s_not"),
            ],
            &[("y", "s_not"), ("z", "a")],
        ));
        // Nodes: a, b, g_and, g_dead, g_not.
        assert_eq!(ids(&netlist), ["g_and", "g_dead", "g_not"]);
        assert_eq!(netlist.outputs(), [4, 0]);
        assert_eq!(netlist.levels(), [0, 0, 1, 1, 2]);
        // `a` feeds both inputs of the AND, the OR and output z.
        assert_eq!(netlist.fan_out(), [4, 1, 1, 0, 1]);
        assert_eq!(netlist.live(), [true, false, true, false, true]);
    }
}
