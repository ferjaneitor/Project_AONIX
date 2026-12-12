//! Who proposes the actions. An agent only has the public face of the episode.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, Write};

use aonix_trans_ai::{AgentEpisode, Step};

/// Widest task the search agent asks about: 2^16 questions.
const SEARCH_INPUTS: usize = 16;

pub trait Agent {
    /// A snake_case name; it names files.
    fn name(&self) -> &str;
    /// The next line to act on, or `None` to give up.
    fn next(&mut self, episode: &AgentEpisode) -> Option<String>;
    /// The answer to the last line.
    fn observe(&mut self, _step: &Step) {}
}

/// A person or an external program on a pair of streams: it is shown the state
/// as TOML, then a line `---`, and answers with one action per line.
pub struct StreamAgent<R, W> {
    name: String,
    input: R,
    output: W,
}

impl<R: BufRead, W: Write> StreamAgent<R, W> {
    pub fn new(name: &str, input: R, output: W) -> Self {
        Self {
            name: name.to_string(),
            input,
            output,
        }
    }
}

impl<R: BufRead, W: Write> Agent for StreamAgent<R, W> {
    fn name(&self) -> &str {
        &self.name
    }

    fn next(&mut self, episode: &AgentEpisode) -> Option<String> {
        writeln!(self.output, "{}---", episode.state().to_toml()).ok()?;
        self.output.flush().ok()?;
        let mut line = String::new();
        match self.input.read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(line.trim().to_string()),
        }
    }
}

/// The baseline to compare others with: it asks the expected output of every
/// input, builds the smallest reduced decision diagram it finds over a few
/// variable orders and types it in.
pub struct SearchAgent {
    name: String,
    inputs: Vec<String>,
    outputs: Vec<String>,
    /// Expected outputs, by row; input `i` is bit `i` of the row.
    answers: Vec<Vec<bool>>,
    asked: usize,
    plan: Option<VecDeque<String>>,
}

impl SearchAgent {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            answers: Vec::new(),
            asked: 0,
            plan: None,
        }
    }
}

impl Agent for SearchAgent {
    fn name(&self) -> &str {
        &self.name
    }

    fn next(&mut self, episode: &AgentEpisode) -> Option<String> {
        if self.outputs.is_empty() {
            let state = episode.state();
            // It learns a function by asking, which says nothing about a machine.
            if !state.wires.is_empty() {
                return None;
            }
            (self.inputs, self.outputs) = (state.inputs, state.outputs);
        }
        let width = self.inputs.len();
        if width == 0 || width > SEARCH_INPUTS {
            return None;
        }
        if self.plan.is_none() {
            if self.asked < 1 << width {
                let row = self.asked;
                self.asked += 1;
                let bits: String = (0..width)
                    .map(|bit| if (row >> bit) & 1 == 1 { '1' } else { '0' })
                    .collect();
                return Some(format!("spec {bits}"));
            }
            // A question left unanswered leaves nothing to build from.
            if self.answers.len() != 1 << width {
                return None;
            }
            self.plan = Some(synthesize(&self.inputs, &self.outputs, &self.answers).into());
        }
        self.plan.as_mut()?.pop_front()
    }

    fn observe(&mut self, step: &Step) {
        if self.plan.is_none() && step.accepted {
            self.answers
                .push(step.feedback.chars().map(|bit| bit == '1').collect());
        }
    }
}

/// The variable orders tried: as declared, reversed, the two halves
/// interleaved (two operands of a word), each also with its last one first.
fn orders(width: usize) -> Vec<Vec<usize>> {
    let identity: Vec<usize> = (0..width).collect();
    let half = width / 2;
    let mut interleaved: Vec<usize> = (0..half).flat_map(|at| [at, at + half]).collect();
    interleaved.extend(2 * half..width);
    let bases = [
        identity.iter().rev().copied().collect(),
        identity,
        interleaved,
    ];
    bases
        .into_iter()
        .flat_map(|order: Vec<usize>| {
            let mut rotated = order.clone();
            rotated.rotate_right(1);
            [order, rotated]
        })
        .collect()
}

