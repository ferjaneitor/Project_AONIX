//! The smallest program on the other side of `docs/formatos/protocolo.md`: it
//! types a fixed solution where a model would choose each line.
//!
//! `cargo run -p aonix-cli --example client -- <path to aonix-cli>`

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::env::args().nth(1).unwrap_or("aonix-cli".to_string());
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
    let mut reply = ask(json!({"cmd": "start", "task": "inverter", "agent": "example"}))?;
    for line in ["signal s0", "not g0 s0 a", "out y s0", "stop"] {
        reply = ask(json!({"cmd": "act", "line": line}))?;
    }
    let result = &reply["result"];
    println!("{} {}", result["verdict"], result["reward"]);
    drop(input); // Closing the stream ends the process.
    aonix.wait()?;
    Ok(())
}
