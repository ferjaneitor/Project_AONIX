//! AONIX structural optimizer — Phase 6 (`docs/subsistemas/optimizador/15-reglas.md`,
//! `docs/subsistemas/optimizador/23-transformaciones.md`).
//!
//! "Optimizar es mejorar sin mentir": transform a circuit to improve its
//! structural metrics while **preserving behaviour exactly**. Every
//! transformation in the catalog is behaviour-preserving by construction (the
//! *algebraic* guarantee); on top of that, [`optimize()`] re-checks each
//! candidate by **differential equivalence against the original circuit** —
//! the invariant of `docs/15` verbatim, `∀v: simular(original,v) ==
//! simular(transformado,v)` — which is the *verification* guarantee. A
//! candidate that is not equivalent (a transformation bug) is **discarded**
//! (backtracking); only strictly-better, verified candidates are kept, and
//! the loop runs to a fixpoint.
//!
//! Catalog ([`TransformId`]): dead-signal (A.1), redundant gate by truth table
//! (A.2), double negation (A.3), idempotence (B.1), De Morgan (C.2), factoring
//! (D.2, D.4), common subexpressions (E.1) and rebalanced chains (F.1). All produce only AND/OR/NOT — the
//! prohibited list `docs/23` P.1–P.7 (collapsing into XOR/NAND/NOR/XNOR or an
//! opaque node, or skipping re-verification) is impossible here: `GateKind`
//! is a closed enum and re-verification is mandatory.

pub mod error;
pub mod optimize;
pub mod transform;

pub use error::OptError;
pub use optimize::{OptReport, OptStep, StepOutcome, optimize, optimize_with};
pub use transform::{Transform, TransformId, mvp_transforms};
