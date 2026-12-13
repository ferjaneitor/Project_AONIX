//! Phase 7: the catalog of levels 0-5 and the game that plays it.

use std::path::{Path, PathBuf};

use aonix::curriculum::{Catalog, Session, TaskKind, parse_level};
use aonix::memory::{CircuitKey, MemoryStore};

#[test]
fn catalog_has_the_tasks_of_the_norm() {
    let catalog = Catalog::builtin().unwrap();
    let counts: Vec<usize> = catalog
        .levels
        .iter()
        .map(|level| level.tasks.len())
        .collect();
    // Level 13 is the computer: its problems are not typed gate by gate.
    assert_eq!(counts, [4, 4, 16, 6, 5, 6, 3, 4, 8, 3, 2, 4, 6, 3]);
    assert!(
        catalog
            .levels
            .iter()
            .enumerate()
            .all(|(n, level)| usize::from(level.id) == n)
    );
    let (level, task) = catalog.find("parity_3").unwrap();
    assert_eq!(level.id, 3);
    assert_eq!(task.name, "Paridad de tres");
    assert!(catalog.find("parity_4").is_none());
}

#[test]
fn level_two_tables_spell_the_function_number() {
    let catalog = Catalog::builtin().unwrap();
    for number in 0..16 {
        let (_, task) = catalog.find(&format!("func2_{number}")).unwrap();
        let TaskKind::Build(build) = &task.kind else {
            panic!("a level-2 task is built");
        };
        // Rows 00, 01, 10, 11: the first input is the most significant bit.
        let spelled: String = [[false, false], [false, true], [true, false], [true, true]]
            .iter()
            .map(|row| if build.expected(row)[0] { '1' } else { '0' })
            .collect();
        assert_eq!(spelled, format!("{number:04b}"), "func2_{number}");
    }
}

#[test]
fn a_level_file_with_a_mistake_is_refused() {
    let level = "[level]\nid = 1\nname = \"n\"\nversion = \"1.0.0\"\nrequired = 1\n";
    let task = "[[task]]\nid = \"t\"\nname = \"t\"\ninputs = [{ name = \"a\" }]\n\
                outputs = [{ name = \"y\" }]\nbest_gates = 1\n";
    let good = format!("{level}{task}truth = {{ y = \"10\" }}\n");
    assert!(parse_level(&good).is_ok());
    for (wrong, because) in [
        (format!("{good}hint = \"use NOT\"\n"), "unknown field"),
        (
            format!("{level}{task}truth = {{ y = \"1\" }}\n"),
            "short table",
        ),
        (
            format!("{level}{task}truth = {{ y = \"1x\" }}\n"),
            "not a bit",
        ),
        (
            format!("{level}{task}truth = {{ z = \"10\" }}\n"),
            "table of no output",
        ),
        (
            format!("{good}{task}truth = {{ y = \"10\" }}\n"),
            "repeated id",
        ),
    ] {
        assert!(parse_level(&wrong).is_err(), "{because} was accepted");
    }
}

// --- the game -------------------------------------------------------------

