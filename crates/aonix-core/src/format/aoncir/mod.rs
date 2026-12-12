//! `.aoncir` format — canonical circuit representation of AONIX.
//!
//! Phase 1.B exposes the **parser** (TOML → [`Circuit`]) and the
//! corresponding **schema** types. Writing back to TOML and computing the
//! canonical hash are scheduled for sub-phases 1.D and 1.H respectively.
//!
//! See `docs/formatos/aoncir/21-sintaxis.md` for the normative specification.
//!
//! [`Circuit`]: crate::circuit_model::Circuit

pub mod document;
pub mod hash;
pub mod parse;
pub mod schema;
pub mod validate;
pub mod write;

pub use document::{CircuitDocument, Temporal, Wire};
pub use hash::{hash_canonical, hash_form};
pub use parse::{SUPPORTED_FORMAT_VERSION, parse, parse_document};
pub use schema::MetaSection;
pub use write::{write, write_document};
