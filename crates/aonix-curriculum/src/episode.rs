//! One construction attempt: typed lines become validator actions, and `stop`
//! hands the circuit to the verifier.

use aonix_core::circuit_model::{Bit, Circuit, InputVector};
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::simulate;
use aonix_validate::{Action, BuildState, ValidationError};

use crate::catalog::BuildTask;
use crate::progress::LevelStats;

/// Words a player might try as a gate; the validator refuses every one.
const FORBIDDEN: [&str; 6] = ["xor", "xnor", "nand", "nor", "mux", "buffer"];

const COMMANDS: &str = "signal <id> | and|or <gate> <output> <input> <input> | \
                        not <gate> <output> <input> | out <port> <source> | del-gate <gate> | \
                        del-signal <id> | show | test <bits> | stop | quit";

pub(crate) struct Episode {
    pub(crate) state: BuildState,
}

enum Parsed {
    Action(Action),
    Forbidden(ValidationError),
    Usage(&'static str),
    Unknown,
}

fn parse(verb: &str, arguments: &[&str]) -> Parsed {
    let owned = |text: &&str| text.to_string();
    let gate = |id: &str, output: &str, inputs: &[&str]| {
        let inputs = inputs.iter().map(owned).collect();
        match Action::create_gate(id, &verb.to_uppercase(), inputs, output) {
            Ok(action) => Parsed::Action(action),
            Err(error) => Parsed::Forbidden(error),
        }
    };
    match (verb, arguments) {
        ("signal", [id]) => Parsed::Action(Action::DeclareSignal {
            id: owned(id),
            semantic_tag: None,
            group: None,
        }),
        ("and" | "or", [id, output, first, second]) => gate(id, output, &[first, second]),
        ("not", [id, output, input]) => gate(id, output, &[input]),
        ("out", [port, source]) => Parsed::Action(Action::AssignOutput {
            port: owned(port),
            source: owned(source),
        }),
        ("del-gate", [id]) => Parsed::Action(Action::DeleteGate { id: owned(id) }),
        ("del-signal", [id]) => Parsed::Action(Action::DeleteSignal { id: owned(id) }),
        ("signal", _) => Parsed::Usage("signal <id>"),
        ("and" | "or", _) => Parsed::Usage("and|or <gate> <output> <input> <input>"),
        ("not", _) => Parsed::Usage("not <gate> <output> <input>"),
        ("out", _) => Parsed::Usage("out <port> <source>"),
        ("del-gate", _) => Parsed::Usage("del-gate <gate>"),
        ("del-signal", _) => Parsed::Usage("del-signal <id>"),
        _ if FORBIDDEN.contains(&verb) => gate("g", "s", &[]),
        _ => Parsed::Unknown,
    }
}

impl Episode {
    pub(crate) fn new(task: &BuildTask) -> Self {
        let state = BuildState::new(task.inputs.clone(), task.outputs.clone())
            .with_semantic_groups(task.groups.clone());
        Self { state }
    }

    /// Every command except `stop` and `quit`, which end the attempt.
    pub(crate) fn command(
        &mut self,
        verb: &str,
        arguments: &[&str],
        stats: &mut LevelStats,
    ) -> String {
        match verb {
            "show" => return self.state.to_string(),
            "help" => return COMMANDS.to_string(),
            "test" => return self.test(arguments),
            _ => {}
        }
        match parse(verb, arguments) {
            Parsed::Action(action) => {
                stats.proposed += 1;
                match self.state.apply(&action) {
                    Ok(()) => "ok".to_string(),
                    Err(error) => {
                        stats.invalid += 1;
                        error.to_string()
                    }
                }
            }
            Parsed::Forbidden(error) => {
                stats.forbidden += 1;
                error.to_string()
            }
            Parsed::Usage(usage) => format!("usage: {usage}"),
            Parsed::Unknown => format!("unknown command {verb:?}. {COMMANDS}"),
        }
    }

    fn test(&self, arguments: &[&str]) -> String {
        let [bits] = arguments else {
            return "usage: test <bits>".to_string();
        };
        match self.state.finalize() {
            Ok(circuit) => run(&circuit, bits),
            Err(error) => format!("not finished: {error}"),
        }
    }
}

/// Simulates `bits` and names each output, or says what was expected.
pub(crate) fn run(circuit: &Circuit, bits: &str) -> String {
    let inputs = circuit.input_count();
    let Some(input) = parse_bits(bits).filter(|input| input.len() == inputs) else {
        return format!("expected {inputs} bit(s), each 0 or 1");
    };
    match simulate(
        circuit,
        &InputVector::new(input.into_iter().map(Bit).collect()),
    ) {
        Ok(output) => circuit
            .outputs_in_order()
            .iter()
            .zip(output.as_slice())
            .map(|(port, bit)| format!("{}={}", port.identifier.as_str(), u8::from(bit.is_one())))
            .collect::<Vec<_>>()
            .join(" "),
        Err(error) => error.to_string(),
    }
}

pub(crate) fn parse_bits(text: &str) -> Option<Vec<bool>> {
    text.chars()
        .map(|character| match character {
            '0' => Some(false),
            '1' => Some(true),
            _ => None,
        })
        .collect()
}

/// Whether some gate feeds two different outputs.
pub(crate) fn shares_a_signal(circuit: &Circuit) -> bool {
    let netlist = Netlist::new(circuit);
    let cones: Vec<Vec<bool>> = netlist
        .outputs()
        .iter()
        .map(|&output| netlist.cone([output]))
        .collect();
    (netlist.input_count()..netlist.node_count())
        .any(|node| cones.iter().filter(|cone| cone[node]).count() >= 2)
}
