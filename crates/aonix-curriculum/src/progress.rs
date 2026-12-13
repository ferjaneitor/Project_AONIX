//! What an agent has done and whether it opens the next level
//! (`docs/subsistemas/curriculo/interno.md`).

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, Level, Task, TaskKind};

#[derive(Debug, thiserror::Error)]
pub enum ProgressError {
    #[error("cannot use {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("{path} is not a progress file: {detail}")]
    Corrupt { path: PathBuf, detail: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    pub agent: String,
    /// The highest level the agent may play. It never goes back down.
    pub open_level: u8,
    /// Indexed by level.
    #[serde(default)]
    pub levels: Vec<LevelStats>,
    #[serde(default)]
    pub tasks: BTreeMap<String, TaskRecord>,
}

/// Construction actions of one level.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelStats {
    pub proposed: u64,
    /// Refused by the validator.
    pub invalid: u64,
    /// Attempts to use a gate other than AND, OR, NOT; not part of `proposed`.
    pub forbidden: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRecord {
    pub attempts: u32,
    pub solved: bool,
    /// Gates of the smallest solution so far.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_gates: Option<usize>,
    pub shares_signal: bool,
}

/// How far an agent is from passing a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelReport {
    pub mastered: usize,
    pub required: usize,
    /// Rounded up, so that 15.1 does not pass a limit of 15.
    pub invalid_percent: u64,
    pub max_invalid_percent: Option<u64>,
    pub sharing: usize,
    pub sharing_required: usize,
}

impl LevelReport {
    pub fn passed(&self) -> bool {
        self.mastered >= self.required
            && self
                .max_invalid_percent
                .is_none_or(|max| self.invalid_percent <= max)
            && self.sharing >= self.sharing_required
    }
}

/// The most gates a solution of `task` may use to count as mastered.
pub(crate) fn gate_limit(level: &Level, task: &Task) -> Option<usize> {
    match (level.gate_factor_percent, &task.kind) {
        (Some(factor), TaskKind::Build(build)) => Some(build.best_gates * factor / 100),
        _ => None,
    }
}

impl Progress {
    /// Reads `file`, or starts from nothing if it does not exist yet. A file
    /// that cannot be understood is an error, so that it is never overwritten.
    pub(crate) fn load(file: &Path, agent: &str, levels: usize) -> Result<Self, ProgressError> {
        let corrupt = |detail: String| ProgressError::Corrupt {
            path: file.to_path_buf(),
            detail,
        };
        let mut progress = match std::fs::read_to_string(file) {
            Ok(text) => {
                toml::from_str::<Self>(&text).map_err(|error| corrupt(error.to_string()))?
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self {
                agent: agent.to_string(),
                ..Self::default()
            },
            Err(source) => {
                return Err(ProgressError::Io {
                    path: file.to_path_buf(),
                    source,
                });
            }
        };
        if usize::from(progress.open_level) >= levels {
            return Err(corrupt(format!(
                "there is no level {}",
                progress.open_level
            )));
        }
        progress.levels.resize(levels, LevelStats::default());
        Ok(progress)
    }

    /// The record of `agent` under `data`, as it is on disk; empty if it has
    /// none yet.
    ///
    /// # Errors
    ///
    /// A record that cannot be read.
    pub fn read(data: &Path, agent: &str, catalog: &Catalog) -> Result<Self, ProgressError> {
        let file = data.join("progress").join(format!("{agent}.toml"));
        Self::load(&file, agent, catalog.levels.len())
    }

    /// Loads the record of `agent` under `data`, lets `change` add to it, opens
    /// what that unlocked and saves, all under a lock so that episodes running
    /// at once do not lose each other's attempts.
    ///
    /// # Errors
    ///
    /// The record cannot be locked, read or written.
    pub fn update(
        data: &Path,
        agent: &str,
        catalog: &Catalog,
        change: impl FnOnce(&mut Self),
    ) -> Result<(), ProgressError> {
        let folder = data.join("progress");
        let lock = folder.join(format!("{agent}.lock"));
        let fail = |source| ProgressError::Io {
            path: lock.clone(),
            source,
        };
        std::fs::create_dir_all(&folder).map_err(fail)?;
        let handle = std::fs::File::create(&lock).map_err(fail)?;
        handle.lock().map_err(fail)?;
        let file = folder.join(format!("{agent}.toml"));
        let mut progress = Self::load(&file, agent, catalog.levels.len())?;
        change(&mut progress);
        progress.advance(catalog);
        progress.save(&file)
    }

    // shortcut: a game saves what it loaded; do not play and run episodes of
    // one agent at the same time.
    pub(crate) fn save(&self, file: &Path) -> Result<(), ProgressError> {
        let fail = |source| ProgressError::Io {
            path: file.to_path_buf(),
            source,
        };
        let text = toml::to_string(self).expect("a progress record is valid TOML");
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(fail)?;
        }
        let temporary = file.with_extension("tmp");
        std::fs::write(&temporary, text).map_err(fail)?;
        aonix_verify::replace_file(&temporary, file).map_err(fail)
    }

    pub fn report(&self, level: &Level) -> LevelReport {
        let records = || {
            level
                .tasks
                .iter()
                .filter_map(|task| Some((task, self.tasks.get(&task.id)?)))
        };
        let mastered = records()
            .filter(|(task, record)| {
                record.solved
                    && gate_limit(level, task)
                        .is_none_or(|limit| record.best_gates.is_some_and(|gates| gates <= limit))
            })
            .count();
        let stats = self
            .levels
            .get(usize::from(level.id))
            .copied()
            .unwrap_or_default();
        let invalid_percent = match stats.proposed {
            0 => 0,
            proposed => (stats.invalid * 100).div_ceil(proposed),
        };
        LevelReport {
            mastered,
            required: level.required,
            invalid_percent,
            max_invalid_percent: level.max_invalid_percent,
            sharing: records().filter(|(_, record)| record.shares_signal).count(),
            sharing_required: level.sharing_required,
        }
    }

    /// Opens every level whose previous one is passed.
    pub(crate) fn advance(&mut self, catalog: &Catalog) {
        while let Some(level) = catalog.levels.get(usize::from(self.open_level)) {
            let last = usize::from(self.open_level) + 1 == catalog.levels.len();
            if last || !self.report(level).passed() {
                break;
            }
            self.open_level += 1;
        }
    }
}
