//! The acceptance criteria of `docs/11` at the size they were written for.
//! Phases 2, 5 and 6 had been accepted with one-bit circuits. The phase-6 one
//! (a redundant four-bit adder) is in `optimizer_fidelity.rs`.

mod common;

use aonix::circuit_model::{Circuit, SignalReference};
use aonix::format::aoncir::{CircuitDocument, hash_canonical};
use aonix::memory::{CircuitKey, MemoryStore, PromotionOutcome};
use aonix::netlist::Netlist;
use aonix::testing::{SuiteConfig, run_recorded_suite};
use aonix::validate::{Action, BuildState};
use aonix::verify::{ReferenceFunction, Specification, Verified, certify, verify};
use common::{adder_reference, ripple_carry_adder};

fn arithmetic(bits: usize, reference: fn(&[bool]) -> Vec<bool>) -> Specification {
    Specification::ReferenceFunction(ReferenceFunction::new(2 * bits + 1, bits + 1, reference))
}

/// The actions that build `blueprint`: declare every signal, create the gates
/// operands first, then wire the outputs.
fn actions_for(blueprint: &Circuit) -> Vec<Action> {
    let name = |reference: &SignalReference| match reference {
        SignalReference::Port(port) => port.as_str().to_string(),
        SignalReference::InternalSignal(signal) => signal.as_str().to_string(),
    };
    let mut actions: Vec<Action> = blueprint
        .signals()
        .map(|signal| Action::DeclareSignal {
            id: signal.identifier.as_str().to_string(),
            semantic_tag: signal.semantic_tag,
            group: None,
        })
        .collect();
    for id in Netlist::new(blueprint).gate_ids() {
        let gate = blueprint.gate(id).unwrap();
        actions.push(
            Action::create_gate(
                id.as_str(),
                gate.kind().canonical_name(),
                gate.inputs().iter().map(name).collect(),
                gate.output().as_str(),
            )
            .unwrap(),
        );
    }
    for port in blueprint.outputs_in_order() {
        actions.push(Action::AssignOutput {
            port: port.identifier.as_str().to_string(),
            source: name(blueprint.output_assignment(&port.identifier).unwrap()),
        });
    }
    actions.push(Action::StopConstruction);
    actions
}

#[test]
fn phase_2_a_four_bit_adder_is_built_action_by_action_and_verified() {
    let blueprint = ripple_carry_adder(4);
    let mut state = BuildState::new(
        blueprint.inputs_in_order().to_vec(),
        blueprint.outputs_in_order().to_vec(),
    )
    .with_semantic_groups(blueprint.semantic_groups().to_vec());
    for action in actions_for(&blueprint) {
        state
            .apply(&action)
            .unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    let built = state.finalize().unwrap();
    assert_eq!(built.gate_count(), 52);

    let report = verify(&built, &arithmetic(4, adder_reference::<4>)).unwrap();
    assert!(report.passed());
    assert_eq!(report.cases_evaluated, 512);
    // A forbidden primitive is refused before it can be an action.
    assert!(Action::create_gate("g_x", "XOR", vec![], "s").is_err());
}

fn adder_proof(circuit: Circuit) -> Verified {
    certify(
        CircuitDocument::from(circuit),
        &arithmetic(4, adder_reference::<4>),
    )
    .unwrap()
}

#[test]
fn phase_4_a_four_bit_adder_is_promoted_replaced_and_recovered() {
    let root = std::env::temp_dir().join("aonix_recertification_memory");
    let _ = std::fs::remove_dir_all(&root);
    let store = MemoryStore::open(&root);
    let key = CircuitKey::new("ripple_carry_adder", "bits_4").unwrap();

    // The same adder with its carry negated twice: worse, same behaviour.
    let canonical = ripple_carry_adder(4);
    let text = aonix::format::aoncir::write(&canonical)
        .replace("hash_canonical", "# hash_canonical")
        .replace("source = \"carry_internal_3\"", "source = \"carry_again\"")
        + "[[signals]]\nid = \"carry_once\"\n[[signals]]\nid = \"carry_again\"\n\
           [[gates]]\nid = \"g_x_once\"\nkind = \"NOT\"\n\
           inputs = [\"carry_internal_3\"]\noutput = \"carry_once\"\n\
           [[gates]]\nid = \"g_x_again\"\nkind = \"NOT\"\n\
           inputs = [\"carry_once\"]\noutput = \"carry_again\"\n";
    let worse = aonix::format::aoncir::parse(&text).unwrap();

    assert!(matches!(
        store.promote(&key, &adder_proof(worse.clone())).unwrap(),
        PromotionOutcome::InstalledFirst { .. }
    ));
    assert!(matches!(
        store
            .promote(&key, &adder_proof(canonical.clone()))
            .unwrap(),
        PromotionOutcome::Replaced { .. }
    ));
    let hex = hash_canonical(&worse).replace("blake3:", "");
    assert_eq!(store.historical(&key, &hex).unwrap(), Some(worse));
    assert_eq!(store.active(&key).unwrap(), Some(canonical));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn phase_5_an_eight_bit_adder_runs_every_kind_of_suite_and_remembers_failures() {
    let history = std::env::temp_dir().join("aonix_recertification_regression.txt");
    let _ = std::fs::remove_file(&history);
    let adder = ripple_carry_adder(8);
    let specification = arithmetic(8, adder_reference::<8>);

    // Exhaustive on the submodule; random and edge cases on the whole adder.
    let submodule = verify(&ripple_carry_adder(1), &arithmetic(1, adder_reference::<1>)).unwrap();
    assert!(submodule.passed());
    let sampled = SuiteConfig {
        exhaustive_if_feasible: false,
        random_samples: 5_000,
        ..SuiteConfig::default()
    };
    let report = run_recorded_suite(&adder, &specification, &sampled, &history).unwrap();
    assert!(report.passed());

    // A broken adder fails, and what it failed on is kept on disk.
    let text = aonix::format::aoncir::write(&adder)
        .replace("hash_canonical", "# hash_canonical")
        .replace(
            "source = \"carry_internal_7\"",
            "source = \"sum_internal_7\"",
        );
    let broken = aonix::format::aoncir::parse(&text).unwrap();
    let report = run_recorded_suite(&broken, &specification, &sampled, &history).unwrap();
    assert!(!report.passed());
    let recorded = std::fs::read_to_string(&history).unwrap().lines().count();
    assert_eq!(recorded, report.failing_cases.len());

    // With nothing but the history, the failure comes back on its own.
    let only_history = SuiteConfig {
        exhaustive_if_feasible: false,
        random_samples: 0,
        edge_cases: false,
        ..SuiteConfig::default()
    };
    let report = run_recorded_suite(&broken, &specification, &only_history, &history).unwrap();
    assert_eq!(report.total_cases, recorded);
    assert_eq!(report.failing_cases.len(), recorded);
    let report = run_recorded_suite(&adder, &specification, &only_history, &history).unwrap();
    assert!(report.passed());

    // And the whole adder can now be checked on all 2^17 inputs.
    let report = verify(&adder, &specification).unwrap();
    assert!(report.passed());
    assert_eq!(report.cases_evaluated, 1 << 17);
    let _ = std::fs::remove_file(&history);
}
