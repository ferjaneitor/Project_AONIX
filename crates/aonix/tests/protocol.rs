//! The contract with the AI that lives in another project
//! (`docs/formatos/protocolo.md`): one JSON line back for each line sent.

use std::path::PathBuf;

use aonix::coord::{Coordinator, serve};
use aonix::curriculum::{Catalog, Progress};
use serde_json::{Value, json};

/// A fresh data folder where `model` has every level open.
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("aonix_serve_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let catalog = Catalog::builtin().unwrap();
    Progress::update(&path, "model", &catalog, |progress| {
        progress.open_level = 13
    })
    .unwrap();
    path
}

/// The replies to `lines`, sent all at once.
fn talk(data: &PathBuf, lines: &[String]) -> Vec<Value> {
    let input = lines
        .iter()
        .map(|line| format!("{line}\n"))
        .collect::<String>();
    let mut output = Vec::new();
    serve(&Coordinator::new(data), input.as_bytes(), &mut output).unwrap();
    String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn start(task: &str) -> String {
    json!({"cmd": "start", "task": task, "agent": "model"}).to_string()
}

fn act(line: &str) -> String {
    json!({"cmd": "act", "line": line}).to_string()
}

#[test]
fn a_client_learns_the_version_and_the_tasks() {
    let replies = talk(
        &folder("hello"),
        &[r#"{"cmd":"hello"}"#.into(), r#"{"cmd":"tasks"}"#.into()],
    );
    assert_eq!(
        (&replies[0]["ok"], &replies[0]["protocol"]),
        (&json!(true), &json!(1))
    );
    let tasks = replies[1]["tasks"].as_array().unwrap();
    let task = |id: &str| tasks.iter().find(|task| task["id"] == id);
    assert_eq!(
        task("inverter").unwrap(),
        &json!({"id":"inverter","level":1,"inputs":["a"],"outputs":["y"],"memory":false})
    );
    assert_eq!(task("sr_latch").unwrap()["memory"], true);
    // A quiz is not an episode.
    assert!(task("world_identify_gate_types").is_none());
}

#[test]
fn episodes_follow_one_another_in_one_process() {
    let solve = ["signal s0", "not g0 s0 a", "out y s0", "stop"].map(act);
    let mut lines = vec![start("inverter")];
    lines.extend(solve.clone());
    lines.push(start("inverter"));
    lines.extend(solve);
    let replies = talk(&folder("episodes"), &lines);
    assert_eq!(replies.len(), lines.len());

    assert_eq!(replies[0]["state"]["task"], "inverter");
    assert_eq!(replies[1]["step"]["accepted"], true);
    assert_eq!(
        replies[1]["state"]["new_gate"]["sources"],
        json!(["a", "s0"])
    );
    assert!(replies[1].get("result").is_none());

    let last = &replies[4];
    assert_eq!(last["step"]["done"], true);
    assert_eq!(last["result"]["verdict"], "solved");
    assert_eq!(last["result"]["gates"], 1);
    assert_eq!(last["result"]["promotion"], "installed_first");
    assert!(PathBuf::from(last["result"]["log"].as_str().unwrap()).exists());
    assert_eq!(replies[9]["result"]["promotion"], "already_active");
}

#[test]
fn an_episode_can_be_left_and_is_recorded() {
    let data = folder("left");
    let replies = talk(&data, &[start("inverter"), r#"{"cmd":"finish"}"#.into()]);
    assert_eq!(replies[1]["result"]["verdict"], "abandoned");
    assert_eq!(replies[1]["result"]["promotion"], Value::Null);

    // The stream ending does the same, and there is nobody left to answer.
    let replies = talk(&data, &[start("inverter"), act("signal s0")]);
    assert_eq!(replies.len(), 2);
    let records = std::fs::read_dir(data.join("learning/inverter")).unwrap();
    assert_eq!(records.count(), 2);
}

#[test]
fn a_mistake_gets_an_error_and_changes_nothing() {
    let data = folder("mistakes");
    let wrong = [
        "not json".to_string(),
        "".to_string(),
        r#"{"cmd":"dance"}"#.to_string(),
        r#"{"cmd":"finish"}"#.to_string(),
        act("stop"),
        start("nothing"),
        r#"{"cmd":"start","task":"inverter","agent":"../out"}"#.to_string(),
    ];
    let mut lines = wrong.to_vec();
    lines.extend([
        start("inverter"),
        start("inverter"),
        r#"{"cmd":"act"}"#.into(),
    ]);
    lines.push(act("signal s0"));
    let replies = talk(&data, &lines);
    assert_eq!(replies.len(), lines.len());
    for (line, reply) in lines.iter().zip(&replies).take(wrong.len()) {
        assert_eq!(reply["ok"], false, "{line}");
        assert!(reply["error"].is_string(), "{line}");
    }
    // Inside the episode: the two wrong lines, then it goes on.
    assert_eq!(replies[wrong.len() + 1]["ok"], false);
    assert_eq!(replies[wrong.len() + 2]["ok"], false);
    assert_eq!(replies.last().unwrap()["step"]["accepted"], true);
}
