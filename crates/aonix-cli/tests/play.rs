//! `aonix-cli play`, driven through standard input.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_cli_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

/// Whether the run succeeded, and everything it printed.
fn play(agent: &str, data: &Path, input: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
        .args(["play", agent, "--data"])
        .arg(data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A run that fails at once may close the pipe before this is written.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    let mut printed = String::from_utf8_lossy(&output.stdout).into_owned();
    printed.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.success(), printed)
}

#[test]
fn a_game_is_played_through_standard_input_and_remembered() {
    let data = folder("game");
    let (success, printed) = play(
        "tester",
        &data,
        "play world_identify_gate_types\r\nanswer and or not\r\nquit\r\n",
    );
    assert!(success && printed.contains("Solved"), "{printed}");

    // No `quit`: the end of the input is a normal way out.
    let (success, printed) = play("tester", &data, "status\n");
    assert!(success, "{printed}");
    assert!(
        printed.contains("Level 0 [open]: 1 of 4 mastered"),
        "{printed}"
    );
}

#[test]
fn a_bad_agent_name_is_reported() {
    let (success, printed) = play("../elsewhere", &folder("name"), "");
    assert!(!success && printed.contains("snake_case"), "{printed}");
}

#[test]
fn a_circuit_is_explained() {
    let adder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aonix/tests/data/one_bit_full_adder.aoncir"
    );
    let explain = |extra: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
            .args(["explain", adder])
            .args(extra)
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(explain(&[]).contains("3 inputs"));
    assert!(explain(&["101"]).contains("because"));
}
