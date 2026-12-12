//! The visual model of `docs/09`: one node per gate and port, one edge per
//! connection, columns by logical depth. It mirrors the circuit and adds nothing.

use std::collections::BTreeSet;

use aonix_core::circuit_model::{Circuit, GateKind};
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::eval_nodes;

/// Width of a node; edges leave and arrive at its sides.
pub(crate) const NODE_WIDTH: f64 = 60.0;
const COLUMN: f64 = 140.0;
const ROW: f64 = 60.0;
const MARGIN: f64 = 60.0;
/// Vertical distance of each operand of a two-input gate from its centre.
const PIN: f64 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Input,
    Output,
    And,
    Or,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    /// Port name or gate id.
    pub id: String,
    /// Logical depth; outputs sit in the last column.
    pub column: usize,
    pub x: f64,
    pub y: f64,
    /// On the deepest path to an output.
    pub critical: bool,
    /// A gate that reaches no output.
    pub dead: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    /// The port or signal it carries.
    pub signal: String,
    /// Orthogonal segments, left to right.
    pub path: Vec<(f64, f64)>,
}

/// Nodes come in a fixed order: input ports, gates (topological), output ports.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualModel {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub width: f64,
    pub height: f64,
}

impl VisualModel {
    /// The nodes the output port `output` depends on, itself included; empty if
    /// there is no such port.
    pub fn cone(&self, output: &str) -> Vec<usize> {
        self.nodes
            .iter()
            .position(|node| node.kind == NodeKind::Output && node.id == output)
            .map_or_else(Vec::new, |at| self.cone_of(at))
    }

    /// The nodes that node `at` depends on, itself included.
    pub fn cone_of(&self, at: usize) -> Vec<usize> {
        let mut pending = vec![at];
        let mut inside = BTreeSet::new();
        while let Some(node) = pending.pop() {
            if inside.insert(node) {
                let feeding = self.edges.iter().filter(|edge| edge.to == node);
                pending.extend(feeding.map(|edge| edge.from));
            }
        }
        inside.into_iter().collect()
    }
}