/// One solution per build task, each with the best known number of gates.
/// `t and a b` declares signal `t` and creates the gate that drives it.
const SOLUTIONS: [(&str, &str); 37] = [
    ("pass_through", "out y a"),
    ("inverter", "t not a; out y t"),
    ("constant_zero", "n not a; t and a n; out y t"),
    ("constant_one", "n not a; t or a n; out y t"),
    ("func2_0", "n not a; t and a n; out y t"),
    ("func2_1", "t and a b; out y t"),
    ("func2_2", "n not b; t and a n; out y t"),
    ("func2_3", "out y a"),
    ("func2_4", "n not a; t and b n; out y t"),
    ("func2_5", "out y b"),
    (
        "func2_6",
        "p and a b; n not p; o or a b; t and n o; out y t",
    ),
    ("func2_7", "t or a b; out y t"),
    ("func2_8", "o or a b; t not o; out y t"),
    ("func2_9", "p and a b; o or a b; n not o; t or p n; out y t"),
    ("func2_10", "t not b; out y t"),
    ("func2_11", "n not b; t or a n; out y t"),
    ("func2_12", "t not a; out y t"),
    ("func2_13", "n not a; t or b n; out y t"),
    ("func2_14", "p and a b; t not p; out y t"),
    ("func2_15", "n not a; t or a n; out y t"),
    ("and_3", "p and a b; t and c p; out y t"),
    ("or_3", "p or a b; t or c p; out y t"),
    (
        "majority_3",
        "p and a b; o or a b; q and c o; t or p q; out y t",
    ),
    (
        "parity_3",
        "p and a b; np not p; o or a b; x and np o; \
         q and x c; nq not q; r or x c; t and nq r; out y t",
    ),
    ("detect_pattern_111", "p and a b; t and c p; out y t"),
    (
        "detect_pattern_010",
        "o or a c; n not o; t and b n; out y t",
    ),
    (
        "half_adder",
        "p and a b; n not p; o or a b; s and n o; out sum s; out carry p",
    ),
    (
        "comparator_1bit",
        "na not a; l and b na; nb not b; g and a nb; d or l g; e not d; \
         out eq e; out gt g; out lt l",
    ),
    (
        "decoder_2_to_4",
        "n0 not s0; n1 not s1; z0 and n0 n1; z1 and s0 n1; z2 and s1 n0; z3 and s0 s1; \
         out y0 z0; out y1 z1; out y2 z2; out y3 z3",
    ),
    (
        "mux_2_to_1",
        "n not s; p and d0 n; q and d1 s; t or p q; out y t",
    ),
    (
        "demux_1_to_2",
        "n not s; p and d n; q and d s; out y0 p; out y1 q",
    ),
    (
        "multiplexer_2_to_1",
        "n not s; p and d0 n; q and d1 s; t or p q; out y t",
    ),
    (
        "multiplexer_4_to_1",
        "n0 not s0; a0 and d0 n0; a1 and d1 s0; low or a0 a1; a2 and d2 n0; a3 and d3 s0; \
         high or a2 a3; n1 not s1; p and low n1; q and high s1; t or p q; out y t",
    ),
    (
        "demultiplexer_1_to_2",
        "n not s; p and d n; q and d s; out y0 p; out y1 q",
    ),
    (
        "one_bit_full_adder",
        "p and a b; o or a b; q and cin o; c or p q; o3 or o cin; nc not c; u and o3 nc; \
         all and p cin; s or u all; out sum s; out cout c",
    ),
    (
        "comparator_2bit",
        "nb1 not b1; hi and a1 nb1; k1 or a1 nb1; nb0 not b0; lo and a0 nb0; k0 or a0 nb0; \
         kk and k1 k0; ge or hi kk; l not ge; kl and k1 lo; g or hi kl; ng not g; e and ge ng; \
         out eq e; out gt g; out lt l",
    ),
    (
        "decoder_3_to_8",
        "n0 not s0; n1 not s1; n2 not s2; p0 and n2 n1; p1 and n2 s1; p2 and s2 n1; p3 and s2 s1; \
         z0 and p0 n0; z1 and p0 s0; z2 and p1 n0; z3 and p1 s0; z4 and p2 n0; z5 and p2 s0; \
         z6 and p3 n0; z7 and p3 s0; out y0 z0; out y1 z1; out y2 z2; out y3 z3; out y4 z4; \
         out y5 z5; out y6 z6; out y7 z7",
    ),
];

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_curriculum_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn open(data: &Path) -> Session {
    Session::open(data, "tester").unwrap()
}

fn say(session: &mut Session, line: &str) -> String {
    session.handle(line).unwrap().text
}

fn build(session: &mut Session, solution: &str) {
    for step in solution.split(';') {
        let words: Vec<&str> = step.split_whitespace().collect();
        match words.as_slice() {
            [signal, kind @ ("and" | "or" | "not"), operands @ ..] => {
                say(session, &format!("signal {signal}"));
                let gate = format!("{kind} g_{signal} {signal} {}", operands.join(" "));
                assert_eq!(say(session, &gate), "ok", "{gate}");
            }
            _ => assert_eq!(say(session, step), "ok", "{step}"),
        }
    }
}

