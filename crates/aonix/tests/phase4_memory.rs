//! Memory takes only verified circuits, and the official one is replaced only by
//! a better circuit with the same interface and the same behaviour.

use std::path::{Path, PathBuf};

use aonix::circuit_model::AonixError;
use aonix::format::aoncir::{CircuitDocument, hash_canonical, parse_document};
use aonix::memory::{CircuitKey, MemoryError, MemoryStore, PromotionOutcome};
use aonix::verify::{Specification, Verified, certify};

fn load_text(file_name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(file_name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path:?}: {error}"))
}

fn document(text: &str) -> CircuitDocument {
    parse_document(text).unwrap_or_else(|error| panic!("{error}"))
}

/// Verified against itself: enough for a proof, and exactly why memory must
/// also compare with what it already holds.
fn certified(text: &str) -> Verified {
    let document = document(text);
    let specification = Specification::ReferenceCircuit(Box::new(document.circuit.clone()));
    certify(document, &specification).expect("passes against itself")
}

fn full_adder() -> String {
    load_text("one_bit_full_adder.aoncir")
}

/// The full adder with its carry negated twice: same behaviour, two more gates.
fn worse_full_adder() -> String {
    let edited = full_adder()
        .replace("hash_canonical", "# hash_canonical")
        .replace("\"seed", "\"worse_seed")
        .replace(
            "source = \"carry_output_internal\"",
            "source = \"carry_twice_negated\"",
        );
    format!(
        "{edited}\n[[signals]]\nid = \"carry_negated_once\"\n\
         [[signals]]\nid = \"carry_twice_negated\"\n\
         [[gates]]\nid = \"g14_negate_carry\"\nkind = \"NOT\"\n\
         inputs = [\"carry_output_internal\"]\noutput = \"carry_negated_once\"\n\
         [[gates]]\nid = \"g15_negate_carry_again\"\nkind = \"NOT\"\n\
         inputs = [\"carry_negated_once\"]\noutput = \"carry_twice_negated\"\n"
    )
}

/// The full adder's ports over a much smaller circuit that computes something
/// else.
const IMPOSTOR: &str = r#"
[format]
format_version = "1.0.0"
[meta]
name = "one_bit_full_adder"
version = "1.0.0"
level = 5
[[ports.inputs]]
name = "operand_a"
semantic_tag = "operand_bit"
[[ports.inputs]]
name = "operand_b"
semantic_tag = "operand_bit"
[[ports.inputs]]
name = "carry_input"
semantic_tag = "carry"
[[ports.outputs]]
name = "sum_output"
semantic_tag = "sum_bit"
[[ports.outputs]]
name = "carry_output"
semantic_tag = "carry"
[[signals]]
id = "either"
[[signals]]
id = "both"
[[gates]]
id = "g_or"
kind = "OR"
inputs = ["operand_a", "operand_b"]
output = "either"
[[gates]]
id = "g_and"
kind = "AND"
inputs = ["operand_a", "carry_input"]
output = "both"
[[outputs]]
port = "sum_output"
source = "either"
[[outputs]]
port = "carry_output"
source = "both"
"#;

fn empty_store(name: &str) -> (PathBuf, MemoryStore, CircuitKey) {
    let root = std::env::temp_dir().join(format!("aonix_memory_{name}"));
    let _ = std::fs::remove_dir_all(&root);
    let store = MemoryStore::open(&root);
    (
        root,
        store,
        CircuitKey::simple("one_bit_full_adder").unwrap(),
    )
}