/// Deterministic layered layout.
pub fn layout(circuit: &Circuit) -> VisualModel {
    let netlist = Netlist::new(circuit);
    let inputs = netlist.input_count();
    let levels = netlist.levels();
    // One column past the deepest node, dead ones included.
    let last = 1 + levels.iter().copied().max().unwrap_or(0);

    // What feeds each node, and the signal that does it.
    let signal_of = |node: usize| match node.checked_sub(inputs) {
        None => circuit.inputs_in_order()[node].identifier.as_str(),
        Some(gate) => circuit
            .gate(&netlist.gate_ids()[gate])
            .expect("the netlist comes from the circuit")
            .output()
            .as_str(),
    };
    let mut nodes = Vec::new();
    let mut feeds: Vec<Vec<usize>> = Vec::new();
    let node = |kind, id: &str, column| Node {
        kind,
        id: id.to_string(),
        column,
        x: 0.0,
        y: 0.0,
        critical: false,
        dead: false,
    };
    for port in circuit.inputs_in_order() {
        nodes.push(node(NodeKind::Input, port.identifier.as_str(), 0));
        feeds.push(Vec::new());
    }
    for (number, gate) in netlist.gates().iter().enumerate() {
        let (kind, operands) = match gate.kind {
            GateKind::And => (NodeKind::And, vec![gate.a, gate.b]),
            GateKind::Or => (NodeKind::Or, vec![gate.a, gate.b]),
            GateKind::Not => (NodeKind::Not, vec![gate.a]),
        };
        let at = inputs + number;
        let mut drawn = node(kind, netlist.gate_ids()[number].as_str(), levels[at]);
        drawn.dead = !netlist.live()[at];
        nodes.push(drawn);
        feeds.push(operands);
    }
    for (port, &source) in circuit.outputs_in_order().iter().zip(netlist.outputs()) {
        nodes.push(node(NodeKind::Output, port.identifier.as_str(), last));
        feeds.push(vec![source]);
    }

    // Rows: inputs as declared; every later column by where its operands are.
    let mut row = vec![0.0_f64; nodes.len()];
    for column in 0..=last {
        let mut members: Vec<usize> = (0..nodes.len())
            .filter(|&at| nodes[at].column == column)
            .collect();
        if column > 0 {
            let centre = |at: usize| {
                let total: f64 = feeds[at].iter().map(|&from| row[from]).sum();
                total / feeds[at].len().max(1) as f64
            };
            members.sort_by(|&a, &b| {
                centre(a)
                    .total_cmp(&centre(b))
                    .then_with(|| nodes[a].id.cmp(&nodes[b].id))
            });
        }
        for (place, &at) in members.iter().enumerate() {
            row[at] = place as f64;
        }
    }
    for (at, node) in nodes.iter_mut().enumerate() {
        node.x = MARGIN + node.column as f64 * COLUMN;
        node.y = MARGIN + row[at] * ROW;
    }

    let mut edges = Vec::new();
    for (to, operands) in feeds.iter().enumerate() {
        for (pin, &from) in operands.iter().enumerate() {
            let offset = match operands.len() {
                2 => [-PIN, PIN][pin],
                _ => 0.0,
            };
            let start = (nodes[from].x + NODE_WIDTH / 2.0, nodes[from].y);
            let end = (nodes[to].x - NODE_WIDTH / 2.0, nodes[to].y + offset);
            // Different sources turn at different places, to keep them apart.
            let turn = end.0 - 14.0 - (from % 8) as f64 * 6.0;
            let path = if nodes[to].column == nodes[from].column + 1 {
                vec![start, (turn, start.1), (turn, end.1), end]
            } else {
                // A longer wire would cross the nodes of its row: it goes
                // along the free strip under that row instead.
                let down = start.0 + 8.0 + (from % 5) as f64 * 5.0;
                let strip = nodes[from].y + 34.0 + (from % 4) as f64 * 2.0;
                vec![
                    start,
                    (down, start.1),
                    (down, strip),
                    (turn, strip),
                    (turn, end.1),
                    end,
                ]
            };
            edges.push(Edge {
                from,
                to,
                signal: signal_of(from).to_string(),
                path,
            });
        }
    }

    mark_critical(&mut nodes, &feeds);
    let height = nodes.iter().map(|node| node.y).fold(0.0, f64::max) + MARGIN;
    VisualModel {
        nodes,
        edges,
        width: MARGIN * 2.0 + last as f64 * COLUMN,
        height,
    }
}

/// One deepest path into an output: from it, always the deepest operand.
fn mark_critical(nodes: &mut [Node], feeds: &[Vec<usize>]) {
    let depth = |nodes: &[Node], at: usize| nodes[at].column;
    let Some(mut at) = (0..nodes.len())
        .filter(|&at| nodes[at].kind == NodeKind::Output)
        .max_by_key(|&at| depth(nodes, feeds[at][0]))
    else {
        return;
    };
    loop {
        nodes[at].critical = true;
        match feeds[at]
            .iter()
            .copied()
            .max_by_key(|&from| depth(nodes, from))
        {
            Some(from) => at = from,
            None => break,
        }
    }
}

/// The value of every node of [`layout`], in the same order, for `input`.
///
/// # Panics
///
/// If `input` does not hold one value per input port.
pub fn values(circuit: &Circuit, input: &[bool]) -> Vec<bool> {
    let netlist = Netlist::new(circuit);
    let words: Vec<u64> = input.iter().map(|&bit| u64::from(bit)).collect();
    let nodes = eval_nodes(&netlist, &words);
    let outputs = netlist.outputs().iter().map(|&node| &nodes[node]);
    nodes
        .iter()
        .chain(outputs)
        .map(|word| word & 1 == 1)
        .collect()
}

/// Gate ids of the circuit, to compare two versions.
pub(crate) fn gate_ids(circuit: &Circuit) -> BTreeSet<String> {
    circuit
        .gates()
        .map(|gate| gate.identifier().as_str().to_string())
        .collect()
}
