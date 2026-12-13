//! Phase 10: whole episodes, from a task to the closed record.

use std::collections::VecDeque;
use std::path::PathBuf;

use aonix::agent::{AgentEpisode, EpisodeTask, Goal, LearningLog, Verdict};
use aonix::circuit_model::{Port, PortIdentifier, PortRole};
use aonix::coord::{Agent, Coordinator, SearchAgent, StreamAgent, catalog_task};
use aonix::curriculum::{Catalog, Progress, Session};
use aonix::memory::{CircuitKey, MemoryStore, PromotionOutcome};
use aonix::verify::{ReferenceFunction, Specification};

/// A fresh data folder where the agents of these tests have every level open:
/// they are about episodes, not about the order of the levels.
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_coord_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let catalog = Catalog::builtin().unwrap();
    for agent in [
        "search", "typed", "external", "stuck", "agent_0", "agent_1", "agent_2", "agent_3",
    ] {
        Progress::update(&path, agent, &catalog, |progress| progress.open_level = 13).unwrap();
    }
    path
}

/// Inputs a0..a3, b0..b3, carry_in; outputs sum0..sum3, carry_out.
fn four_bit_full_adder() -> EpisodeTask {
    let port =
        |name: String, role| Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None);
    let mut inputs: Vec<Port> = ["a", "b"]
        .iter()
        .flat_map(|operand| (0..4).map(move |bit| format!("{operand}{bit}")))
        .map(|name| port(name, PortRole::Input))
        .collect();
    inputs.push(port("carry_in".to_string(), PortRole::Input));
    let mut outputs: Vec<Port> = (0..4)
        .map(|bit| port(format!("sum{bit}"), PortRole::Output))
        .collect();
    outputs.push(port("carry_out".to_string(), PortRole::Output));
    fn add(input: &[bool]) -> Vec<bool> {
        let number = |from: usize| {
            (0..4)
                .map(|bit| u32::from(input[from + bit]) << bit)
                .sum::<u32>()
        };
        let total = number(0) + number(4) + u32::from(input[8]);
        (0..5).map(|bit| (total >> bit) & 1 == 1).collect()
    }
    EpisodeTask {
        id: "four_bit_full_adder".to_string(),
        level: 8,
        inputs,
        outputs,
        groups: Vec::new(),
        goal: Goal::Combinational(Specification::ReferenceFunction(ReferenceFunction::new(
            9, 5, add,
        ))),
        best_gates: None,
    }
}

/// An agent with its moves written down, which never looks at the state.
struct Typed(VecDeque<String>);

impl Agent for Typed {
    fn name(&self) -> &str {
        "typed"
    }

    fn next(&mut self, _episode: &AgentEpisode) -> Option<String> {
        self.0.pop_front()
    }
}

fn inverter() -> EpisodeTask {
    catalog_task(&Catalog::builtin().unwrap(), "inverter").unwrap()
}

#[test]
fn a_search_agent_completes_a_four_bit_adder_episode() {
    let data = folder("adder");
    let coordinator = Coordinator::new(&data);
    let result = coordinator
        .run(four_bit_full_adder(), &mut SearchAgent::new("search"))
        .unwrap();
    assert_eq!(result.verdict, Verdict::Solved);
    assert!(matches!(
        result.promotion,
        Some(PromotionOutcome::InstalledFirst { .. })
    ));
    assert!(result.offered_gates.unwrap() <= result.gates);

    let key = CircuitKey::simple("four_bit_full_adder").unwrap();
    assert!(
        MemoryStore::open(data.join("memory"))
            .active(&key)
            .unwrap()
            .is_some()
    );
    let log = LearningLog::from_toml(&std::fs::read_to_string(&result.log).unwrap()).unwrap();
    assert!(!log.aftermath.as_ref().unwrap().official_hash.is_empty());
    log.replay(four_bit_full_adder()).unwrap();

    // The same answer again does not replace the official version.
    let again = coordinator
        .run(four_bit_full_adder(), &mut SearchAgent::new("search"))
        .unwrap();
    assert!(!matches!(
        again.promotion,
        Some(PromotionOutcome::Replaced { .. })
    ));
    assert_ne!(again.log, result.log);
}

#[test]
fn episodes_at_once_leave_one_official_version_and_every_record() {
    let data = folder("concurrent");
    let coordinator = Coordinator::new(&data);
    let installed = std::thread::scope(|scope| {
        let episodes: Vec<_> = (0..8)
            .map(|number| {
                let coordinator = &coordinator;
                scope.spawn(move || {
                    let mut agent = SearchAgent::new(&format!("agent_{}", number % 4));
                    coordinator.run(inverter(), &mut agent).unwrap()
                })
            })
            .collect();
        episodes
            .into_iter()
            .map(|episode| episode.join().unwrap())
            .filter(|result| {
                matches!(
                    result.promotion,
                    Some(PromotionOutcome::InstalledFirst { .. })
                )
            })
            .count()
    });
    assert_eq!(installed, 1);
    assert_eq!(
        std::fs::read_dir(data.join("learning/inverter"))
            .unwrap()
            .count(),
        8
    );
    // Two attempts per agent reached its record.
    let session = Session::open(&data, "agent_0").unwrap();
    let record = &session.progress().tasks["inverter"];
    assert_eq!(
        (record.attempts, record.solved, record.best_gates),
        (2, true, Some(1))
    );
}

