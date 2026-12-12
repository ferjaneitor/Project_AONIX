//! A visual model and how to look at it, turned into coloured triangles. The
//! order is that of the layers of `docs/09`: edges, nodes, comparison,
//! selection; the panel is apart, in screen units.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::font;
use crate::model::{Node, NodeKind, VisualModel};

/// A corner of a triangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
}

// Okabe-Ito colours, told apart with the common kinds of colour blindness.
pub const BACKGROUND: [f32; 4] = [0.98, 0.98, 0.99, 1.0];
/// A signal or node that carries 1.
pub const ONE: [f32; 4] = [0.0, 0.447, 0.698, 1.0];
/// A signal or node that carries 0.
pub const ZERO: [f32; 4] = [0.75, 0.75, 0.78, 1.0];
const WIRE: [f32; 4] = [0.45, 0.45, 0.48, 1.0];
const OUTLINE: [f32; 4] = [0.15, 0.15, 0.17, 1.0];
const CRITICAL: [f32; 4] = [0.835, 0.369, 0.0, 1.0];
const REMOVED: [f32; 4] = [0.8, 0.475, 0.655, 1.0];
const ADDED: [f32; 4] = [0.0, 0.62, 0.451, 1.0];
const SELECTED: [f32; 4] = [0.902, 0.624, 0.0, 1.0];
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

const FADED: f32 = 0.12;
const DEAD: f32 = 0.3;

/// What became of a gate between two versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Removed,
    Added,
}

/// What of a model to show, and how.
#[derive(Debug, Clone, Default)]
pub struct Look {
    /// One value per node; empty if nothing is being simulated.
    pub values: Vec<bool>,
    /// Columns up to this one show their value.
    pub shown: usize,
    /// Nodes outside are faded.
    pub cone: Option<BTreeSet<usize>>,
    pub selected: Option<usize>,
    pub marked: BTreeMap<usize, Mark>,
    /// Whether names are drawn.
    pub labels: bool,
}

/// Triangles, three vertices each, and which of them belong to each node.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub nodes: Vec<Range<usize>>,
}

pub(crate) fn triangle(out: &mut Vec<Vertex>, corners: [[f32; 2]; 3], color: [f32; 4]) {
    out.extend(corners.map(|position| Vertex { position, color }));
}

pub(crate) fn rectangle(out: &mut Vec<Vertex>, from: [f32; 2], to: [f32; 2], color: [f32; 4]) {
    triangle(out, [from, [to[0], from[1]], to], color);
    triangle(out, [from, to, [from[0], to[1]]], color);
}

fn line(out: &mut Vec<Vertex>, from: [f32; 2], to: [f32; 2], thickness: f32, color: [f32; 4]) {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = (dx * dx + dy * dy).sqrt();
    if length == 0.0 {
        return;
    }
    let half = thickness / 2.0;
    let (nx, ny) = (-dy / length * half, dx / length * half);
    // Longer by half a width at each end, so that corners close.
    let (ex, ey) = (dx / length * half, dy / length * half);
    let a = [from[0] - ex + nx, from[1] - ey + ny];
    let b = [to[0] + ex + nx, to[1] + ey + ny];
    let c = [to[0] + ex - nx, to[1] + ey - ny];
    let d = [from[0] - ex - nx, from[1] - ey - ny];
    triangle(out, [a, b, c], color);
    triangle(out, [a, c, d], color);
}

/// A shape given by its left and right side at each height, filled and
/// outlined.
fn profile(
    out: &mut Vec<Vertex>,
    centre: [f32; 2],
    half_height: f32,
    sides: impl Fn(f32) -> (f32, f32),
    fill: [f32; 4],
    outline: [f32; 4],
    thickness: f32,
) {
    const SLICES: usize = 12;
    let at = |slice: usize| {
        let y = -half_height + 2.0 * half_height * slice as f32 / SLICES as f32;
        let (left, right) = sides(y);
        (
            [centre[0] + left, centre[1] + y],
            [centre[0] + right, centre[1] + y],
        )
    };
    for slice in 0..SLICES {
        let ((a, b), (d, c)) = (at(slice), at(slice + 1));
        triangle(out, [a, b, c], fill);
        triangle(out, [a, c, d], fill);
    }
    for slice in 0..SLICES {
        let ((a, b), (d, c)) = (at(slice), at(slice + 1));
        line(out, a, d, thickness, outline);
        line(out, b, c, thickness, outline);
    }
    for slice in [0, SLICES] {
        let (left, right) = at(slice);
        line(out, left, right, thickness, outline);
    }
}

