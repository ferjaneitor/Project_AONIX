//! The contract with an AI that lives in another project: one JSON object per
//! line each way (`docs/formatos/protocolo.md`). AONIX holds no model; whoever
//! chooses the lines is on the other side.

use std::io::{self, BufRead, Write};
use std::path::Path;

use aonix_curriculum::{Catalog, Session, TaskKind, TaskSpec};
use aonix_memory::PromotionOutcome;
use aonix_trans_ai::{AgentEpisode, Step};
use serde::Deserialize;
use serde_json::{Value, json};

use aonix_verify::RANDOM_TESTS;

use crate::agent::Agent;
use crate::computer::SubmitResult;
use crate::coordinator::{Coordinator, EpisodeResult, catalog_task};

/// Raised only when something is removed, renamed or changes its meaning.
pub const PROTOCOL: u32 = 1;

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Hello,
    Tasks,
    Start {
        task: String,
        agent: String,
    },
    Act {
        line: String,
    },
    Finish,
    /// The problems of the computer levels.
    Problems,
    /// A computer on one input, counting nothing.
    Try {
        folder: String,
        problem: String,
        input: Vec<u8>,
    },
    /// A version of the agent's computer.
    Submit {
        agent: String,
        folder: String,
    },
    /// One line of the game of `agent`: quizzes and typed levels.
    Game {
        agent: String,
        line: String,
    },
}

struct Pipe<R, W> {
    input: R,
    output: W,
}

impl<R: BufRead, W: Write> Pipe<R, W> {
    /// The next request, or why its line is not one; `None` once input ends.
    fn read(&mut self) -> io::Result<Option<Result<Request, String>>> {
        let mut line = Vec::new();
        if self.input.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        Ok(Some(
            serde_json::from_slice(&line).map_err(|error| format!("not a request: {error}")),
        ))
    }

    fn send(&mut self, reply: &Value) -> io::Result<()> {
        writeln!(self.output, "{reply}")?;
        self.output.flush()
    }

    fn refuse(&mut self, why: &str) -> io::Result<()> {
        self.send(&json!({"ok": false, "error": why}))
    }
}

/// The other side during one episode.
struct Remote<'a, R, W> {
    pipe: &'a mut Pipe<R, W>,
    name: String,
    /// The answer to the last line, not sent yet.
    step: Option<Step>,
    /// Input ended: nobody is left to answer.
    gone: bool,
    broken: Option<io::Error>,
}

impl<R: BufRead, W: Write> Remote<'_, R, W> {
    /// Answers with the state, then waits for a line to act on.
    fn exchange(&mut self, episode: &AgentEpisode) -> io::Result<Option<String>> {
        let mut reply = json!({"ok": true, "state": episode.state()});
        if let Some(step) = self.step.take() {
            reply["step"] = json!(step);
        }
        self.pipe.send(&reply)?;
        loop {
            match self.pipe.read()? {
                None => {
                    self.gone = true;
                    return Ok(None);
                }
                Some(Ok(Request::Act { line })) => return Ok(Some(line)),
                Some(Ok(Request::Finish)) => return Ok(None),
                Some(Ok(_)) => self.pipe.refuse("an episode is open: act or finish")?,
                Some(Err(why)) => self.pipe.refuse(&why)?,
            }
        }
    }
}

impl<R: BufRead, W: Write> Agent for Remote<'_, R, W> {
    fn name(&self) -> &str {
        &self.name
    }

    fn next(&mut self, episode: &AgentEpisode) -> Option<String> {
        self.exchange(episode).unwrap_or_else(|error| {
            self.broken = Some(error);
            None
        })
    }

    fn observe(&mut self, step: &Step) {
        self.step = Some(step.clone());
    }
}

