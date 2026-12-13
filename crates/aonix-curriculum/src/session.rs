//! A game: one line of text in, one reply out. The command-line tool only
//! moves those lines between the terminal and this.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use aonix_core::circuit_model::{Circuit, SignalIdentifier};
use aonix_core::format::aoncir::CircuitDocument;
use aonix_eval::evaluate;
use aonix_memory::{CircuitKey, MemoryStore, PromotionOutcome};
use aonix_trans_human::{explain_failure, explain_replacement};
use aonix_verify::{Guarantee, Specification, VerificationReport, certify, check};

use crate::catalog::{BuildTask, Catalog, CatalogError, Level, Task, TaskKind, TaskSpec};
use crate::episode::{Episode, parse_bits, shares_a_signal};
use crate::progress::{Progress, ProgressError, gate_limit};
use crate::quiz::{Answer, Quiz};
use crate::sequential;

/// Failing rows shown after a wrong circuit.
const SHOWN_FAILURES: usize = 5;

const MENU: &str = "tasks | play <task> | status | help | quit";

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("the agent name {0:?} is not snake_case")]
    AgentName(String),
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Progress(#[from] ProgressError),
}

pub struct Reply {
    pub text: String,
    /// The player asked to leave.
    pub quit: bool,
}

enum Activity {
    Build(Box<Episode>),
    Quiz(Quiz),
}

struct Current {
    level: usize,
    task: usize,
    activity: Activity,
}

pub struct Session {
    catalog: Catalog,
    progress: Progress,
    file: PathBuf,
    memory: MemoryStore,
    current: Option<Current>,
}

impl Session {
    /// Opens the game of `agent`, whose record and memory live under `data`.
    ///
    /// # Errors
    ///
    /// A name that is not snake_case (it becomes a file name) or a progress
    /// file that cannot be read.
    pub fn open(data: &Path, agent: &str) -> Result<Self, SessionError> {
        SignalIdentifier::new(agent).map_err(|_| SessionError::AgentName(agent.to_string()))?;
        let catalog = Catalog::builtin()?;
        let file = data.join("progress").join(format!("{agent}.toml"));
        let progress = Progress::load(&file, agent, catalog.levels.len())?;
        Ok(Self {
            catalog,
            progress,
            file,
            memory: MemoryStore::open(data.join("memory")),
            current: None,
        })
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// The task being played, if any.
    pub fn playing(&self) -> Option<&str> {
        let current = self.current.as_ref()?;
        Some(&self.catalog.levels[current.level].tasks[current.task].id)
    }

    /// # Errors
    ///
    /// Only when the progress record cannot be saved.
    pub fn handle(&mut self, line: &str) -> Result<Reply, SessionError> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let mut reply = Reply {
            text: String::new(),
            quit: false,
        };
        let Some((verb, arguments)) = words.split_first() else {
            return Ok(reply);
        };
        // Only the command is case-insensitive: identifiers are snake_case.
        let verb = verb.to_ascii_lowercase();
        match self.current.take() {
            Some(current) => reply.text = self.play(current, &verb, arguments)?,
            None => match (verb.as_str(), arguments) {
                ("quit" | "exit", _) => reply.quit = true,
                ("tasks", _) => reply.text = self.tasks(),
                ("status", _) => reply.text = self.status(),
                ("play", [id]) => reply.text = self.start(id),
                ("help", _) => reply.text = MENU.to_string(),
                _ => reply.text = format!("unknown command {verb:?}. {MENU}"),
            },
        }
        Ok(reply)
    }

    /// The input ended: an open attempt counts as left.
    ///
    /// # Errors
    ///
    /// Only when the progress record cannot be saved.
    pub fn close(&mut self) -> Result<(), SessionError> {
        if let Some(current) = self.current.take() {
            self.finish(&current)?;
        }
        Ok(())
    }

