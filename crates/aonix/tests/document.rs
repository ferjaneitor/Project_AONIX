//! Reading and rewriting a `.aoncir` keeps what travels with the circuit.

use aonix::circuit_model::AonixError;
use aonix::format::aoncir::{hash_canonical, parse, parse_document, write, write_document};

const DOCUMENT: &str = r#"
[format]
format_version = "1.0.0"
[meta]
name = "buffered_inverter"
version = "1.2.3-alpha.1+build.7"
parameters = { width = 4, variant = "low power" }
level = 5
task_id = "inverter"
predecessor = "blake3:0011"
author = "Ana \"la jefa\" \\ dos"
created_at = "2026-12-11T10:00:00Z"
status = "experimental"
[[ports.inputs]]
name = "data_input"
[[ports.outputs]]
name = "data_output"
[[signals]]
id = "inverted"
[[gates]]
id = "g_invert"
kind = "NOT"
inputs = ["data_input"]
output = "inverted"
[[outputs]]
port = "data_output"
source = "inverted"
[layout]
grid = 8
[layout.nodes.g_invert]
x = 3
y = 4.5
[metrics]
gate_count = 99
[verification]
passed = true
[history]
note = "old"
"#;

#[test]
fn rewriting_a_document_keeps_meta_and_layout() {
    let original = parse_document(DOCUMENT).unwrap();
    let rewritten = parse_document(&write_document(&original)).unwrap();
    assert_eq!(rewritten, original);
    assert_eq!(rewritten.meta.name, "buffered_inverter");
    assert_eq!(
        rewritten.meta.author.as_deref(),
        Some(r#"Ana "la jefa" \ dos"#)
    );
    assert_eq!(rewritten.meta.predecessor.as_deref(), Some("blake3:0011"));
    assert_eq!(rewritten.meta.parameters.len(), 2);
    assert!(rewritten.layout.is_some());
}

#[test]
fn rewriting_drops_metrics_verification_and_history() {
    let text = write_document(&parse_document(DOCUMENT).unwrap());
    assert!(text.contains("[layout"));
    for section in ["[metrics]", "[verification]", "[history]"] {
        assert!(!text.contains(section), "{section} was rewritten");
    }
}

#[test]
fn a_written_document_declares_the_hash_of_its_circuit() {
    let document = parse_document(DOCUMENT).unwrap();
    let declaration = format!("hash_canonical = \"{}\"", hash_canonical(&document.circuit));
    assert!(write_document(&document).contains(&declaration));
}

#[test]
fn a_changed_circuit_no_longer_matches_its_declared_hash() {
    let written = write_document(&parse_document(DOCUMENT).unwrap());
    let renamed = written.replace("\"inverted\"", "\"flipped\"");
    assert!(matches!(
        parse_document(&renamed),
        Err(AonixError::HashMismatch { .. })
    ));
}

#[test]
fn an_empty_hash_is_accepted() {
    let text = DOCUMENT.replacen("level = 5", "level = 5\nhash_canonical = \"\"", 1);
    assert!(parse_document(&text).is_ok());
}

#[test]
fn meta_values_outside_the_norm_are_rejected() {
    let name = r#"name = "buffered_inverter""#;
    let version = r#"version = "1.2.3-alpha.1+build.7""#;
    let status = r#"status = "experimental""#;
    for (field, from, to) in [
        ("name", name, r#"name = "Buffered""#),
        ("name", name, r#"name = "nand_gate""#),
        ("version", version, r#"version = "1.0""#),
        ("version", version, r#"version = "01.0.0""#),
        ("version", version, r#"version = "1.0.0-""#),
        ("version", version, r#"version = "1.0.x""#),
        ("status", status, r#"status = "draft""#),
        ("parameters", "width = 4", "width = 0"),
        ("parameters", "width = 4", "width = 1.5"),
        ("parameters", "width = 4", "width = true"),
    ] {
        match parse_document(&DOCUMENT.replacen(from, to, 1)) {
            Err(AonixError::InvalidMeta { field: actual, .. }) => assert_eq!(actual, field, "{to}"),
            other => panic!("{to} should be rejected, got {other:?}"),
        }
    }
}

#[test]
fn writing_a_bare_circuit_gives_a_file_that_reads_back() {
    let circuit = parse(DOCUMENT).unwrap();
    let document = parse_document(&write(&circuit)).unwrap();
    assert_eq!(document.circuit, circuit);
    assert_eq!(document.meta.name, "unnamed_circuit");
    assert_eq!(document.layout, None);
}

/// `docs/21` requires its complete examples to load. The third one is labelled
/// as a sketch.
#[test]
fn the_complete_examples_of_the_norm_load() {
    let norm = include_str!("../../../docs/formatos/aoncir/21-sintaxis.md").replace("\r\n", "\n");
    for heading in ["## Ejemplo completo 1", "## Ejemplo completo 2"] {
        let section = &norm[norm.find(heading).expect(heading)..];
        let start = section.find("```toml\n").expect("a toml block") + "```toml\n".len();
        let length = section[start..].find("```").expect("a closed block");
        parse(&section[start..start + length]).unwrap_or_else(|error| panic!("{heading}: {error}"));
    }
}
