//! AONIX translation for AI agents, layer 12: the state an agent sees, the
//! actions it may take, its reward and the learning log of the attempt
//! (`docs/subsistemas/traduccion-ia/interno.md`).

mod episode;
mod log;

pub use episode::{
    AgentEpisode, AgentState, Closed, EpisodeTask, Goal, NewGate, Step, TABLE_INPUTS,
};
pub use log::{Aftermath, LearningLog, LogError, LogStep, Verdict};