    fn play(
        &mut self,
        mut current: Current,
        verb: &str,
        arguments: &[&str],
    ) -> Result<String, SessionError> {
        if verb == "quit" {
            let id = self.catalog.levels[current.level].tasks[current.task]
                .id
                .clone();
            let opened = self.finish(&current)?;
            return Ok(format!("left {id}{opened}"));
        }
        let (level, task) = (current.level, current.task);
        let (mut text, over) = match &mut current.activity {
            Activity::Build(_) if verb == "spec" => (self.expected(level, task, arguments), false),
            Activity::Build(episode) if verb == "run" => {
                let TaskKind::Build(build) = &self.catalog.levels[level].tasks[task].kind else {
                    unreachable!("only a build task has an episode");
                };
                (sequential::run(build, &episode.state, arguments), false)
            }
            Activity::Build(episode) if verb == "stop" => {
                let circuit = episode.state.finalize().map_err(|error| error.to_string());
                self.judge(level, task, circuit)
            }
            Activity::Build(episode) => {
                let stats = &mut self.progress.levels[level];
                (episode.command(verb, arguments, stats), false)
            }
            Activity::Quiz(quiz) => match quiz.command(verb, arguments) {
                Answer::Open(text) => (text, false),
                Answer::Wrong => ("Wrong. Play it again when you are ready.".to_string(), true),
                Answer::Solved => (self.record_quiz(level, task), true),
            },
        };
        if over {
            text.push_str(&self.finish(&current)?);
        } else {
            self.current = Some(current);
        }
        Ok(text)
    }

    /// Counts the attempt, opens what it unlocked and saves. Returns the notice
    /// of a newly opened level, empty if there is none.
    fn finish(&mut self, current: &Current) -> Result<String, SessionError> {
        let id = self.catalog.levels[current.level].tasks[current.task]
            .id
            .clone();
        self.progress.tasks.entry(id).or_default().attempts += 1;
        let before = self.progress.open_level;
        self.progress.advance(&self.catalog);
        self.progress.save(&self.file)?;
        Ok(match self.progress.open_level {
            level if level > before => format!("\nLevel {level} is now open."),
            _ => String::new(),
        })
    }

    fn record_quiz(&mut self, level: usize, task: usize) -> String {
        let id = &self.catalog.levels[level].tasks[task].id;
        self.progress.tasks.entry(id.clone()).or_default().solved = true;
        format!("Solved {id}.")
    }

    /// Verifies the finished circuit. Returns the reply and whether the
    /// attempt is over.
    fn judge(
        &mut self,
        level: usize,
        task: usize,
        circuit: Result<Circuit, String>,
    ) -> (String, bool) {
        let level = &self.catalog.levels[level];
        let task = &level.tasks[task];
        let TaskKind::Build(build) = &task.kind else {
            unreachable!("only a build task has an episode");
        };
        let circuit = match circuit {
            Ok(circuit) => circuit,
            Err(error) => return (format!("not finished: {error}"), false),
        };
        let Some(specification) = build.specification() else {
            return judge_sequence(&mut self.progress, level, task, &circuit);
        };
        let (report, guarantee) = match check(&circuit, &specification) {
            Ok(checked) => checked,
            Err(error) => return (error.to_string(), false),
        };
        if !report.passed() {
            let mut text = failures(build, &report);
            if let Some(case) = report.failing_cases.first() {
                let _ = write!(text, "\n{}", explain_failure(&circuit, case));
            }
            return (text, true);
        }
        let metrics = evaluate(&circuit);
        if metrics.dead_signals > 0 {
            return (unused(metrics.dead_signals), false);
        }

        let gates = metrics.gate_count_total;
        let mut text = format!("Solved with {gates} gate(s).");
        if let Some(limit) = gate_limit(level, task) {
            if gates <= limit {
                let _ = write!(text, " Mastered (limit {limit}).");
            } else {
                let _ = write!(text, " To master it use at most {limit}: limit {limit}.");
            }
        }
        if let Guarantee::Sampled { vectors } = guarantee {
            let _ = write!(
                text,
                " (checked on {vectors} sampled inputs, not on every one)\nmemory: not offered, it only takes what was checked in full"
            );
        } else if level.id >= 2 {
            match offer(&self.memory, task, &circuit, &specification) {
                Ok(outcome) => {
                    let _ = write!(text, "\nmemory: {outcome}");
                }
                Err(error) => {
                    return (format!("memory: {error}. Nothing was recorded."), false);
                }
            }
        }
        record_solved(&mut self.progress, &task.id, &circuit, gates);
        (text, true)
    }

