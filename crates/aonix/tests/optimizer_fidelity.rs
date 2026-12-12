//! The optimizer tries every opportunity, keeps what carries meaning and says
//! how thoroughly it compared.

mod common;

use aonix::circuit_model::{Circuit, GateIdentifier};
use aonix::eval::DEFAULT_RANKING;
use aonix::format::aoncir::{hash_canonical, parse, write};
use aonix::opt::{OptError, Transform, TransformId, optimize, optimize_with};
use aonix::verify::Guarantee;
use common::{gate_chain, ripple_carry_adder};

const FULL_ADDER: &str = include_str!("data/one_bit_full_adder.aoncir");
const REDUNDANT: &str = include_str!("data/one_bit_full_adder_redundant.aoncir");

/// Offers a circuit that computes something else first, and the good one second.
struct WrongThenRight {
    wrong: Circuit,
    right: Circuit,
}

impl Transform for WrongThenRight {
    fn id(&self) -> TransformId {
        TransformId::Idempotence
    }

    fn apply(&self, current: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError> {
        if current == &self.right {
            return Ok(None);
        }
        Ok([&self.wrong, &self.right]
            .get(skip)
            .map(|&circuit| circuit.clone()))
    }
}

#[test]
fn a_rejected_opportunity_does_not_hide_the_next_one() {
    // The full adder with its two outputs swapped.
    let swapped = FULL_ADDER
        .replace("hash_canonical", "# hash_canonical")
        .replace("source = \"sum_output_internal\"", "source = \"held\"")
        .replace(
            "source = \"carry_output_internal\"",
            "source = \"sum_output_internal\"",
        )
        .replace("source = \"held\"", "source = \"carry_output_internal\"");
    let right = parse(FULL_ADDER).unwrap();
    let transform = WrongThenRight {
        wrong: parse(&swapped).unwrap(),
        right: right.clone(),
    };
    let original = parse(REDUNDANT).unwrap();
    let report = optimize_with(&original, &[Box::new(transform)], DEFAULT_RANKING).unwrap();
    assert_eq!(report.circuit, right);
}

/// `data_output = NOT NOT data_input`, with the second NOT driving a signal
/// tagged `sum_bit`.
fn double_negation(input_tag: &str) -> Circuit {
    let text = format!(
        r#"
[format]
format_version = "1.0.0"
[meta]
name = "tagged_buffer"
version = "1.0.0"
level = 1
[[ports.inputs]]
name = "data_input"
semantic_tag = "{input_tag}"
[[ports.outputs]]
name = "data_output"
[[signals]]
id = "once"
[[signals]]
id = "twice"
semantic_tag = "sum_bit"
[[gates]]
id = "g_inner"
kind = "NOT"
inputs = ["data_input"]
output = "once"
[[gates]]
id = "g_outer"
kind = "NOT"
inputs = ["once"]
output = "twice"
[[outputs]]
port = "data_output"
source = "twice"
"#
    );
    parse(&text).unwrap()
}

#[test]
fn a_tagged_signal_is_only_replaced_by_one_with_the_same_tag() {
    let outer = GateIdentifier::new("g_outer").unwrap();

    let untagged = optimize(&double_negation("")).unwrap();
    assert!(
        untagged.circuit.gate(&outer).is_some(),
        "the tag would be lost"
    );

    let same_tag = optimize(&double_negation("sum_bit")).unwrap();
    assert_eq!(same_tag.circuit.gate_count(), 0);
}

#[test]
fn a_redundant_four_bit_adder_returns_to_the_canonical_one() {
    let canonical = ripple_carry_adder(4);
    // Idempotence, double negation, a repeated gate and a dead one.
    let redundant = write(&canonical)
        .replace("hash_canonical", "# hash_canonical")
        .replace("source = \"carry_internal_3\"", "source = \"carry_again\"")
        + "[[signals]]\nid = \"carry_copy\"\n\
           [[signals]]\nid = \"carry_negated_once\"\n\
           [[signals]]\nid = \"carry_again\"\n\
           [[signals]]\nid = \"repeated\"\n\
           [[signals]]\nid = \"unused\"\n\
           [[gates]]\nid = \"g_x_copy\"\nkind = \"AND\"\n\
           inputs = [\"carry_internal_3\", \"carry_internal_3\"]\noutput = \"carry_copy\"\n\
           [[gates]]\nid = \"g_x_once\"\nkind = \"NOT\"\n\
           inputs = [\"carry_copy\"]\noutput = \"carry_negated_once\"\n\
           [[gates]]\nid = \"g_x_twice\"\nkind = \"NOT\"\n\
           inputs = [\"carry_negated_once\"]\noutput = \"carry_again\"\n\
           [[gates]]\nid = \"g_x_repeated\"\nkind = \"AND\"\n\
           inputs = [\"operand_b_bit_0\", \"operand_a_bit_0\"]\noutput = \"repeated\"\n\
           [[gates]]\nid = \"g_x_unused\"\nkind = \"NOT\"\n\
           inputs = [\"operand_a_bit_1\"]\noutput = \"unused\"\n";
    let redundant = parse(&redundant).unwrap();
    assert_eq!(redundant.gate_count(), 52 + 5);

    let report = optimize(&redundant).unwrap();
    assert_eq!(hash_canonical(&report.circuit), hash_canonical(&canonical));
    assert_eq!(
        report.circuit.semantic_groups(),
        canonical.semantic_groups()
    );
    assert_eq!(report.guarantee, Guarantee::Exhaustive);
}

#[test]
fn beyond_the_exhaustive_limit_the_report_says_it_sampled() {
    let report = optimize(&gate_chain(21, true)).unwrap();
    assert_eq!(report.circuit.gate_count(), 20);
    match report.guarantee {
        // docs/07 asks for at least 10 000 vectors for 21 to 24 inputs.
        Guarantee::Sampled { vectors } => assert!(vectors >= 10_000, "{vectors}"),
        other => panic!("expected a sampled guarantee, got {other:?}"),
    }
}
