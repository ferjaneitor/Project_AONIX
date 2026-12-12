//! Why an output is what it is: the gates that force it, back to the inputs.

use std::collections::BTreeSet;

use aonix_core::circuit_model::{Circuit, GateKind};
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::eval_nodes;

use crate::behaviour::node_name;

/// Why an output has its value for one input vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub value: bool,
    /// One line per gate on the way from the output back to the inputs.
    pub steps: Vec<String>,
    /// Input positions that are enough to force the value.
    pub inputs: Vec<usize>,
}

/// Explains output number `output` of `circuit` for `input`.
///
/// # Panics
///
/// If `input` does not hold one value per input port, or there is no such output.
pub fn why(circuit: &Circuit, input: &[bool], output: usize) -> Reason {
    let netlist = Netlist::new(circuit);
    let words: Vec<u64> = input.iter().map(|&bit| u64::from(bit)).collect();
    let values: Vec<bool> = eval_nodes(&netlist, &words)
        .into_iter()
        .map(|word| word & 1 == 1)
        .collect();
    let count = netlist.input_count();
    let name = |node| node_name(circuit, &netlist, node);
    let told = |node: usize| format!("{} = {}", name(node), u8::from(values[node]));

    let root = netlist.outputs()[output];
    let mut pending = vec![root];
    let mut seen = BTreeSet::new();
    let mut steps = Vec::new();
    let mut inputs = BTreeSet::new();
    if root < count {
        // No gate to go through: the output is the input itself.
        let port = circuit.outputs_in_order()[output].identifier.as_str();
        steps.push(format!(
            "{port} = {}, wired straight to input {}",
            u8::from(values[root]),
            name(root)
        ));
    }
    while let Some(node) = pending.pop() {
        if !seen.insert(node) {
            continue;
        }
        let Some(gate) = node.checked_sub(count) else {
            inputs.insert(node);
            continue;
        };
        let gate = netlist.gates()[gate];
        // The operands that already decide the result.
        let (expression, mut cited) = match gate.kind {
            GateKind::Not => (format!("NOT {}", name(gate.a)), vec![gate.a]),
            GateKind::And | GateKind::Or => {
                // 0 decides an AND, 1 decides an OR.
                let decides = gate.kind == GateKind::Or;
                let cited = match [gate.a, gate.b]
                    .into_iter()
                    .find(|&at| values[at] == decides)
                {
                    Some(one) => vec![one],
                    None => vec![gate.a, gate.b],
                };
                let word = gate.kind.canonical_name();
                (format!("{} {word} {}", name(gate.a), name(gate.b)), cited)
            }
        };
        cited.dedup();
        steps.push(format!(
            "{} = {expression} = {}, because {}",
            name(node),
            u8::from(values[node]),
            cited
                .iter()
                .map(|&at| told(at))
                .collect::<Vec<_>>()
                .join(" and ")
        ));
        // Last in, first out: the first operand is explained first.
        pending.extend(cited.into_iter().rev());
    }
    Reason {
        value: values[root],
        steps,
        inputs: inputs.into_iter().collect(),
    }
}