/// Answers requests until the input ends.
///
/// # Errors
///
/// The streams failing. Everything else is answered, not returned.
pub fn serve(coordinator: &Coordinator, input: impl BufRead, output: impl Write) -> io::Result<()> {
    let catalog = Catalog::builtin().map_err(io::Error::other)?;
    let mut pipe = Pipe { input, output };
    // The game of one agent at a time, kept open between its lines.
    let mut game: Option<(String, Session)> = None;
    while let Some(request) = pipe.read()? {
        // A game holds its progress in memory: it is closed (and saved) before
        // anything else writes that progress, and read again on its next line.
        if !matches!(request, Ok(Request::Game { .. }))
            && let Some((_, mut session)) = game.take()
        {
            session.close().map_err(io::Error::other)?;
        }
        match request {
            Ok(Request::Problems) => {
                pipe.send(&json!({"ok": true, "problems": problems(&catalog)}))?;
            }
            Ok(Request::Try {
                folder,
                problem,
                input,
            }) => match coordinator.try_problem(Path::new(&folder), &problem, &input) {
                Ok((ran, expected)) => pipe.send(&json!({
                    "ok": true,
                    "output": ran.output,
                    "expected": expected,
                    "time": ran.time,
                    "energy": ran.energy,
                }))?,
                Err(error) => pipe.refuse(&error.to_string())?,
            },
            Ok(Request::Submit { agent, folder }) => {
                match coordinator.submit(&agent, Path::new(&folder)) {
                    Ok(result) => pipe.send(&submitted(&result))?,
                    Err(error) => pipe.refuse(&error.to_string())?,
                }
            }
            Ok(Request::Game { agent, line }) => {
                if game.as_ref().is_none_or(|(playing, _)| *playing != agent) {
                    if let Some((_, mut session)) = game.take() {
                        session.close().map_err(io::Error::other)?;
                    }
                    match Session::open(coordinator.data(), &agent) {
                        Ok(session) => game = Some((agent, session)),
                        Err(error) => {
                            pipe.refuse(&error.to_string())?;
                            continue;
                        }
                    }
                }
                let (_, session) = game.as_mut().expect("opened above");
                match session.handle(&line) {
                    Ok(reply) => pipe.send(&json!({"ok": true, "text": reply.text}))?,
                    Err(error) => pipe.refuse(&error.to_string())?,
                }
            }
            Ok(Request::Hello) => pipe.send(&json!({
                "ok": true,
                "protocol": PROTOCOL,
                "aonix": env!("CARGO_PKG_VERSION"),
            }))?,
            Ok(Request::Tasks) => pipe.send(&json!({"ok": true, "tasks": tasks(&catalog)}))?,
            Ok(Request::Start { task, agent }) => {
                let Some(task) = catalog_task(&catalog, &task) else {
                    pipe.refuse(&format!("there is no task {task:?} to build"))?;
                    continue;
                };
                let mut remote = Remote {
                    pipe: &mut pipe,
                    name: agent,
                    step: None,
                    gone: false,
                    broken: None,
                };
                let outcome = coordinator.run(task, &mut remote);
                let (step, gone) = (remote.step.take(), remote.gone);
                if let Some(error) = remote.broken {
                    return Err(error);
                }
                match outcome {
                    _ if gone => break,
                    Ok(result) => {
                        let mut reply = json!({"ok": true, "result": summary(&result)});
                        if let Some(step) = step {
                            reply["step"] = json!(step);
                        }
                        pipe.send(&reply)?;
                    }
                    // A refused name never opened an episode; after a step one
                    // was open and is lost.
                    Err(error) => {
                        let mut reply = json!({"ok": false, "error": error.to_string()});
                        if step.is_some() {
                            reply["ended"] = json!(true);
                        }
                        pipe.send(&reply)?;
                    }
                }
            }
            Ok(Request::Act { .. } | Request::Finish) => pipe.refuse("no episode is open")?,
            Err(why) => pipe.refuse(&why)?,
        }
    }
    if let Some((_, mut session)) = game {
        session.close().map_err(io::Error::other)?;
    }
    Ok(())
}

/// Every problem of the computer levels, without its inputs.
fn problems(catalog: &Catalog) -> Vec<Value> {
    catalog
        .levels
        .iter()
        .flat_map(|level| level.tasks.iter().map(move |task| (level.id, task)))
        .filter_map(|(level, task)| {
            let TaskKind::Computer(computer) = &task.kind else {
                return None;
            };
            Some(json!({
                "id": task.id,
                "level": level,
                "goal": computer.goal,
                "time_weight": computer.time_weight,
                "energy_weight": computer.energy_weight,
                "run_ticks": computer.limits.run_ticks,
                "boot_ticks": computer.limits.boot_ticks,
                "program_bytes": computer.limits.program_bytes,
                "gates": computer.limits.gates,
                "tests": (computer.problem.edge_cases)().len() + RANDOM_TESTS,
            }))
        })
        .collect()
}

fn submitted(result: &SubmitResult) -> Value {
    let problems: Vec<Value> = result
        .problems
        .iter()
        .map(|problem| {
            let report = &problem.report;
            json!({
                "id": problem.id,
                "level": problem.level,
                "passed": report.passed,
                "mean_time": report.mean_time,
                "max_time": report.max_time,
                "mean_energy": report.mean_energy,
                "time_ratio": problem.time_ratio,
                "energy_ratio": problem.energy_ratio,
                "failure": report.failure.as_ref().map(|failure| json!({
                    "input": failure.input,
                    "expected": failure.expected,
                    "got": failure.got,
                })),
            })
        })
        .collect();
    json!({
        "ok": true,
        "version": result.version,
        "gates": result.gates,
        "area_ratio": result.area_ratio,
        "levels_passed": result.levels_passed,
        "reward": result.reward,
        "record": result.record,
        "problems": problems,
    })
}

/// Every task an episode can be about.
fn tasks(catalog: &Catalog) -> Vec<Value> {
    catalog
        .levels
        .iter()
        .flat_map(|level| level.tasks.iter().map(move |task| (level.id, task)))
        .filter_map(|(level, task)| {
            let TaskKind::Build(build) = &task.kind else {
                return None;
            };
            let names = |ports: &[aonix_core::circuit_model::Port]| {
                ports
                    .iter()
                    .map(|port| port.identifier.as_str().to_string())
                    .collect::<Vec<_>>()
            };
            Some(json!({
                "id": task.id,
                "level": level,
                "inputs": names(&build.inputs),
                "outputs": names(&build.outputs),
                "memory": matches!(build.spec, TaskSpec::Sequential { .. }),
            }))
        })
        .collect()
}

fn summary(result: &EpisodeResult) -> Value {
    json!({
        "verdict": result.verdict,
        "reward": result.reward,
        "gates": result.gates,
        "offered_gates": result.offered_gates,
        "promotion": result.promotion.as_ref().map(promotion),
        "log": result.log,
    })
}

/// Part of the contract: these names do not follow the Rust ones.
fn promotion(outcome: &PromotionOutcome) -> &'static str {
    match outcome {
        PromotionOutcome::InstalledFirst { .. } => "installed_first",
        PromotionOutcome::Replaced { .. } => "replaced",
        PromotionOutcome::AlreadyActive { .. } => "already_active",
        PromotionOutcome::RejectedNotBetter { .. } => "rejected_not_better",
        PromotionOutcome::RejectedDeadSignals { .. } => "rejected_dead_signals",
        PromotionOutcome::RejectedInterfaceMismatch { .. } => "rejected_interface_mismatch",
        PromotionOutcome::RejectedRegression { .. } => "rejected_regression",
    }
}
