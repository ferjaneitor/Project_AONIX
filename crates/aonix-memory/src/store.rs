//! Flat-file canonical/historical memory store.

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use aonix_core::circuit_model::{AonixError, Circuit};
use aonix_core::format::aoncir::{
    CircuitDocument, hash_canonical, hash_form, parse, parse_document, write_document,
};
use aonix_eval::{Criterion, DEFAULT_RANKING, evaluate, is_strictly_better};
use aonix_verify::{Specification, Verified, VerifyError, verify};
use thiserror::Error;

/// Identity of a circuit family member: a canonical `name` plus a
/// `parameters` token (e.g. `width`). Each `(name, parameters)` keeps its own
/// official-active version and its own history (`docs/19` V.7).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CircuitKey {
    name: String,
    parameters: String,
}

impl CircuitKey {
    /// Builds a key, validating that both tokens are filesystem-safe
    /// (`[a-z0-9_]`, non-empty) so they cannot escape the store root.
    pub fn new(
        name: impl Into<String>,
        parameters: impl Into<String>,
    ) -> Result<Self, MemoryError> {
        let name = name.into();
        let parameters = parameters.into();
        validate_token(&name)?;
        validate_token(&parameters)?;
        Ok(Self { name, parameters })
    }

    /// Key with the default `"base"` parameters slot (non-parametric circuit).
    pub fn simple(name: impl Into<String>) -> Result<Self, MemoryError> {
        Self::new(name, "base")
    }

    /// The circuit's canonical name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// The parameters token.
    pub fn parameters(&self) -> &str {
        &self.parameters
    }
}

/// Result of a [`MemoryStore::promote`] call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromotionOutcome {
    /// No prior active version existed; the candidate became active.
    InstalledFirst { hash: String },
    /// The candidate strictly improved on the incumbent, which was archived.
    Replaced {
        new_hash: String,
        archived_hash: String,
    },
    /// The candidate is structurally identical to the active version
    /// (same canonical hash); nothing changed (dedup).
    AlreadyActive { hash: String },
    /// The candidate did not strictly improve on the active version; it was
    /// recorded in experimental memory and the active version kept.
    RejectedNotBetter {
        candidate_hash: String,
        active_hash: String,
    },
    /// The official version has no dead signals (`docs/13` rule 26).
    RejectedDeadSignals {
        candidate_hash: String,
        dead_signals: usize,
    },
    /// The ports differ from the official version's.
    RejectedInterfaceMismatch {
        candidate_hash: String,
        active_hash: String,
    },
    /// The candidate computes something else than the official version.
    RejectedRegression {
        candidate_hash: String,
        active_hash: String,
        failing_input: Vec<bool>,
    },
}

