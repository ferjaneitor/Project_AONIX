//! Tag rules by level (`docs/24` §C.2 and category 8, finding H-26).

use aonix::format::aoncir::{parse, parse_document, write};

/// A wire from each input to an output, the inputs tagged as given.
fn document(level: u32, tags: &[&str], group: &str) -> String {
    let mut text = format!(
        "[format]\nformat_version = \"1.0.0\"\nencoding = \"utf-8\"\n\n[meta]\nname = \"t\"\n\
         version = \"1.0.0\"\nparameters = {{}}\nlevel = {level}\ntask_id = \"t\"\npredecessor = \"\"\n\
         author = \"test\"\ncreated_at = \"2026-12-12T00:00:00Z\"\nstatus = \"experimental\"\n"
    );
    for (n, tag) in tags.iter().enumerate() {
        text += &format!("\n[[ports.inputs]]\nname = \"in{n}\"\nsemantic_tag = \"{tag}\"\n");
        if !group.is_empty() {
            text += &format!("group = \"g\"\nbit_position = {n}\n");
        }
    }
    for n in 0..tags.len() {
        text += &format!("\n[[ports.outputs]]\nname = \"out{n}\"\n");
    }
    if !group.is_empty() {
        let members: Vec<String> = (0..tags.len()).map(|n| format!("\"in{n}\"")).collect();
        text += &format!(
            "\n[[semantic_groups]]\nid = \"g\"\nkind = \"{group}\"\nmembers = [{}]\nwidth = {}\n",
            members.join(", "),
            tags.len()
        );
    }
    for n in 0..tags.len() {
        text += &format!("\n[[outputs]]\nport = \"out{n}\"\nsource = \"in{n}\"\n");
    }
    text
}

fn accepted(level: u32, tags: &[&str], group: &str) -> bool {
    parse_document(&document(level, tags, group)).is_ok()
}

#[test]
fn time_memory_and_instruction_tags_need_their_level() {
    for tag in ["clock", "reset", "enable", "write_enable", "read_enable"] {
        assert!(!accepted(10, &[tag], ""), "{tag} at 10");
        assert!(accepted(11, &[tag], ""), "{tag} at 11");
    }
    assert!(!accepted(11, &["data_bit"], "address_bus"));
    assert!(accepted(12, &["data_bit"], "address_bus"));
    for tag in [
        "opcode_bit",
        "register_index_bit",
        "immediate_bit",
        "program_counter_bit",
        "memory_word_bit",
        "pc_increment_signal",
    ] {
        assert!(!accepted(12, &[tag], ""), "{tag} at 12");
        assert!(accepted(13, &[tag], ""), "{tag} at 13");
    }
    assert!(!accepted(12, &["data_bit"], "instruction_bus"));
    assert!(accepted(
        13,
        &["opcode_bit", "immediate_bit"],
        "instruction_bus"
    ));
}

#[test]
fn a_circuit_has_at_most_one_clock() {
    assert!(accepted(11, &["clock", "reset"], ""));
    assert!(!accepted(11, &["clock", "clock"], ""));
}

/// A circuit written without meta has no level to check against, and must still
/// be readable.
#[test]
fn a_circuit_without_meta_keeps_its_tags() {
    let circuit = parse(&document(11, &["clock"], "")).unwrap();
    assert_eq!(parse(&write(&circuit)).unwrap(), circuit);
}

/// `docs/24` §U.7: LSB first, for every group and with no way to say otherwise.
#[test]
fn a_group_cannot_declare_its_own_endianness() {
    let text = document(1, &["data_bit", "data_bit"], "bus");
    assert!(parse_document(&text).is_ok());
    let big = text.replace("kind = \"bus\"", "kind = \"bus\"\nendianness = \"big\"");
    assert!(parse_document(&big).is_err());
}

/// `docs/24` §"Política de extensión": no namespace is registered.
#[test]
fn a_tag_of_an_unregistered_namespace_is_rejected() {
    assert!(!accepted(1, &["lab1:special_marker"], ""));
}
