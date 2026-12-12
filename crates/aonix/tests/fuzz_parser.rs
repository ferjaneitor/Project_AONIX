//! Phase 14: seeded damage to whatever comes from outside. Files and typed
//! lines get an answer or an error, never a panic.

use aonix::agent::{AgentEpisode, LearningLog};
use aonix::coord::catalog_task;
use aonix::curriculum::{Catalog, Session, parse_level};
use aonix::format::aoncir::{parse_document, write_document};
use aonix::testing::SplitMix64;

const SEEDS: [&str; 5] = [
    include_str!("data/one_bit_full_adder.aoncir"),
    include_str!("data/multiplexer_2_to_1.aoncir"),
    include_str!("data/bus_passthrough_two_bit.aoncir"),
    include_str!("data/pass_through.aoncir"),
    include_str!("data/temporal/minimal_cpu.aoncir"),
];

/// Fragments that steer damage towards the grammar rather than into noise.
const PIECES: [&str; 24] = [
    "\"",
    "[",
    "]",
    "{",
    "}",
    "=",
    "\n",
    ".",
    ",",
    " ",
    "0",
    "-1",
    "99999999999999999999",
    "[[gates]]\n",
    "[[signals]]\n",
    "[temporal]\n",
    "[[semantic_groups]]\n",
    "kind = \"XOR\"\n",
    "width = 4294967295\n",
    "bit_position = 4294967295\n",
    "level = 300\n",
    "é",
    "\0",
    "nand",
];

fn damage(text: &str, random: &mut SplitMix64) -> String {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let pick =
        |random: &mut SplitMix64, limit: usize| (random.next_u64() % limit.max(1) as u64) as usize;
    for _ in 0..=pick(random, 4) {
        if lines.is_empty() {
            break;
        }
        let at = pick(random, lines.len());
        match pick(random, 6) {
            0 => {
                lines.remove(at);
            }
            1 => {
                let copy = lines[at].clone();
                lines.insert(at, copy);
            }
            2 => {
                let other = pick(random, lines.len());
                lines.swap(at, other);
            }
            3 => {
                let characters: Vec<char> = lines[at].chars().collect();
                let cut = pick(random, characters.len() + 1);
                lines[at] = characters[..cut].iter().collect();
            }
            4 => {
                // Use one name where another stood.
                let other = lines[pick(random, lines.len())].clone();
                if let (Some(name), Some(start)) = (other.split('"').nth(1), lines[at].find('"'))
                    && let Some(length) = lines[at][start + 1..].find('"')
                {
                    lines[at].replace_range(start + 1..start + 1 + length, name);
                }
            }
            _ => {
                let characters = lines[at].chars().count();
                let place = pick(random, characters + 1);
                let index = lines[at]
                    .char_indices()
                    .nth(place)
                    .map_or(lines[at].len(), |(index, _)| index);
                lines[at].insert_str(index, PIECES[pick(random, PIECES.len())]);
            }
        }
    }
    lines.join("\n")
}

#[test]
fn damaged_files_are_refused_or_survive_a_round_trip() {
    let mut random = SplitMix64::new(0x0A0C_1A17);
    let mut accepted = 0;
    for case in 0..3_000 {
        let text = damage(SEEDS[case % SEEDS.len()], &mut random);
        let Ok(mut document) = parse_document(&text) else {
            continue;
        };
        accepted += 1;
        let written = write_document(&document);
        let again = parse_document(&written).unwrap_or_else(|error| {
            panic!("case {case}: {error}\n--- read\n{text}\n--- written\n{written}")
        });
        // The writer fills in the hash; everything else must be what was read.
        document.meta = again.meta.clone();
        assert_eq!(again, document, "case {case}\n{text}");
    }
    assert!(
        accepted > 100,
        "the damage is so strong that nothing is read: {accepted}"
    );
}

#[test]
fn a_damaged_level_file_is_refused_without_panicking() {
    let level = include_str!("../../aonix-curriculum/catalog/level-11.toml");
    let mut random = SplitMix64::new(77);
    for _ in 0..600 {
        let _ = parse_level(&damage(level, &mut random));
    }
}

/// Verbs, names and values that commands are made of, some of them nonsense.
const WORDS: [&str; 34] = [
    "signal",
    "and",
    "or",
    "not",
    "out",
    "del-gate",
    "del-signal",
    "stop",
    "show",
    "test",
    "why",
    "spec",
    "run",
    "xor",
    "answer",
    "predict",
    "play",
    "tasks",
    "status",
    "a",
    "b",
    "y",
    "s",
    "r",
    "q",
    "s0",
    "s1",
    "g0",
    "g1",
    "0",
    "01",
    "110",
    "é\u{0}",
    "-1",
];

fn line(random: &mut SplitMix64) -> String {
    let words = 1 + random.next_u64() % 5;
    (0..words)
        .map(|_| WORDS[(random.next_u64() % WORDS.len() as u64) as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn random_lines_from_an_agent_never_panic_and_always_replay() {
    let catalog = Catalog::builtin().unwrap();
    let mut random = SplitMix64::new(5);
    for case in 0..150 {
        // The last two have feedback wires: `spec` and `run` take sequences.
        let id = [
            "inverter",
            "func2_6",
            "half_adder",
            "sr_latch",
            "d_flip_flop",
        ][case % 5];
        let task = || catalog_task(&catalog, id).unwrap();
        let mut episode = AgentEpisode::new(task(), "fuzz");
        for _ in 0..60 {
            // Mostly legal moves, so that circuits get somewhere.
            let legal = episode.legal_actions();
            let next = if !legal.is_empty() && random.next_u64() % 3 != 0 {
                legal[(random.next_u64() % legal.len() as u64) as usize].clone()
            } else {
                line(&mut random)
            };
            episode.act(&next);
        }
        let _ = episode.state().to_toml();
        let log = episode.finish().log;
        let read = LearningLog::from_toml(&log.to_toml()).unwrap();
        assert_eq!(read, log, "case {case}");
        read.replay(task())
            .unwrap_or_else(|error| panic!("case {case} {id}: {error}"));
    }
}

#[test]
fn random_lines_in_a_game_never_panic() {
    let data = std::env::temp_dir().join(format!("aonix_fuzz_game_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let mut session = Session::open(&data, "fuzz").unwrap();
    let mut random = SplitMix64::new(11);
    let tasks = [
        "world_identify_gate_types",
        "world_read_truth_table",
        "inverter",
        "sr_latch",
    ];
    for case in 0..3_000 {
        let typed = if case % 40 == 0 {
            format!("play {}", tasks[(case / 40) % tasks.len()])
        } else {
            line(&mut random)
        };
        session.handle(&typed).unwrap();
    }
    session.close().unwrap();
    let _ = std::fs::remove_dir_all(&data);
}
