//! AONIX verifier — layer 6 of `docs/arquitectura/02-capas.md`.
//!
//! The verifier answers the single question "does this circuit satisfy its
//! specification?" with a **binary** decision (PASA/FALLA — no shades), per
//! `docs/subsistemas/verificador/07-pruebas-y-verificacion.md`. It is the *only* authority on
//! correctness; the simulator computes and the evaluator measures, but
//! neither decides.
//!
//! Verification is **exhaustive**: for a circuit with `n` input ports
//! (n ≤ [`aonix_sim::simulation::MAX_EXHAUSTIVE_INPUT_BITS`]), every one of the
//! 2ⁿ input combinations is compared against the specification.
//!
//! A specification ([`Specification`]) is a [`TruthTable`], a reference circuit
//! or a pure Rust [`ReferenceFunction`]. The result is a
//! [`VerificationReport`] listing every failing case; [`certify`] turns a full
//! pass into [`Verified`], the proof the memory asks for.
//!
//! The [`suite`] module (layer 8) chooses inputs by level and feeds them to
//! [`verify_inputs`].

pub mod generators;
pub mod spec;
pub mod suite;
pub mod report;
mod sequence;
pub mod verify;

pub use sequence::{MachineStep, SequenceOutcome, verify_sequence};
pub use report::{Decision, FailingCase, Guarantee, VerificationReport, VerifyError};
pub use spec::{Coverage, ReferenceFunction, Specification, SpecError, TruthTable};
pub use generators::{edge_cases, exhaustive, random, EXHAUSTIVE_LIMIT};
pub use suite::{
    run_recorded_suite, run_suite, RegressionSuite, SuiteConfig, SuiteError, SuiteReport,
};
pub use verify::{certify, check, compare_behaviour, verify, verify_inputs, Verified};
