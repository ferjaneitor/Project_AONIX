//! A `.aoncir` file as a whole: the circuit and what travels with it.

use std::collections::BTreeMap;
use std::fmt::Display;

use crate::circuit_model::port::validate_snake_case_identifier;
use crate::circuit_model::{AonixError, AonixResult, Circuit};

use super::schema::MetaSection;

/// A `.aoncir` file: the circuit, which is the technical truth, and the data
/// that travels with it.
#[derive(Debug, Clone, PartialEq)]
pub struct CircuitDocument {
    pub meta: MetaSection,
    /// `[layout]`, kept as read. `[metrics]`, `[verification]` and `[history]`
    /// are not kept: they are recomputed and could contradict the circuit (D-7).
    pub layout: Option<toml::Table>,
    pub circuit: Circuit,
    /// `[temporal]`: what closes a sequential circuit.
    pub temporal: Option<Temporal>,
}

/// The feedback wires of a sequential circuit, each from an output port to an
/// input port: the loop is broken, and documented, there (`docs/03` §2).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Temporal {
    pub feedback: Vec<Wire>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {
    pub from: String,
    pub to: String,
}

impl Temporal {
    /// The wires as (output port, input port) pairs.
    pub fn wires(&self) -> Vec<(&str, &str)> {
        self.feedback
            .iter()
            .map(|wire| (wire.from.as_str(), wire.to.as_str()))
            .collect()
    }
}

impl From<Circuit> for CircuitDocument {
    /// A circuit that was never in a file: neutral meta and no layout.
    fn from(circuit: Circuit) -> Self {
        Self {
            meta: MetaSection::unnamed(),
            layout: None,
            circuit,
            temporal: None,
        }
    }
}

/// Values `[meta].status` may take (`docs/21` §meta).
const STATUSES: [&str; 6] = [
    "official_active",
    "historical",
    "experimental",
    "withdrawn",
    "imported",
    "degraded",
];

/// Names `docs/21` reserves: they would read as primitives that do not exist,
/// or that are not circuits.
const RESERVED_NAMES: [&str; 7] = [
    "and_gate",
    "or_gate",
    "not_gate",
    "xor_gate",
    "xnor_gate",
    "nand_gate",
    "nor_gate",
];

impl MetaSection {
    /// What is declared for a circuit that was never given any meta.
    /// The name of a circuit that was never given meta.
    pub(super) const UNNAMED: &'static str = "unnamed_circuit";

    pub(super) fn unnamed() -> Self {
        Self {
            name: Self::UNNAMED.to_string(),
            version: "1.0.0".to_string(),
            parameters: BTreeMap::new(),
            level: 0,
            task_id: None,
            hash_canonical: None,
            predecessor: None,
            author: None,
            created_at: None,
            status: None,
        }
    }

    /// Checks the values against `docs/21` §meta. `hash_canonical` is checked
    /// by the parser, which has the circuit.
    pub(super) fn validate(&self) -> AonixResult<()> {
        let invalid = |field: &'static str, value: &dyn Display| {
            Err(AonixError::InvalidMeta {
                field,
                value: value.to_string(),
            })
        };
        if validate_snake_case_identifier(&self.name).is_err()
            || RESERVED_NAMES.contains(&self.name.as_str())
        {
            return invalid("name", &self.name);
        }
        if !is_semver(&self.version) {
            return invalid("version", &self.version);
        }
        if let Some(status) = &self.status
            && !STATUSES.contains(&status.as_str())
        {
            return invalid("status", status);
        }
        for (key, value) in &self.parameters {
            let allowed = match value {
                toml::Value::Integer(number) => *number > 0,
                toml::Value::String(_) => true,
                _ => false,
            };
            if !allowed {
                return invalid("parameters", &format!("{key} = {value}"));
            }
        }
        Ok(())
    }
}

/// `MAJOR.MINOR.PATCH` with optional `-pre-release` and `+build` (semver 2.0).
fn is_semver(version: &str) -> bool {
    let (rest, build) = match version.split_once('+') {
        Some((rest, build)) => (rest, Some(build)),
        None => (version, None),
    };
    let (core, pre_release) = match rest.split_once('-') {
        Some((core, pre_release)) => (core, Some(pre_release)),
        None => (rest, None),
    };
    let number = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    let labels = |part: Option<&str>| {
        part.is_none_or(|part| {
            part.split('.').all(|label| {
                !label.is_empty()
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
        })
    };
    let numbers: Vec<&str> = core.split('.').collect();
    numbers.len() == 3 && numbers.into_iter().all(number) && labels(pre_release) && labels(build)
}
