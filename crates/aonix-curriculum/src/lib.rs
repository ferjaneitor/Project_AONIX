//! AONIX curriculum, layer 10: levels, tasks and the game that plays them
//! (`docs/subsistemas/curriculo/interno.md`).

pub mod catalog;
mod episode;
mod machine;
pub mod progress;
mod quiz;
mod reference;
mod sequential;
pub mod session;

pub use catalog::{
    BuildTask, Catalog, CatalogError, Level, QuizKind, Task, TaskKind, TaskSpec, parse_level,
};
pub use episode::shares_a_signal;
pub use progress::{LevelReport, LevelStats, Progress, ProgressError, TaskRecord};
pub use session::{Reply, Session, SessionError};
