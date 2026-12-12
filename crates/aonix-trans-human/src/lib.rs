//! AONIX human translation, layer 11: what a circuit does and why, derived
//! only from its structure and from simulation
//! (`docs/subsistemas/traduccion-humana/interno.md`).

mod behaviour;
mod report;
mod why;

pub use behaviour::{Behaviour, TABULATED_INPUTS, behaviour, describe};
pub use report::{explain_failure, explain_optimization, explain_replacement};
pub use why::{Reason, why};
