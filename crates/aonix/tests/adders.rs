//! Multi-bit adder fixtures: they load from `.aoncir` text and add correctly.

mod common;

use aonix::eval::evaluate;
use aonix::format::aoncir::{parse, write};
use aonix::testing::{SuiteConfig, run_suite};
use aonix::verify::{ReferenceFunction, Specification, verify};
use common::{adder_reference, ripple_carry_adder};

fn specification(bits: usize, reference: fn(&[bool]) -> Vec<bool>) -> Specification {
    Specification::ReferenceFunction(ReferenceFunction::new(2 * bits + 1, bits + 1, reference))
}

#[test]
fn one_bit_adder_has_the_shape_of_the_canonical_full_adder() {
    let canonical = parse(include_str!("data/one_bit_full_adder.aoncir")).expect("fixture");
    let generated = evaluate(&ripple_carry_adder(1));
    let expected = evaluate(&canonical);
    assert_eq!(
        (
            generated.and_count,
            generated.or_count,
            generated.not_count,
            generated.depth
        ),
        (
            expected.and_count,
            expected.or_count,
            expected.not_count,
            expected.depth
        )
    );
}

#[test]
fn four_bit_adder_reloads_from_text_and_adds_every_input() {
    let circuit = ripple_carry_adder(4);
    let reloaded = parse(&write(&circuit)).expect("written adder parses");
    assert_eq!(reloaded, circuit);
    assert_eq!(reloaded.gate_count(), 4 * 13);
    assert_eq!(reloaded.semantic_group_count(), 3);

    let report = verify(&reloaded, &specification(4, adder_reference::<4>)).expect("arity");
    assert_eq!(report.cases_evaluated, 1 << 9);
    assert!(report.passed(), "{:?}", report.failing_cases.first());
}

#[test]
fn eight_bit_adder_reloads_from_text_and_adds_edge_and_random_inputs() {
    let circuit = ripple_carry_adder(8);
    let reloaded = parse(&write(&circuit)).expect("written adder parses");
    assert_eq!(reloaded, circuit);
    assert_eq!(reloaded.gate_count(), 8 * 13);

    // 17 inputs: sampled here to keep the default test run fast.
    let config = SuiteConfig {
        exhaustive_if_feasible: false,
        random_samples: 2_000,
        ..SuiteConfig::default()
    };
    let report =
        run_suite(&reloaded, &specification(8, adder_reference::<8>), &config).expect("arity");
    assert!(report.passed(), "{:?}", report.failing_cases.first());
}
