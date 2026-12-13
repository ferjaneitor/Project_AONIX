//! Delivered computers (`docs/subsistemas/computadora/interno.md`): one
//! computer and a program per problem, checked on inputs nobody saw before,
//! compared with the human reference and kept in the agent's history.

use std::path::{Path, PathBuf};

use aonix_core::circuit_model::SignalIdentifier;
use aonix_core::format::aoncir::{CircuitDocument, parse_document};
use aonix_curriculum::{Catalog, ComputerTask, Progress, TaskKind};
use aonix_verify::{ProblemReport, Run, run, verify_problem};
use serde::Serialize;

use crate::coordinator::{Coordinator, CoordinatorError};

/// The first level of computers.
const FIRST: u8 = 13;
/// What a correct problem is worth before comparing with people.
const CORRECT: f64 = 10.0;
/// How far a problem may move from that by being faster or slower.
const PER_PROBLEM: f64 = 4.0;
/// How far the size of the computer may move the total.
const AREA: f64 = 2.0;

/// How a problem came out against the humans: ratios are human / agent, so
/// above 1 the agent did better.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProblemScore {
    pub time_weight: f64,
    pub energy_weight: f64,
    pub time_ratio: f64,
    pub energy_ratio: f64,
}

/// `docs/proyecto/diseno-computadora.md` §8.5. Twice as good adds what half as
/// good takes away; a version that fails anything gets 0.
pub fn reward(problems: &[ProblemScore], area_ratio: f64, passed: bool) -> f64 {
    if !passed {
        return 0.0;
    }
    let compared: f64 = problems
        .iter()
        .map(|score| {
            let better = score.time_weight * score.time_ratio.log2()
                + score.energy_weight * score.energy_ratio.log2();
            CORRECT + better.clamp(-PER_PROBLEM, PER_PROBLEM)
        })
        .sum();
    compared + area_ratio.log2().clamp(-AREA, AREA)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProblemResult {
    pub id: String,
    pub level: u8,
    pub report: ProblemReport,
    /// Human time over the agent's; 0 if it failed.
    pub time_ratio: f64,
    pub energy_ratio: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubmitResult {
    pub version: u32,
    /// Where the version is kept.
    pub record: PathBuf,
    pub gates: usize,
    /// Human gates over the agent's.
    pub area_ratio: f64,
    pub problems: Vec<ProblemResult>,
    /// The levels the version solves completely, from 13 on.
    pub levels_passed: Vec<u8>,
    pub reward: f64,
}

/// What is written next to a version: everything needed to repeat it.
#[derive(Serialize)]
struct Record<'a> {
    agent: &'a str,
    /// As text: a seed is any u64 and TOML integers stop at i64::MAX.
    seed: String,
    gates: usize,
    area_ratio: f64,
    reward: f64,
    levels_passed: &'a [u8],
    problems: Vec<ProblemRecord<'a>>,
}

#[derive(Serialize)]
struct ProblemRecord<'a> {
    id: &'a str,
    passed: bool,
    mean_time: f64,
    max_time: u64,
    mean_energy: f64,
    time_ratio: f64,
    energy_ratio: f64,
    failure: Option<String>,
}

/// A problem of the catalog, with its level.
fn problems(catalog: &Catalog, up_to: u8) -> Vec<(u8, String, &ComputerTask)> {
    catalog
        .levels
        .iter()
        .filter(|level| (FIRST..=up_to).contains(&level.id))
        .flat_map(|level| {
            level.tasks.iter().filter_map(move |task| match &task.kind {
                TaskKind::Computer(computer) => Some((level.id, task.id.clone(), &**computer)),
                _ => None,
            })
        })
        .collect()
}

fn fresh_seed() -> u64 {
    use std::hash::BuildHasher;
    // Random keys from the system: the agent cannot know them in advance.
    std::collections::hash_map::RandomState::new().hash_one(0u64)
}

fn read_computer(folder: &Path) -> Result<(String, CircuitDocument), CoordinatorError> {
    let file = folder.join("computer.aoncir");
    let text = std::fs::read_to_string(&file)
        .map_err(|error| CoordinatorError(format!("cannot read {}: {error}", file.display())))?;
    let computer = parse_document(&text).map_err(|error| {
        CoordinatorError(format!("{} is not a circuit: {error}", file.display()))
    })?;
    Ok((text, computer))
}

