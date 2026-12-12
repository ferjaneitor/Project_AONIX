//! What each output computes: a recognisable name when there is one, a reduced
//! sum of products otherwise.

use std::collections::BTreeSet;
use std::fmt::Write;

use aonix_core::circuit_model::{Circuit, GateKind};
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::{eval_block, exhaustive_blocks};

/// Above this many inputs an output is not tabulated.
pub const TABULATED_INPUTS: usize = 12;

/// Terms of a sum of products written out in a description.
const SHOWN_TERMS: usize = 8;

/// What one output computes, over input positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Behaviour {
    Constant(bool),
    Literal {
        input: usize,
        negated: bool,
    },
    All {
        inputs: Vec<usize>,
        negated: bool,
    },
    Any {
        inputs: Vec<usize>,
        negated: bool,
    },
    Parity {
        inputs: Vec<usize>,
        negated: bool,
    },
    Majority {
        inputs: Vec<usize>,
    },
    /// Each term lists the inputs it needs and the value each must have.
    SumOfProducts(Vec<Vec<(usize, bool)>>),
    /// Too many inputs to tabulate: only what it depends on.
    Untabulated {
        inputs: Vec<usize>,
    },
}

impl Behaviour {
    /// The output for `input`, unless the behaviour was not tabulated.
    pub fn value(&self, input: &[bool]) -> Option<bool> {
        let ones = |inputs: &[usize]| inputs.iter().filter(|&&at| input[at]).count();
        Some(match self {
            Self::Constant(value) => *value,
            Self::Literal { input: at, negated } => input[*at] != *negated,
            Self::All { inputs, negated } => (ones(inputs) == inputs.len()) != *negated,
            Self::Any { inputs, negated } => (ones(inputs) > 0) != *negated,
            Self::Parity { inputs, negated } => (ones(inputs) % 2 == 1) != *negated,
            Self::Majority { inputs } => ones(inputs) * 2 > inputs.len(),
            Self::SumOfProducts(terms) => terms
                .iter()
                .any(|term| term.iter().all(|&(at, value)| input[at] == value)),
            Self::Untabulated { .. } => return None,
        })
    }
}

/// What output number `output` (in port order) computes.
///
/// # Panics
///
/// If the circuit has no such output.
pub fn behaviour(circuit: &Circuit, output: usize) -> Behaviour {
    let netlist = Netlist::new(circuit);
    let count = netlist.input_count();
    if count > TABULATED_INPUTS {
        let cone = netlist.cone([netlist.outputs()[output]]);
        let inputs = (0..count).filter(|&at| cone[at]).collect();
        return Behaviour::Untabulated { inputs };
    }
    let mut table = Vec::with_capacity(1 << count);
    for (words, lanes) in exhaustive_blocks(count) {
        let word = eval_block(&netlist, &words)[output];
        table.extend((0..lanes).map(|lane| (word >> lane) & 1 == 1));
    }
    name(&table, count)
}

/// Names the function of a table whose row number has input `i` at bit `i`.
fn name(table: &[bool], count: usize) -> Behaviour {
    // Only the inputs that change the value somewhere take part.
    let inputs: Vec<usize> = (0..count)
        .filter(|&at| (0..table.len()).any(|row| table[row] != table[row ^ (1 << at)]))
        .collect();
    let width = inputs.len();
    let small: Vec<bool> = (0..1usize << width)
        .map(|row| {
            let wide = (0..width)
                .filter(|bit| (row >> bit) & 1 == 1)
                .fold(0, |wide, bit| wide | 1 << inputs[bit]);
            table[wide]
        })
        .collect();
    match width {
        0 => return Behaviour::Constant(table[0]),
        1 => {
            return Behaviour::Literal {
                input: inputs[0],
                negated: small[0],
            };
        }
        _ => {}
    }
    let matches =
        |value: &dyn Fn(usize) -> bool| (0..small.len()).all(|row| small[row] == value(row));
    let full = small.len() - 1;
    for negated in [false, true] {
        if matches(&|row| (row == full) != negated) {
            return Behaviour::All { inputs, negated };
        }
        if matches(&|row| (row != 0) != negated) {
            return Behaviour::Any { inputs, negated };
        }
    }
    for negated in [false, true] {
        if matches(&|row| (row.count_ones() % 2 == 1) != negated) {
            return Behaviour::Parity { inputs, negated };
        }
    }
    if width % 2 == 1 && matches(&|row| row.count_ones() as usize * 2 > width) {
        return Behaviour::Majority { inputs };
    }
    let terms = reduced_cover(&small, width)
        .into_iter()
        .map(|(care, value)| {
            (0..width)
                .filter(|bit| care & (1 << bit) != 0)
                .map(|bit| (inputs[bit], value & (1 << bit) != 0))
                .collect()
        })
        .collect();
    Behaviour::SumOfProducts(terms)
}

