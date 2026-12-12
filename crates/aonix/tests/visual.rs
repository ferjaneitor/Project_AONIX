//! Phase 11: the visual model covers the circuit, only mirrors it and is
//! deterministic.

mod common;

use std::collections::BTreeSet;

use aonix::circuit_model::InputVector;
use aonix::netlist::Netlist;
use aonix::simulation::simulate;
use aonix::view::{NodeKind, comparison_page, layout, page, shown_inputs, svg, values};
use common::{random_circuit, ripple_carry_adder};

#[test]
fn every_gate_and_port_is_drawn_once_and_every_connection_has_an_edge() {
    for seed in 0..100 {
        let circuit = random_circuit(seed);
        let model = layout(&circuit);
        let gates = model
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::And | NodeKind::Or | NodeKind::Not))
            .count();
        assert_eq!(gates, circuit.gate_count(), "seed {seed}");
        assert_eq!(
            model.nodes.len(),
            gates + circuit.input_count() + circuit.output_count()
        );
        let ids: BTreeSet<&str> = model.nodes.iter().map(|node| node.id.as_str()).collect();
        assert_eq!(ids.len(), model.nodes.len(), "seed {seed}");
        let connections: usize = circuit
            .gates()
            .map(|gate| gate.inputs().len())
            .sum::<usize>()
            + circuit.output_count();
        assert_eq!(model.edges.len(), connections, "seed {seed}");
    }
}

#[test]
fn the_layout_flows_left_to_right_without_overlaps_and_is_always_the_same() {
    for seed in 0..100 {
        let circuit = random_circuit(seed);
        let model = layout(&circuit);
        assert_eq!(model, layout(&circuit), "seed {seed}");
        let mut places = BTreeSet::new();
        for node in &model.nodes {
            assert!(node.x.is_finite() && node.y.is_finite());
            assert!(
                node.x >= 0.0 && node.y >= 0.0 && node.x <= model.width && node.y <= model.height
            );
            assert!(
                places.insert((node.x as i64, node.y as i64)),
                "seed {seed}: overlap"
            );
        }
        for edge in &model.edges {
            assert!(
                model.nodes[edge.from].column < model.nodes[edge.to].column,
                "seed {seed}"
            );
            for pair in edge.path.windows(2) {
                assert!(
                    pair[0].0 == pair[1].0 || pair[0].1 == pair[1].1,
                    "not orthogonal"
                );
            }
        }
    }
}

#[test]
fn values_and_cones_are_those_of_the_circuit() {
    let adder = ripple_carry_adder(4);
    let model = layout(&adder);
    for input in [vec![false; 9], vec![true; 9]] {
        let seen = values(&adder, &input);
        let vector = InputVector::new(input.iter().map(|&bit| bit.into()).collect());
        let expected = simulate(&adder, &vector).unwrap();
        for (port, bit) in adder.outputs_in_order().iter().zip(expected.as_slice()) {
            let at = model
                .nodes
                .iter()
                .position(|node| node.id == port.identifier.as_str())
                .unwrap();
            assert_eq!(seen[at], bit.is_one());
        }
    }
    // The first sum bit does not depend on the highest operand bits.
    let first = adder.outputs_in_order()[0].identifier.as_str().to_string();
    let cone = model.cone(&first);
    assert!(cone.len() < Netlist::new(&adder).node_count());
    let inputs: Vec<&str> = cone
        .iter()
        .map(|&at| &model.nodes[at])
        .filter(|node| node.kind == NodeKind::Input)
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(inputs.len(), 3, "{inputs:?}");
}

#[test]
fn the_drawing_and_the_page_hold_only_and_or_not() {
    let adder = ripple_carry_adder(4);
    let model = layout(&adder);
    let drawing = svg(&model);
    assert_eq!(drawing.matches("class=\"node ").count(), model.nodes.len());
    let gates = ["node and", "node or", "node not"]
        .iter()
        .map(|kind| drawing.matches(kind).count())
        .sum::<usize>();
    assert_eq!(gates, adder.gate_count());
    assert!(model.nodes.iter().any(|node| node.critical));

    let html = page("four_bit_full_adder", &adder);
    assert!(html.starts_with("<!DOCTYPE html>") && html.contains("</svg>"));
    // Nine inputs: every row is there, computed by the simulator.
    assert_eq!(shown_inputs(9).len(), 512);
    assert!(shown_inputs(17).len() < 40);
    assert!(
        !html.contains("http://cdn") && !html.contains("https://"),
        "self-contained"
    );
}

#[test]
fn a_comparison_marks_what_disappeared() {
    let redundant = {
        let path = format!(
            "{}/tests/data/one_bit_full_adder_redundant.aoncir",
            env!("CARGO_MANIFEST_DIR")
        );
        aonix::format::aoncir::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    };
    let optimized = aonix::opt::optimize(&redundant).unwrap().circuit;
    let html = comparison_page("adder", &redundant, &optimized);
    assert!(
        html.contains("removed") && html.matches("<svg").count() == 2,
        "{html}"
    );
}

#[test]
fn a_title_cannot_inject_markup() {
    let html = page("<script>alert(1)</script>", &ripple_carry_adder(1));
    assert!(!html.contains("<script>alert(1)"));
}

/// A wire drawn across a gate reads as a connection that does not exist.
#[test]
fn no_wire_runs_through_a_node() {
    for seed in 0..200 {
        let model = layout(&random_circuit(seed));
        for edge in &model.edges {
            for pair in edge.path.windows(2) {
                let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
                for (at, node) in model.nodes.iter().enumerate() {
                    if at == edge.from || at == edge.to {
                        continue;
                    }
                    let across = x1.max(x2) > node.x - 30.0 && x1.min(x2) < node.x + 30.0;
                    let level = y1.max(y2) > node.y - 18.0 && y1.min(y2) < node.y + 18.0;
                    assert!(
                        !(across && level),
                        "seed {seed}: the wire of {} crosses {}",
                        edge.signal,
                        node.id
                    );
                }
            }
        }
    }
}
