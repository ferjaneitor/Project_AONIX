//! Construction actions an agent proposes
//! (`docs/subsistemas/validador/08-acciones-y-recompensas.md` §"Acciones permitidas").

use aonix_core::circuit_model::{GateKind, SemanticTag};

use crate::validate::ValidationError;

/// The category of an [`Action`], used to enumerate which kinds of action
/// are currently legal without committing to a concrete identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    DeclareSignal,
    CreateGate,
    AssignOutput,
    DeleteSignal,
    DeleteGate,
    StopConstruction,
}

/// A single action over the partial circuit. **Closed set**: the only
/// gate-creating variant carries a [`GateKind`], which is itself a closed
/// AND/OR/NOT enum, so no derived primitive can be expressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Declare an internal signal (a wire a gate will later drive).
    DeclareSignal {
        id: String,
        semantic_tag: Option<SemanticTag>,
        group: Option<String>,
    },
    /// Create an AND/OR/NOT gate writing to a declared internal signal.
    CreateGate {
        id: String,
        kind: GateKind,
        inputs: Vec<String>,
        output: String,
    },
    /// Tie a circuit output port to a signal source (an input port or a
    /// declared internal signal).
    AssignOutput { port: String, source: String },
    /// Remove a dead internal signal.
    DeleteSignal { id: String },
    /// Remove a gate whose output is no longer consumed.
    DeleteGate { id: String },
    /// Declare the construction finished (the coordinator then verifies).
    StopConstruction,
}

impl Action {
    /// The category of this action.
    pub fn kind(&self) -> ActionKind {
        match self {
            Action::DeclareSignal { .. } => ActionKind::DeclareSignal,
            Action::CreateGate { .. } => ActionKind::CreateGate,
            Action::AssignOutput { .. } => ActionKind::AssignOutput,
            Action::DeleteSignal { .. } => ActionKind::DeleteSignal,
            Action::DeleteGate { .. } => ActionKind::DeleteGate,
            Action::StopConstruction => ActionKind::StopConstruction,
        }
    }

    /// Agent-facing gate-creation constructor. The gate kind is parsed
    /// through the closed AND/OR/NOT catalog and **any derived primitive**
    /// (XOR/NAND/NOR/XNOR, or any unknown name) is rejected at the action
    /// layer with [`ValidationError::ForbiddenGateKind`] — the direct
    /// enforcement of R2 on the action interface
    /// (`docs/08` §"Acciones prohibidas").
    pub fn create_gate(
        id: impl Into<String>,
        kind_name: &str,
        inputs: Vec<String>,
        output: impl Into<String>,
    ) -> Result<Action, ValidationError> {
        let kind = GateKind::from_canonical_name(kind_name).map_err(|_| {
            ValidationError::ForbiddenGateKind {
                kind: kind_name.to_string(),
            }
        })?;
        Ok(Action::CreateGate {
            id: id.into(),
            kind,
            inputs,
            output: output.into(),
        })
    }
}

/// What a typed command means.
pub enum ParsedAction {
    Action(Action),
    /// A gate other than AND, OR, NOT.
    Forbidden(ValidationError),
    Usage(&'static str),
    /// Not an action at all: a typo, or some other command.
    Unknown,
}

/// Words someone might try as a gate; the validator refuses every one.
const FORBIDDEN: [&str; 6] = ["xor", "xnor", "nand", "nor", "mux", "buffer"];

/// Reads the text form of an action: the verb (lowercase) and its arguments.
///
/// `signal s0`, `and g0 s0 a b`, `not g1 s1 s0`, `out y s1`, `del-gate g0`,
/// `del-signal s0`, `stop`.
pub fn parse_action(verb: &str, arguments: &[&str]) -> ParsedAction {
    let owned = |text: &&str| text.to_string();
    let gate = |id: &str, output: &str, inputs: &[&str]| {
        let inputs = inputs.iter().map(owned).collect();
        match Action::create_gate(id, &verb.to_uppercase(), inputs, output) {
            Ok(action) => ParsedAction::Action(action),
            Err(error) => ParsedAction::Forbidden(error),
        }
    };
    let ready = ParsedAction::Action;
    match (verb, arguments) {
        ("signal", [id]) => ready(Action::DeclareSignal {
            id: owned(id),
            semantic_tag: None,
            group: None,
        }),
        ("and" | "or", [id, output, first, second]) => gate(id, output, &[first, second]),
        ("not", [id, output, input]) => gate(id, output, &[input]),
        ("out", [port, source]) => ready(Action::AssignOutput {
            port: owned(port),
            source: owned(source),
        }),
        ("del-gate", [id]) => ready(Action::DeleteGate { id: owned(id) }),
        ("del-signal", [id]) => ready(Action::DeleteSignal { id: owned(id) }),
        ("stop", []) => ready(Action::StopConstruction),
        ("signal", _) => ParsedAction::Usage("signal <id>"),
        ("and" | "or", _) => ParsedAction::Usage("and|or <gate> <output> <input> <input>"),
        ("not", _) => ParsedAction::Usage("not <gate> <output> <input>"),
        ("out", _) => ParsedAction::Usage("out <port> <source>"),
        ("del-gate", _) => ParsedAction::Usage("del-gate <gate>"),
        ("del-signal", _) => ParsedAction::Usage("del-signal <id>"),
        ("stop", _) => ParsedAction::Usage("stop"),
        _ if FORBIDDEN.contains(&verb) => gate("g", "s", &[]),
        _ => ParsedAction::Unknown,
    }
}

/// The text [`parse_action`] reads. Semantic tags and groups of a signal have
/// no text form.
impl std::fmt::Display for Action {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::DeclareSignal { id, .. } => write!(formatter, "signal {id}"),
            Action::CreateGate {
                id,
                kind,
                inputs,
                output,
            } => {
                let verb = kind.canonical_name().to_lowercase();
                write!(formatter, "{verb} {id} {output} {}", inputs.join(" "))
            }
            Action::AssignOutput { port, source } => write!(formatter, "out {port} {source}"),
            Action::DeleteSignal { id } => write!(formatter, "del-signal {id}"),
            Action::DeleteGate { id } => write!(formatter, "del-gate {id}"),
            Action::StopConstruction => formatter.write_str("stop"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_gate_accepts_and_or_not() {
        for (name, expected) in [
            ("AND", GateKind::And),
            ("OR", GateKind::Or),
            ("NOT", GateKind::Not),
        ] {
            let action = Action::create_gate("g", name, vec!["a".into(), "b".into()], "out")
                .expect("AND/OR/NOT accepted");
            match action {
                Action::CreateGate { kind, .. } => assert_eq!(kind, expected),
                other => panic!("expected CreateGate, got {other:?}"),
            }
        }
    }

    #[test]
    fn create_gate_rejects_derived_primitives() {
        for forbidden in ["XOR", "XNOR", "NAND", "NOR", "buffer", "and"] {
            let result = Action::create_gate("g", forbidden, vec!["a".into(), "b".into()], "out");
            assert!(
                matches!(result, Err(ValidationError::ForbiddenGateKind { ref kind }) if kind == forbidden),
                "{forbidden:?} must be rejected as a forbidden gate kind",
            );
        }
    }
}