fn solve(session: &mut Session, task: &str, solution: &str) -> String {
    say(session, &format!("play {task}"));
    build(session, solution);
    say(session, "stop")
}

fn pass_level_zero(session: &mut Session) {
    say(session, "play world_identify_gate_types");
    say(session, "answer not or and");
    say(session, "play world_read_truth_table");
    say(session, "answer 10");
    say(session, "answer 0001");
    say(session, "play world_simulate_single_input");
    for prediction in ["00 0", "01 1", "10 1", "11 1"] {
        say(session, &format!("predict {prediction}"));
    }
    let mut reply = say(session, "play world_identify_signal_types");
    // The last question of a circuit is followed by the first of the next one.
    while let Some(start) = reply.rfind("What is `") {
        let name = reply[start + 9..].split('`').next().unwrap();
        let kind = match name {
            "a" | "b" | "c" | "d" => "input",
            "y" => "output",
            _ => "signal",
        };
        reply = say(session, &format!("answer {kind}"));
    }
    assert_eq!(session.progress().open_level, 1, "{reply}");
}

fn pass_up_to(session: &mut Session, last_level: u8) {
    pass_level_zero(session);
    let catalog = Catalog::builtin().unwrap();
    for (task, solution) in SOLUTIONS {
        if catalog.find(task).unwrap().0.id <= last_level {
            solve(session, task, solution);
        }
    }
}

#[test]
fn every_task_can_be_solved_at_its_best_known_size_and_all_levels_pass() {
    let data = folder("playthrough");
    let mut session = open(&data);
    pass_level_zero(&mut session);
    for (task, solution) in SOLUTIONS {
        let reply = solve(&mut session, task, solution);
        assert!(reply.contains("Solved"), "{task}: {reply}");
    }
    for (task, lines) in advanced_solutions() {
        let reply = solve_lines(&mut session, &task, &lines);
        assert!(reply.contains("Solved"), "{task}: {reply}");
        // Wider than 20 inputs: sampled, and so kept out of the official memory.
        let wide = task.starts_with("sixteen") || task.starts_with("thirty_two");
        assert_eq!(reply.contains("sampled"), wide, "{task}: {reply}");
        let key = CircuitKey::simple(task.as_str()).unwrap();
        let store = MemoryStore::open(data.join("memory"));
        assert_eq!(store.active(&key).unwrap().is_none(), wide, "{task}");
    }
    for (task, lines) in temporal_solutions() {
        let reply = solve_lines(&mut session, &task, &lines);
        assert!(reply.contains("Solved"), "{task}: {reply}");
        // The decoder is combinational; the rest are checked over sequences.
        let sequential = task != "instruction_decoder";
        assert_eq!(
            reply.contains("every sequence"),
            sequential,
            "{task}: {reply}"
        );
    }
    // Level 13 is passed by delivering a computer, not by typing: the human
    // reference will do.
    session.close().unwrap();
    let reference = Catalog::builtin().unwrap().levels[13].reference().unwrap();
    let delivery = data.join("delivery");
    std::fs::create_dir_all(delivery.join("programs")).unwrap();
    std::fs::write(
        delivery.join("computer.aoncir"),
        aonix::format::aoncir::write_document(&reference.computer),
    )
    .unwrap();
    for (id, program) in &reference.programs {
        std::fs::write(delivery.join(format!("programs/{id}.bin")), program).unwrap();
    }
    let delivered = aonix::coord::Coordinator::new(&data)
        .submit_with_seed("tester", &delivery, 1)
        .unwrap();
    assert_eq!(delivered.levels_passed, [13]);
    let session = open(&data);
    for level in &Catalog::builtin().unwrap().levels {
        let report = session.progress().report(level);
        assert!(report.passed(), "level {}", level.id);
        for task in &level.tasks {
            let record = &session.progress().tasks[&task.id];
            assert!(record.solved, "{}", task.id);
            if let TaskKind::Build(build) = &task.kind {
                assert_eq!(record.best_gates, Some(build.best_gates), "{}", task.id);
            }
        }
    }
    // The record is on disk, not only in the session.
    assert_eq!(open(&data).progress().tasks.len(), 74);
}