fn circle(out: &mut Vec<Vertex>, centre: [f32; 2], radius: f32, color: [f32; 4]) {
    const SIDES: usize = 12;
    let at = |side: usize| {
        let angle = side as f32 / SIDES as f32 * std::f32::consts::TAU;
        [
            centre[0] + radius * angle.cos(),
            centre[1] + radius * angle.sin(),
        ]
    };
    for side in 0..SIDES {
        triangle(out, [centre, at(side), at(side + 1)], color);
    }
}

/// The classic symbol of the node, its fill and outline, and its name.
fn symbol(out: &mut Vec<Vertex>, node: &Node, fill: [f32; 4], outline: [f32; 4], labels: bool) {
    let centre = [node.x as f32, node.y as f32];
    let [x, y] = centre;
    let thickness = if outline == OUTLINE { 1.6 } else { 2.8 };
    match node.kind {
        NodeKind::And => {
            let sides = |dy: f32| (-22.0, 4.0 + (324.0 - dy * dy).max(0.0).sqrt());
            profile(out, centre, 18.0, sides, fill, outline, thickness);
            line(out, [x + 22.0, y], [x + 30.0, y], 1.4, outline);
        }
        NodeKind::Or => {
            // A concave back and two curves that meet in a point.
            let sides = |dy: f32| {
                let bulge = 1.0 - (dy / 18.0) * (dy / 18.0);
                (-26.0 + 12.0 * bulge, -26.0 + 50.0 * bulge)
            };
            profile(out, centre, 18.0, sides, fill, outline, thickness);
            line(out, [x + 24.0, y], [x + 30.0, y], 1.4, outline);
        }
        NodeKind::Not => {
            let sides = |dy: f32| (-20.0, 16.0 - 36.0 * dy.abs() / 16.0);
            profile(out, centre, 16.0, sides, fill, outline, thickness);
            circle(out, [x + 21.0, y], 5.0 + thickness / 2.0, outline);
            circle(out, [x + 21.0, y], 5.0 - thickness / 2.0, fill);
            line(out, [x - 30.0, y], [x - 20.0, y], 1.4, outline);
            line(out, [x + 26.0, y], [x + 30.0, y], 1.4, outline);
        }
        NodeKind::Input | NodeKind::Output => {
            profile(
                out,
                centre,
                12.0,
                |_| (-30.0, 30.0),
                fill,
                outline,
                thickness,
            );
        }
    }
    if matches!(node.kind, NodeKind::And | NodeKind::Or) {
        for pin in [-8.0, 8.0] {
            line(out, [x - 30.0, y + pin], [x - 21.0, y + pin], 1.4, outline);
        }
    }
    if !labels {
        return;
    }
    // Port names go inside their box, gate ids under the symbol; both shrink
    // to fit.
    let port = matches!(node.kind, NodeKind::Input | NodeKind::Output);
    let widest = if port { 56.0 } else { 130.0 };
    let pixel = (widest / font::width(&node.id, 1.0).max(1.0)).min(1.2);
    let top = if port {
        y - font::HEIGHT * pixel / 2.0
    } else {
        y + 22.0
    };
    let ink = if port && fill == ONE { WHITE } else { OUTLINE };
    let left = x - font::width(&node.id, pixel) / 2.0;
    font::text(out, &node.id, [left, top], pixel, ink);
}

