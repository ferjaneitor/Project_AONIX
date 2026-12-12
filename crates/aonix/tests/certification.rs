//! Specifications and the `Verified` proof: only a circuit checked on every
//! input gets one.

mod common;

use aonix::circuit_model::Circuit;
use aonix::format::aoncir::{parse, parse_document, write};
use aonix::testing::{SuiteConfig, run_suite};
use aonix::verify::{
    Coverage, Guarantee, Specification, TruthTable, VerifyError, certify, compare_behaviour,
    verify, verify_inputs,
};
use common::ripple_carry_adder;

const FULL_ADDER: &str = include_str!("data/one_bit_full_adder.aoncir");

fn fixture(name: &str) -> Circuit {
    let path = format!("{}/tests/data/{name}.aoncir", env!("CARGO_MANIFEST_DIR"));
    parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn behaves_like(circuit: Circuit) -> Specification {
    Specification::ReferenceCircuit(Box::new(circuit))
}

#[test]
fn a_table_that_claims_to_be_complete_needs_every_row() {
    let table = TruthTable::from_rows(2, 1, [(vec![false, false], vec![false])]).unwrap();
    let specification = Specification::TruthTable(table);
    let and = fixture("two_input_and");
    for result in [
        verify(&and, &specification),
        verify_inputs(&and, &specification, &[vec![true, true]]),
    ] {
        assert!(
            matches!(
                result,
                Err(VerifyError::IncompleteTruthTable { rows: 1, inputs: 2 })
            ),
            "{result:?}"
        );
    }
}

#[test]
fn a_partial_table_is_checked_as_declared_but_certifies_nothing() {
    let table = TruthTable::from_rows(2, 1, [(vec![true, true], vec![true])])
        .unwrap()
        .partial();
    let specification = Specification::TruthTable(table);
    let and = fixture("two_input_and");

    let report = verify(&and, &specification).unwrap();
    assert!(report.passed());
    assert_eq!(
        (report.cases_evaluated, report.coverage),
        (1, Coverage::Partial)
    );
    // An input the table says nothing about is not counted.
    let inputs = [vec![false, false], vec![true, true]];
    let report = verify_inputs(&and, &specification, &inputs).unwrap();
    assert_eq!(report.cases_evaluated, 1);

    assert!(matches!(
        certify(and.into(), &specification),
        Err(VerifyError::PartialCoverage)
    ));
}

#[test]
fn checking_only_some_inputs_is_reported_as_partial() {
    let and = fixture("two_input_and");
    let report = verify_inputs(
        &and,
        &behaves_like(and.clone()),
        &[vec![true, true], vec![true, true]],
    )
    .unwrap();
    assert_eq!(report.coverage, Coverage::Partial);
}

#[test]
fn a_reference_circuit_accepts_what_behaves_like_it_and_lists_what_does_not() {
    // One more gate than the reference, same behaviour.
    let full_adder = behaves_like(fixture("one_bit_full_adder"));
    let report = verify(&fixture("one_bit_full_adder_redundant"), &full_adder).unwrap();
    assert!(report.passed());
    assert_eq!(
        (report.cases_evaluated, report.coverage),
        (8, Coverage::Complete)
    );

    // OR is not AND: they differ when exactly one input is set.
    let report = verify(
        &fixture("two_input_or"),
        &behaves_like(fixture("two_input_and")),
    )
    .unwrap();
    assert!(!report.passed());
    let failing: Vec<&[bool]> = report
        .failing_cases
        .iter()
        .map(|case| case.input.as_slice())
        .collect();
    assert_eq!(failing, [[true, false], [false, true]]);
}

#[test]
fn a_proof_is_handed_out_only_when_everything_passes() {
    let document = parse_document(FULL_ADDER).unwrap();
    let specification = behaves_like(document.circuit.clone());
    let proof = certify(document.clone(), &specification).unwrap();
    assert!(proof.report().passed());
    assert_eq!(proof.document(), &document);
    assert_eq!(proof.circuit(), &document.circuit);

    let wrong = certify(
        fixture("two_input_or").into(),
        &behaves_like(fixture("two_input_and")),
    );
    match wrong {
        Err(VerifyError::Failed(report)) => assert_eq!(report.failing_cases.len(), 2),
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[test]
fn suites_can_check_against_a_reference_circuit() {
    // 17 inputs, and the suite is told to sample them.
    let adder = ripple_carry_adder(8);
    let config = SuiteConfig {
        exhaustive_if_feasible: false,
        random_samples: 500,
        ..SuiteConfig::default()
    };
    let report = run_suite(&adder, &behaves_like(adder.clone()), &config).unwrap();
    assert!(report.passed());
    assert!(report.total_cases > 500);
}

#[test]
fn nothing_is_certified_beyond_the_exhaustive_limit() {
    let wide = ripple_carry_adder(10);
    let result = certify(wide.clone().into(), &behaves_like(wide));
    assert!(
        matches!(
            result,
            Err(VerifyError::NotExhaustivelyVerifiable { inputs: 21, .. })
        ),
        "{result:?}"
    );
}

#[test]
fn comparing_behaviour_says_what_it_covered_and_shows_a_difference() {
    let and = fixture("two_input_and");
    assert_eq!(
        compare_behaviour(&and, &fixture("two_input_or")).unwrap(),
        (Guarantee::Exhaustive, Some(vec![true, false]))
    );

    // 21 inputs: sampled. Swapping two outputs of the adder is still found.
    let adder = ripple_carry_adder(10);
    let (guarantee, difference) = compare_behaviour(&adder, &adder).unwrap();
    assert!(matches!(guarantee, Guarantee::Sampled { vectors } if vectors > 10_000));
    assert_eq!(difference, None);
    let swapped = write(&adder)
        .replace("hash_canonical", "# hash_canonical")
        .replace("source = \"carry_internal_9\"", "source = \"held\"")
        .replace(
            "source = \"sum_internal_0\"",
            "source = \"carry_internal_9\"",
        )
        .replace("source = \"held\"", "source = \"sum_internal_0\"");
    let (_, difference) = compare_behaviour(&adder, &parse(&swapped).unwrap()).unwrap();
    assert_eq!(difference.expect("the circuits differ").len(), 21);
}
