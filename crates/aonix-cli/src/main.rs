//! AONIX command-line interface (sub-phase 1.J).
//!
//! Thin shell over the deterministic library `aonix`. Every technical
//! decision — whether a `.aoncir` is valid, what a circuit outputs, its
//! canonical hash — is computed by the library, never by the CLI. The CLI
//! only reads files, forwards arguments and prints results.
//!
//! Subcommands:
//!
//! ```text
//! aonix validate     <file.aoncir>            parse + validate, print a summary
//! aonix hash         <file.aoncir>            print the canonical blake3 hash
//! aonix canon        <file.aoncir>            print the canonical re-serialization
//! aonix simulate     <file.aoncir> <bits>     simulate one input vector (e.g. 101)
//! aonix truth-table  <file.aoncir>            print the full truth table
//! aonix play         <agent> [--data <folder>] play levels 0-5, one command per line
//! aonix explain      <file.aoncir> [bits]     say what it computes, or why for one input
//! aonix run          <task> [--agent search|stdin] [--name <agent>] [--data <folder>]
//! aonix serve        [--data <folder>]      JSON lines for a program in another project
//! aonix submit       <agent> <folder> [--data <folder>]  deliver a computer (level 13 on)
//! aonix help                                  show this help
//! ```

use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use aonix::agent::Goal;
use aonix::circuit_model::{Bit, Circuit, InputVector};
use aonix::coord::{Agent, Coordinator, SearchAgent, StreamAgent, catalog_task, serve};
use aonix::curriculum::{Catalog, Session};
use aonix::explain::{describe, why};
use aonix::format::aoncir::{hash_canonical, parse, parse_document, write_document};
use aonix::memory::{CircuitKey, MemoryStore, PromotionOutcome};
use aonix::simulation::{Sequential, simulate, simulate_exhaustive};
use aonix::verify::{Specification, certify};

const PROMOTE_USAGE: &str =
    "usage: aonix-cli mem promote <root> <name> <params> <file> --spec <reference.aoncir>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.get(1).map(String::as_str) {
        Some("validate") => cmd_validate(args.get(2)),
        Some("hash") => cmd_hash(args.get(2)),
        Some("canon") => cmd_canon(args.get(2)),
        Some("simulate") => cmd_simulate(args.get(2), args.get(3..).unwrap_or_default()),
        Some("truth-table") => cmd_truth_table(args.get(2)),
        Some("mem") => cmd_mem(args),
        Some("play") => cmd_play(args.get(2..).unwrap_or_default()),
        Some("explain") => cmd_explain(args.get(2), args.get(3)),
        Some("run") => cmd_run(args.get(2..).unwrap_or_default()),
        Some("serve") => cmd_serve(args.get(2..).unwrap_or_default()),
        Some("submit") => cmd_submit(args.get(2..).unwrap_or_default()),
        Some("help") | Some("--help") | Some("-h") | None => {
            print_usage();
            Ok(())
        }
        Some(other) => Err(format!(
            "unknown subcommand {other:?}. Run `aonix-cli help` for the list."
        )),
    }
}

fn load(path: Option<&String>) -> Result<Circuit, String> {
    parse(&read(path)?).map_err(|error| format!("invalid .aoncir: {error}"))
}

fn read(path: Option<&String>) -> Result<String, String> {
    let path = path.ok_or("missing <file.aoncir> argument")?;
    std::fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))
}

fn cmd_validate(path: Option<&String>) -> Result<(), String> {
    let circuit = load(path)?;
    println!(
        "valid: {} input(s), {} output(s), {} signal(s), {} gate(s), {} semantic group(s)",
        circuit.input_count(),
        circuit.output_count(),
        circuit.signal_count(),
        circuit.gate_count(),
        circuit.semantic_group_count(),
    );
    Ok(())
}

fn cmd_hash(path: Option<&String>) -> Result<(), String> {
    let circuit = load(path)?;
    println!("{}", hash_canonical(&circuit));
    Ok(())
}