#[test]
fn a_level_is_closed_until_the_previous_one_is_passed() {
    let mut session = open(&folder("locked"));
    assert!(say(&mut session, "play inverter").contains("closed"));
    pass_level_zero(&mut session);
    assert!(say(&mut session, "play func2_1").contains("closed"));
    assert!(say(&mut session, "play inverter").contains("a | y"));
}

#[test]
fn a_wrong_circuit_shows_the_failing_cases_and_does_not_count() {
    let mut session = open(&folder("wrong"));
    pass_level_zero(&mut session);
    say(&mut session, "play inverter");
    say(&mut session, "out y a");
    let reply = say(&mut session, "stop");
    assert!(
        reply.contains("Failed") && reply.contains("a=0: expected y=1, got y=0"),
        "{reply}"
    );
    let record = &session.progress().tasks["inverter"];
    assert!(!record.solved && record.attempts == 1);
    // The attempt is over.
    assert!(say(&mut session, "stop").contains("unknown command"));
}

#[test]
fn a_bigger_solution_is_solved_but_not_mastered_and_the_best_one_is_kept() {
    let mut session = open(&folder("bigger"));
    pass_level_zero(&mut session);
    let level = &Catalog::builtin().unwrap().levels[1];
    let three_nots = "p not a; q not p; t not q; out y t";

    let reply = solve(&mut session, "inverter", three_nots);
    assert!(
        reply.contains("Solved") && reply.contains("limit 1"),
        "{reply}"
    );
    assert_eq!(session.progress().report(level).mastered, 0);
    solve(&mut session, "inverter", "t not a; out y t");
    solve(&mut session, "inverter", three_nots);
    assert_eq!(session.progress().tasks["inverter"].best_gates, Some(1));
    assert_eq!(session.progress().report(level).mastered, 1);
}

#[test]
fn invalid_actions_forbidden_gates_and_typos_are_counted_apart() {
    let mut session = open(&folder("counting"));
    pass_level_zero(&mut session);
    say(&mut session, "play inverter");
    say(&mut session, "signal t");
    assert!(say(&mut session, "signal t").contains("duplicate"));
    assert!(say(&mut session, "xor g t a a").contains("only AND, OR and NOT"));
    assert!(say(&mut session, "sinal t").contains("unknown command"));
    assert!(say(&mut session, "not g t").contains("usage"));
    say(&mut session, "quit");
    let stats = &session.progress().levels[1];
    assert_eq!((stats.proposed, stats.invalid, stats.forbidden), (2, 1, 1));
}

#[test]
fn leaving_an_attempt_or_ending_the_input_keeps_its_mistakes() {
    let data = folder("leaving");
    let mut session = open(&data);
    pass_level_zero(&mut session);
    say(&mut session, "play inverter");
    say(&mut session, "out y nothing");
    say(&mut session, "quit");
    say(&mut session, "play inverter");
    say(&mut session, "out y nothing");
    session.close().unwrap();

    let reopened = open(&data);
    assert_eq!(reopened.progress().levels[1].invalid, 2);
    assert_eq!(reopened.progress().tasks["inverter"].attempts, 2);
}

#[test]
fn an_unfinished_circuit_or_an_unused_signal_keeps_the_attempt_open() {
    let mut session = open(&folder("unfinished"));
    pass_level_zero(&mut session);
    say(&mut session, "play inverter");
    assert!(say(&mut session, "stop").contains("not finished"));
    build(&mut session, "signal spare; t not a; out y t");
    assert!(say(&mut session, "stop").contains("unused"));
    say(&mut session, "del-signal spare");
    assert!(say(&mut session, "stop").contains("Solved"));
}