/// Why a memory operation failed.
#[derive(Debug, Error)]
pub enum MemoryError {
    /// Filesystem error.
    #[error("memory I/O error: {0}")]
    Io(#[from] io::Error),
    /// A stored `.aoncir` failed to parse (corruption or version skew).
    #[error("stored .aoncir failed to parse: {0}")]
    Parse(#[from] AonixError),
    /// A key token was empty or contained unsafe characters.
    #[error("invalid memory key: {detail}")]
    InvalidKey { detail: String },
    #[error("not a canonical hash: {hex:?}")]
    InvalidHash { hex: String },
    #[error("comparing with the official version: {0}")]
    Verification(#[from] VerifyError),
}

/// A flat-file memory store rooted at a directory.
///
/// Layout per key:
///
/// ```text
/// <root>/<name>/<parameters>/active.aoncir
/// <root>/<name>/<parameters>/history/<hash_hex>.aoncir
/// <root>/<name>/<parameters>/experimental/<hash_hex>.aoncir
/// ```
#[derive(Debug, Clone)]
pub struct MemoryStore {
    root: PathBuf,
}

impl MemoryStore {
    /// Opens (or lazily creates on first write) a store at `root`.
    pub fn open(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Offers a verified circuit as the official version of `key`, ranking it
    /// with [`DEFAULT_RANKING`]. See [`MemoryStore::promote_with_ranking`].
    pub fn promote(
        &self,
        key: &CircuitKey,
        verified: &Verified,
    ) -> Result<PromotionOutcome, MemoryError> {
        self.promote_with_ranking(key, verified, DEFAULT_RANKING)
    }

    /// Offers a verified circuit as the official version of `key`.
    ///
    /// It replaces the incumbent only if it has no dead signals, has the same
    /// ports, computes the same function and is strictly better under
    /// `ranking` (ties favour the incumbent, `docs/19` V.4). The first circuit
    /// installed under a key defines its interface and function. The stored
    /// files keep the candidate's meta; memory sets `status` and `predecessor`.
    pub fn promote_with_ranking(
        &self,
        key: &CircuitKey,
        verified: &Verified,
        ranking: &[Criterion],
    ) -> Result<PromotionOutcome, MemoryError> {
        // Read, compare and write as one step.
        let _lock = self.lock(key)?;
        let circuit = verified.circuit();
        let candidate_hash = hash_canonical(circuit);
        let candidate_metrics = evaluate(circuit);

        // The official version has no dead signals (docs/13 rule 26).
        if candidate_metrics.dead_signals > 0 {
            self.keep_experimental(key, verified.document(), &candidate_hash)?;
            return Ok(PromotionOutcome::RejectedDeadSignals {
                candidate_hash,
                dead_signals: candidate_metrics.dead_signals,
            });
        }

        let Some(active_text) = self.read_optional(&self.active_path(key))? else {
            self.install(key, verified.document(), None)?;
            return Ok(PromotionOutcome::InstalledFirst {
                hash: candidate_hash,
            });
        };
        let mut active = parse_document(&active_text)?;
        let active_hash = hash_canonical(&active.circuit);
        // The same circuit under other names is the one already held.
        if hash_form(&active.circuit) == hash_form(circuit) {
            return Ok(PromotionOutcome::AlreadyActive { hash: active_hash });
        }
        if circuit.inputs_in_order() != active.circuit.inputs_in_order()
            || circuit.outputs_in_order() != active.circuit.outputs_in_order()
        {
            return Ok(PromotionOutcome::RejectedInterfaceMismatch {
                candidate_hash,
                active_hash,
            });
        }
        // Whatever it was verified against, it must compute what the official
        // version computes (docs/13 rule 27).
        let official = Specification::ReferenceCircuit(Box::new(active.circuit.clone()));
        if let Some(case) = verify(circuit, &official)?.failing_cases.into_iter().next() {
            return Ok(PromotionOutcome::RejectedRegression {
                candidate_hash,
                active_hash,
                failing_input: case.input,
            });
        }
        if !is_strictly_better(&candidate_metrics, &evaluate(&active.circuit), ranking) {
            self.keep_experimental(key, verified.document(), &candidate_hash)?;
            return Ok(PromotionOutcome::RejectedNotBetter {
                candidate_hash,
                active_hash,
            });
        }

        // Archive the incumbent first (append-only); only then swap the active
        // file in atomically.
        active.meta.status = Some("historical".to_string());
        write_if_absent(
            &self
                .history_dir(key)
                .join(format!("{}.aoncir", hex_part(&active_hash))),
            &write_document(&active),
        )?;
        self.install(key, verified.document(), Some(active_hash.clone()))?;
        Ok(PromotionOutcome::Replaced {
            new_hash: candidate_hash,
            archived_hash: active_hash,
        })
    }

    /// Holds the key's lock until dropped: one writer at a time, across threads
    /// and processes. The operating system releases it if the process dies.
    fn lock(&self, key: &CircuitKey) -> Result<File, MemoryError> {
        let directory = self.key_dir(key);
        fs::create_dir_all(&directory)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(directory.join(".lock"))?;
        file.lock()?;
        Ok(file)
    }

    fn install(
        &self,
        key: &CircuitKey,
        document: &CircuitDocument,
        predecessor: Option<String>,
    ) -> Result<(), MemoryError> {
        let mut document = document.clone();
        document.meta.status = Some("official_active".to_string());
        document.meta.predecessor = predecessor;
        write_atomic(&self.active_path(key), &write_document(&document))?;
        Ok(())
    }

    fn keep_experimental(
        &self,
        key: &CircuitKey,
        document: &CircuitDocument,
        hash: &str,
    ) -> Result<(), MemoryError> {
        let mut document = document.clone();
        document.meta.status = Some("experimental".to_string());
        let path = self
            .experimental_dir(key)
            .join(format!("{}.aoncir", hex_part(hash)));
        write_if_absent(&path, &write_document(&document))?;
        Ok(())
    }

    /// The official-active circuit for `key`, if any.
    pub fn active(&self, key: &CircuitKey) -> Result<Option<Circuit>, MemoryError> {
        match self.read_optional(&self.active_path(key))? {
            Some(text) => Ok(Some(parse(&text)?)),
            None => Ok(None),
        }
    }

    /// The canonical hash of the active version for `key`, if any.
    pub fn active_hash(&self, key: &CircuitKey) -> Result<Option<String>, MemoryError> {
        Ok(self.active(key)?.as_ref().map(hash_canonical))
    }

    /// The hash-hex names of every archived (historical) version for `key`,
    /// sorted deterministically.
    pub fn history_hexes(&self, key: &CircuitKey) -> Result<Vec<String>, MemoryError> {
        list_hexes(&self.history_dir(key))
    }

    /// Recovers an archived circuit by its hash-hex, if present (`docs/19`
    /// §"Cualquier versión histórica puede consultarse").
    pub fn historical(
        &self,
        key: &CircuitKey,
        hash_hex: &str,
    ) -> Result<Option<Circuit>, MemoryError> {
        // Only a hash: the argument becomes part of a path.
        let is_hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if hash_hex.len() != 64 || !hash_hex.bytes().all(is_hex) {
            return Err(MemoryError::InvalidHash {
                hex: hash_hex.to_string(),
            });
        }
        match self.read_optional(&self.history_dir(key).join(format!("{hash_hex}.aoncir")))? {
            Some(text) => Ok(Some(parse(&text)?)),
            None => Ok(None),
        }
    }

    /// The hash-hex names of every experimental (rejected) version for `key`.
    pub fn experimental_hexes(&self, key: &CircuitKey) -> Result<Vec<String>, MemoryError> {
        list_hexes(&self.experimental_dir(key))
    }

    /// Every `(name, parameters)` key present in the store, sorted.
    pub fn list(&self) -> Result<Vec<CircuitKey>, MemoryError> {
        let mut keys = Vec::new();
        if !self.root.exists() {
            return Ok(keys);
        }
        for name_entry in fs::read_dir(&self.root)? {
            let name_entry = name_entry?;
            if !name_entry.file_type()?.is_dir() {
                continue;
            }
            let name = name_entry.file_name().to_string_lossy().into_owned();
            for param_entry in fs::read_dir(name_entry.path())? {
                let param_entry = param_entry?;
                if !param_entry.file_type()?.is_dir() {
                    continue;
                }
                let parameters = param_entry.file_name().to_string_lossy().into_owned();
                keys.push(CircuitKey {
                    name: name.clone(),
                    parameters,
                });
            }
        }
        keys.sort();
        Ok(keys)
    }

    fn key_dir(&self, key: &CircuitKey) -> PathBuf {
        self.root.join(&key.name).join(&key.parameters)
    }
    fn active_path(&self, key: &CircuitKey) -> PathBuf {
        self.key_dir(key).join("active.aoncir")
    }
    fn history_dir(&self, key: &CircuitKey) -> PathBuf {
        self.key_dir(key).join("history")
    }
    fn experimental_dir(&self, key: &CircuitKey) -> PathBuf {
        self.key_dir(key).join("experimental")
    }

    fn read_optional(&self, path: &Path) -> Result<Option<String>, MemoryError> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(MemoryError::Io(error)),
        }
    }
}

fn validate_token(token: &str) -> Result<(), MemoryError> {
    if token.is_empty()
        || !token.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
    {
        return Err(MemoryError::InvalidKey {
            detail: format!("token {token:?} must be non-empty and match [a-z0-9_]"),
        });
    }
    Ok(())
}

fn hex_part(hash: &str) -> &str {
    hash.split_once(':').map(|(_, hex)| hex).unwrap_or(hash)
}

fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // Writers of one key are serialised by its lock, so the name can be fixed.
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp)?;
    file.write_all(content.as_bytes())?;
    // On disk before the rename makes it visible.
    file.sync_all()?;
    drop(file);
    aonix_verify::replace_file(&temp, path)
}

