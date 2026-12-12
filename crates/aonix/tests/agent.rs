//! Phase 9: the legal actions, the state an agent sees, its reward and the log.

use std::collections::BTreeSet;

use aonix::agent::{AgentEpisode, AgentState, EpisodeTask, Goal, LearningLog, Verdict};
use aonix::circuit_model::{GateKind, Port, PortIdentifier, PortRole};
use aonix::coord::catalog_task;
use aonix::curriculum::Catalog;
use aonix::testing::SplitMix64;
use aonix::validate::{Action, BuildState, ParsedAction, parse_action};
use aonix::verify::{Specification, TruthTable};

fn port(name: &str, role: PortRole) -> Port {
    Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None)
}

/// `y = NOT a`, or `y = a AND b` when `gate` is AND.
fn task(gate: GateKind) -> EpisodeTask {
    let (names, rows): (&[&str], &[(&[bool], bool)]) = match gate {
        GateKind::Not => (&["a"], &[(&[false], true), (&[true], false)]),
        _ => (
            &["a", "b"],
            &[
                (&[false, false], false),
                (&[true, false], false),
                (&[false, true], false),
                (&[true, true], true),
            ],
        ),
    };
    let table = TruthTable::from_rows(
        names.len(),
        1,
        rows.iter()
            .map(|&(input, output)| (input.to_vec(), vec![output])),
    )
    .unwrap();
    EpisodeTask {
        id: "practice".to_string(),
        level: 1,
        inputs: names
            .iter()
            .map(|name| port(name, PortRole::Input))
            .collect(),
        outputs: vec![port("y", PortRole::Output)],
        groups: Vec::new(),
        goal: Goal::Combinational(Specification::TruthTable(table)),
        best_gates: Some(1),
    }
}

/// Every construction action over a small set of names, legal or not.
fn candidates(state: &BuildState, names: &[String]) -> Vec<Action> {
    let fresh = |prefix: &str| {
        (0..)
            .map(|n| format!("{prefix}{n}"))
            .find(|id| !names.contains(id) && !state.to_string().contains(&format!("{id}:")))
            .unwrap()
    };
    let gate = fresh("g");
    let mut all = vec![
        Action::DeclareSignal {
            id: fresh("s"),
            semantic_tag: None,
            group: None,
        },
        Action::StopConstruction,
    ];
    for output in names {
        for first in names {
            all.push(Action::create_gate(&gate, "NOT", vec![first.clone()], output).unwrap());
            for second in names.iter().filter(|second| *second >= first) {
                for kind in ["AND", "OR"] {
                    let inputs = vec![first.clone(), second.clone()];
                    all.push(Action::create_gate(&gate, kind, inputs, output).unwrap());
                }
            }
        }
    }
    for port in names {
        for source in names {
            all.push(Action::AssignOutput {
                port: port.clone(),
                source: source.clone(),
            });
        }
        all.push(Action::DeleteSignal { id: port.clone() });
    }
    for id in state
        .to_string()
        .lines()
        .filter_map(|line| line.split_once(": "))
    {
        all.push(Action::DeleteGate {
            id: id.0.to_string(),
        });
    }
    all
}

#[test]
fn the_legal_list_is_exactly_what_the_validator_accepts() {
    let mut random = SplitMix64::new(7);
    for _ in 0..60 {
        let mut state = BuildState::new(
            vec![port("a", PortRole::Input), port("b", PortRole::Input)],
            vec![port("y", PortRole::Output), port("z", PortRole::Output)],
        );
        let mut names: Vec<String> = ["a", "b", "y", "z"].map(String::from).to_vec();
        for _ in 0..12 {
            let legal: BTreeSet<String> = state
                .legal_actions()
                .iter()
                .map(Action::to_string)
                .collect();
            let expected: BTreeSet<String> = candidates(&state, &names)
                .into_iter()
                .filter(|action| state.validate(action).is_ok())
                .map(|action| action.to_string())
                .collect();
            assert_eq!(legal, expected, "{state}");

            let actions = state.legal_actions();
            let at = (random.next_u64() % actions.len() as u64) as usize;
            if let Action::DeclareSignal { id, .. } = &actions[at] {
                names.push(id.clone());
            }
            state.apply(&actions[at]).unwrap();
            if let Action::DeleteSignal { id } = &actions[at] {
                names.retain(|name| name != id);
            }
        }
    }
}

