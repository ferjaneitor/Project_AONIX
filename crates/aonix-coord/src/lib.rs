//! AONIX central coordinator, layer 15: one episode from the task to the
//! closed record. Not an AI: it applies the rules of the other layers in order
//! (`docs/subsistemas/coordinador/interno.md`).

mod agent;
mod computer;
mod coordinator;
mod protocol;

pub use agent::{Agent, SearchAgent, StreamAgent};
pub use computer::{ProblemResult, ProblemScore, SubmitResult, reward};
pub use coordinator::{Coordinator, CoordinatorError, EpisodeResult, Limits, catalog_task};
pub use protocol::{PROTOCOL, serve};
