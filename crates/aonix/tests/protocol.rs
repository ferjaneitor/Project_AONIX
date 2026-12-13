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

/// A folder with the human reference of level 13, as an agent would deliver it.
fn reference_version(at: &std::path::Path) -> PathBuf {
    let reference = Catalog::builtin().unwrap().levels[13].reference().unwrap();
    std::fs::create_dir_all(at.join("programs")).unwrap();
    std::fs::write(
        at.join("computer.aoncir"),
        aonix::format::aoncir::write_document(&reference.computer),
    )
    .unwrap();
    for (id, program) in &reference.programs {
        std::fs::write(at.join(format!("programs/{id}.bin")), program).unwrap();
    }
    at.to_path_buf()
}

#[test]
fn problems_lists_level_13() {
    let replies = talk(&folder("problems"), &[r#"{"cmd":"problems"}"#.into()]);
    let problems = replies[0]["problems"].as_array().unwrap();
    let ids: Vec<&str> = problems.iter().map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["eco", "suma", "maximo"]);
    assert_eq!(problems[1]["level"], 13);
    assert_eq!(problems[1]["time_weight"], 0.7);
    assert!(problems[1]["tests"].as_u64().unwrap() > 32);
}

#[test]
fn the_game_answers_through_the_protocol() {
    let line = json!({"cmd": "game", "agent": "fresh", "line": "tasks"}).to_string();
    let replies = talk(&folder("game"), &[line]);
    assert_eq!(replies[0]["ok"], true);
    let text = replies[0]["text"].as_str().unwrap();
    assert!(text.contains("world_identify_gate_types"), "{text}");
}

/// A game left in the middle of a task does not save a progress older than
/// what a delivery wrote in between.
#[test]
fn a_game_in_progress_keeps_what_a_delivery_wrote() {
    let data = folder("game_then_submit");
    let delivered = reference_version(&data.join("delivery"));
    let path = delivered.display().to_string();
    let replies = talk(
        &data,
        &[
            json!({"cmd": "game", "agent": "model", "line": "play func2_6"}).to_string(),
            json!({"cmd": "submit", "agent": "model", "folder": path}).to_string(),
        ],
    );
    assert_eq!(replies[1]["levels_passed"], json!([13]), "{replies:?}");
    let catalog = Catalog::builtin().unwrap();
    let progress = Progress::read(&data, "model", &catalog).unwrap();
    for id in ["eco", "suma", "maximo"] {
        let solved = progress.tasks.get(id).is_some_and(|task| task.solved);
        assert!(solved, "{id} lost: {:?}", progress.tasks);
    }
}

#[test]
fn a_program_delivers_a_computer_through_the_protocol() {
    let data = folder("deliver");
    let delivered = reference_version(&data.join("delivery"));
    let path = delivered.display().to_string();
    let replies = talk(
        &data,
        &[
            json!({"cmd": "try", "folder": path, "problem": "suma", "input": [3, 1, 2, 3]})
                .to_string(),
            json!({"cmd": "submit", "agent": "model", "folder": path}).to_string(),
        ],
    );
    assert_eq!(replies[0]["output"], json!([6]));
    assert_eq!(replies[0]["expected"], json!([6]));
    assert!(replies[0]["time"].as_u64().unwrap() > 0);
    let submitted = &replies[1];
    assert_eq!(submitted["levels_passed"], json!([13]));
    assert_eq!(submitted["reward"], 30.0);
    assert_eq!(submitted["problems"][0]["passed"], true);
    assert_eq!(submitted["problems"][0]["failure"], Value::Null);
}

#[test]
fn start_of_a_closed_level_is_refused() {
    let line = json!({"cmd": "start", "task": "inverter", "agent": "fresh"}).to_string();
    let replies = talk(&folder("closed"), &[line]);
    assert_eq!(replies[0]["ok"], false);
    assert!(replies[0]["error"].as_str().unwrap().contains("not open"));
}