fn write_if_absent(path: &Path, content: &str) -> io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    write_atomic(path, content)
}

fn list_hexes(dir: &Path) -> Result<Vec<String>, MemoryError> {
    let mut hexes = Vec::new();
    if !dir.exists() {
        return Ok(hexes);
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("aoncir")
            && let Some(stem) = path.file_stem().and_then(|stem| stem.to_str())
        {
            hexes.push(stem.to_string());
        }
    }
    hexes.sort();
    Ok(hexes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aonix_core::circuit_model::{
        CircuitBuilder, Gate, GateIdentifier, GateKind, Port, PortIdentifier, PortRole, Signal,
        SignalIdentifier, SignalReference,
    };
    use aonix_verify::certify;

    fn temp_root(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("aonix_memory_test_{label}"));
        let _ = fs::remove_dir_all(&root);
        root
    }

    /// `result = NOT a` as a chain of `nots` inverters: one is lean, three
    /// behave the same with more gates.
    fn inverter(nots: usize) -> Circuit {
        let port = |name: &str, role| {
            Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None)
        };
        let mut builder = CircuitBuilder::new();
        builder
            .add_input_port(port("operand_a", PortRole::Input))
            .unwrap();
        builder
            .add_output_port(port("result", PortRole::Output))
            .unwrap();
        let mut last = SignalReference::Port(PortIdentifier::new("operand_a").unwrap());
        for index in 0..nots {
            let signal = SignalIdentifier::new(format!("inner_{index}")).unwrap();
            builder
                .add_signal(Signal::new(signal.clone(), None, None))
                .unwrap();
            let id = GateIdentifier::new(format!("g_not_{index}")).unwrap();
            let gate = Gate::new(id, GateKind::Not, vec![last], signal.clone()).unwrap();
            builder.add_gate(gate).unwrap();
            last = SignalReference::InternalSignal(signal);
        }
        builder
            .assign_output(PortIdentifier::new("result").unwrap(), last)
            .unwrap();
        builder.finish().unwrap()
    }

    fn proof(circuit: Circuit) -> Verified {
        let specification = Specification::ReferenceCircuit(Box::new(circuit.clone()));
        certify(circuit.into(), &specification).unwrap()
    }

    #[test]
    fn first_promotion_installs_active() {
        let store = MemoryStore::open(temp_root("first_install"));
        let key = CircuitKey::simple("inverter").unwrap();
        let outcome = store.promote(&key, &proof(inverter(1))).unwrap();
        assert!(matches!(outcome, PromotionOutcome::InstalledFirst { .. }));
        assert!(store.active(&key).unwrap().is_some());
    }

    #[test]
    fn identical_circuit_is_deduplicated() {
        let store = MemoryStore::open(temp_root("dedup"));
        let key = CircuitKey::simple("inverter").unwrap();
        store.promote(&key, &proof(inverter(1))).unwrap();
        let outcome = store.promote(&key, &proof(inverter(1))).unwrap();
        assert!(matches!(outcome, PromotionOutcome::AlreadyActive { .. }));
        assert!(store.history_hexes(&key).unwrap().is_empty());
    }

    #[test]
    fn worse_candidate_is_rejected_to_experimental() {
        let store = MemoryStore::open(temp_root("reject"));
        let key = CircuitKey::simple("inverter").unwrap();
        store.promote(&key, &proof(inverter(1))).unwrap();
        let outcome = store.promote(&key, &proof(inverter(3))).unwrap();
        assert!(matches!(
            outcome,
            PromotionOutcome::RejectedNotBetter { .. }
        ));
        // Active is unchanged (still the lean inverter).
        let active_hash = store.active_hash(&key).unwrap().unwrap();
        assert_eq!(active_hash, hash_canonical(&inverter(1)));
        assert_eq!(store.experimental_hexes(&key).unwrap().len(), 1);
        assert!(store.history_hexes(&key).unwrap().is_empty());
    }

    #[test]
    fn better_candidate_replaces_and_archives_incumbent() {
        let store = MemoryStore::open(temp_root("replace"));
        let key = CircuitKey::simple("inverter").unwrap();
        // Start with the worse version as active.
        store.promote(&key, &proof(inverter(3))).unwrap();
        let outcome = store.promote(&key, &proof(inverter(1))).unwrap();
        assert!(matches!(outcome, PromotionOutcome::Replaced { .. }));
        // Active is now the lean inverter; the worse one is in history.
        assert_eq!(
            store.active_hash(&key).unwrap().unwrap(),
            hash_canonical(&inverter(1))
        );
        let archived_hex = hex_part(&hash_canonical(&inverter(3))).to_string();
        assert_eq!(
            store.history_hexes(&key).unwrap(),
            vec![archived_hex.clone()]
        );
        // Historical recovery without loss.
        let recovered = store.historical(&key, &archived_hex).unwrap().unwrap();
        assert_eq!(hash_canonical(&recovered), hash_canonical(&inverter(3)));
    }

    /// Many writers at once: one first install, every replaced version
    /// archived, and the leanest circuit ends up official.
    #[test]
    fn concurrent_promotions_keep_one_official_and_a_complete_history() {
        let candidates: Vec<Verified> = [15, 13, 11, 9, 7, 5, 3, 1]
            .into_iter()
            .map(|nots| proof(inverter(nots)))
            .collect();
        let key = CircuitKey::simple("inverter").unwrap();
        for round in 0..100 {
            let root = temp_root(&format!("race_{round}"));
            let store = MemoryStore::open(&root);
            let barrier = std::sync::Barrier::new(candidates.len());
            let outcomes: Vec<_> = std::thread::scope(|scope| {
                let writers: Vec<_> = candidates
                    .iter()
                    .map(|candidate| {
                        scope.spawn(|| {
                            barrier.wait();
                            store.promote(&key, candidate)
                        })
                    })
                    .collect();
                writers
                    .into_iter()
                    .map(|writer| writer.join().unwrap().unwrap())
                    .collect()
            });
            let count = |wanted: fn(&PromotionOutcome) -> bool| {
                outcomes.iter().filter(|&outcome| wanted(outcome)).count()
            };
            let installed = count(|o| matches!(o, PromotionOutcome::InstalledFirst { .. }));
            let replaced = count(|o| matches!(o, PromotionOutcome::Replaced { .. }));
            assert_eq!(installed, 1, "round {round}: {outcomes:?}");
            assert_eq!(
                store.history_hexes(&key).unwrap().len(),
                replaced,
                "round {round}: {outcomes:?}"
            );
            assert_eq!(
                store.active_hash(&key).unwrap().unwrap(),
                hash_canonical(&inverter(1)),
                "round {round}"
            );
            let _ = fs::remove_dir_all(root);
        }
    }

    #[test]
    fn a_historical_lookup_only_takes_a_hash() {
        let store = MemoryStore::open(temp_root("hex"));
        let key = CircuitKey::simple("inverter").unwrap();
        for hex in ["../../secret", "abc", &"F".repeat(64)] {
            assert!(
                matches!(
                    store.historical(&key, hex),
                    Err(MemoryError::InvalidHash { .. })
                ),
                "{hex}"
            );
        }
        assert!(store.historical(&key, &"0".repeat(64)).unwrap().is_none());
    }

    #[test]
    fn list_reports_keys() {
        let store = MemoryStore::open(temp_root("list"));
        let inverted = proof(inverter(1));
        store
            .promote(&CircuitKey::new("inverter", "base").unwrap(), &inverted)
            .unwrap();
        store
            .promote(&CircuitKey::new("adder", "w1").unwrap(), &inverted)
            .unwrap();
        let keys = store.list().unwrap();
        assert_eq!(keys.len(), 2);
        assert!(
            keys.iter()
                .any(|k| k.name() == "adder" && k.parameters() == "w1")
        );
    }

    #[test]
    fn invalid_key_is_rejected() {
        assert!(matches!(
            CircuitKey::new("Bad Name", "base"),
            Err(MemoryError::InvalidKey { .. })
        ));
        assert!(matches!(
            CircuitKey::new("ok", "../escape"),
            Err(MemoryError::InvalidKey { .. })
        ));
    }
}
