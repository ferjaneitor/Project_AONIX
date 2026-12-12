//! Hermetic core: a `Circuit` that exists can be simulated, and what it says
//! about its semantic groups is true. The `.aoncir` reproductions of multiple
//! and missing producers live in `parse_invalid.rs`.

use std::path::Path;

use aonix::circuit_model::{
    AonixError, CircuitBuilder, Gate, GateIdentifier, GateKind, GroupIdentifier, Port,
    PortIdentifier, PortRole, SemanticGroup, SemanticGroupIdentifier, SemanticGroupKind,
    SemanticGroupMember, SemanticTag, Signal, SignalIdentifier, SignalReference,
};
use aonix::format::aoncir::parse;
use aonix::opt::optimize;
use aonix::simulation::simulate_exhaustive;
use aonix::validate::{Action, BuildState};

fn port(name: &str, role: PortRole, group: Option<&str>) -> Port {
    Port::new(
        PortIdentifier::new(name).unwrap(),
        role,
        Some(SemanticTag::DataBit),
        group.map(|group| GroupIdentifier::new(group).unwrap()),
        group.map(|_| 0),
    )
}

/// One input wired straight to one output.
fn wire_builder(input_group: Option<&str>) -> CircuitBuilder {
    let mut builder = CircuitBuilder::new();
    builder
        .add_input_port(port("data_input", PortRole::Input, input_group))
        .unwrap();
    builder
        .add_output_port(port("data_output", PortRole::Output, None))
        .unwrap();
    builder
        .assign_output(
            PortIdentifier::new("data_output").unwrap(),
            SignalReference::Port(PortIdentifier::new("data_input").unwrap()),
        )
        .unwrap();
    builder
}

fn group(id: &str, kind: SemanticGroupKind, members: &[&str]) -> SemanticGroup {
    SemanticGroup::new(
        SemanticGroupIdentifier::new(id).unwrap(),
        kind,
        members
            .iter()
            .map(|&member| SemanticGroupMember::new(member).unwrap())
            .collect(),
        members.len() as u32,
    )
}

#[test]
fn builder_rejects_a_group_whose_member_does_not_exist() {
    let mut builder = wire_builder(None);
    builder.add_semantic_group(group("status", SemanticGroupKind::Flags, &["ghost"]));
    assert!(matches!(
        builder.finish(),
        Err(AonixError::GroupMemberNotFound { .. })
    ));
}

#[test]
fn builder_rejects_a_port_that_names_an_undeclared_group() {
    assert!(matches!(
        wire_builder(Some("ghost_bus")).finish(),
        Err(AonixError::UndeclaredGroupReference { .. })
    ));
}

#[test]
fn optimizer_keeps_the_semantic_groups() {
    let text = include_str!("data/bus_passthrough_two_bit.aoncir").replacen(
        "[[gates]]",
        "[[signals]]\nid = \"dead_signal\"\n\n\
         [[gates]]\nid = \"g_dead\"\nkind = \"NOT\"\n\
         inputs = [\"operand_bit_zero\"]\noutput = \"dead_signal\"\n\n\
         [[gates]]",
        1,
    );
    // The edited circuit no longer has the fixture's hash, so drop the claim.
    let text = text.replace("hash_canonical", "# hash_canonical");
    let original = parse(&text).expect("bus with a dead gate parses");
    let report = optimize(&original).expect("optimizes");
    assert!(report.improved, "the dead gate is removed");
    assert_eq!(report.circuit.semantic_groups(), original.semantic_groups());
}

/// Every transform has an opportunity here, and each would leave a member of
/// the `status` group without a producer.
const FLAGGED_CIRCUIT: &str = r#"
[format]
format_version = "1.0.0"
[meta]
name = "flagged_buffer"
version = "1.0.0"
level = 9
[[ports.inputs]]
name = "data_input"
[[ports.outputs]]
name = "data_output"
[[semantic_groups]]
id = "status"
kind = "flags"
members = ["zero_status", "same_status", "unused_status"]
width = 3
[[signals]]
id = "negated"
[[signals]]
id = "zero_status"
semantic_tag = "zero_flag"
group = "status"
[[signals]]
id = "same_status"
semantic_tag = "equal_flag"
group = "status"
[[signals]]
id = "unused_status"
semantic_tag = "parity_flag"
group = "status"
[[gates]]
id = "g_inner"
kind = "NOT"
inputs = ["data_input"]
output = "negated"
[[gates]]
id = "g_outer"
kind = "NOT"
inputs = ["negated"]
output = "zero_status"
[[gates]]
id = "g_same"
kind = "AND"
inputs = ["data_input", "data_input"]
output = "same_status"
[[gates]]
id = "g_unused"
kind = "NOT"
inputs = ["data_input"]
output = "unused_status"
[[outputs]]
port = "data_output"
source = "zero_status"
"#;

#[test]
fn optimizer_keeps_the_gates_that_drive_grouped_signals() {
    let original = parse(FLAGGED_CIRCUIT).expect("flagged circuit parses");
    let report = optimize(&original).expect("optimizes");
    assert_eq!(report.circuit.semantic_groups(), original.semantic_groups());
    for gate in ["g_outer", "g_same", "g_unused"] {
        let id = GateIdentifier::new(gate).unwrap();
        assert!(report.circuit.gate(&id).is_some(), "{gate} must survive");
    }
}

