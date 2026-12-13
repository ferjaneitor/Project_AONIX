//! The problems of the computer levels and level 13 itself
//! (`docs/proyecto/diseno-computadora.md` §8.3).

mod common;

use aonix::coord::{Coordinator, catalog_task, serve};
use aonix::curriculum::{Catalog, Progress, Session, TaskKind};
use aonix::verify::{Limits, Problem, RANDOM_TESTS, inputs, verify_problem};
use common::echo_with;

fn problem(id: &str) -> Problem {
    let catalog = Catalog::builtin().unwrap();
    let (_, task) = catalog.find(id).unwrap();
    let TaskKind::Computer(computer) = &task.kind else {
        panic!("{id} is a computer problem");
    };
    computer.problem
}

fn folder(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_problems_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn each_problem_says_what_must_come_out() {
    let list = [3, 1, 2, 3];
    assert_eq!((problem("eco").expected)(&list), [1, 2, 3]);
    assert_eq!((problem("suma").expected)(&list), [6]);
    assert_eq!((problem("maximo").expected)(&list), [3]);
    assert_eq!((problem("suma").expected)(&[2, 255, 2]), [1]);
}

#[test]
fn inputs_are_the_same_for_a_seed_and_differ_between_seeds() {
    for id in ["eco", "suma", "maximo"] {
        let problem = problem(id);
        let first = inputs(&problem, 7);
        assert_eq!(first, inputs(&problem, 7), "{id}");
        assert_ne!(first, inputs(&problem, 8), "{id}");
        assert_eq!(first.len(), (problem.edge_cases)().len() + RANDOM_TESTS);
        for input in &first {
            let n = usize::from(input[0]);
            assert!(
                (1..=32).contains(&n) && input.len() == n + 1,
                "{id}: {input:?}"
            );
        }
    }
}

#[test]
fn level_13_holds_three_computer_problems_with_weights_that_add_to_one() {
    let catalog = Catalog::builtin().unwrap();
    let level = &catalog.levels[13];
    assert_eq!(level.required, 3);
    let ids: Vec<&str> = level.tasks.iter().map(|task| task.id.as_str()).collect();
    assert_eq!(ids, ["eco", "suma", "maximo"]);
    for task in &level.tasks {
        let TaskKind::Computer(computer) = &task.kind else {
            panic!("{} is a computer problem", task.id);
        };
        let total = computer.time_weight + computer.energy_weight;
        assert!((total - 1.0).abs() < 1e-9, "{}", task.id);
    }
}

#[test]
fn a_wrong_number_of_bytes_fails_and_says_why() {
    // It returns the first byte it is given and stops: the count, not the list.
    let early = echo_with(&[("done", "out_ack")], &[]);
    let limits = Limits {
        boot_ticks: 100,
        run_ticks: 100,
        program_bytes: 8,
        gates: 100,
    };
    let problem = problem("eco");
    let report = verify_problem(&early, &[], &problem, 3, &limits);
    assert!(!report.passed);
    let failure = report.failure.unwrap();
    assert_eq!(failure.input, inputs(&problem, 3)[0]);
    assert_eq!(failure.expected, (problem.expected)(&failure.input));
    assert_eq!(failure.got, format!("{:?}", [failure.input[0]]));
}

#[test]
fn computer_problems_are_not_offered_as_episodes() {
    let catalog = Catalog::builtin().unwrap();
    assert!(catalog_task(&catalog, "eco").is_none());
    let mut output = Vec::new();
    serve(
        &Coordinator::new(folder("tasks")),
        &b"{\"cmd\":\"tasks\"}\n"[..],
        &mut output,
    )
    .unwrap();
    let listed = String::from_utf8(output).unwrap();
    assert!(
        listed.contains("inverter") && !listed.contains("\"eco\""),
        "{listed}"
    );
}

#[test]
fn playing_a_computer_problem_explains_how_to_deliver_it() {
    let data = folder("play");
    let catalog = Catalog::builtin().unwrap();
    Progress::update(&data, "player", &catalog, |progress| {
        progress.open_level = 13
    })
    .unwrap();
    let mut session = Session::open(&data, "player").unwrap();
    let reply = session.handle("play eco").unwrap().text;
    assert!(reply.contains("aonix-cli submit"), "{reply}");
}
