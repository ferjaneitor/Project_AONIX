//! The smallest program on the other side of `docs/formatos/protocolo.md`: it
//! checks the version, lists the computer problems, tries a computer on one
//! input and delivers it. A model would build that computer; here it is given.
//!
//! `cargo run -p aonix-cli --example client -- <path to aonix-cli> <computer folder> [agent]`
//! (for instance `crates/aonix-curriculum/reference/level-13`). Delivering
//! needs an agent that has reached level 13; any other is told so.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let program = arguments.next().unwrap_or("aonix-cli".to_string());
    let folder = arguments.next().ok_or("give the folder of a computer")?;
    let agent = arguments.next().unwrap_or("example".to_string());
    let mut aonix = Command::new(program)
        .args(["serve", "--data", "aonix-data"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = aonix.stdin.take().expect("piped");
    let mut replies = BufReader::new(aonix.stdout.take().expect("piped")).lines();
    let mut ask = |request: Value| -> Result<Value, Box<dyn std::error::Error>> {
        writeln!(input, "{request}")?;
        let reply: Value = serde_json::from_str(&replies.next().ok_or("AONIX left")??)?;
        if reply["ok"] != true {
            return Err(reply["error"].to_string().into());
        }
        Ok(reply)
    };

    if ask(json!({"cmd": "hello"}))?["protocol"] != 1 {
        return Err("this client speaks protocol 1".into());
    }
    let listed = ask(json!({"cmd": "problems"}))?;
    for problem in listed["problems"].as_array().into_iter().flatten() {
        println!("{}: {}", problem["id"], problem["goal"]);
    }
    let tried = ask(json!({
        "cmd": "try",
        "folder": folder,
        "problem": "suma",
        "input": [3, 1, 2, 3],
    }))?;
    println!(
        "suma of 1, 2, 3: got {}, expected {}, in {} units",
        tried["output"], tried["expected"], tried["time"]
    );
    match ask(json!({"cmd": "submit", "agent": agent, "folder": folder})) {
        Ok(kept) => {
            for problem in kept["problems"].as_array().into_iter().flatten() {
                println!(
                    "{}: passed {}, {} units",
                    problem["id"], problem["passed"], problem["mean_time"]
                );
            }
            println!("reward {}", kept["reward"]);
        }
        Err(refused) => println!("not delivered: {refused}"),
    }
    drop(input); // Closing the stream ends the process.
    aonix.wait()?;
    Ok(())
}
