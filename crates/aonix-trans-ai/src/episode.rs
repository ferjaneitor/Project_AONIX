//! One attempt of an agent. The state it is shown is built from the task and
//! its own partial circuit, never from memory.

use std::collections::BTreeMap;

use aonix_core::circuit_model::{Bit, Circuit, InputVector, Port, SemanticGroup};
use aonix_core::format::aoncir::{self, CircuitDocument, Temporal, Wire};
use aonix_eval::evaluate;
use aonix_sim::simulation::{Sequential, simulate};
use aonix_trans_human::why;
use aonix_validate::{Action, BuildState, ParsedAction, parse_action};
use aonix_verify::{
    Guarantee, MachineStep, SequenceOutcome, Specification, check, verify_sequence,
};
use serde::Serialize;

use crate::log::{LearningLog, LogStep, Verdict};

/// Up to this many inputs the agent is given the whole truth table.
pub const TABLE_INPUTS: usize = 6;

const RULES: &str = "Only AND, OR, NOT gates exist. AONIX decides what is correct.";

/// How to read the legal moves of a state: `legal_actions` as written, plus
/// these, filled from `new_gate` and `open_outputs`.
const MOVES: [&str; 3] = [
    "and|or <new_gate.id> <output> <source> <source>",
    "not <new_gate.id> <output> <source>",
    "out <open_output> <source>",
];

// The reward of `docs/08`; correctness dominates everything else.
const VALID_STEP: f64 = 0.01;
const MOST_FOR_STEPS: f64 = 0.5;
const INVALID_STEP: f64 = -0.05;
const FORBIDDEN_STEP: f64 = -0.5;
const CORRECT: f64 = 10.0;
const OPTIMIZATION: f64 = 2.0;
const ELEGANCE: f64 = 0.5;
const DEAD_SIGNAL: f64 = 0.2;
const LEAST_WHEN_CORRECT: f64 = 1.0;

/// What the circuit of a task has to do.
pub enum Goal {
    /// A table, a reference circuit or a function: no time.
    Combinational(Specification),
    /// Behaving as a machine through feedback wires (`[temporal]`).
    Sequential {
        /// Each from an output port to an input port.
        wires: Vec<(String, String)>,
        /// Leading outputs the machine says something about.
        observed: usize,
        machine: MachineStep,
        /// The behaviour in words.
        description: String,
    },
}

/// What an attempt is about.
pub struct EpisodeTask {
    pub id: String,
    pub level: u8,
    pub inputs: Vec<Port>,
    pub outputs: Vec<Port>,
    pub groups: Vec<SemanticGroup>,
    pub goal: Goal,
    /// Fewest gates known; used for the reward, never shown.
    pub best_gates: Option<usize>,
}

/// The answer to one action.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    pub accepted: bool,
    pub feedback: String,
    pub reward: f64,
    pub done: bool,
}

/// Everything an agent is given.
#[derive(Debug, Clone, Serialize)]
pub struct AgentState {
    pub task: String,
    pub level: u8,
    pub rules: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    /// `00 -> 1`, the first input being the leftmost bit. Empty for wide tasks
    /// and for tasks with memory.
    pub truth_table: Vec<String>,
    /// Feedback wires of a task with memory, `output -> input`.
    pub wires: Vec<String>,
    /// What a task with memory must do, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    /// The partial circuit.
    pub circuit: Vec<String>,
    pub last_feedback: String,
    pub reward: f64,
    /// The legal actions that need no choice of operands.
    pub legal_actions: Vec<String>,
    /// The rest, described: see [`NewGate`] and `open_outputs`.
    pub moves: Vec<String>,
    /// Output ports not assigned yet; each may take any source.
    pub open_outputs: Vec<String>,
    /// Questions it may ask, which change nothing.
    pub queries: Vec<String>,
    pub new_gate: NewGate,
}

/// Every legal gate as a product instead of a list: any output with any one or
/// two sources it may read. A list would grow with the square of the signals.
#[derive(Debug, Clone, Serialize)]
pub struct NewGate {
    /// The identifier it takes.
    pub id: String,
    /// Input ports and signals, in name order.
    pub sources: Vec<String>,
    /// Signals nothing drives yet, each with the sources it may not read.
    pub outputs: BTreeMap<String, Vec<String>>,
}

/// A closed attempt: its record and, if it was ever completed, its circuit.
pub struct Closed {
    pub log: LearningLog,
    pub circuit: Option<Circuit>,
    /// The task given to the episode, back for whoever goes on with it.
    pub task: EpisodeTask,
}

pub struct AgentEpisode {
    task: EpisodeTask,
    agent: String,
    state: BuildState,
    steps: Vec<LogStep>,
    /// Positive step rewards so far, capped.
    earned: f64,
    /// Sum of every reward given.
    total: f64,
    verdict: Option<Verdict>,
}

