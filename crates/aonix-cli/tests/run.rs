//! `aonix-cli run`: one episode with the search agent or over the streams.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_run_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

/// Opens every level to `agent`, as a record that passed them would.
fn opened(data: PathBuf, agent: &str) -> PathBuf {
    std::fs::create_dir_all(data.join("progress")).unwrap();
    let record = format!("agent = \"{agent}\"\nopen_level = 13\n");
    std::fs::write(data.join(format!("progress/{agent}.toml")), record).unwrap();
    data
}

fn run(arguments: &[&str], data: &Path, input: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
        .arg("run")
        .args(arguments)
        .arg("--data")
        .arg(data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    let mut printed = String::from_utf8_lossy(&output.stdout).into_owned();
    printed.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.success(), printed)
}

#[test]
fn the_search_agent_runs_a_task() {
    let (success, printed) = run(&["func2_6"], &opened(folder("search"), "search"), "");
    assert!(success, "{printed}");
    assert!(
        printed.contains("solved") && printed.contains("InstalledFirst"),
        "{printed}"
    );
}

#[test]
fn a_program_can_play_over_the_streams() {
    let script = "signal s0\nnot g0 s0 a\nout y s0\nstop\n";
    let (success, printed) = run(
        &["inverter", "--agent", "stdin", "--name", "program"],
        &opened(folder("stream"), "program"),
        script,
    );
    assert!(success, "{printed}");
    assert!(
        printed.contains("legal_actions") && printed.contains("solved"),
        "{printed}"
    );
}

#[test]
fn an_unknown_task_is_reported() {
    let (success, printed) = run(&["nothing"], &folder("unknown"), "");
    assert!(!success && printed.contains("no task"), "{printed}");
}

#[test]
fn a_sequential_file_is_simulated_step_by_step() {
    let cpu = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aonix/tests/data/temporal/minimal_cpu.aoncir"
    );
    // clock, reset: one reset cycle, then the first instruction (LDI 5).
    let output = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
        .args(["simulate", cpu, "01", "11", "00", "10"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed.lines().count(), 4, "{printed}");
    let last = printed.lines().last().unwrap();
    assert!(
        last.starts_with("4: acc0=1 acc1=0 acc2=1 acc3=0 pc0=1 pc1=0"),
        "{printed}"
    );
}

#[test]
fn extra_bits_for_a_circuit_without_time_are_an_error() {
    let adder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aonix/tests/data/one_bit_full_adder.aoncir"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
        .args(["simulate", adder, "000", "111"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn a_task_with_memory_needs_another_agent() {
    let (success, printed) = run(&["sr_latch"], &folder("memory"), "");
    assert!(!success && printed.contains("--agent stdin"), "{printed}");
}

#[test]
fn another_program_is_served_json_lines() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
        .args(["serve", "--data"])
        .arg(folder("serve"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let script = concat!(
        r#"{"cmd":"hello"}"#,
        "\n",
        r#"{"cmd":"start","task":"inverter","agent":"model"}"#,
        "\n",
    );
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    // Nothing but the replies: the other side parses every line.
    let printed = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines.len(), 2, "{printed}");
    assert!(lines.iter().all(|line| line.starts_with('{')), "{printed}");
    assert!(lines[0].contains("\"protocol\":1"), "{printed}");
}

#[test]
fn the_binary_takes_a_computer() {
    let reference = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aonix-curriculum/reference/level-13"
    );
    let data = opened(folder("submit"), "model");
    let output = Command::new(env!("CARGO_BIN_EXE_aonix-cli"))
        .args(["submit", "model", reference, "--data"])
        .arg(&data)
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{printed}");
    assert!(printed.contains("reward 30"), "{printed}");
    assert!(printed.contains("suma: passed"), "{printed}");
}