#[test]
fn finishing_a_very_long_gate_chain_does_not_overflow_the_stack() {
    const LENGTH: usize = 50_000;
    let mut builder = CircuitBuilder::new();
    builder
        .add_input_port(port("data_input", PortRole::Input, None))
        .unwrap();
    builder
        .add_output_port(port("data_output", PortRole::Output, None))
        .unwrap();
    let mut last = SignalReference::Port(PortIdentifier::new("data_input").unwrap());
    for step in 0..LENGTH {
        let signal = SignalIdentifier::new(format!("link_{step}")).unwrap();
        builder
            .add_signal(Signal::new(signal.clone(), None, None))
            .unwrap();
        // Ids run backwards so the search starts at the far end of the chain.
        let id = GateIdentifier::new(format!("g_{:05}", LENGTH - step)).unwrap();
        let gate = Gate::new(id, GateKind::Not, vec![last], signal.clone()).unwrap();
        builder.add_gate(gate).unwrap();
        last = SignalReference::InternalSignal(signal);
    }
    builder
        .assign_output(PortIdentifier::new("data_output").unwrap(), last)
        .unwrap();
    assert_eq!(
        builder.finish().expect("a chain is acyclic").gate_count(),
        LENGTH
    );
}

#[test]
fn every_valid_fixture_can_be_simulated() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let mut simulated = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_none_or(|extension| extension != "aoncir")
        {
            continue;
        }
        let circuit = parse(&std::fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|error| panic!("{path:?}: {error}"));
        simulate_exhaustive(&circuit).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        simulated += 1;
    }
    assert!(simulated >= 9, "only {simulated} fixtures found");
}

#[test]
fn finalize_rejects_an_output_fed_by_a_signal_no_gate_produces() {
    let mut state = BuildState::new(
        vec![port("data_input", PortRole::Input, None)],
        vec![port("data_output", PortRole::Output, None)],
    );
    for action in [
        Action::DeclareSignal {
            id: "floating".into(),
            semantic_tag: None,
            group: None,
        },
        Action::AssignOutput {
            port: "data_output".into(),
            source: "floating".into(),
        },
    ] {
        state.apply(&action).unwrap();
    }
    assert!(matches!(
        state.finalize(),
        Err(AonixError::UndrivenSignal { .. })
    ));
}

#[test]
fn an_action_built_circuit_can_carry_the_groups_of_its_interface() {
    let mut state = BuildState::new(
        vec![port("data_input", PortRole::Input, Some("source_word"))],
        vec![port("data_output", PortRole::Output, None)],
    )
    .with_semantic_groups(vec![group(
        "source_word",
        SemanticGroupKind::Bus,
        &["data_input"],
    )]);
    state
        .apply(&Action::AssignOutput {
            port: "data_output".into(),
            source: "data_input".into(),
        })
        .unwrap();
    let circuit = state.finalize().expect("grouped interface");
    assert_eq!(circuit.semantic_group_count(), 1);
}

/// An agent may build far longer chains than a person (H-14): no recursion, and
/// no walk of the whole graph for each action.
#[test]
fn a_very_long_chain_can_be_built_action_by_action() {
    use aonix::circuit_model::{Port, PortIdentifier, PortRole};
    use aonix::validate::{Action, BuildState};

    const LENGTH: usize = 20_000;
    let port =
        |name: &str, role| Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None);
    let mut state = BuildState::new(
        vec![port("a", PortRole::Input)],
        vec![port("y", PortRole::Output)],
    );
    let declare = |id: String| Action::DeclareSignal {
        id,
        semantic_tag: None,
        group: None,
    };
    for n in 0..LENGTH {
        state.apply(&declare(format!("s{n}"))).unwrap();
    }
    for n in 0..LENGTH {
        let from = if n == 0 {
            "a".to_string()
        } else {
            format!("s{}", n - 1)
        };
        let gate =
            Action::create_gate(format!("g{n}"), "NOT", vec![from], format!("s{n}")).unwrap();
        state.apply(&gate).unwrap();
    }
    // A loop back to the start is still found, at the far end of the chain.
    state
        .apply(&Action::DeleteGate {
            id: "g0".to_string(),
        })
        .unwrap_err();
    state.apply(&declare("back".to_string())).unwrap();
    let out = Action::AssignOutput {
        port: "y".to_string(),
        source: format!("s{}", LENGTH - 1),
    };
    state.apply(&out).unwrap();
    assert_eq!(state.finalize().unwrap().gate_count(), LENGTH);
}

#[test]
fn a_loop_closed_out_of_order_is_refused_however_long_it_is() {
    use aonix::circuit_model::{Port, PortIdentifier, PortRole};
    use aonix::validate::{Action, BuildState, ValidationError};

    const LENGTH: usize = 20_000;
    let port =
        |name: &str, role| Port::new(PortIdentifier::new(name).unwrap(), role, None, None, None);
    let mut state = BuildState::new(
        vec![port("a", PortRole::Input)],
        vec![port("y", PortRole::Output)],
    );
    for n in 0..=LENGTH {
        let declare = Action::DeclareSignal {
            id: format!("s{n}"),
            semantic_tag: None,
            group: None,
        };
        state.apply(&declare).unwrap();
    }
    // s1 reads s0, s2 reads s1, ... while s0 itself is not yet driven.
    for n in 1..=LENGTH {
        let gate = Action::create_gate(
            format!("g{n}"),
            "NOT",
            vec![format!("s{}", n - 1)],
            format!("s{n}"),
        )
        .unwrap();
        state.apply(&gate).unwrap();
    }
    let closing = Action::create_gate("g0", "NOT", vec![format!("s{LENGTH}")], "s0").unwrap();
    assert!(matches!(
        state.apply(&closing),
        Err(ValidationError::CycleIntroduced { .. })
    ));
}
