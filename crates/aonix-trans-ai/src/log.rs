use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::episode::{AgentEpisode, EpisodeTask};

#[derive(Debug, thiserror::Error)]
pub enum LogError {
    /// The file is already there; a closed log is never replaced.
    #[error("{0} already exists")]
    Exists(String),
    #[error("{0}")]
    Other(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Solved,
    Failed,
    Abandoned,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogStep {
    pub action: String,
    pub accepted: bool,
    pub feedback: String,
    pub reward: f64,
    pub gates: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LearningLog {
    pub format_version: String,
    pub aonix_version: String,
    pub agent: String,
    pub task: String,
    pub level: u8,
    pub verdict: Verdict,
    /// Empty if the circuit was never completed.
    pub circuit_hash: String,
    pub reward: f64,
    #[serde(default)]
    pub circuit: String,
    #[serde(default)]
    pub steps: Vec<LogStep>,
    /// What happened after the attempt closed; filled by the coordinator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aftermath: Option<Aftermath>,
}

/// The fate of a solved circuit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aftermath {
    /// The version offered to memory, after optimizing.
    pub offered_hash: String,
    pub offered_gates: usize,
    /// The official version once the episode was over.
    pub official_hash: String,
    /// What memory did with the offer, or why it could not.
    pub promotion: String,
}

impl LearningLog {
    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("a learning log is valid TOML")
    }

    /// # Errors
    ///
    /// Text that is not a log of this format version.
    pub fn from_toml(text: &str) -> Result<Self, LogError> {
        let log: Self = toml::from_str(text).map_err(|error| LogError::Other(error.to_string()))?;
        if log.format_version != "1.0.0" {
            return Err(LogError::Other(format!(
                "unknown format {}",
                log.format_version
            )));
        }
        Ok(log)
    }

    /// Writes a new file. A closed log is never overwritten.
    ///
    /// # Errors
    ///
    /// The file already exists, or it cannot be written.
    pub fn write_new(&self, file: &Path) -> Result<(), LogError> {
        let fail = |error: std::io::Error| LogError::Other(format!("{}: {error}", file.display()));
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(fail)?;
        }
        let mut handle = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(file)
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::AlreadyExists => LogError::Exists(file.display().to_string()),
                _ => fail(error),
            })?;
        handle.write_all(self.to_toml().as_bytes()).map_err(fail)?;
        handle.sync_all().map_err(fail)
    }

    /// Takes the recorded steps again on `task` and requires the same answers,
    /// rewards and circuit.
    ///
    /// # Errors
    ///
    /// Names the first thing that comes out differently.
    pub fn replay(&self, task: EpisodeTask) -> Result<(), LogError> {
        if task.id != self.task {
            return Err(LogError::Other(format!("this is the log of {}", self.task)));
        }
        let mut episode = AgentEpisode::new(task, &self.agent);
        for (number, step) in self.steps.iter().enumerate() {
            let again = episode.act(&step.action);
            let same = again.accepted == step.accepted
                && again.feedback == step.feedback
                && again.reward == step.reward
                && episode.gate_count() == step.gates;
            if !same {
                return Err(LogError::Other(format!(
                    "step {} differs: {}",
                    number + 1,
                    step.action
                )));
            }
        }
        let mut recorded = self.clone();
        recorded.aftermath = None;
        if episode.finish().log != recorded {
            return Err(LogError::Other("the outcome differs".to_string()));
        }
        Ok(())
    }
}
