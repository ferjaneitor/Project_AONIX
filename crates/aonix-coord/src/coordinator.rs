//! The cycle of `docs/10`: task, actions, verification, optimization, memory,
//! record.

use std::path::{Path, PathBuf};

use aonix_core::circuit_model::{Circuit, SignalIdentifier};
use aonix_core::format::aoncir::{CircuitDocument, hash_canonical};
use aonix_curriculum::{Catalog, Progress, TaskKind, TaskSpec, shares_a_signal};
use aonix_eval::evaluate;
use aonix_memory::{CircuitKey, MemoryStore, PromotionOutcome};
use aonix_opt::optimize;
use aonix_trans_ai::{
    Aftermath, AgentEpisode, Closed, EpisodeTask, Goal, LearningLog, LogError, Verdict,
};
use aonix_verify::{EXHAUSTIVE_LIMIT, Specification, Verified, certify};

use crate::agent::Agent;

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct CoordinatorError(pub String);

pub(crate) fn platform(error: impl std::fmt::Display) -> CoordinatorError {
    CoordinatorError(error.to_string())
}

/// When an episode is cut off.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub steps: usize,
    pub refused_in_a_row: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            steps: 100_000,
            refused_in_a_row: 100,
        }
    }
}

#[derive(Debug)]
pub struct EpisodeResult {
    pub verdict: Verdict,
    pub reward: f64,
    /// Gates of the circuit the agent built.
    pub gates: usize,
    /// Gates of the version offered to memory.
    pub offered_gates: Option<usize>,
    pub promotion: Option<PromotionOutcome>,
    pub log: PathBuf,
}

/// Runs episodes over one data folder. Episodes may run at once: nothing
/// mutable is shared but the files, which are locked.
pub struct Coordinator {
    pub limits: Limits,
    data: PathBuf,
    memory: MemoryStore,
}

/// What happened to a solved circuit.
struct Offer {
    aftermath: Aftermath,
    outcome: Result<PromotionOutcome, CoordinatorError>,
}

impl Coordinator {
    pub fn new(data: impl Into<PathBuf>) -> Self {
        let data = data.into();
        Self {
            limits: Limits::default(),
            memory: MemoryStore::open(data.join("memory")),
            data,
        }
    }

    /// One whole episode.
    ///
    /// # Errors
    ///
    /// A name that cannot name a file, or a failure of the platform itself,
    /// which is noted in the record and never charged to the agent.
    pub fn run(
        &self,
        task: EpisodeTask,
        agent: &mut dyn Agent,
    ) -> Result<EpisodeResult, CoordinatorError> {
        let name = agent.name().to_string();
        SignalIdentifier::new(name.as_str())
            .map_err(|_| CoordinatorError(format!("the agent name {name:?} is not snake_case")))?;
        // A task of the curriculum only once its level is open (in order).
        let catalog = Catalog::builtin().map_err(platform)?;
        if let Some((level, _)) = catalog.find(&task.id) {
            let open = Progress::read(&self.data, &name, &catalog).map_err(platform)?;
            if level.id > open.open_level {
                return Err(CoordinatorError(format!(
                    "level {} is not open for {name}: pass level {} first",
                    level.id, open.open_level
                )));
            }
        }

        let mut episode = AgentEpisode::new(task, &name);
        let mut refused = 0;
        for _ in 0..self.limits.steps {
            let Some(line) = agent.next(&episode) else {
                break;
            };
            let step = episode.act(&line);
            agent.observe(&step);
            refused = if step.accepted { 0 } else { refused + 1 };
            if step.done || refused >= self.limits.refused_in_a_row {
                break;
            }
        }

        let Closed {
            mut log,
            circuit,
            task,
        } = episode.finish();
        let gates = circuit.as_ref().map_or(0, Circuit::gate_count);
        let solved = circuit.as_ref().filter(|_| log.verdict == Verdict::Solved);
        // Memory takes only what can be checked on every input, and it compares
        // functions: nothing with feedback wires.
        let offer = match &task.goal {
            Goal::Combinational(specification) => solved
                .filter(|circuit| circuit.input_count() <= EXHAUSTIVE_LIMIT)
                .map(|circuit| self.offer(&task.id, specification, circuit)),
            Goal::Sequential { .. } => None,
        };
        let mut offered_gates = None;
        let mut promotion = None;
        let mut failure = None;
        match offer {
            Some(Ok(offer)) => {
                offered_gates = Some(offer.aftermath.offered_gates);
                log.aftermath = Some(offer.aftermath);
                match offer.outcome {
                    Ok(outcome) => promotion = Some(outcome),
                    Err(error) => failure = Some(error),
                }
            }
            Some(Err(error)) => failure = Some(error),
            None => {}
        }
        if let Err(error) = self.record_progress(&name, &log, circuit.as_ref()) {
            failure.get_or_insert(error);
        }
        let file = self.write_log(&log)?;
        if let Some(error) = failure {
            return Err(error);
        }
        Ok(EpisodeResult {
            verdict: log.verdict,
            reward: log.reward,
            gates,
            offered_gates,
            promotion,
            log: file,
        })
    }