impl AgentEpisode {
    pub fn new(task: EpisodeTask, agent: &str) -> Self {
        let state = BuildState::new(task.inputs.clone(), task.outputs.clone())
            .with_semantic_groups(task.groups.clone());
        Self {
            task,
            agent: agent.to_string(),
            state,
            steps: Vec::new(),
            earned: 0.0,
            total: 0.0,
            verdict: None,
        }
    }

    /// Whether `stop` closed the attempt.
    pub fn done(&self) -> bool {
        self.verdict.is_some()
    }

    pub(crate) fn gate_count(&self) -> usize {
        self.state.gate_count()
    }

    /// Every action it may take now, spelled out: it grows with the square of
    /// the signals, so [`AgentEpisode::state`] describes the same ones instead.
    pub fn legal_actions(&self) -> Vec<String> {
        self.written(BuildState::legal_actions)
    }

    /// `actions` as lines; `stop` only once the circuit is complete.
    fn written(&self, actions: fn(&BuildState) -> Vec<Action>) -> Vec<String> {
        if self.done() {
            return Vec::new();
        }
        let complete = self.state.finalize().is_ok();
        actions(&self.state)
            .iter()
            .filter(|action| complete || **action != Action::StopConstruction)
            .map(Action::to_string)
            .collect()
    }

    pub fn state(&self) -> AgentState {
        let names = |ports: &[Port]| {
            ports
                .iter()
                .map(|port| port.identifier.as_str().to_string())
                .collect()
        };
        let open = !self.done();
        let (wires, goal, queries): (_, _, &[&str]) = match &self.task.goal {
            Goal::Combinational(_) => (
                Vec::new(),
                None,
                &["test <bits>", "why <bits>", "spec <bits>"],
            ),
            Goal::Sequential {
                wires, description, ..
            } => (
                wires
                    .iter()
                    .map(|(from, to)| format!("{from} -> {to}"))
                    .collect(),
                Some(description.clone()),
                &[
                    "test <bits>",
                    "why <bits>",
                    "spec <step> <step>...",
                    "run <step> <step>...",
                ],
            ),
        };
        AgentState {
            task: self.task.id.clone(),
            level: self.task.level,
            rules: RULES.to_string(),
            inputs: names(&self.task.inputs),
            outputs: names(&self.task.outputs),
            truth_table: self.truth_table(),
            wires,
            goal,
            circuit: self.state.to_string().lines().map(String::from).collect(),
            last_feedback: self
                .steps
                .last()
                .map(|step| step.feedback.clone())
                .unwrap_or_default(),
            reward: self.total,
            legal_actions: self.written(BuildState::single_actions),
            moves: MOVES.map(String::from).to_vec(),
            open_outputs: if open {
                self.state.open_outputs()
            } else {
                Vec::new()
            },
            queries: queries.iter().map(ToString::to_string).collect(),
            new_gate: NewGate {
                id: self.state.fresh_id("g"),
                sources: if open {
                    self.state.sources()
                } else {
                    Vec::new()
                },
                outputs: if open {
                    self.state.open_signals()
                } else {
                    BTreeMap::new()
                },
            },
        }
    }

    fn truth_table(&self) -> Vec<String> {
        let inputs = self.task.inputs.len();
        let Goal::Combinational(specification) = &self.task.goal else {
            return Vec::new();
        };
        if inputs > TABLE_INPUTS {
            return Vec::new();
        }
        (0..1usize << inputs)
            .filter_map(|row| {
                let input: Vec<bool> = (0..inputs).rev().map(|bit| (row >> bit) & 1 == 1).collect();
                let output = specification.expected_output(&input)?;
                Some(format!("{} -> {}", text(&input), text(&output)))
            })
            .collect()
    }

    /// Takes one line: an action or a query. Every line is recorded.
    pub fn act(&mut self, line: &str) -> Step {
        if self.done() {
            return Step {
                accepted: false,
                feedback: "the attempt is over".to_string(),
                reward: 0.0,
                done: true,
            };
        }
        let line = line.trim();
        let words: Vec<&str> = line.split_whitespace().collect();
        let (accepted, feedback, reward) = match words.split_first() {
            Some((verb, arguments)) => self.perform(&verb.to_ascii_lowercase(), arguments),
            None => (false, "empty action".to_string(), INVALID_STEP),
        };
        self.total += reward;
        self.steps.push(LogStep {
            action: line.to_string(),
            accepted,
            feedback: feedback.clone(),
            reward,
            gates: self.state.gate_count(),
        });
        Step {
            accepted,
            feedback,
            reward,
            done: self.done(),
        }
    }