/// The lines that build a circuit for `answers`, ending in `stop`.
fn synthesize(inputs: &[String], outputs: &[String], answers: &[Vec<bool>]) -> Vec<String> {
    orders(inputs.len())
        .into_iter()
        .map(|order| {
            let mut diagram = Diagram::default();
            for (at, port) in outputs.iter().enumerate() {
                // The table of this output, with bit `j` of the index being
                // variable `order[j]`.
                let table: Vec<bool> = (0..answers.len())
                    .map(|index| {
                        let row = (0..order.len())
                            .filter(|bit| (index >> bit) & 1 == 1)
                            .fold(0, |row, bit| row | 1 << order[bit]);
                        answers[row][at]
                    })
                    .collect();
                let node = diagram.build(table, &order, inputs);
                let source = match node {
                    Node::Wire(name) => name,
                    constant => {
                        let first = inputs[0].as_str();
                        let not_first = diagram.gate("not", first, None);
                        let kind = if constant == Node::One { "or" } else { "and" };
                        diagram.gate(kind, first, Some(&not_first))
                    }
                };
                diagram.lines.push(format!("out {port} {source}"));
            }
            diagram.lines.push("stop".to_string());
            diagram.lines
        })
        .min_by_key(Vec::len)
        .expect("there is always an order")
}

#[derive(Clone, PartialEq, Eq)]
enum Node {
    Zero,
    One,
    Wire(String),
}

/// A reduced decision diagram written as gates: equal sub-functions and equal
/// gates are built once.
#[derive(Default)]
struct Diagram {
    lines: Vec<String>,
    functions: HashMap<(usize, Vec<bool>), Node>,
    gates: HashMap<(&'static str, String, String), String>,
}

impl Diagram {
    fn gate(&mut self, kind: &'static str, first: &str, second: Option<&str>) -> String {
        let mut operands = [first, second.unwrap_or_default()];
        if second.is_some() {
            operands.sort_unstable();
        }
        let key = (kind, operands[0].to_string(), operands[1].to_string());
        if let Some(signal) = self.gates.get(&key) {
            return signal.clone();
        }
        let number = self.gates.len();
        // A prefix no port of a task uses.
        let signal = format!("syn{number}");
        self.lines.push(format!("signal {signal}"));
        let line = format!("{kind} gsyn{number} {signal} {}", operands.join(" "));
        self.lines.push(line.trim_end().to_string());
        self.gates.insert(key, signal.clone());
        signal
    }

    /// The node of `table`, which ranges over the variables `order`.
    fn build(&mut self, table: Vec<bool>, order: &[usize], inputs: &[String]) -> Node {
        if table.iter().all(|&value| !value) {
            return Node::Zero;
        }
        if table.iter().all(|&value| value) {
            return Node::One;
        }
        let key = (order.len(), table);
        if let Some(node) = self.functions.get(&key) {
            return node.clone();
        }
        let split = |from: usize| key.1.iter().skip(from).step_by(2).copied().collect();
        let (low, high): (Vec<bool>, Vec<bool>) = (split(0), split(1));
        let node = if low == high {
            self.build(low, &order[1..], inputs)
        } else {
            let low = self.build(low, &order[1..], inputs);
            let high = self.build(high, &order[1..], inputs);
            let variable = inputs[order[0]].as_str();
            let wire = match (high, low) {
                (Node::One, Node::Zero) => variable.to_string(),
                (Node::Zero, Node::One) => self.gate("not", variable, None),
                (Node::One, Node::Wire(low)) => self.gate("or", variable, Some(&low)),
                (Node::Wire(high), Node::Zero) => self.gate("and", variable, Some(&high)),
                (Node::Zero, Node::Wire(low)) => {
                    let negated = self.gate("not", variable, None);
                    self.gate("and", &negated, Some(&low))
                }
                (Node::Wire(high), Node::One) => {
                    let negated = self.gate("not", variable, None);
                    self.gate("or", &negated, Some(&high))
                }
                (Node::Wire(high), Node::Wire(low)) => {
                    let negated = self.gate("not", variable, None);
                    let when_one = self.gate("and", variable, Some(&high));
                    let when_zero = self.gate("and", &negated, Some(&low));
                    self.gate("or", &when_one, Some(&when_zero))
                }
                (Node::Zero, Node::Zero) | (Node::One, Node::One) => {
                    unreachable!("equal halves are handled above")
                }
            };
            Node::Wire(wire)
        };
        self.functions.insert(key, node.clone());
        node
    }
}