#[test]
fn full_promotion_lifecycle() {
    let (root, store, key) = empty_store("lifecycle");
    let worse = certified(&worse_full_adder());
    let better = certified(&full_adder());

    assert!(matches!(
        store.promote(&key, &worse).unwrap(),
        PromotionOutcome::InstalledFirst { .. }
    ));
    match store.promote(&key, &better).unwrap() {
        PromotionOutcome::Replaced {
            new_hash,
            archived_hash,
        } => {
            assert_eq!(new_hash, hash_canonical(better.circuit()));
            assert_eq!(archived_hash, hash_canonical(worse.circuit()));
        }
        other => panic!("expected Replaced, got {other:?}"),
    }
    assert!(matches!(
        store.promote(&key, &better).unwrap(),
        PromotionOutcome::AlreadyActive { .. }
    ));
    assert!(matches!(
        store.promote(&key, &worse).unwrap(),
        PromotionOutcome::RejectedNotBetter { .. }
    ));

    // The replaced version is still there, intact.
    let hexes = store.history_hexes(&key).unwrap();
    assert_eq!(hexes.len(), 1);
    let archived = store.historical(&key, &hexes[0]).unwrap().unwrap();
    assert_eq!(&archived, worse.circuit());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_different_interface_never_replaces_the_official() {
    let (root, store, key) = empty_store("interface");
    let official = certified(&full_adder());
    store.promote(&key, &official).unwrap();

    let outcome = store
        .promote(&key, &certified(&load_text("two_input_and.aoncir")))
        .unwrap();
    assert!(
        matches!(outcome, PromotionOutcome::RejectedInterfaceMismatch { .. }),
        "{outcome:?}"
    );
    assert_eq!(&store.active(&key).unwrap().unwrap(), official.circuit());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_different_behaviour_never_replaces_the_official() {
    let (root, store, key) = empty_store("behaviour");
    let official = certified(&full_adder());
    store.promote(&key, &official).unwrap();

    match store.promote(&key, &certified(IMPOSTOR)).unwrap() {
        PromotionOutcome::RejectedRegression { failing_input, .. } => {
            assert_eq!(failing_input.len(), 3);
        }
        other => panic!("expected RejectedRegression, got {other:?}"),
    }
    assert_eq!(&store.active(&key).unwrap().unwrap(), official.circuit());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_circuit_with_dead_signals_is_never_official() {
    let (root, store, key) = empty_store("dead");
    let outcome = store
        .promote(
            &key,
            &certified(&load_text("one_bit_full_adder_redundant.aoncir")),
        )
        .unwrap();
    assert!(
        matches!(
            outcome,
            PromotionOutcome::RejectedDeadSignals {
                dead_signals: 1,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(store.active(&key).unwrap().is_none());
    assert_eq!(store.experimental_hexes(&key).unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn stored_files_keep_their_meta_and_record_their_lineage() {
    let (root, store, key) = empty_store("lineage");
    let worse = certified(&worse_full_adder());
    store.promote(&key, &worse).unwrap();
    store.promote(&key, &certified(&full_adder())).unwrap();

    let base = root.join("one_bit_full_adder").join("base");
    let read = |path: PathBuf| document(&std::fs::read_to_string(path).unwrap());
    let active = read(base.join("active.aoncir")).meta;
    assert_eq!(active.name, "one_bit_full_adder");
    assert_eq!(active.author, document(&full_adder()).meta.author);
    assert_eq!(active.status.as_deref(), Some("official_active"));
    assert_eq!(active.predecessor, Some(hash_canonical(worse.circuit())));

    let hex = &store.history_hexes(&key).unwrap()[0];
    let archived = read(base.join("history").join(format!("{hex}.aoncir"))).meta;
    assert_eq!(archived.status.as_deref(), Some("historical"));
    assert_eq!(archived.author, worse.document().meta.author);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_hand_edited_memory_file_is_reported() {
    let (root, store, key) = empty_store("tampered");
    store.promote(&key, &certified(&full_adder())).unwrap();

    // Rename one internal signal by hand: still a valid circuit, another hash.
    let active = root
        .join("one_bit_full_adder")
        .join("base")
        .join("active.aoncir");
    let text = std::fs::read_to_string(&active).unwrap();
    std::fs::write(&active, text.replace("\"operand_a_negated\"", "\"edited\"")).unwrap();

    assert!(matches!(
        store.active(&key),
        Err(MemoryError::Parse(AonixError::HashMismatch { .. }))
    ));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_same_circuit_under_other_names_is_not_stored_twice() {
    let (root, store, key) = empty_store("renamed");
    store.promote(&key, &certified(&full_adder())).unwrap();

    let renamed = full_adder()
        .replace("hash_canonical", "# hash_canonical")
        .replace("\"operand_a_negated\"", "\"first_inverse\"");
    let outcome = store.promote(&key, &certified(&renamed)).unwrap();
    assert!(
        matches!(outcome, PromotionOutcome::AlreadyActive { .. }),
        "{outcome:?}"
    );
    assert!(store.experimental_hexes(&key).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
