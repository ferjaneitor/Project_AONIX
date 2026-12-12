//! What the game says and checks about a sequential task.

use std::fmt::Write;

use aonix_core::circuit_model::{Circuit, Port};
use aonix_sim::simulation::Sequential;
use aonix_validate::BuildState;
use aonix_verify::{MachineStep, SequenceOutcome, verify_sequence};

use crate::catalog::{BuildTask, TaskSpec};
use crate::episode::parse_bits;

/// What the task needs, borrowed from its specification.
struct Parts<'a> {
    wires: Vec<(&'a str, &'a str)>,
    observed: &'a [Port],
    /// Names of the inputs no wire drives.
    external: Vec<&'a str>,
    machine: MachineStep,
}

fn parts(build: &BuildTask) -> Option<Parts<'_>> {
    let TaskSpec::Sequential {
        wires,
        observed,
        machine,
    } = &build.spec
    else {
        return None;
    };
    let wires: Vec<(&str, &str)> = wires
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .collect();
    let external = build
        .inputs
        .iter()
        .map(|port| port.identifier.as_str())
        .filter(|name| wires.iter().all(|(_, to)| to != name))
        .collect();
    Some(Parts {
        wires,
        observed: &build.outputs[..*observed],
        external,
        machine: *machine,
    })
}

pub(crate) fn goal(build: &BuildTask) -> String {
    let parts = parts(build).expect("a sequential task");
    let names = |ports: &[Port]| {
        ports
            .iter()
            .map(|port| port.identifier.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let wires: Vec<String> = parts
        .wires
        .iter()
        .map(|(from, to)| format!("{from} -> {to}"))
        .collect();
    format!(
        "inputs: {}\noutputs: {}\nwires: {}\n{}\nThe wires start at 0. You drive: {}.\n\
         run <bits> <bits>... tries your circuit, spec <bits> <bits>... shows what is expected.\n\
         Build it, then type stop (help lists the commands).",
        names(&build.inputs),
        names(&build.outputs),
        wires.join(", "),
        build.goal.as_deref().unwrap_or_default(),
        parts.external.join(" ")
    )
}

/// The steps typed after `run` or `spec`, each with one bit per external input.
fn steps(arguments: &[&str], width: usize) -> Option<Vec<Vec<bool>>> {
    if arguments.is_empty() {
        return None;
    }
    arguments
        .iter()
        .map(|bits| parse_bits(bits).filter(|input| input.len() == width))
        .collect()
}

fn named(ports: &[Port], values: &[bool]) -> String {
    ports
        .iter()
        .zip(values)
        .map(|(port, &value)| format!("{}={}", port.identifier.as_str(), u8::from(value)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn usage(verb: &str, parts: &Parts) -> String {
    format!(
        "usage: {verb} <bits> <bits>..., each with {} bit(s): {}",
        parts.external.len(),
        parts.external.join(" ")
    )
}

/// `spec`: what the reference shows from the start along these inputs.
pub(crate) fn expected(build: &BuildTask, arguments: &[&str]) -> String {
    let parts = parts(build).expect("a sequential task");
    let Some(inputs) = steps(arguments, parts.external.len()) else {
        return usage("spec", &parts);
    };
    let mut state = 0;
    let lines: Vec<String> = inputs
        .iter()
        .enumerate()
        .map(|(number, input)| match (parts.machine)(&mut state, input) {
            Some(outputs) => format!("{}: {}", number + 1, named(parts.observed, &outputs)),
            None => format!("{}: not defined", number + 1),
        })
        .collect();
    lines.join("\n")
}

/// `run`: the player's circuit from the start along these inputs.
pub(crate) fn run(build: &BuildTask, state: &BuildState, arguments: &[&str]) -> String {
    let Some(parts) = parts(build) else {
        return "only a task with wires has runs: use test <bits>".to_string();
    };
    let Some(inputs) = steps(arguments, parts.external.len()) else {
        return usage("run", &parts);
    };
    let circuit = match state.finalize() {
        Ok(circuit) => circuit,
        Err(error) => return format!("not finished: {error}"),
    };
    let mut running = match Sequential::new(&circuit, &parts.wires) {
        Ok(running) => running,
        Err(error) => return error.to_string(),
    };
    let mut lines = Vec::new();
    for (number, input) in inputs.iter().enumerate() {
        match running.step(input) {
            Ok(outputs) => {
                let shown = &outputs[..parts.observed.len()];
                lines.push(format!("{}: {}", number + 1, named(parts.observed, shown)));
            }
            Err(error) => {
                lines.push(format!("{}: {error}", number + 1));
                break;
            }
        }
    }
    lines.join("\n")
}

/// Checks the circuit over every sequence. `Ok` says how far it was checked;
/// `Err` is the reply and whether the attempt is over.
pub(crate) fn check(build: &BuildTask, circuit: &Circuit) -> Result<&'static str, (String, bool)> {
    let parts = parts(build).expect("a sequential task");
    let outcome = verify_sequence(circuit, &parts.wires, parts.machine)
        .map_err(|error| (error.to_string(), false))?;
    let shown = |sequence: &[Vec<bool>]| {
        let mut text = String::new();
        for (number, input) in sequence.iter().enumerate() {
            let given: Vec<String> = parts
                .external
                .iter()
                .zip(input)
                .map(|(name, &value)| format!("{name}={}", u8::from(value)))
                .collect();
            let _ = write!(text, "\n  {}: {}", number + 1, given.join(" "));
        }
        text
    };
    match outcome {
        SequenceOutcome::Equivalent { complete: true, .. } => Ok("over every sequence of inputs"),
        SequenceOutcome::Equivalent { pairs, .. } => Err((
            format!("Too many states to check them all ({pairs} pairs): not counted."),
            false,
        )),
        SequenceOutcome::Differs {
            sequence,
            expected,
            produced,
        } => Err((
            format!(
                "Failed after this sequence:{}\nexpected {}, got {}",
                shown(&sequence),
                named(parts.observed, &expected),
                named(parts.observed, &produced)
            ),
            true,
        )),
        SequenceOutcome::DoesNotSettle { sequence } => Err((
            format!(
                "Failed: the circuit does not settle after this sequence:{}",
                shown(&sequence)
            ),
            true,
        )),
    }
}