    /// Optimizes, verifies again and offers the result to memory.
    fn offer(
        &self,
        task: &str,
        specification: &Specification,
        circuit: &Circuit,
    ) -> Result<Offer, CoordinatorError> {
        let certified =
            |candidate: &Circuit| certify(CircuitDocument::from(candidate.clone()), specification);
        // The optimized version has to pass on its own; if not, the agent's does.
        let optimized = optimize(circuit)
            .ok()
            .and_then(|report| certified(&report.circuit).ok());
        let verified: Verified = match optimized {
            Some(verified) => verified,
            None => certified(circuit).map_err(platform)?,
        };
        let offered = &verified.document().circuit;
        let key = CircuitKey::simple(task).map_err(platform)?;
        let outcome = self.memory.promote(&key, &verified);
        // Best effort: a memory that just failed may not answer this either.
        let official_hash = self
            .memory
            .active_hash(&key)
            .ok()
            .flatten()
            .unwrap_or_default();
        let aftermath = Aftermath {
            offered_hash: hash_canonical(offered),
            offered_gates: offered.gate_count(),
            official_hash,
            promotion: match &outcome {
                Ok(outcome) => format!("{outcome:?}"),
                Err(error) => format!("aborted: {error}"),
            },
        };
        Ok(Offer {
            aftermath,
            outcome: outcome.map_err(platform),
        })
    }

    /// Adds an attempt on a curriculum task to the record of the agent.
    fn record_progress(
        &self,
        agent: &str,
        log: &LearningLog,
        circuit: Option<&Circuit>,
    ) -> Result<(), CoordinatorError> {
        let catalog = Catalog::builtin().map_err(platform)?;
        let Some((level, task)) = catalog.find(&log.task) else {
            return Ok(());
        };
        let (level, task) = (usize::from(level.id), task.id.clone());
        let solved = circuit.filter(|circuit| {
            log.verdict == Verdict::Solved && evaluate(circuit).dead_signals == 0
        });
        Progress::update(&self.data, agent, &catalog, |progress| {
            let stats = &mut progress.levels[level];
            for step in &log.steps {
                let verb = step.action.split_whitespace().next().unwrap_or_default();
                if step.feedback.starts_with("forbidden") {
                    stats.forbidden += 1;
                } else if matches!(
                    verb,
                    "signal" | "and" | "or" | "not" | "out" | "del-gate" | "del-signal"
                ) && !step.feedback.starts_with("usage")
                {
                    stats.proposed += 1;
                    stats.invalid += u64::from(!step.accepted);
                }
            }
            let record = progress.tasks.entry(task).or_default();
            record.attempts += 1;
            if let Some(circuit) = solved {
                let gates = circuit.gate_count();
                record.solved = true;
                record.best_gates = Some(record.best_gates.map_or(gates, |best| best.min(gates)));
                record.shares_signal |= shares_a_signal(circuit);
            }
        })
        .map_err(platform)
    }

    /// Writes the record under the next free number.
    fn write_log(&self, log: &LearningLog) -> Result<PathBuf, CoordinatorError> {
        let folder = self.data.join("learning").join(&log.task);
        let taken = |number: u32| {
            folder
                .join(format!("{}-{number}.aonclg", log.agent))
                .exists()
        };
        // Numbers are handed out in order, so the first free one is found by
        // doubling and halving: a training loop leaves thousands behind.
        let mut free = 1;
        while taken(free) {
            free *= 2;
        }
        let mut last = free / 2;
        while last + 1 < free {
            let middle = last + (free - last) / 2;
            if taken(middle) {
                last = middle;
            } else {
                free = middle;
            }
        }
        for number in free.. {
            let file = folder.join(format!("{}-{number}.aonclg", log.agent));
            match log.write_new(&file) {
                Ok(()) => return Ok(file),
                // Taken, by an earlier episode or one running now.
                Err(LogError::Exists(_)) => continue,
                Err(error) => return Err(platform(error)),
            }
        }
        unreachable!("the numbers do not run out")
    }

    pub fn data(&self) -> &Path {
        &self.data
    }
}

/// A buildable task of the curriculum, as an episode.
pub fn catalog_task(catalog: &Catalog, id: &str) -> Option<EpisodeTask> {
    let (level, task) = catalog.find(id)?;
    let TaskKind::Build(build) = &task.kind else {
        return None;
    };
    Some(EpisodeTask {
        id: task.id.clone(),
        level: level.id,
        inputs: build.inputs.clone(),
        outputs: build.outputs.clone(),
        groups: build.groups.clone(),
        goal: match &build.spec {
            TaskSpec::Sequential {
                wires,
                observed,
                machine,
            } => Goal::Sequential {
                wires: wires.clone(),
                observed: *observed,
                machine: *machine,
                description: build.goal.clone().unwrap_or_default(),
            },
            _ => Goal::Combinational(build.specification()?),
        },
        best_gates: Some(build.best_gates),
    })
}