/// Quine-McCluskey: prime implicants as (bits that matter, their values), then
/// the essential ones and a greedy choice for what is left. Always a correct
/// cover; not promised to be the smallest.
fn reduced_cover(table: &[bool], width: usize) -> Vec<(usize, usize)> {
    let full = (1usize << width) - 1;
    let minterms: Vec<usize> = (0..table.len()).filter(|&row| table[row]).collect();

    let mut current: BTreeSet<(usize, usize)> = minterms.iter().map(|&row| (full, row)).collect();
    let mut primes = BTreeSet::new();
    while !current.is_empty() {
        let mut next = BTreeSet::new();
        let mut merged = BTreeSet::new();
        for &(care, value) in &current {
            for bit in (0..width).map(|bit| 1 << bit) {
                if care & bit != 0 && value & bit == 0 && current.contains(&(care, value | bit)) {
                    next.insert((care & !bit, value));
                    merged.insert((care, value));
                    merged.insert((care, value | bit));
                }
            }
        }
        primes.extend(current.difference(&merged).copied());
        current = next;
    }

    let covers = |(care, value): (usize, usize), row: usize| row & care == value;
    // The rows of a term: its values plus every combination of the other bits.
    let rows = move |(care, value): (usize, usize)| {
        let free = full & !care;
        let mut subset = Some(0usize);
        std::iter::from_fn(move || {
            let current = subset?;
            let following = current.wrapping_sub(free) & free;
            subset = (following != 0).then_some(following);
            Some(value | current)
        })
    };
    let mut uncovered = table.to_vec();
    let mut chosen: Vec<(usize, usize)> = Vec::new();
    for &row in &minterms {
        let mut able = primes.iter().filter(|&&prime| covers(prime, row));
        if let (Some(&only), None) = (able.next(), able.next())
            && !chosen.contains(&only)
        {
            chosen.push(only);
        }
    }
    for &term in &chosen {
        rows(term).for_each(|row| uncovered[row] = false);
    }
    while uncovered.iter().any(|&open| open) {
        // Most rows still open, then fewest literals.
        let best = primes
            .iter()
            .copied()
            .min_by_key(|&term| {
                let open = rows(term).filter(|&row| uncovered[row]).count();
                (std::cmp::Reverse(open), term.0.count_ones())
            })
            .expect("an open row belongs to some prime");
        rows(best).for_each(|row| uncovered[row] = false);
        chosen.push(best);
    }
    chosen
}

/// "1 gate", "3 gates".
pub(crate) fn plural(count: usize, noun: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {noun}{ending}")
}

/// One sentence about one output.
fn sentence(output: &str, behaviour: &Behaviour, names: &[&str]) -> String {
    let list = |inputs: &[usize]| {
        inputs
            .iter()
            .map(|&at| names[at])
            .collect::<Vec<_>>()
            .join(", ")
    };
    match behaviour {
        Behaviour::Constant(value) => format!("`{output}` is always {}.", u8::from(*value)),
        Behaviour::Literal {
            input,
            negated: false,
        } => {
            format!("`{output}` is the same as {}.", names[*input])
        }
        Behaviour::Literal { input, .. } => {
            format!(
                "`{output}` is the opposite of {0} (NOT {0}).",
                names[*input]
            )
        }
        Behaviour::All {
            inputs,
            negated: false,
        } => {
            format!(
                "`{output}` is 1 only when all of {} are 1 (AND).",
                list(inputs)
            )
        }
        Behaviour::All { inputs, .. } => {
            format!(
                "`{output}` is 0 only when all of {} are 1 (NAND).",
                list(inputs)
            )
        }
        Behaviour::Any {
            inputs,
            negated: false,
        } => {
            format!(
                "`{output}` is 1 when at least one of {} is 1 (OR).",
                list(inputs)
            )
        }
        Behaviour::Any { inputs, .. } => {
            format!(
                "`{output}` is 1 only when all of {} are 0 (NOR).",
                list(inputs)
            )
        }
        Behaviour::Parity { inputs, negated } => {
            let (parity, name) = if *negated {
                ("even", "XNOR")
            } else {
                ("odd", "XOR")
            };
            format!(
                "`{output}` is 1 when an {parity} number of {} are 1 ({name}).",
                list(inputs)
            )
        }
        Behaviour::Majority { inputs } => format!(
            "`{output}` is 1 when at least {} of {} are 1 (majority).",
            inputs.len() / 2 + 1,
            list(inputs)
        ),
        Behaviour::SumOfProducts(terms) => {
            let mut shown: Vec<String> = terms
                .iter()
                .take(SHOWN_TERMS)
                .map(|term| {
                    let conditions = term
                        .iter()
                        .map(|&(at, value)| format!("{}={}", names[at], u8::from(value)))
                        .collect::<Vec<_>>();
                    format!("({})", conditions.join(" and "))
                })
                .collect();
            if terms.len() > SHOWN_TERMS {
                shown.push(format!("{} other cases", terms.len() - SHOWN_TERMS));
            }
            format!("`{output}` is 1 when {}.", shown.join(" or "))
        }
        Behaviour::Untabulated { inputs } => format!(
            "`{output}` depends on {} (too many inputs to tabulate).",
            list(inputs)
        ),
    }
}