#[test]
fn a_typed_action_and_its_text_are_the_same_thing() {
    for line in [
        "signal s0",
        "and g0 s0 a b",
        "or g0 s0 a b",
        "not g1 s1 s0",
        "out y s1",
        "del-gate g0",
        "del-signal s0",
        "stop",
    ] {
        let words: Vec<&str> = line.split(' ').collect();
        let ParsedAction::Action(action) = parse_action(words[0], &words[1..]) else {
            panic!("{line} did not parse");
        };
        assert_eq!(action.to_string(), line);
    }
    assert!(matches!(
        parse_action("nand", &[]),
        ParsedAction::Forbidden(_)
    ));
}

#[test]
fn an_agent_solves_a_task_using_only_the_legal_list() {
    let mut episode = AgentEpisode::new(task(GateKind::Not), "scripted");
    for wanted in ["signal s0", "not g0 s0 a", "out y s0", "stop"] {
        assert!(
            episode.legal_actions().contains(&wanted.to_string()),
            "{wanted}"
        );
        let step = episode.act(wanted);
        assert!(step.accepted, "{wanted}: {}", step.feedback);
    }
    let closed = episode.finish();
    assert_eq!(closed.log.verdict, Verdict::Solved);
    assert!(closed.log.reward > 10.0, "{}", closed.log.reward);
    assert!(closed.circuit.is_some() && closed.log.circuit_hash.starts_with("blake3:"));
}

#[test]
fn the_state_shows_the_goal_and_the_moves_but_no_answer() {
    let mut episode = AgentEpisode::new(task(GateKind::And), "reader");
    episode.act("signal s0");
    let text = episode.state().to_toml();
    let parsed: toml::Table = text.parse().unwrap();
    assert!(
        !parsed["legal_actions"].as_array().unwrap().is_empty(),
        "{text}"
    );
    let sources = parsed["new_gate"]["sources"].as_array().unwrap();
    assert_eq!(sources.len(), 3, "{text}");
    for part in ["AND, OR, NOT", "truth_table", "s0"] {
        assert!(text.contains(part), "missing {part:?}: {text}");
    }
    assert!(
        !text.contains("best_gates") && !text.contains("official"),
        "{text}"
    );
}

#[test]
fn a_wrong_circuit_never_earns_more_than_a_right_one() {
    // Right, after every mistake there is.
    let mut clumsy = AgentEpisode::new(task(GateKind::Not), "clumsy");
    for _ in 0..50 {
        clumsy.act("xor g s a a");
        clumsy.act("out y nothing");
    }
    for line in ["signal s0", "not g0 s0 a", "out y s0", "stop"] {
        clumsy.act(line);
    }
    let right = clumsy.finish().log;
    assert_eq!(right.verdict, Verdict::Solved);

    // Wrong, after every small reward there is.
    let mut busy = AgentEpisode::new(task(GateKind::Not), "busy");
    for n in 0..200 {
        busy.act(&format!("signal t{n}"));
    }
    busy.act("out y a");
    assert!(busy.act("stop").done);
    let wrong = busy.finish().log;
    assert_eq!(wrong.verdict, Verdict::Failed);
    assert!(
        wrong.reward <= 0.5 && right.reward >= 1.0,
        "{} {}",
        wrong.reward,
        right.reward
    );
}

#[test]
fn the_log_rebuilds_the_attempt_and_is_written_only_once() {
    let mut episode = AgentEpisode::new(task(GateKind::Not), "scripted");
    for line in [
        "signal s0",
        "signal s0",
        "nor g s a a",
        "not g0 s0 a",
        "test 1",
        "out y s0",
        "stop",
    ] {
        episode.act(line);
    }
    let log = episode.finish().log;
    assert_eq!(log.steps.len(), 7);
    assert!(!log.steps[1].accepted && !log.steps[2].accepted);

    let file = std::env::temp_dir().join(format!("aonix_log_{}.aonclg", std::process::id()));
    let _ = std::fs::remove_file(&file);
    log.write_new(&file).unwrap();
    assert!(
        log.write_new(&file).is_err(),
        "a closed log is never overwritten"
    );
    let read = LearningLog::from_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(read, log);
    read.replay(task(GateKind::Not)).unwrap();

    let mut altered = read.clone();
    altered.steps[3].action = "not g0 s0 s0".to_string();
    assert!(altered.replay(task(GateKind::Not)).is_err());
    let _ = std::fs::remove_file(&file);
}