fn read_program(folder: &Path, id: &str) -> Result<Vec<u8>, CoordinatorError> {
    let file = folder.join("programs").join(format!("{id}.bin"));
    std::fs::read(&file)
        .map_err(|error| CoordinatorError(format!("cannot read {}: {error}", file.display())))
}

impl Coordinator {
    /// Checks a version on fresh inputs. See [`Coordinator::submit_with_seed`].
    ///
    /// # Errors
    ///
    /// As [`Coordinator::submit_with_seed`].
    pub fn submit(&self, agent: &str, folder: &Path) -> Result<SubmitResult, CoordinatorError> {
        self.submit_with_seed(agent, folder, fresh_seed())
    }

    /// Checks the computer and programs in `folder` on every problem of the
    /// computer levels open to `agent`, compares them with the human
    /// reference on the same inputs, keeps the version and records what it
    /// solved.
    ///
    /// # Errors
    ///
    /// A name that is not snake_case, level 13 not open, a folder without the
    /// computer or a program, or a failure of the platform. Nothing is kept
    /// then.
    pub fn submit_with_seed(
        &self,
        agent: &str,
        folder: &Path,
        seed: u64,
    ) -> Result<SubmitResult, CoordinatorError> {
        SignalIdentifier::new(agent)
            .map_err(|_| CoordinatorError(format!("the agent name {agent:?} is not snake_case")))?;
        let catalog = Catalog::builtin().map_err(crate::coordinator::platform)?;
        let progress =
            Progress::read(self.data(), agent, &catalog).map_err(crate::coordinator::platform)?;
        if progress.open_level < FIRST {
            return Err(CoordinatorError(format!(
                "level {FIRST} is not open for {agent}: pass the levels before it first"
            )));
        }
        let up_to = progress.open_level;
        let problems = problems(&catalog, up_to);
        let (text, computer) = read_computer(folder)?;
        let programs = problems
            .iter()
            .map(|(_, id, _)| read_program(folder, id))
            .collect::<Result<Vec<_>, _>>()?;
        let highest = problems
            .iter()
            .map(|&(level, ..)| level)
            .max()
            .unwrap_or(FIRST);
        let reference = catalog.levels[usize::from(highest)]
            .reference()
            .ok_or_else(|| CoordinatorError(format!("level {highest} has no reference")))?;

        let mut results = Vec::with_capacity(problems.len());
        for ((level, id, task), program) in problems.iter().zip(&programs) {
            let report = verify_problem(&computer, program, &task.problem, seed, &task.limits);
            let human_program = reference.programs.get(id).ok_or_else(|| {
                CoordinatorError(format!("the reference has no program for {id}"))
            })?;
            let human = verify_problem(
                &reference.computer,
                human_program,
                &task.problem,
                seed,
                &task.limits,
            );
            if !human.passed {
                return Err(CoordinatorError(format!("the reference fails {id}")));
            }
            let ratio = |people: f64, agent: f64| {
                if report.passed {
                    people.max(1.0) / agent.max(1.0)
                } else {
                    0.0
                }
            };
            results.push(ProblemResult {
                id: id.clone(),
                level: *level,
                time_ratio: ratio(human.mean_time, report.mean_time),
                energy_ratio: ratio(human.mean_energy, report.mean_energy),
                report,
            });
        }

        let gates = computer.circuit.gate_count();
        let area_ratio =
            reference.computer.circuit.gate_count().max(1) as f64 / gates.max(1) as f64;
        let levels_passed: Vec<u8> = (FIRST..=up_to)
            .take_while(|&level| {
                results
                    .iter()
                    .filter(|result| result.level == level)
                    .all(|result| result.report.passed)
            })
            .filter(|&level| results.iter().any(|result| result.level == level))
            .collect();
        let passed = results.iter().all(|result| result.report.passed);
        let scores: Vec<ProblemScore> = results
            .iter()
            .zip(&problems)
            .map(|(result, (_, _, task))| ProblemScore {
                time_weight: task.time_weight,
                energy_weight: task.energy_weight,
                time_ratio: result.time_ratio,
                energy_ratio: result.energy_ratio,
            })
            .collect();
        let reward = reward(&scores, area_ratio, passed);

        let (version, record) = self.keep(agent, &text, &problems, &programs)?;
        let written = Record {
            agent,
            seed: seed.to_string(),
            gates,
            area_ratio,
            reward,
            levels_passed: &levels_passed,
            problems: results
                .iter()
                .map(|result| ProblemRecord {
                    id: &result.id,
                    passed: result.report.passed,
                    mean_time: result.report.mean_time,
                    max_time: result.report.max_time,
                    mean_energy: result.report.mean_energy,
                    time_ratio: result.time_ratio,
                    energy_ratio: result.energy_ratio,
                    failure: result.report.failure.as_ref().map(|failure| {
                        format!(
                            "input {:?}, expected {:?}, got {}",
                            failure.input, failure.expected, failure.got
                        )
                    }),
                })
                .collect(),
        };
        let toml = toml::to_string(&written).expect("a record is valid TOML");
        std::fs::write(record.join("result.toml"), toml).map_err(crate::coordinator::platform)?;

        Progress::update(self.data(), agent, &catalog, |progress| {
            for result in &results {
                let entry = progress.tasks.entry(result.id.clone()).or_default();
                entry.attempts += 1;
                entry.solved |= levels_passed.contains(&result.level);
            }
        })
        .map_err(crate::coordinator::platform)?;

        Ok(SubmitResult {
            version,
            record,
            gates,
            area_ratio,
            problems: results,
            levels_passed,
            reward,
        })
    }

