//! AONIX — umbrella crate re-exporting the workspace's public API.
//!
//! The implementation lives in focused crates following the layered
//! architecture of `docs/arquitectura/02-capas.md`:
//!
//! - `aonix-core` — circuit model and canonical `.aoncir` format (layers 1–3).
//! - `aonix-sim` — deterministic combinational simulator (layer 5).
//! - `aonix-validate` — action validator (layer 4).
//! - `aonix-verify` — exhaustive verifier and scalable testing suites
//!   (layers 6 and 8).
//! - `aonix-eval` — structural evaluator (layer 7).
//! - `aonix-memory` — canonical/historical memory (layer 9).
//!
//! This facade preserves the flat, stable paths `aonix::circuit_model`,
//! `aonix::format`, `aonix::simulation`, `aonix::validate`, `aonix::verify`,
//! `aonix::eval`, `aonix::memory` and `aonix::testing` for downstream code
//! (CLI, tests and future crates) regardless of how the implementation crates
//! evolve.

pub use aonix_core::{circuit_model, format, netlist};
pub use aonix_sim::simulation;

/// Action validator (layer 4) — see `aonix_validate`.
pub mod validate {
    pub use aonix_validate::*;
}

/// Exhaustive verifier (layer 6) — see `aonix_verify`.
pub mod verify {
    pub use aonix_verify::*;
}

/// Structural evaluator (layer 7) — see `aonix_eval`.
pub mod eval {
    pub use aonix_eval::*;
}

/// Canonical/historical memory (layer 9) — see `aonix_memory`.
pub mod memory {
    pub use aonix_memory::*;
}

/// Scalable testing suites (layer 8) — see `aonix_verify::suite`. Exposed as
/// `aonix::testing` (not `aonix::test`, which would clash with the test
/// attribute namespace in downstream code).
pub mod testing {
    pub use aonix_sim::{prng, SplitMix64};
    pub use aonix_verify::{
        edge_cases, exhaustive, generators, random, run_recorded_suite, run_suite, suite,
        RegressionSuite, SuiteConfig, SuiteError, SuiteReport, EXHAUSTIVE_LIMIT,
    };
}

/// Structural optimizer (Phase 6) — see `aonix_opt`.
pub mod opt {
    pub use aonix_opt::*;
}

/// Explanations for people (layer 11) — see `aonix_trans_human`.
pub mod explain {
    pub use aonix_trans_human::*;
}

/// What an AI agent sees and records (layer 12) — see `aonix_trans_ai`.
pub mod agent {
    pub use aonix_trans_ai::*;
}

/// Whole episodes (layer 15) — see `aonix_coord`.
pub mod coord {
    pub use aonix_coord::*;
}

/// Drawing circuits (layer 13) — see `aonix_vis`.
pub mod view {
    pub use aonix_vis::*;
}

/// Levels, tasks and the game that plays them (layer 10) — see `aonix_curriculum`.
pub mod curriculum {
    pub use aonix_curriculum::*;
}