    /// `spec <bits>`: the outputs the task asks for on one input.
    fn expected(&self, level: usize, task: usize, arguments: &[&str]) -> String {
        let TaskKind::Build(build) = &self.catalog.levels[level].tasks[task].kind else {
            unreachable!("only a build task has an episode");
        };
        if matches!(build.spec, TaskSpec::Sequential { .. }) {
            return sequential::expected(build, arguments);
        }
        let count = build.inputs.len();
        let input = match arguments {
            [bits] => parse_bits(bits).filter(|input| input.len() == count),
            _ => None,
        };
        let Some(input) = input else {
            return format!("usage: spec <bits>, with {count} bit(s)");
        };
        build
            .outputs
            .iter()
            .zip(build.expected(&input))
            .map(|(port, bit)| format!("{}={}", port.identifier.as_str(), u8::from(bit)))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn start(&mut self, id: &str) -> String {
        let found = self
            .catalog
            .levels
            .iter()
            .enumerate()
            .find_map(|(number, level)| {
                let task = level.tasks.iter().position(|task| task.id == id)?;
                Some((number, task))
            });
        let Some((level, task)) = found else {
            return format!("there is no task {id:?} (type tasks)");
        };
        if level > usize::from(self.progress.open_level) {
            return format!(
                "level {level} is closed: pass level {} first (type status)",
                self.progress.open_level
            );
        }
        let entry: &Task = &self.catalog.levels[level].tasks[task];
        let mut text = format!("{id} - {} (level {level})\n", entry.name);
        let activity = match &entry.kind {
            TaskKind::Build(build) => {
                text.push_str(&goal(build));
                Activity::Build(Box::new(Episode::new(build)))
            }
            TaskKind::Quiz(kind) => {
                let quiz = Quiz::new(kind);
                text.push_str(quiz.question());
                Activity::Quiz(quiz)
            }
            // Nothing to type: the whole computer is delivered at once.
            TaskKind::Computer(computer) => {
                text.push_str(&computer.goal);
                text.push_str(
                    "\nThis is a problem for your computer: build it and its programs, then \
                     deliver them with `aonix-cli submit <agent> <folder>`.",
                );
                return text;
            }
        };
        self.current = Some(Current {
            level,
            task,
            activity,
        });
        text
    }

    fn tasks(&self) -> String {
        let mut text = String::new();
        for level in &self.catalog.levels {
            let state = self.level_state(level);
            let _ = writeln!(text, "Level {} - {} [{state}]", level.id, level.name);
            for task in &level.tasks {
                let solved = self.progress.tasks.get(&task.id).is_some_and(|r| r.solved);
                let mark = if solved { 'x' } else { ' ' };
                let _ = writeln!(text, "  [{mark}] {}  {}", task.id, task.name);
            }
        }
        text
    }

    fn status(&self) -> String {
        let mut text = String::new();
        for level in &self.catalog.levels {
            let report = self.progress.report(level);
            let _ = write!(
                text,
                "Level {} [{}]: {} of {} mastered",
                level.id,
                self.level_state(level),
                report.mastered,
                report.required
            );
            if let Some(max) = report.max_invalid_percent {
                let _ = write!(
                    text,
                    ", invalid actions {}% (max {max}%)",
                    report.invalid_percent
                );
            }
            if report.sharing_required > 0 {
                let _ = write!(
                    text,
                    ", solutions sharing a signal {} of {}",
                    report.sharing, report.sharing_required
                );
            }
            text.push('\n');
        }
        text
    }

    fn level_state(&self, level: &Level) -> &'static str {
        if level.id > self.progress.open_level {
            "closed"
        } else if self.progress.report(level).passed() {
            "passed"
        } else {
            "open"
        }
    }
}

/// The same as `judge`, for a sequential task: no memory, which compares
/// combinational functions.
fn judge_sequence(
    progress: &mut Progress,
    level: &Level,
    task: &Task,
    circuit: &Circuit,
) -> (String, bool) {
    let TaskKind::Build(build) = &task.kind else {
        unreachable!("only a build task has an episode");
    };
    let checked = match sequential::check(build, circuit) {
        Ok(checked) => checked,
        Err(reply) => return reply,
    };
    let metrics = evaluate(circuit);
    if metrics.dead_signals > 0 {
        return (unused(metrics.dead_signals), false);
    }
    let gates = metrics.gate_count_total;
    let mut text = format!("Solved with {gates} gate(s), checked {checked}.");
    if let Some(limit) = gate_limit(level, task) {
        let _ = write!(text, " Limit {limit}.");
    }
    record_solved(progress, &task.id, circuit, gates);
    (text, true)
}

