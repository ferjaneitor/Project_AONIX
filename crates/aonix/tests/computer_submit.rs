//! Delivering a computer: verification against the human reference, reward,
//! history and progress (`docs/proyecto/diseno-computadora.md` §8.4–8.5).

use std::path::{Path, PathBuf};

use aonix::coord::{Coordinator, ProblemScore, reward};
use aonix::curriculum::{Catalog, Progress, Session};
use aonix::format::aoncir::write_document;

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_submit_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn open_levels(data: &Path, agent: &str) {
    let catalog = Catalog::builtin().unwrap();
    Progress::update(data, agent, &catalog, |progress| progress.open_level = 13).unwrap();
}

/// A version folder with the reference computer; `programs` replaces some of
/// its programs, and an empty one leaves that program out.
fn version(at: &Path, programs: &[(&str, Vec<u8>)]) -> PathBuf {
    let reference = Catalog::builtin().unwrap().levels[13].reference().unwrap();
    std::fs::create_dir_all(at.join("programs")).unwrap();
    std::fs::write(
        at.join("computer.aoncir"),
        write_document(&reference.computer),
    )
    .unwrap();
    for (id, program) in &reference.programs {
        let program = programs
            .iter()
            .find(|(replaced, _)| replaced == id)
            .map_or(program.clone(), |(_, given)| given.clone());
        if !program.is_empty() {
            std::fs::write(at.join(format!("programs/{id}.bin")), program).unwrap();
        }
    }
    at.to_path_buf()
}

fn same(time_weight: f64) -> ProblemScore {
    ProblemScore {
        time_weight,
        energy_weight: 1.0 - time_weight,
        time_ratio: 1.0,
        energy_ratio: 1.0,
    }
}

#[test]
fn the_reward_is_ten_per_problem_when_equal_to_the_humans() {
    assert_eq!(reward(&[same(0.5), same(0.7), same(0.3)], 1.0, true), 30.0);
}

#[test]
fn twice_as_fast_adds_what_half_as_fast_takes_away() {
    let faster = ProblemScore {
        time_ratio: 2.0,
        ..same(1.0)
    };
    let slower = ProblemScore {
        time_ratio: 0.5,
        ..same(1.0)
    };
    assert_eq!(reward(&[faster], 1.0, true), 11.0);
    assert_eq!(reward(&[slower], 1.0, true), 9.0);
}

#[test]
fn the_reward_is_clipped_and_a_failure_gets_nothing() {
    let far = ProblemScore {
        time_ratio: 1e9,
        energy_ratio: 1e9,
        ..same(0.5)
    };
    assert_eq!(reward(&[far], 1.0, true), 14.0);
    assert_eq!(reward(&[same(0.5)], 1e9, true), 12.0);
    assert_eq!(reward(&[same(0.5)], 1e-9, true), 8.0);
    assert_eq!(reward(&[far], 1e9, false), 0.0);
}

#[test]
fn the_reference_delivered_as_a_version_passes_level_13() {
    let data = folder("reference");
    open_levels(&data, "model");
    let delivered = version(&data.join("delivery"), &[]);
    let result = Coordinator::new(&data)
        .submit_with_seed("model", &delivered, 5)
        .unwrap();
    assert_eq!(result.levels_passed, [13]);
    assert_eq!(result.reward, 30.0);
    assert_eq!(result.version, 1);
    assert!(result.problems.iter().all(|problem| problem.report.passed));
    assert!(result.record.join("computer.aoncir").exists());
    assert!(result.record.join("programs/suma.bin").exists());
    assert!(result.record.join("result.toml").exists());
    let session = Session::open(&data, "model").unwrap();
    for id in ["eco", "suma", "maximo"] {
        assert!(session.progress().tasks[id].solved, "{id}");
    }
    let catalog = Catalog::builtin().unwrap();
    assert!(session.progress().report(&catalog.levels[13]).passed());
}

#[test]
fn hardcoded_answers_do_not_pass() {
    let data = folder("hardcoded");
    open_levels(&data, "model");
    // IN, LDA 4, OUT, HALT, 42: whatever the list, it answers 42.
    let answer = vec![5, 0xE0, 0x04, 0xE1, 0xE2, 42];
    let delivered = version(&data.join("delivery"), &[("suma", answer)]);
    let result = Coordinator::new(&data)
        .submit_with_seed("model", &delivered, 5)
        .unwrap();
    assert!(result.levels_passed.is_empty());
    assert_eq!(result.reward, 0.0);
    let suma = result.problems.iter().find(|p| p.id == "suma").unwrap();
    let failure = suma.report.failure.as_ref().unwrap();
    assert_eq!(failure.got, "[42]");
    let session = Session::open(&data, "model").unwrap();
    assert!(
        !session
            .progress()
            .tasks
            .get("suma")
            .is_some_and(|r| r.solved)
    );
}

#[test]
fn a_level_that_is_not_open_cannot_be_delivered() {
    let data = folder("closed");
    let delivered = version(&data.join("delivery"), &[]);
    assert!(
        Coordinator::new(&data)
            .submit("newcomer", &delivered)
            .is_err()
    );
    assert!(!data.join("computers").exists());
}

#[test]
fn a_broken_folder_writes_nothing() {
    let data = folder("broken");
    open_levels(&data, "model");
    let missing = version(&data.join("missing"), &[("suma", Vec::new())]);
    let coordinator = Coordinator::new(&data);
    assert!(coordinator.submit("model", &missing).is_err());
    let unreadable = version(&data.join("unreadable"), &[]);
    std::fs::write(unreadable.join("computer.aoncir"), "not a circuit").unwrap();
    assert!(coordinator.submit("model", &unreadable).is_err());
    assert!(!data.join("computers").exists());
    let session = Session::open(&data, "model").unwrap();
    assert!(session.progress().tasks.is_empty());
}

#[test]
fn two_deliveries_at_once_get_two_numbers() {
    let data = folder("together");
    open_levels(&data, "model");
    let delivered = version(&data.join("delivery"), &[]);
    let coordinator = Coordinator::new(&data);
    let mut numbers: Vec<u32> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(|| {
                    coordinator
                        .submit_with_seed("model", &delivered, 1)
                        .unwrap()
                })
            })
            .collect();
        runs.into_iter()
            .map(|run| run.join().unwrap().version)
            .collect()
    });
    numbers.sort_unstable();
    assert_eq!(numbers, [1, 2]);
}

#[test]
fn the_same_seed_gives_the_same_numbers() {
    let data = folder("again");
    open_levels(&data, "model");
    let answer = vec![5, 0xE0, 0x04, 0xE1, 0xE2, 42];
    let delivered = version(&data.join("delivery"), &[("suma", answer)]);
    let coordinator = Coordinator::new(&data);
    let first = coordinator
        .submit_with_seed("model", &delivered, 9)
        .unwrap();
    let second = coordinator
        .submit_with_seed("model", &delivered, 9)
        .unwrap();
    let numbers = |result: &aonix::coord::SubmitResult| -> Vec<(bool, u64)> {
        result
            .problems
            .iter()
            .map(|problem| (problem.report.passed, problem.report.max_time))
            .collect()
    };
    assert_eq!(numbers(&first), numbers(&second));
    assert_eq!(first.reward, second.reward);
}

#[test]
fn an_episode_of_a_closed_level_is_refused() {
    let catalog = Catalog::builtin().unwrap();
    let task = aonix::coord::catalog_task(&catalog, "inverter").unwrap();
    let mut agent = aonix::coord::SearchAgent::new("newcomer");
    assert!(
        Coordinator::new(folder("episode"))
            .run(task, &mut agent)
            .is_err()
    );
}