fn cmd_canon(path: Option<&String>) -> Result<(), String> {
    let document =
        parse_document(&read(path)?).map_err(|error| format!("invalid .aoncir: {error}"))?;
    print!("{}", write_document(&document));
    Ok(())
}

fn cmd_simulate(path: Option<&String>, steps: &[String]) -> Result<(), String> {
    let document =
        parse_document(&read(path)?).map_err(|error| format!("invalid .aoncir: {error}"))?;
    let circuit = document.circuit;
    let first = steps
        .first()
        .ok_or("missing <input-bits> argument, e.g. 101")?;
    // A file with feedback wires is run over time: one argument per step.
    if let Some(temporal) = &document.temporal {
        return run_steps(&circuit, &temporal.wires(), steps);
    }
    if steps.len() > 1 {
        return Err("only a file with feedback wires takes more than one input".into());
    }
    let input = InputVector::new(parse_bits(first)?);
    let output = simulate(&circuit, &input).map_err(|error| error.to_string())?;

    let labelled: Vec<String> = circuit
        .outputs_in_order()
        .iter()
        .zip(output.as_slice())
        .map(|(port, bit)| format!("{}={}", port.identifier.as_str(), bit_char(*bit)))
        .collect();
    println!("out = {}", bits_to_string(output.as_slice()));
    println!("{}", labelled.join("  "));
    Ok(())
}

fn run_steps(circuit: &Circuit, wires: &[(&str, &str)], steps: &[String]) -> Result<(), String> {
    let mut running = Sequential::new(circuit, wires).map_err(|error| error.to_string())?;
    for (number, step) in steps.iter().enumerate() {
        let input: Vec<bool> = parse_bits(step)?.iter().map(|bit| bit.is_one()).collect();
        let outputs = running.step(&input).map_err(|error| error.to_string())?;
        let named: Vec<String> = circuit
            .outputs_in_order()
            .iter()
            .zip(outputs)
            .map(|(port, bit)| format!("{}={}", port.identifier.as_str(), u8::from(bit)))
            .collect();
        println!("{}: {}", number + 1, named.join(" "));
    }
    Ok(())
}

fn cmd_truth_table(path: Option<&String>) -> Result<(), String> {
    let circuit = load(path)?;
    let input_names: Vec<&str> = circuit
        .inputs_in_order()
        .iter()
        .map(|port| port.identifier.as_str())
        .collect();
    let output_names: Vec<&str> = circuit
        .outputs_in_order()
        .iter()
        .map(|port| port.identifier.as_str())
        .collect();
    let table = simulate_exhaustive(&circuit).map_err(|error| error.to_string())?;

    println!("# {} | {}", input_names.join(" "), output_names.join(" "));
    for (input, output) in table {
        println!(
            "{} | {}",
            bits_to_string(input.as_slice()),
            bits_to_string(output.as_slice())
        );
    }
    Ok(())
}

fn cmd_mem(args: &[String]) -> Result<(), String> {
    match args.get(2).map(String::as_str) {
        Some("list") => mem_list(args.get(3)),
        Some("show") => mem_show(args.get(3), args.get(4), args.get(5)),
        Some("history") => mem_history(args.get(3), args.get(4), args.get(5)),
        Some("promote") => mem_promote(args.get(3..).unwrap_or_default()),
        _ => Err(
            "usage: aonix-cli mem <list|show|history|promote> <memory-root> [name] [parameters] [file]".into(),
        ),
    }
}

fn open_store(root: Option<&String>) -> Result<MemoryStore, String> {
    let root = root.ok_or("missing <memory-root> argument")?;
    Ok(MemoryStore::open(root))
}

fn make_key(name: Option<&String>, parameters: Option<&String>) -> Result<CircuitKey, String> {
    let name = name.ok_or("missing <name> argument")?;
    let key = match parameters {
        Some(parameters) => CircuitKey::new(name.clone(), parameters.clone()),
        None => CircuitKey::simple(name.clone()),
    };
    key.map_err(|error| error.to_string())
}