#[test]
fn stray_spaces_carriage_returns_and_capitals_are_accepted() {
    let mut session = open(&folder("spacing"));
    pass_level_zero(&mut session);
    say(&mut session, "  PLAY inverter \r");
    assert_eq!(say(&mut session, "SIGNAL t\r"), "ok");
    assert_eq!(say(&mut session, "  Not g t a"), "ok");
    assert!(say(&mut session, "show").contains("t = NOT a"));
    say(&mut session, "out y t");
    assert!(say(&mut session, "test 1\r").contains("y=0"));
    assert!(say(&mut session, "stop\r").contains("Solved"));
}

#[test]
fn testing_too_early_or_with_the_wrong_bits_explains_itself() {
    let mut session = open(&folder("testing"));
    pass_level_zero(&mut session);
    say(&mut session, "play inverter");
    assert!(say(&mut session, "test 1").contains("not finished"));
    say(&mut session, "out y a");
    assert!(say(&mut session, "test 11").contains("1 bit"));
    assert!(say(&mut session, "test x").contains("1 bit"));
    assert!(say(&mut session, "test").contains("usage"));
}

#[test]
fn from_level_two_a_solution_is_offered_to_memory() {
    let data = folder("memory");
    let mut session = open(&data);
    pass_up_to(&mut session, 1);
    let store = MemoryStore::open(data.join("memory"));
    assert!(store.list().unwrap().is_empty());
    let reply = solve(&mut session, "func2_1", "t and a b; out y t");
    assert!(reply.contains("memory"), "{reply}");
    let key = CircuitKey::simple("func2_1").unwrap();
    assert!(store.active(&key).unwrap().is_some());
}

#[test]
fn a_wrong_answer_ends_a_level_zero_attempt() {
    let mut session = open(&folder("quiz"));
    say(&mut session, "play world_identify_gate_types");
    assert!(say(&mut session, "answer and or xor").contains("Wrong"));
    assert!(!session.progress().tasks["world_identify_gate_types"].solved);
    assert!(say(&mut session, "answer and or not").contains("unknown command"));
}

#[test]
fn an_unreadable_progress_file_is_reported_and_left_alone() {
    let data = folder("corrupt");
    let file = data.join("progress").join("tester.toml");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "not a progress file").unwrap();
    assert!(Session::open(&data, "tester").is_err());
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "not a progress file"
    );
}

#[test]
fn an_agent_name_cannot_leave_the_data_folder() {
    let data = folder("names");
    for name in ["../x", "a/b", "a\\b", "Fer", ""] {
        assert!(Session::open(&data, name).is_err(), "{name:?}");
    }
}

#[test]
fn punctuation_in_an_answer_is_not_a_mistake() {
    let mut session = open(&folder("punctuation"));
    say(&mut session, "play world_identify_gate_types");
    assert!(say(&mut session, "answer {AND, OR, NOT}").contains("Solved"));
}

#[test]
fn a_malformed_answer_is_asked_again_instead_of_failing_the_attempt() {
    let mut session = open(&folder("malformed"));
    say(&mut session, "play world_read_truth_table");
    for typo in ["answer 1O", "answer 101"] {
        assert!(
            say(&mut session, typo).contains("expected 2 bit(s)"),
            "{typo}"
        );
    }
    assert!(say(&mut session, "answer 10").contains("Give the output"));
    say(&mut session, "quit");

    say(&mut session, "play world_simulate_single_input");
    assert!(say(&mut session, "predict 00 x").contains("expected 1 bit(s)"));
    // The input was not used up by the typo.
    assert!(say(&mut session, "predict 00 0").contains("Simulation 2 of 4"));
    say(&mut session, "quit");

    say(&mut session, "play world_identify_signal_types");
    assert!(say(&mut session, "answer inptu").contains("input, output or signal"));
    assert!(say(&mut session, "answer input").contains("What is `"));
}

#[test]
fn passing_a_level_says_that_the_next_one_opened() {
    let mut session = open(&folder("opened"));
    pass_up_to(&mut session, 0);
    let mut last = String::new();
    for (task, solution) in SOLUTIONS.iter().take(4) {
        last = solve(&mut session, task, solution);
    }
    assert!(last.contains("Level 2 is now open"), "{last}");
    assert!(!solve(&mut session, "inverter", "t not a; out y t").contains("now open"));
}