/// What an outside agent does with the state: the listed actions plus the ones
/// the compact fields describe. AND and OR come with their operands in order.
fn every_move(state: &AgentState) -> BTreeSet<String> {
    let mut all: BTreeSet<String> = state.legal_actions.iter().cloned().collect();
    let new = &state.new_gate;
    for (output, except) in &new.outputs {
        let usable: Vec<&String> = new
            .sources
            .iter()
            .filter(|source| !except.contains(source))
            .collect();
        for (at, first) in usable.iter().enumerate() {
            all.insert(format!("not {} {output} {first}", new.id));
            for second in &usable[at..] {
                all.insert(format!("and {} {output} {first} {second}", new.id));
                all.insert(format!("or {} {output} {first} {second}", new.id));
            }
        }
    }
    for port in &state.open_outputs {
        for source in &new.sources {
            all.insert(format!("out {port} {source}"));
        }
    }
    all
}

#[test]
fn the_state_describes_the_same_moves_as_the_full_list() {
    let mut random = SplitMix64::new(3);
    for _ in 0..40 {
        let mut episode = AgentEpisode::new(task(GateKind::And), "walker");
        for _ in 0..16 {
            let full = episode.legal_actions();
            let described = every_move(&episode.state());
            assert_eq!(described, full.iter().cloned().collect());
            // `stop` would close the attempt.
            let open: Vec<&String> = full.iter().filter(|action| *action != "stop").collect();
            let at = (random.next_u64() % open.len() as u64) as usize;
            assert!(episode.act(open[at]).accepted, "{}", open[at]);
        }
    }
}

#[test]
fn the_state_grows_with_the_circuit_and_not_with_its_square() {
    let mut episode = AgentEpisode::new(task(GateKind::And), "builder");
    let mut last = "a".to_string();
    for n in 0..200 {
        episode.act(&format!("signal t{n}"));
        episode.act(&format!("and g{n} t{n} {last} b"));
        last = format!("t{n}");
    }
    episode.act("signal free");
    // 200 gates made some 40 000 lines; now there is one per name.
    let text = episode.state().to_toml();
    assert!(text.len() < 30_000, "{} bytes", text.len());
    assert!(episode.legal_actions().len() > 40_000);
}

fn latch() -> EpisodeTask {
    catalog_task(&Catalog::builtin().unwrap(), "sr_latch").unwrap()
}

fn say(episode: &mut AgentEpisode, line: &str) -> String {
    let step = episode.act(line);
    assert!(step.accepted, "{line}: {}", step.feedback);
    step.feedback
}

#[test]
fn a_task_with_memory_is_shown_and_questioned_over_time() {
    let mut episode = AgentEpisode::new(latch(), "curious");
    let state = episode.state();
    assert_eq!(state.wires, ["q -> q_previous"]);
    assert!(state.truth_table.is_empty());
    assert!(state.goal.unwrap().contains("keeps its value"));

    // Set, keep, clear, keep: one bit per step for each external input.
    assert_eq!(say(&mut episode, "spec 10 00 01 00"), "1 1 0 0");
    assert_eq!(say(&mut episode, "spec 10 11"), "1 -");
    assert!(!episode.act("run 10").accepted, "nothing is built yet");
    assert!(!episode.act("spec 101").accepted, "s and r only");

    for line in [
        "signal w0",
        "or g0 w0 q_previous s",
        "signal w1",
        "not g1 w1 r",
        "signal w2",
        "and g2 w2 w0 w1",
        "out q w2",
    ] {
        say(&mut episode, line);
    }
    assert_eq!(say(&mut episode, "run 10 00 01 00"), "1 1 0 0");
    assert_eq!(say(&mut episode, "stop"), "solved with 3 gate(s)");

    let log = episode.finish().log;
    assert_eq!(log.verdict, Verdict::Solved);
    // The record holds a whole file: the wires go with the circuit.
    let written = aonix::format::aoncir::parse_document(&log.circuit).unwrap();
    assert_eq!(written.temporal.unwrap().wires(), [("q", "q_previous")]);
    log.replay(latch()).unwrap();
}

#[test]
fn a_circuit_that_forgets_fails_with_the_length_of_the_sequence() {
    let mut episode = AgentEpisode::new(latch(), "forgetful");
    say(&mut episode, "out q s");
    let feedback = say(&mut episode, "stop");
    assert_eq!(feedback, "failed after a sequence of 2 step(s)");
    let log = episode.finish().log;
    assert_eq!(log.verdict, Verdict::Failed);
    assert!(log.reward <= 0.5);
}