fn record_solved(progress: &mut Progress, id: &str, circuit: &Circuit, gates: usize) {
    let shares = shares_a_signal(circuit);
    let record = progress.tasks.entry(id.to_string()).or_default();
    record.solved = true;
    record.best_gates = Some(record.best_gates.map_or(gates, |best| best.min(gates)));
    record.shares_signal |= shares;
}

fn unused(count: usize) -> String {
    format!(
        "Correct, but {count} signal(s) are unused: delete them (del-gate, del-signal) and stop again."
    )
}

/// Above this many inputs the table is not printed.
const SHOWN_INPUTS: usize = 6;

/// What the player has to reach: the truth table or, for a wide task, its
/// definition.
fn goal(build: &BuildTask) -> String {
    let names = |ports: &[aonix_core::circuit_model::Port]| {
        ports
            .iter()
            .map(|port| port.identifier.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    if matches!(build.spec, TaskSpec::Sequential { .. }) {
        return sequential::goal(build);
    }
    let inputs = build.inputs.len();
    if inputs > SHOWN_INPUTS {
        let definition = build.goal.as_deref().unwrap_or("see spec");
        return format!(
            "inputs: {}\noutputs: {}\n{definition}\nAsk any row with spec <bits>. Build it, then type stop (help lists the commands).",
            names(&build.inputs),
            names(&build.outputs)
        );
    }
    let mut text = format!("{} | {}\n", names(&build.inputs), names(&build.outputs));
    for row in 0..1usize << inputs {
        let input: Vec<bool> = (0..inputs).rev().map(|bit| (row >> bit) & 1 == 1).collect();
        let _ = writeln!(text, "{} | {}", bits(&input), bits(&build.expected(&input)));
    }
    text.push_str("Build it, then type stop (help lists the commands).");
    text
}

fn bits(values: &[bool]) -> String {
    values
        .iter()
        .map(|&value| if value { "1" } else { "0" })
        .collect::<Vec<_>>()
        .join(" ")
}

fn failures(build: &BuildTask, report: &VerificationReport) -> String {
    let named = |ports: &[aonix_core::circuit_model::Port], values: &[bool]| {
        ports
            .iter()
            .zip(values)
            .map(|(port, &value)| format!("{}={}", port.identifier.as_str(), u8::from(value)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut text = format!(
        "Failed on {} of {} inputs.",
        report.failing_cases.len(),
        report.cases_evaluated
    );
    for case in report.failing_cases.iter().take(SHOWN_FAILURES) {
        let _ = write!(
            text,
            "\n  {}: expected {}, got {}",
            named(&build.inputs, &case.input),
            named(&build.outputs, &case.expected),
            named(&build.outputs, &case.produced)
        );
    }
    text
}

/// Offers a solution as the official version of its task.
fn offer(
    memory: &MemoryStore,
    task: &Task,
    circuit: &Circuit,
    specification: &Specification,
) -> Result<String, String> {
    let key = CircuitKey::simple(task.id.clone()).map_err(|error| error.to_string())?;
    let verified = certify(CircuitDocument::from(circuit.clone()), specification)
        .map_err(|error| error.to_string())?;
    let previous = memory.active(&key).map_err(|error| error.to_string())?;
    let outcome = memory
        .promote(&key, &verified)
        .map_err(|error| error.to_string())?;
    let text = match outcome {
        PromotionOutcome::InstalledFirst { .. } => "installed as the official version",
        PromotionOutcome::Replaced { .. } => {
            let why = previous.map(|old| explain_replacement(&old, circuit));
            return Ok(format!(
                "it replaces the official version. {}",
                why.unwrap_or_default()
            ));
        }
        PromotionOutcome::AlreadyActive { .. } => "it is already the official version",
        PromotionOutcome::RejectedNotBetter { .. } => "the official version is as good or better",
        PromotionOutcome::RejectedDeadSignals { .. } => "refused: unused signals",
        PromotionOutcome::RejectedInterfaceMismatch { .. } => "refused: different ports",
        PromotionOutcome::RejectedRegression { .. } => "refused: differs from the official version",
    };
    Ok(text.to_string())
}