#[test]
fn the_game_explains_why_and_what_replaced_what() {
    let mut session = open(&folder("explained"));
    pass_up_to(&mut session, 1);

    say(&mut session, "play func2_1");
    assert!(say(&mut session, "why 11").contains("not finished"));
    say(&mut session, "out y a");
    let why = say(&mut session, "why 10");
    assert!(why.contains("y = 1") && why.contains("input a"), "{why}");
    let failed = say(&mut session, "stop");
    assert!(
        failed.contains("wired") && failed.contains("was expected"),
        "{failed}"
    );

    solve(
        &mut session,
        "func2_1",
        "p and a b; q not p; t not q; out y t",
    );
    let reply = solve(&mut session, "func2_1", "t and a b; out y t");
    assert!(
        reply.contains("replaces the official version") && reply.contains("wins on gate count"),
        "{reply}"
    );
}

/// `task|line;line;…` for levels 6 to 10, in level order.
fn advanced_solutions() -> Vec<(String, Vec<String>)> {
    include_str!("data/solutions_6_10.txt")
        .lines()
        .map(|line| {
            let (task, lines) = line.split_once('|').unwrap();
            (
                task.to_string(),
                lines.split(';').map(String::from).collect(),
            )
        })
        .collect()
}

fn solve_lines(session: &mut Session, task: &str, lines: &[String]) -> String {
    say(session, &format!("play {task}"));
    for line in lines {
        assert_eq!(say(session, line), "ok", "{task}: {line}");
    }
    say(session, "stop")
}

#[test]
fn a_wide_task_is_described_and_answers_instead_of_printing_its_table() {
    let mut session = open(&folder("wide"));
    pass_up_to(&mut session, 5);
    let catalog = Catalog::builtin().unwrap();
    for (task, lines) in advanced_solutions() {
        if catalog.find(&task).unwrap().0.id < 8 {
            solve_lines(&mut session, &task, &lines);
        }
    }
    let shown = say(&mut session, "play four_bit_full_adder");
    assert!(
        shown.contains("carry_out sum = a + b + carry_in"),
        "{shown}"
    );
    assert!(!shown.contains(" | "), "{shown}");
    // a = 3, b = 1, no carry: the sum is 4, bit 0 first.
    assert_eq!(
        say(&mut session, "spec 110010000"),
        "sum0=0 sum1=0 sum2=1 sum3=0 carry_out=0"
    );

    for port in ["sum0", "sum1", "sum2", "sum3", "carry_out"] {
        say(&mut session, &format!("out {port} a0"));
    }
    let failed = say(&mut session, "stop");
    assert!(
        failed.contains("Failed") && failed.contains("expected"),
        "{failed}"
    );
}

fn temporal_solutions() -> Vec<(String, Vec<String>)> {
    include_str!("data/solutions_11_13.txt")
        .lines()
        .map(|line| {
            let (task, lines) = line.split_once('|').unwrap();
            (
                task.to_string(),
                lines.split(';').map(String::from).collect(),
            )
        })
        .collect()
}

#[test]
fn a_sequential_task_is_tried_and_judged_over_time() {
    let mut session = open(&folder("sequential"));
    pass_up_to(&mut session, 5);
    for (task, lines) in advanced_solutions() {
        solve_lines(&mut session, &task, &lines);
    }
    let shown = say(&mut session, "play sr_latch");
    assert!(
        shown.contains("q -> q_previous") && shown.contains("run <bits>"),
        "{shown}"
    );
    // The expected behaviour can be asked: set, then hold.
    assert_eq!(say(&mut session, "spec 10 00"), "1: q=1\n2: q=1");
    say(&mut session, "signal t");
    say(&mut session, "or g t s q_previous");
    say(&mut session, "out q t");
    assert_eq!(say(&mut session, "run 10 01"), "1: q=1\n2: q=1");
    let failed = say(&mut session, "stop");
    assert!(failed.contains("Failed after this sequence"), "{failed}");
    assert!(
        failed.contains("2: s=0 r=1") && failed.contains("expected q=0"),
        "{failed}"
    );
}