fn mem_list(root: Option<&String>) -> Result<(), String> {
    let store = open_store(root)?;
    let keys = store.list().map_err(|error| error.to_string())?;
    if keys.is_empty() {
        println!("(memory empty)");
    }
    for key in keys {
        let active = store.active_hash(&key).map_err(|error| error.to_string())?;
        let history = store
            .history_hexes(&key)
            .map_err(|error| error.to_string())?
            .len();
        println!(
            "{} [{}]  active={}  history={}",
            key.name(),
            key.parameters(),
            active.as_deref().unwrap_or("<none>"),
            history,
        );
    }
    Ok(())
}

fn mem_show(
    root: Option<&String>,
    name: Option<&String>,
    parameters: Option<&String>,
) -> Result<(), String> {
    let store = open_store(root)?;
    let key = make_key(name, parameters)?;
    match store.active(&key).map_err(|error| error.to_string())? {
        Some(circuit) => {
            println!("active hash : {}", hash_canonical(&circuit));
            println!(
                "interface   : {} input(s), {} output(s), {} gate(s)",
                circuit.input_count(),
                circuit.output_count(),
                circuit.gate_count(),
            );
        }
        None => println!(
            "no active version for {} [{}]",
            key.name(),
            key.parameters()
        ),
    }
    Ok(())
}

fn mem_history(
    root: Option<&String>,
    name: Option<&String>,
    parameters: Option<&String>,
) -> Result<(), String> {
    let store = open_store(root)?;
    let key = make_key(name, parameters)?;
    let hexes = store
        .history_hexes(&key)
        .map_err(|error| error.to_string())?;
    if hexes.is_empty() {
        println!("(no history)");
    }
    for hex in hexes {
        println!("blake3:{hex}");
    }
    Ok(())
}

/// `mem promote <root> <name> <params> <file> --spec <reference.aoncir>`
fn mem_promote(args: &[String]) -> Result<(), String> {
    let [root, name, parameters, file, flag, reference] = args else {
        return Err(PROMOTE_USAGE.into());
    };
    if flag != "--spec" {
        return Err(PROMOTE_USAGE.into());
    }
    let store = open_store(Some(root))?;
    let key = make_key(Some(name), Some(parameters))?;
    let document =
        parse_document(&read(Some(file))?).map_err(|error| format!("invalid .aoncir: {error}"))?;
    let reference = load(Some(reference))?;
    let specification = Specification::ReferenceCircuit(Box::new(reference));
    let verified =
        certify(document, &specification).map_err(|error| format!("not verified: {error}"))?;
    let outcome = store
        .promote(&key, &verified)
        .map_err(|error| error.to_string())?;
    match outcome {
        PromotionOutcome::InstalledFirst { hash } => println!("installed first active: {hash}"),
        PromotionOutcome::Replaced {
            new_hash,
            archived_hash,
        } => println!("replaced: new={new_hash} archived={archived_hash}"),
        PromotionOutcome::AlreadyActive { hash } => println!("already active (dedup): {hash}"),
        PromotionOutcome::RejectedNotBetter {
            candidate_hash,
            active_hash,
        } => println!(
            "rejected (not strictly better): candidate={candidate_hash} active={active_hash}"
        ),
        PromotionOutcome::RejectedDeadSignals {
            candidate_hash,
            dead_signals,
        } => println!("rejected ({dead_signals} dead signals): candidate={candidate_hash}"),
        PromotionOutcome::RejectedInterfaceMismatch {
            candidate_hash,
            active_hash,
        } => {
            println!("rejected (different ports): candidate={candidate_hash} active={active_hash}")
        }
        PromotionOutcome::RejectedRegression {
            candidate_hash,
            active_hash,
            failing_input,
        } => println!(
            "rejected (differs from the official version on input {}): candidate={candidate_hash} active={active_hash}",
            failing_input
                .iter()
                .map(|&bit| if bit { '1' } else { '0' })
                .collect::<String>()
        ),
    }
    Ok(())
}

