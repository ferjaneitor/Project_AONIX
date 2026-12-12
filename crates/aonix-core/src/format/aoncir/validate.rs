//! Document-level validation of a parsed `.aoncir` (`AoncirDocument`).
//!
//! Only the rules that need the raw names of the file live here: how gates may
//! refer to ports (C1, C2). They run before the circuit is built, so the error
//! can name the offending port.
//!
//! Every other rule holds for any circuit, whatever its origin, and is
//! enforced by [`crate::circuit_model::CircuitBuilder::finish`]: identifiers,
//! references, producers, cycles and semantic groups.
//!
//! The auxiliary sections `[verification]`, `[metrics]`, `[layout]` and
//! `[history]` are accepted as opaque `toml::Value`s and never read: they
//! cannot alter the technical truth.

use std::collections::BTreeMap;

use crate::circuit_model::{AonixError, AonixResult};

use super::schema::AoncirDocument;

/// Runs every document-level validation. Called by the parser after the TOML
/// deserialization and the `format_version` check.
pub fn validate_document(document: &AoncirDocument) -> AonixResult<()> {
    validate_gate_references(document)
}

/// C — gate input/output reference rules.
fn validate_gate_references(document: &AoncirDocument) -> AonixResult<()> {
    let output_port_names: BTreeMap<&str, ()> = document
        .ports
        .outputs
        .iter()
        .map(|port| (port.name.as_str(), ()))
        .collect();
    let any_port_names: BTreeMap<&str, ()> = document
        .ports
        .inputs
        .iter()
        .chain(&document.ports.outputs)
        .map(|port| (port.name.as_str(), ()))
        .collect();

    for gate in &document.gates {
        // C1 — no gate input may read an output port.
        for input_name in &gate.inputs {
            if output_port_names.contains_key(input_name.as_str()) {
                return Err(AonixError::GateInputReferencesOutputPort {
                    gate: gate.id.clone(),
                    output_port: input_name.clone(),
                });
            }
        }
        // C2 — a gate output must be an internal signal, never a port.
        if any_port_names.contains_key(gate.output.as_str()) {
            return Err(AonixError::GateOutputCollidesWithPort {
                gate: gate.id.clone(),
                port: gate.output.clone(),
            });
        }
    }

    Ok(())
}