    /// Copies the version under the next free number of the agent.
    fn keep(
        &self,
        agent: &str,
        text: &str,
        problems: &[(u8, String, &ComputerTask)],
        programs: &[Vec<u8>],
    ) -> Result<(u32, PathBuf), CoordinatorError> {
        let history = self.data().join("computers").join(agent);
        std::fs::create_dir_all(&history).map_err(crate::coordinator::platform)?;
        for number in 1u32.. {
            let folder = history.join(number.to_string());
            match std::fs::create_dir(&folder) {
                Ok(()) => {
                    let fail = crate::coordinator::platform;
                    std::fs::write(folder.join("computer.aoncir"), text).map_err(fail)?;
                    std::fs::create_dir(folder.join("programs")).map_err(fail)?;
                    for ((_, id, _), program) in problems.iter().zip(programs) {
                        std::fs::write(folder.join("programs").join(format!("{id}.bin")), program)
                            .map_err(fail)?;
                    }
                    return Ok((number, folder));
                }
                // Taken, by an earlier version or one being kept now.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(crate::coordinator::platform(error)),
            }
        }
        unreachable!("the numbers do not run out")
    }

    /// Runs the computer in `folder` on `input` of `problem` without counting
    /// anything: the run and what was expected.
    ///
    /// # Errors
    ///
    /// No such problem, a folder without the computer or that program, or a
    /// run that fails.
    pub fn try_problem(
        &self,
        folder: &Path,
        problem: &str,
        input: &[u8],
    ) -> Result<(Run, Vec<u8>), CoordinatorError> {
        let catalog = Catalog::builtin().map_err(crate::coordinator::platform)?;
        let Some((_, task)) = catalog.find(problem) else {
            return Err(CoordinatorError(format!("there is no problem {problem:?}")));
        };
        let TaskKind::Computer(task) = &task.kind else {
            return Err(CoordinatorError(format!(
                "{problem} is not a computer problem"
            )));
        };
        let (_, computer) = read_computer(folder)?;
        let program = read_program(folder, problem)?;
        let ran =
            run(&computer, &program, input, &task.limits).map_err(crate::coordinator::platform)?;
        Ok((ran, (task.problem.expected)(input)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A seed is any u64; TOML integers stop at i64::MAX.
    #[test]
    fn any_seed_can_be_kept() {
        let record = Record {
            agent: "model",
            seed: u64::MAX.to_string(),
            gates: 1,
            area_ratio: 1.0,
            reward: 0.0,
            levels_passed: &[],
            problems: Vec::new(),
        };
        let text = toml::to_string(&record).unwrap();
        assert!(text.contains(&u64::MAX.to_string()), "{text}");
    }
}