    fn perform(&mut self, verb: &str, arguments: &[&str]) -> (bool, String, f64) {
        if matches!(verb, "spec" | "run") && matches!(self.task.goal, Goal::Sequential { .. }) {
            return match self.over_time(verb, arguments) {
                Ok(answer) => (true, answer, 0.0),
                Err(problem) => (false, problem, INVALID_STEP),
            };
        }
        match (verb, arguments) {
            // The specification as a black box (`docs/16` §3): what is expected.
            ("spec", [bits]) => match self.expected(bits) {
                Ok(answer) => (true, answer, 0.0),
                Err(problem) => (false, problem, INVALID_STEP),
            },
            ("test" | "why", [bits]) => match self.query(verb, bits) {
                Ok(answer) => (true, answer, 0.0),
                Err(problem) => (false, problem, INVALID_STEP),
            },
            ("stop", []) => self.stop(),
            _ => match parse_action(verb, arguments) {
                ParsedAction::Action(action) => match self.state.apply(&action) {
                    Ok(()) => {
                        let reward = VALID_STEP.min(MOST_FOR_STEPS - self.earned);
                        self.earned += reward;
                        (true, "ok".to_string(), reward)
                    }
                    Err(error) => (false, error.to_string(), INVALID_STEP),
                },
                ParsedAction::Forbidden(error) => (false, error.to_string(), FORBIDDEN_STEP),
                ParsedAction::Usage(usage) => (false, format!("usage: {usage}"), INVALID_STEP),
                ParsedAction::Unknown => (false, "unknown action".to_string(), INVALID_STEP),
            },
        }
    }

    fn expected(&self, bits: &str) -> Result<String, String> {
        let input = read_bits(bits, self.task.inputs.len())?;
        let Goal::Combinational(specification) = &self.task.goal else {
            return Err("a task with memory is asked step by step".to_string());
        };
        match specification.expected_output(&input) {
            Some(output) => Ok(text(&output)),
            None => Err("the specification says nothing about that input".to_string()),
        }
    }

    /// `spec` and `run` of a task with memory: one string of bits per step, for
    /// the inputs no wire drives, answered with the observed outputs.
    fn over_time(&self, verb: &str, steps: &[&str]) -> Result<String, String> {
        let Goal::Sequential {
            wires,
            observed,
            machine,
            ..
        } = &self.task.goal
        else {
            return Err("this task has no memory".to_string());
        };
        let width = self
            .task
            .inputs
            .iter()
            .filter(|port| wires.iter().all(|(_, to)| to != port.identifier.as_str()))
            .count();
        if steps.is_empty() {
            return Err(format!("expected steps of {width} bit(s)"));
        }
        let steps = steps
            .iter()
            .map(|bits| read_bits(bits, width))
            .collect::<Result<Vec<_>, _>>()?;
        let answers: Vec<String> = if verb == "spec" {
            // `-` where the machine leaves the input undefined.
            let mut held = 0;
            steps
                .iter()
                .map(|input| machine(&mut held, input).map_or("-".to_string(), |out| text(&out)))
                .collect()
        } else {
            let circuit = self
                .state
                .finalize()
                .map_err(|error| format!("not finished: {error}"))?;
            let mut running =
                Sequential::new(&circuit, &pairs(wires)).map_err(|error| error.to_string())?;
            steps
                .iter()
                .map(|input| match running.step(input) {
                    Ok(outputs) => Ok(text(&outputs[..*observed])),
                    Err(error) => Err(error.to_string()),
                })
                .collect::<Result<_, _>>()?
        };
        Ok(answers.join(" "))
    }

    /// `Ok(Ok(note))` the circuit passes, `Ok(Err(why))` it fails, `Err` it
    /// could not be judged.
    fn judge(&self, circuit: &Circuit) -> Result<Result<String, String>, String> {
        match &self.task.goal {
            Goal::Combinational(specification) => {
                let (report, guarantee) =
                    check(circuit, specification).map_err(|error| error.to_string())?;
                if !report.passed() {
                    return Ok(Err(format!(
                        "failed on {} of {} inputs",
                        report.failing_cases.len(),
                        report.cases_evaluated
                    )));
                }
                Ok(Ok(match guarantee {
                    Guarantee::Sampled { vectors } => {
                        format!(", checked on {vectors} sampled inputs")
                    }
                    _ => String::new(),
                }))
            }
            Goal::Sequential { wires, machine, .. } => {
                match verify_sequence(circuit, &pairs(wires), *machine)
                    .map_err(|error| error.to_string())?
                {
                    SequenceOutcome::Equivalent { complete: true, .. } => Ok(Ok(String::new())),
                    SequenceOutcome::Equivalent { pairs, .. } => {
                        Err(format!("too many states to check them all ({pairs} pairs)"))
                    }
                    SequenceOutcome::Differs { sequence, .. } => Ok(Err(format!(
                        "failed after a sequence of {} step(s)",
                        sequence.len()
                    ))),
                    SequenceOutcome::DoesNotSettle { sequence } => Ok(Err(format!(
                        "does not settle after a sequence of {} step(s)",
                        sequence.len()
                    ))),
                }
            }
        }
    }