/// One episode of the coordinator. `stdin` prints the state and reads one
/// action per line, so a person or another program can be the agent.
fn cmd_run(args: &[String]) -> Result<(), String> {
    const USAGE: &str =
        "usage: aonix-cli run <task> [--agent search|stdin] [--name <agent>] [--data <folder>]";
    let (id, mut options) = args.split_first().ok_or(USAGE)?;
    let (mut kind, mut name, mut data) = ("search", None, "aonix-data");
    while let [flag, value, rest @ ..] = options {
        match flag.as_str() {
            "--agent" => kind = value.as_str(),
            "--name" => name = Some(value.as_str()),
            "--data" => data = value.as_str(),
            _ => return Err(USAGE.into()),
        }
        options = rest;
    }
    if !options.is_empty() {
        return Err(USAGE.into());
    }
    let catalog = Catalog::builtin().map_err(|error| error.to_string())?;
    let task = catalog_task(&catalog, id)
        .ok_or_else(|| format!("there is no task {id:?} to build (see `play`, then `tasks`)"))?;
    if kind == "search" && matches!(task.goal, Goal::Sequential { .. }) {
        return Err("the search agent builds no memory: use --agent stdin".into());
    }
    let coordinator = Coordinator::new(data);
    let mut agent: Box<dyn Agent> = match kind {
        "search" => Box::new(SearchAgent::new(name.unwrap_or("search"))),
        "stdin" => Box::new(StreamAgent::new(
            name.unwrap_or("external"),
            std::io::stdin().lock(),
            std::io::stdout(),
        )),
        _ => return Err(USAGE.into()),
    };
    let result = coordinator
        .run(task, agent.as_mut())
        .map_err(|error| error.to_string())?;
    let verdict = format!("{:?}", result.verdict).to_lowercase();
    println!(
        "{verdict}: {} gate(s), reward {:.2}",
        result.gates, result.reward
    );
    if let (Some(gates), Some(outcome)) = (result.offered_gates, &result.promotion) {
        println!("memory: {gates} gate(s) offered, {outcome:?}");
    }
    println!("record: {}", result.log.display());
    Ok(())
}

/// The contract of `docs/formatos/protocolo.md`: nothing else may reach
/// standard output.
fn cmd_serve(args: &[String]) -> Result<(), String> {
    let data = match args {
        [] => "aonix-data",
        [flag, data] if flag == "--data" => data.as_str(),
        _ => return Err("usage: aonix-cli serve [--data <folder>]".into()),
    };
    serve(
        &Coordinator::new(data),
        std::io::stdin().lock(),
        std::io::stdout().lock(),
    )
    .map_err(|error| error.to_string())
}

/// Delivers the computer in a folder (`computer.aoncir`, `programs/*.bin`).
fn cmd_submit(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: aonix-cli submit <agent> <folder> [--data <folder>]";
    let (agent, folder, data) = match args {
        [agent, folder] => (agent, folder, "aonix-data"),
        [agent, folder, flag, data] if flag == "--data" => (agent, folder, data.as_str()),
        _ => return Err(USAGE.into()),
    };
    let result = Coordinator::new(data)
        .submit(agent, Path::new(folder))
        .map_err(|error| error.to_string())?;
    println!(
        "version {} of {agent}: {} gates ({:.2} of the humans' size)",
        result.version,
        result.gates,
        1.0 / result.area_ratio
    );
    for problem in &result.problems {
        match &problem.report.failure {
            None => println!(
                "{}: passed, {:.0} units, {:.0} changes ({:.2}x and {:.2}x the humans)",
                problem.id,
                problem.report.mean_time,
                problem.report.mean_energy,
                problem.time_ratio,
                problem.energy_ratio
            ),
            Some(failure) => println!(
                "{}: failed on {:?}: expected {:?}, got {}",
                problem.id, failure.input, failure.expected, failure.got
            ),
        }
    }
    println!(
        "levels passed {:?}, reward {}, kept in {}",
        result.levels_passed,
        result.reward,
        result.record.display()
    );
    Ok(())
}

