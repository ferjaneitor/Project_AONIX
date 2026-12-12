//! The window viewer without a window: what is drawn and how it reacts
//! (`docs/subsistemas/visualizacion/interno.md`).

mod common;

use aonix::circuit_model::Circuit;
use aonix::view::{Look, NodeKind, ONE, Viewer, ZERO, layout, tessellate};
use common::ripple_carry_adder;

fn fixture(name: &str) -> Circuit {
    let path = format!("{}/tests/data/{name}.aoncir", env!("CARGO_MANIFEST_DIR"));
    aonix::format::aoncir::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn node(viewer: &Viewer, id: &str) -> usize {
    viewer
        .model()
        .nodes
        .iter()
        .position(|node| node.id == id)
        .unwrap()
}

/// Where on screen the centre of a node is.
fn point(viewer: &Viewer, at: usize) -> [f32; 2] {
    let node = &viewer.model().nodes[at];
    viewer.to_screen([node.x as f32, node.y as f32])
}

fn viewer(circuit: Circuit) -> Viewer {
    let mut viewer = Viewer::new(circuit);
    viewer.resize(1200.0, 800.0);
    viewer.fit();
    viewer
}

#[test]
fn every_node_is_drawn_with_triangles() {
    let adder = ripple_carry_adder(4);
    let model = layout(&adder);
    let mesh = tessellate(&model, &Look::default());
    assert_eq!(mesh.vertices.len() % 3, 0);
    assert_eq!(mesh.nodes.len(), model.nodes.len());
    assert!(mesh.nodes.iter().all(|range| !range.is_empty()));
    assert!(
        mesh.vertices
            .iter()
            .all(|vertex| vertex.position.iter().all(|at| at.is_finite()))
    );
    // Names are optional: they are dropped when zoomed far out.
    let labelled = tessellate(
        &model,
        &Look {
            labels: true,
            ..Look::default()
        },
    );
    assert!(labelled.vertices.len() > mesh.vertices.len());
}

#[test]
fn the_colour_of_a_node_is_its_simulated_value() {
    let mut viewer = viewer(fixture("inverter"));
    let colours = |viewer: &Viewer, id: &str| -> Vec<[f32; 4]> {
        let mesh = tessellate(viewer.model(), &viewer.look());
        let range = mesh.nodes[node(viewer, id)].clone();
        mesh.vertices[range]
            .iter()
            .map(|vertex| vertex.color)
            .collect()
    };
    // Input 0, so the output of an inverter is 1.
    assert!(colours(&viewer, "data_input").contains(&ZERO));
    assert!(colours(&viewer, "data_output").contains(&ONE));
    viewer.toggle(0);
    assert!(colours(&viewer, "data_input").contains(&ONE));
    assert!(colours(&viewer, "data_output").contains(&ZERO));
}

#[test]
fn the_camera_keeps_the_point_under_the_cursor_and_fits_the_circuit() {
    let mut viewer = viewer(ripple_carry_adder(4));
    for at in 0..viewer.model().nodes.len() {
        let [x, y] = point(&viewer, at);
        assert!(
            (0.0..=1200.0).contains(&x) && (0.0..=800.0).contains(&y),
            "{x} {y}"
        );
    }
    let cursor = [300.0, 200.0];
    let before = viewer.to_world(cursor);
    viewer.zoom_at(cursor, 2.5);
    let after = viewer.to_world(cursor);
    assert!((before[0] - after[0]).abs() < 0.01 && (before[1] - after[1]).abs() < 0.01);

    let held = point(&viewer, 0);
    viewer.pan([10.0, -20.0]);
    let moved = point(&viewer, 0);
    assert!((moved[0] - held[0] - 10.0).abs() < 0.01 && (moved[1] - held[1] + 20.0).abs() < 0.01);
}

#[test]
fn clicking_flips_an_input_shows_a_cone_and_selects() {
    let mut viewer = viewer(fixture("one_bit_full_adder"));
    let sum = node(&viewer, "sum_output");
    let carry = node(&viewer, "carry_output");
    let first = node(&viewer, "operand_a");

    assert!(viewer.click(point(&viewer, first)));
    assert_eq!(viewer.inputs(), [true, false, false]);

    viewer.click(point(&viewer, carry));
    let look = viewer.look();
    let cone = look.cone.as_ref().unwrap();
    assert!(cone.contains(&carry) && !cone.contains(&sum));
    // What is outside the cone fades.
    let mesh = tessellate(viewer.model(), &look);
    assert!(
        mesh.vertices[mesh.nodes[sum].clone()]
            .iter()
            .all(|v| v.color[3] < 0.5)
    );
    assert!(
        viewer.status().contains("carry_output"),
        "{}",
        viewer.status()
    );

    viewer.click([1.0, 1.0]);
    assert!(viewer.look().cone.is_none() && viewer.look().selected.is_none());
}

#[test]
fn a_signal_is_animated_level_by_level() {
    let mut viewer = viewer(ripple_carry_adder(1));
    let last = viewer
        .model()
        .nodes
        .iter()
        .map(|node| node.column)
        .max()
        .unwrap();
    viewer.animate();
    assert_eq!(viewer.look().shown, 0);
    let mut steps = 0;
    while viewer.tick() {
        steps += 1;
        assert!(steps <= last, "it never ends");
    }
    assert_eq!((steps, viewer.look().shown), (last, last));
}

#[test]
fn two_versions_are_shown_together_with_what_changed() {
    let before = fixture("one_bit_full_adder_redundant");
    let after = aonix::opt::optimize(&before).unwrap().circuit;
    let alone = layout(&before).nodes.len() + layout(&after).nodes.len();
    let mut viewer = Viewer::comparing(before, after);
    viewer.resize(1200.0, 800.0);
    viewer.fit();
    assert_eq!(viewer.model().nodes.len(), alone);
    assert!(!viewer.look().marked.is_empty());
    // Both versions take the same inputs.
    viewer.toggle(0);
    let look = viewer.look();
    let outputs: Vec<bool> = viewer
        .model()
        .nodes
        .iter()
        .zip(&look.values)
        .filter(|(node, _)| node.kind == NodeKind::Output)
        .map(|(_, &value)| value)
        .collect();
    assert_eq!(outputs[..outputs.len() / 2], outputs[outputs.len() / 2..]);
}

#[test]
fn a_path_lights_only_what_lies_between_an_input_and_an_output() {
    let mut viewer = viewer(fixture("one_bit_full_adder"));
    let [a, b, carry_in] = ["operand_a", "operand_b", "carry_input"].map(|id| node(&viewer, id));
    let [sum, carry] = ["sum_output", "carry_output"].map(|id| node(&viewer, id));
    let lit = |viewer: &Viewer| viewer.look().cone.unwrap();

    // Right click on an input: everything it can affect.
    assert!(viewer.mark_from(point(&viewer, carry_in)));
    let reached = lit(&viewer);
    assert!(reached.contains(&sum) && reached.contains(&carry) && !reached.contains(&a));

    // Then an output: only what lies between the two.
    viewer.click(point(&viewer, carry));
    let path = lit(&viewer);
    assert!(path.contains(&carry_in) && path.contains(&carry) && !path.contains(&sum));
    assert!(!path.contains(&b));
    assert!(viewer.status().contains("path carry_input -> carry_output"));
    assert_eq!(viewer.inputs(), [false; 3], "nothing was flipped");

    // The same right click takes the mark away, and the cone is left.
    viewer.mark_from(point(&viewer, carry_in));
    assert!(lit(&viewer).contains(&b));
}

#[test]
fn a_recorded_attempt_is_replayed_line_by_line() {
    let inverter = fixture("inverter");
    let gate = layout(&inverter).nodes[1].id.clone();
    let line = |text: String, accepted| (text, accepted);
    let steps = vec![
        line("signal data_output_internal".into(), true),
        line("xor g s data_input data_input".into(), false),
        line(format!("NOT {gate} data_output_internal data_input"), true),
        line("out data_output data_output_internal".into(), true),
        line("stop".into(), true),
    ];
    let mut viewer = Viewer::replaying(inverter, steps);
    viewer.resize(1200.0, 800.0);
    viewer.fit();
    let input = node(&viewer, "data_input");
    let inverted = node(&viewer, &gate);
    let output = node(&viewer, "data_output");
    let built = |viewer: &Viewer| {
        let lit = viewer.look().cone.unwrap();
        [input, inverted, output].map(|at| lit.contains(&at))
    };

    assert!(!viewer.step(false), "there is nothing before the start");
    assert_eq!(built(&viewer), [true, false, false]);
    for _ in 0..3 {
        assert!(viewer.step(true));
    }
    assert_eq!(built(&viewer), [true, true, false]);
    assert!(
        viewer.status().contains("step 3/5: NOT"),
        "{}",
        viewer.status()
    );
    assert!(viewer.step(true));
    assert_eq!(built(&viewer), [true, true, true]);
    assert!(viewer.step(true) && !viewer.step(true));
}