#[test]
fn an_external_agent_is_shown_the_state_and_its_lines_are_taken() {
    let data = folder("stream");
    let script = b"signal s0\nnot g0 s0 a\nout y s0\nstop\n";
    let mut shown = Vec::new();
    let mut agent = StreamAgent::new("external", &script[..], &mut shown);
    let result = Coordinator::new(&data).run(inverter(), &mut agent).unwrap();
    assert_eq!(result.verdict, Verdict::Solved);
    let shown = String::from_utf8(shown).unwrap();
    assert!(
        shown.contains("legal_actions") && shown.contains("\n---\n"),
        "{shown}"
    );
}

#[test]
fn an_agent_that_only_repeats_mistakes_is_cut_off() {
    let data = folder("mistakes");
    let script = "out y nothing\n".repeat(20);
    let mut agent = StreamAgent::new("stuck", script.as_bytes(), Vec::new());
    let mut coordinator = Coordinator::new(&data);
    coordinator.limits.refused_in_a_row = 5;
    let result = coordinator.run(inverter(), &mut agent).unwrap();
    assert_eq!(result.verdict, Verdict::Abandoned);
    let log = LearningLog::from_toml(&std::fs::read_to_string(&result.log).unwrap()).unwrap();
    assert_eq!(log.steps.len(), 5);
    assert!(result.promotion.is_none());
}

#[test]
fn an_agent_name_cannot_leave_the_data_folder() {
    let mut agent = StreamAgent::new("../out", &b""[..], Vec::new());
    assert!(
        Coordinator::new(folder("name"))
            .run(inverter(), &mut agent)
            .is_err()
    );
}

#[test]
fn a_task_too_wide_to_check_in_full_is_solved_on_samples_and_not_promoted() {
    let lines = include_str!("data/solutions_6_10.txt")
        .lines()
        .find_map(|line| line.strip_prefix("sixteen_bit_full_adder|"))
        .unwrap();
    let mut agent = Typed(lines.split(';').chain(["stop"]).map(String::from).collect());
    let data = folder("wide");
    let task = catalog_task(&Catalog::builtin().unwrap(), "sixteen_bit_full_adder").unwrap();
    let result = Coordinator::new(&data).run(task, &mut agent).unwrap();
    assert_eq!(result.verdict, Verdict::Solved);
    assert!(result.promotion.is_none() && result.offered_gates.is_none());
}

#[test]
fn a_memory_failure_is_noted_in_the_record_and_reported() {
    let data = folder("broken");
    std::fs::create_dir_all(&data).unwrap();
    // A file where the memory folder should be.
    std::fs::write(data.join("memory"), "not a folder").unwrap();
    let moves = ["signal s0", "not g0 s0 a", "out y s0", "stop"];
    let mut agent = Typed(moves.map(String::from).into());
    assert!(Coordinator::new(&data).run(inverter(), &mut agent).is_err());

    let file = data
        .join("learning")
        .join("inverter")
        .join("typed-1.aonclg");
    let log = LearningLog::from_toml(&std::fs::read_to_string(file).unwrap()).unwrap();
    assert_eq!(log.verdict, Verdict::Solved);
    assert!(log.aftermath.unwrap().promotion.starts_with("aborted"));
}

#[test]
fn every_task_with_memory_can_be_solved_in_an_episode() {
    let catalog = Catalog::builtin().unwrap();
    let data = folder("temporal");
    let coordinator = Coordinator::new(&data);
    for solution in include_str!("data/solutions_11_13.txt").lines() {
        let (id, lines) = solution.split_once('|').unwrap();
        let mut agent = Typed(lines.split(';').chain(["stop"]).map(String::from).collect());
        let task = || catalog_task(&catalog, id).unwrap();
        let result = coordinator.run(task(), &mut agent).unwrap();
        assert_eq!(result.verdict, Verdict::Solved, "{id}");
        let log = LearningLog::from_toml(&std::fs::read_to_string(&result.log).unwrap()).unwrap();
        log.replay(task())
            .unwrap_or_else(|error| panic!("{id}: {error}"));
        // A circuit with wires is never offered to memory.
        if log.circuit.contains("temporal") {
            assert!(result.promotion.is_none(), "{id}");
        }
    }
    let session = Session::open(&data, "typed").unwrap();
    assert!(session.progress().tasks["sr_latch"].solved);
}

#[test]
fn the_search_agent_leaves_a_task_with_memory_alone() {
    let data = folder("no_search");
    let task = catalog_task(&Catalog::builtin().unwrap(), "d_latch").unwrap();
    let result = Coordinator::new(&data)
        .run(task, &mut SearchAgent::new("search"))
        .unwrap();
    assert_eq!(result.verdict, Verdict::Abandoned);
    let log = LearningLog::from_toml(&std::fs::read_to_string(&result.log).unwrap()).unwrap();
    assert!(log.steps.is_empty());
}

/// A training loop leaves thousands of records of one task behind.
#[test]
fn a_record_takes_the_number_after_the_last_one() {
    let data = folder("numbers");
    let records = data.join("learning/inverter");
    std::fs::create_dir_all(&records).unwrap();
    for number in 1..=37 {
        std::fs::write(records.join(format!("search-{number}.aonclg")), "kept").unwrap();
    }
    let result = Coordinator::new(&data)
        .run(inverter(), &mut SearchAgent::new("search"))
        .unwrap();
    assert!(result.log.ends_with("search-38.aonclg"), "{:?}", result.log);
    let first = std::fs::read_to_string(records.join("search-1.aonclg")).unwrap();
    assert_eq!(first, "kept");
}