fn fill_of(kind: NodeKind) -> [f32; 4] {
    match kind {
        NodeKind::And => [0.84, 0.91, 1.0, 1.0],
        NodeKind::Or => [1.0, 0.91, 0.78, 1.0],
        NodeKind::Not => [0.93, 0.86, 0.98, 1.0],
        NodeKind::Input => [0.87, 0.95, 0.90, 1.0],
        NodeKind::Output => [0.99, 0.89, 0.92, 1.0],
    }
}

fn fade(vertices: &mut [Vertex], alpha: f32) {
    for vertex in vertices {
        vertex.color[3] *= alpha;
    }
}

/// The triangles of the model, in world units.
pub fn tessellate(model: &VisualModel, look: &Look) -> Mesh {
    let mut out = Vec::new();
    let value = |at: usize| {
        (model.nodes[at].column <= look.shown)
            .then(|| look.values.get(at).copied())
            .flatten()
    };
    let inside = |at: usize| look.cone.as_ref().is_none_or(|cone| cone.contains(&at));

    for edge in &model.edges {
        let (from, to) = (&model.nodes[edge.from], &model.nodes[edge.to]);
        let critical = from.critical && to.critical;
        let (color, thickness) = match value(edge.from) {
            Some(true) => (ONE, 2.8),
            Some(false) => (ZERO, 1.6),
            None if critical => (CRITICAL, 2.6),
            None => (WIRE, 1.4),
        };
        let first = out.len();
        for pair in edge.path.windows(2) {
            let point = |(x, y): (f64, f64)| [x as f32, y as f32];
            line(&mut out, point(pair[0]), point(pair[1]), thickness, color);
        }
        if !(inside(edge.from) && inside(edge.to)) {
            fade(&mut out[first..], FADED);
        } else if to.dead {
            fade(&mut out[first..], DEAD);
        }
    }

    let mut nodes = Vec::with_capacity(model.nodes.len());
    for (at, node) in model.nodes.iter().enumerate() {
        let first = out.len();
        let fill = match value(at) {
            Some(true) => ONE,
            Some(false) => ZERO,
            None => fill_of(node.kind),
        };
        let outline = if node.critical { CRITICAL } else { OUTLINE };
        symbol(&mut out, node, fill, outline, look.labels);
        if !inside(at) {
            fade(&mut out[first..], FADED);
        } else if node.dead {
            fade(&mut out[first..], DEAD);
        }
        nodes.push(first..out.len());
    }

    // Comparison and selection are frames around the node, over everything.
    let frame = |out: &mut Vec<Vertex>, at: usize, grow: f32, color| {
        let node = &model.nodes[at];
        let (x, y) = (node.x as f32, node.y as f32);
        let (left, top) = (x - 30.0 - grow, y - 18.0 - grow);
        let (right, bottom) = (x + 30.0 + grow, y + 18.0 + grow);
        for (from, to) in [
            ([left, top], [right, top]),
            ([right, top], [right, bottom]),
            ([right, bottom], [left, bottom]),
            ([left, bottom], [left, top]),
        ] {
            line(out, from, to, 3.0, color);
        }
    };
    for (&at, mark) in &look.marked {
        let color = match mark {
            Mark::Removed => REMOVED,
            Mark::Added => ADDED,
        };
        frame(&mut out, at, 3.0, color);
    }
    if let Some(at) = look.selected {
        frame(&mut out, at, 7.0, SELECTED);
    }
    Mesh {
        vertices: out,
        nodes,
    }
}

/// A bar along the bottom with `text`, one line each, in screen units.
pub fn panel(text: &str, viewport: [f32; 2]) -> Vec<Vertex> {
    const PIXEL: f32 = 2.0;
    const LINE: f32 = 20.0;
    let lines: Vec<&str> = text.lines().collect();
    let top = viewport[1] - lines.len() as f32 * LINE - 10.0;
    let mut out = Vec::new();
    rectangle(&mut out, [0.0, top], viewport, [0.12, 0.12, 0.14, 0.92]);
    for (number, line) in lines.iter().enumerate() {
        let origin = [10.0, top + 7.0 + number as f32 * LINE];
        font::text(&mut out, line, origin, PIXEL, WHITE);
    }
    out
}