/// Without bits, what the circuit computes; with them, why each output has its
/// value for that input.
fn cmd_explain(path: Option<&String>, bits: Option<&String>) -> Result<(), String> {
    let circuit = load(path)?;
    let Some(bits) = bits else {
        println!("{}", describe(&circuit));
        return Ok(());
    };
    let input: Vec<bool> = parse_bits(bits)?.iter().map(|bit| bit.is_one()).collect();
    if input.len() != circuit.input_count() {
        return Err(format!("expected {} input bit(s)", circuit.input_count()));
    }
    for output in 0..circuit.output_count() {
        for step in why(&circuit, &input, output).steps {
            println!("{step}");
        }
    }
    Ok(())
}

/// `play <agent> [--data <folder>]`: one command per line, from a terminal or
/// a pipe. Everything about the game lives in `aonix::curriculum`.
fn cmd_play(args: &[String]) -> Result<(), String> {
    let (agent, data) = match args {
        [agent] => (agent, "aonix-data"),
        [agent, flag, data] if flag == "--data" => (agent, data.as_str()),
        _ => return Err("usage: aonix-cli play <agent> [--data <folder>]".into()),
    };
    let mut session = Session::open(Path::new(data), agent).map_err(|error| error.to_string())?;
    let interactive = std::io::stdin().is_terminal();
    println!(
        "AONIX - {agent}, open up to level {}. Type help.",
        session.progress().open_level
    );
    let mut lines = std::io::stdin().lock().lines();
    loop {
        if interactive {
            print!("{}> ", session.playing().unwrap_or_default());
            std::io::stdout()
                .flush()
                .map_err(|error| error.to_string())?;
        }
        let Some(line) = lines.next() else { break };
        let line = line.map_err(|error| format!("cannot read the input: {error}"))?;
        let reply = session.handle(&line).map_err(|error| error.to_string())?;
        if reply.quit {
            break;
        }
        if !reply.text.is_empty() {
            println!("{}", reply.text.trim_end());
        }
    }
    session.close().map_err(|error| error.to_string())
}

fn parse_bits(spec: &str) -> Result<Vec<Bit>, String> {
    spec.chars()
        .map(|character| match character {
            '0' => Ok(Bit::ZERO),
            '1' => Ok(Bit::ONE),
            other => Err(format!(
                "invalid bit {other:?}; use only the digits 0 and 1"
            )),
        })
        .collect()
}

fn bit_char(bit: Bit) -> char {
    if bit.is_one() { '1' } else { '0' }
}

fn bits_to_string(bits: &[Bit]) -> String {
    bits.iter().map(|bit| bit_char(*bit)).collect()
}

fn print_usage() {
    println!("AONIX - AND-OR-NOT Integrated eXploration");
    println!();
    println!("Usage: aonix-cli <subcommand> [arguments]");
    println!();
    println!("Subcommands:");
    println!("  validate     <file.aoncir>          parse + validate, print a summary");
    println!("  hash         <file.aoncir>          print the canonical blake3 hash");
    println!("  canon        <file.aoncir>          print the canonical re-serialization");
    println!("  simulate     <file.aoncir> <bits>   simulate one input vector (e.g. 101);");
    println!("                                      a sequential file takes one per step");
    println!("  truth-table  <file.aoncir>          print the full truth table");
    println!("  mem list     <root>                            list circuits in the memory store");
    println!("  mem show     <root> <name> [params]            show the active version");
    println!("  mem history  <root> <name> [params]            list archived versions");
    println!("  mem promote  <root> <name> <params> <file> --spec <reference.aoncir>");
    println!("                                                 verify, then promote");
    println!("  play         <agent> [--data <dir>] play levels 0-5 (default folder: aonix-data)");
    println!("  explain      <file.aoncir> [bits]   say what it computes, or why for one input");
    println!("  run          <task> [--agent search|stdin] [--name <agent>] [--data <dir>]");
    println!("  serve        [--data <dir>]         JSON lines for a program in another project");
    println!("  submit       <agent> <folder> [--data <dir>]  deliver a computer (level 13 on)");
    println!("  help                                show this help");
}
