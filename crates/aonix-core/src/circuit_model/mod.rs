//! Circuit model — foundational data types of AONIX.
//!
//! This module groups the core data structures: identifiers, semantic tags,
//! signals, gates, ports, logical values, and the circuit itself.
//!
//! The absolute rule R2 of AONIX (only AND, OR and NOT as primitive gates)
//! is enforced **at the type system level**: [`gate::GateKind`] is a closed
//! enum with exactly three variants. No external code, and no parser, can
//! introduce a new primitive without modifying this module.

pub mod circuit;
pub mod error;
pub mod gate;
pub mod port;
pub mod semantic_group;
pub mod signal;
pub mod value;

pub use circuit::{Circuit, CircuitBuilder};
pub use error::{AonixError, AonixResult};
pub use gate::{Gate, GateIdentifier, GateKind, SignalReference};
pub use port::{GroupIdentifier, Port, PortIdentifier, PortRole, SemanticTag};
pub use semantic_group::{
    SemanticGroup, SemanticGroupIdentifier, SemanticGroupKind, SemanticGroupMember,
};
pub use signal::{Signal, SignalIdentifier};
pub use value::{Bit, InputVector, OutputVector};