/// One paragraph: the interface, what each output computes and the shape of
/// the graph.
pub fn describe(circuit: &Circuit) -> String {
    let inputs: Vec<&str> = circuit
        .inputs_in_order()
        .iter()
        .map(|port| port.identifier.as_str())
        .collect();
    let outputs: Vec<&str> = circuit
        .outputs_in_order()
        .iter()
        .map(|port| port.identifier.as_str())
        .collect();
    let mut text = format!(
        "This circuit has {} ({}) and {} ({}).",
        plural(inputs.len(), "input"),
        inputs.join(", "),
        plural(outputs.len(), "output"),
        outputs.join(", ")
    );
    for (at, output) in outputs.iter().enumerate() {
        let _ = write!(
            text,
            " {}",
            sentence(output, &behaviour(circuit, at), &inputs)
        );
    }

    let netlist = Netlist::new(circuit);
    let kinds = |kind| {
        netlist
            .gates()
            .iter()
            .filter(|gate| gate.kind == kind)
            .count()
    };
    let depth = netlist
        .outputs()
        .iter()
        .map(|&node| netlist.levels()[node])
        .max()
        .unwrap_or(0);
    let _ = write!(
        text,
        " It uses {} ({} AND, {} OR, {} NOT), {} deep.",
        plural(netlist.gates().len(), "gate"),
        kinds(GateKind::And),
        kinds(GateKind::Or),
        kinds(GateKind::Not),
        plural(depth, "level")
    );
    if depth > 1 {
        let path = longest_path(&netlist);
        let names: Vec<&str> = path
            .iter()
            .map(|&node| netlist.gate_ids()[node - netlist.input_count()].as_str())
            .collect();
        let _ = write!(text, " The longest path is {}.", names.join(" -> "));
    }
    let most_read = (0..netlist.node_count())
        .max_by_key(|&node| (netlist.fan_out()[node], std::cmp::Reverse(node)));
    if let Some(node) = most_read.filter(|&node| netlist.fan_out()[node] > 1) {
        let _ = write!(
            text,
            " The most shared signal is `{}`, read {} times.",
            node_name(circuit, &netlist, node),
            netlist.fan_out()[node]
        );
    }
    text
}

/// The port or signal carried by a node.
pub(crate) fn node_name<'a>(circuit: &'a Circuit, netlist: &Netlist, node: usize) -> &'a str {
    match node.checked_sub(netlist.input_count()) {
        None => circuit.inputs_in_order()[node].identifier.as_str(),
        Some(gate) => circuit
            .gate(&netlist.gate_ids()[gate])
            .expect("the netlist comes from the circuit")
            .output()
            .as_str(),
    }
}

/// Gate nodes of one of the deepest paths that reach an output, from the inputs
/// towards it.
fn longest_path(netlist: &Netlist) -> Vec<usize> {
    let levels = netlist.levels();
    let Some(mut node) = netlist
        .outputs()
        .iter()
        .copied()
        .max_by_key(|&node| levels[node])
    else {
        return Vec::new();
    };
    let mut path = Vec::new();
    while let Some(gate) = node.checked_sub(netlist.input_count()) {
        path.push(node);
        let gate = netlist.gates()[gate];
        node = if levels[gate.a] >= levels[gate.b] {
            gate.a
        } else {
            gate.b
        };
    }
    path.reverse();
    path
}
