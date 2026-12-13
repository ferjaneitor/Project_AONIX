//! Deterministic combinational simulator for AONIX circuits.
//!
//! Given a [`aonix_core::circuit_model::Circuit`] and an
//! [`aonix_core::circuit_model::InputVector`] of the right length, it
//! computes the [`aonix_core::circuit_model::OutputVector`] whose order is
//! the formal contract of `[[ports.outputs]]`.
//!
//! [`simulate`] takes one vector, [`simulate_batch`] many and
//! [`simulate_exhaustive`] the full 2^n truth table; all of them run on
//! [`eval_block`], which evaluates 64 vectors per pass.
//!
//! **Determinism guarantee.** Same circuit + same input ⇒ same output, every
//! time, on every machine. Gates are evaluated in the topological order of
//! [`aonix_core::netlist::Netlist`].

pub mod evaluation;
mod temporal;
mod timed;

pub use temporal::{Sequential, TemporalError};
pub use timed::Timed;

pub use evaluation::{
    MAX_EXHAUSTIVE_INPUT_BITS, eval_block, eval_nodes, exhaustive_blocks, lane_bits, simulate,
    simulate_batch, simulate_exhaustive,
};