    fn query(&self, verb: &str, bits: &str) -> Result<String, String> {
        let circuit = self
            .state
            .finalize()
            .map_err(|error| format!("not finished: {error}"))?;
        let input = read_bits(bits, circuit.input_count())?;
        if verb == "why" {
            let steps: Vec<String> = (0..circuit.output_count())
                .flat_map(|output| why(&circuit, &input, output).steps)
                .collect();
            return Ok(steps.join("; "));
        }
        let vector = InputVector::new(input.into_iter().map(Bit).collect());
        let output = simulate(&circuit, &vector).map_err(|error| error.to_string())?;
        Ok(output
            .as_slice()
            .iter()
            .map(|bit| if bit.is_one() { '1' } else { '0' })
            .collect())
    }

    /// Closes the attempt: the verifier decides, the reward follows.
    fn stop(&mut self) -> (bool, String, f64) {
        let circuit = match self.state.finalize() {
            Ok(circuit) => circuit,
            Err(error) => return (false, format!("not finished: {error}"), INVALID_STEP),
        };
        let note = match self.judge(&circuit) {
            Ok(Ok(note)) => note,
            Ok(Err(feedback)) => {
                self.verdict = Some(Verdict::Failed);
                // No partial credit: a wrong circuit keeps at most the small steps.
                return (true, feedback, MOST_FOR_STEPS.min(self.total) - self.total);
            }
            Err(error) => return (false, error, INVALID_STEP),
        };
        self.verdict = Some(Verdict::Solved);
        let metrics = evaluate(&circuit);
        let gates = metrics.gate_count_total;
        let optimization = match self.task.best_gates {
            Some(best) if gates > best => OPTIMIZATION * best as f64 / gates as f64,
            _ => OPTIMIZATION,
        };
        let elegance = ELEGANCE * metrics.shared_signal_count as f64 / gates.max(1) as f64;
        let closing = CORRECT + optimization + elegance - DEAD_SIGNAL * metrics.dead_signals as f64;
        let total = (self.total + closing).max(LEAST_WHEN_CORRECT);
        let feedback = format!("solved with {gates} gate(s){note}");
        (true, feedback, total - self.total)
    }

    /// Ends the attempt, whatever its state.
    pub fn finish(mut self) -> Closed {
        let verdict = self.verdict.unwrap_or_else(|| {
            self.total = self.total.min(MOST_FOR_STEPS);
            Verdict::Abandoned
        });
        let circuit = self.state.finalize().ok();
        let task = self.task.id.clone();
        let temporal = match &self.task.goal {
            Goal::Combinational(_) => None,
            Goal::Sequential { wires, .. } => Some(Temporal {
                feedback: wires
                    .iter()
                    .map(|(from, to)| Wire {
                        from: from.clone(),
                        to: to.clone(),
                    })
                    .collect(),
            }),
        };
        let file = circuit.clone().map(|circuit| {
            aoncir::write_document(&CircuitDocument {
                temporal,
                ..CircuitDocument::from(circuit)
            })
        });
        let log = LearningLog {
            format_version: "1.0.0".to_string(),
            aonix_version: env!("CARGO_PKG_VERSION").to_string(),
            agent: self.agent,
            task,
            level: self.task.level,
            verdict,
            circuit_hash: circuit
                .as_ref()
                .map(aoncir::hash_canonical)
                .unwrap_or_default(),
            reward: self.total,
            circuit: file.unwrap_or_default(),
            steps: self.steps,
            aftermath: None,
        };
        Closed {
            log,
            circuit,
            task: self.task,
        }
    }
}

fn text(bits: &[bool]) -> String {
    bits.iter()
        .map(|&bit| if bit { '1' } else { '0' })
        .collect()
}

fn pairs(wires: &[(String, String)]) -> Vec<(&str, &str)> {
    wires
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .collect()
}

fn read_bits(bits: &str, count: usize) -> Result<Vec<bool>, String> {
    let well_formed = bits.len() == count && bits.chars().all(|bit| bit == '0' || bit == '1');
    if !well_formed {
        return Err(format!("expected {count} bit(s)"));
    }
    Ok(bits.chars().map(|bit| bit == '1').collect())
}

impl AgentState {
    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("an agent state is valid TOML")
    }
}
