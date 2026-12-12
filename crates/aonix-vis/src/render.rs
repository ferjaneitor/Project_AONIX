//! SVG drawings and the self-contained viewer page. The page computes nothing:
//! every value it shows was produced by the simulator.

use std::fmt::Write;

use aonix_core::circuit_model::Circuit;

use crate::model::{Node, NodeKind, VisualModel, gate_ids, layout, values};

/// Up to this many inputs every input vector is precomputed for the page.
const EVERY_ROW_INPUTS: usize = 10;

const STYLE: &str = "
body{margin:0;font:14px system-ui,sans-serif;background:#fbfbfd;color:#1d1d1f}
header{display:flex;flex-wrap:wrap;gap:10px;align-items:center;padding:10px 14px;border-bottom:1px solid #ddd}
h1{font-size:16px;margin:0 12px 0 0}
button{font:inherit;padding:3px 10px;border:1px solid #bbb;border-radius:6px;background:#fff;cursor:pointer}
button.one{background:#0b7a3b;color:#fff;border-color:#0b7a3b}
main{display:flex;gap:8px}
svg.circuit{width:100%;height:calc(100vh - 110px);cursor:grab;touch-action:none}
.node path,.node circle{fill:#fff;stroke:#333;stroke-width:1.6}
.node.and path{fill:#e3efff}.node.or path{fill:#fff0d9}.node.not path,.node.not circle{fill:#f0e3ff}
.node.input path{fill:#e6f6ea}.node.output path{fill:#fde8ea;cursor:pointer}
.node text{font-size:11px;text-anchor:middle;fill:#1d1d1f;pointer-events:none}
.edge{fill:none;stroke:#8a8a8f;stroke-width:1.4}
.critical path,.edge.critical{stroke:#d9480f;stroke-width:2.6}
.node.one path,.node.one circle{fill:#1f9d55}.edge.one{stroke:#1f9d55;stroke-width:2.6}
.node.zero path,.node.zero circle{fill:#e4e4e7}.edge.zero{stroke:#b4b4bb}
.dead{opacity:.3}.outside{opacity:.12}
.removed path,.removed circle{fill:#ffc9c9;stroke:#c92a2a}.added path,.added circle{fill:#b2f2bb;stroke:#2b8a3e}
#note{color:#666}
";

const SCRIPT: &str = r#"
const svg = document.querySelector('svg.circuit');
const nodes = [...svg.querySelectorAll('.node')];
const edges = [...svg.querySelectorAll('.edge')];
const bits = DATA.inputs.map(() => 0);
let cone = null, timer = null;
function row() { return DATA.rows[bits.join('')]; }
function paint(upTo) {
  const known = row();
  const shade = (element, index) => {
    element.classList.remove('one', 'zero');
    if (known && DATA.columns[index] <= upTo) element.classList.add(known[index] === '1' ? 'one' : 'zero');
  };
  nodes.forEach(node => shade(node, +node.dataset.node));
  edges.forEach(edge => shade(edge, +edge.dataset.from));
  document.getElementById('note').textContent = known ? '' : 'this input was not precomputed';
  const outputs = DATA.outputs.map(at => DATA.names[at] + '=' + (known ? known[at] : '?'));
  document.getElementById('outputs').textContent = outputs.join('  ');
}
const last = Math.max(...DATA.columns);
DATA.inputs.forEach((name, index) => {
  const button = document.createElement('button');
  const label = () => { button.textContent = name + '=' + bits[index]; button.classList.toggle('one', !!bits[index]); };
  button.onclick = () => { bits[index] ^= 1; label(); clearInterval(timer); paint(last); };
  label();
  document.getElementById('inputs').appendChild(button);
});
document.getElementById('animate').onclick = () => {
  let level = 0;
  clearInterval(timer);
  paint(level);
  timer = setInterval(() => { paint(++level); if (level >= last) clearInterval(timer); }, 350);
};
nodes.filter(node => node.classList.contains('output')).forEach(node => {
  node.onclick = () => {
    const at = +node.dataset.node;
    cone = cone === at ? null : at;
    const inside = cone === null ? null : new Set(DATA.cones[at]);
    nodes.forEach(n => n.classList.toggle('outside', !!inside && !inside.has(+n.dataset.node)));
    edges.forEach(e => e.classList.toggle('outside', !!inside && !(inside.has(+e.dataset.from) && inside.has(+e.dataset.to))));
  };
});
const whole = svg.getAttribute('viewBox').split(' ').map(Number);
let box = [...whole], drag = null;
const apply = () => svg.setAttribute('viewBox', box.join(' '));
const point = event => new DOMPoint(event.clientX, event.clientY).matrixTransform(svg.getScreenCTM().inverse());
svg.addEventListener('wheel', event => {
  event.preventDefault();
  const at = point(event), factor = event.deltaY > 0 ? 1.15 : 1 / 1.15;
  box = [at.x - (at.x - box[0]) * factor, at.y - (at.y - box[1]) * factor, box[2] * factor, box[3] * factor];
  apply();
}, { passive: false });
svg.addEventListener('pointerdown', event => { drag = point(event); });
window.addEventListener('pointerup', () => { drag = null; });
svg.addEventListener('pointermove', event => {
  if (!drag) return;
  const now = point(event);
  box[0] += drag.x - now.x; box[1] += drag.y - now.y;
  apply();
});
document.getElementById('fit').onclick = () => { box = [...whole]; apply(); };
paint(last);
"#;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The outline of each kind of node, centred, between x = -30 and 30.
fn shape(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::And => {
            "<path d=\"M-22,-18 L4,-18 A18,18 0 0 1 4,18 L-22,18 Z\"/><path d=\"M22,0 L30,0 M-30,-8 L-22,-8 M-30,8 L-22,8\"/>"
        }
        NodeKind::Or => {
            "<path d=\"M-26,-18 Q2,-18 24,0 Q2,18 -26,18 Q-14,0 -26,-18 Z\"/><path d=\"M24,0 L30,0 M-30,-8 L-21,-8 M-30,8 L-21,8\"/>"
        }
        NodeKind::Not => {
            "<path d=\"M-20,-16 L16,0 L-20,16 Z\"/><circle cx=\"21\" cy=\"0\" r=\"5\"/><path d=\"M26,0 L30,0 M-30,0 L-20,0\"/>"
        }
        NodeKind::Input | NodeKind::Output => "<path d=\"M-30,-12 h60 v24 h-60 Z\"/>",
    }
}

fn kind_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Input => "input",
        NodeKind::Output => "output",
        NodeKind::And => "and",
        NodeKind::Or => "or",
        NodeKind::Not => "not",
    }
}

fn draw(model: &VisualModel, mark: &dyn Fn(&Node) -> Option<&'static str>) -> String {
    let mut text = format!(
        "<svg class=\"circuit\" viewBox=\"0 0 {} {}\" preserveAspectRatio=\"xMidYMid meet\">",
        model.width, model.height
    );
    for edge in &model.edges {
        let on_path = model.nodes[edge.from].critical && model.nodes[edge.to].critical;
        let mut path = String::new();
        for (at, (x, y)) in edge.path.iter().enumerate() {
            let command = if at == 0 { 'M' } else { 'L' };
            let _ = write!(path, "{command}{x},{y} ");
        }
        let _ = write!(
            text,
            "<path class=\"edge{}\" data-from=\"{}\" data-to=\"{}\" d=\"{}\"><title>{}</title></path>",
            if on_path { " critical" } else { "" },
            edge.from,
            edge.to,
            path.trim_end(),
            escape(&edge.signal)
        );
    }
    for (at, node) in model.nodes.iter().enumerate() {
        let mut classes = kind_name(node.kind).to_string();
        for (set, class) in [(node.critical, "critical"), (node.dead, "dead")] {
            if set {
                classes.push(' ');
                classes.push_str(class);
            }
        }
        if let Some(class) = mark(node) {
            classes.push(' ');
            classes.push_str(class);
        }
        // Port names go inside their box, gate ids under the symbol.
        let label = match node.kind {
            NodeKind::Input | NodeKind::Output => 4,
            _ => 30,
        };
        let _ = write!(
            text,
            "<g class=\"node {classes}\" data-node=\"{at}\" transform=\"translate({},{})\">{}<text y=\"{label}\">{}</text><title>{} ({})</title></g>",
            node.x,
            node.y,
            shape(node.kind),
            escape(&node.id),
            escape(&node.id),
            kind_name(node.kind)
        );
    }
    text.push_str("</svg>");
    text
}

/// The drawing of a model.
pub fn svg(model: &VisualModel) -> String {
    draw(model, &|_| None)
}

/// The input vectors the page precomputes: all of them for narrow circuits,
/// else all-zero, all-one and each single bit set or cleared.
pub fn shown_inputs(width: usize) -> Vec<Vec<bool>> {
    if width <= EVERY_ROW_INPUTS {
        return (0..1usize << width)
            .map(|row| (0..width).map(|bit| (row >> bit) & 1 == 1).collect())
            .collect();
    }
    let mut rows = vec![vec![false; width], vec![true; width]];
    for (base, flipped) in [(false, true), (true, false)] {
        rows.extend((0..width).map(|at| {
            let mut row = vec![base; width];
            row[at] = flipped;
            row
        }));
    }
    rows
}

fn bits(values: &[bool]) -> String {
    values
        .iter()
        .map(|&bit| if bit { '1' } else { '0' })
        .collect()
}

/// What the script needs, as a JavaScript literal. Names are snake_case.
fn data(circuit: &Circuit, model: &VisualModel) -> String {
    let quoted = |names: &mut dyn Iterator<Item = &str>| {
        names
            .map(|name| format!("\"{name}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let numbers = |values: &mut dyn Iterator<Item = usize>| {
        values
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    let outputs: Vec<usize> = (0..model.nodes.len())
        .filter(|&at| model.nodes[at].kind == NodeKind::Output)
        .collect();
    let cones: Vec<String> = outputs
        .iter()
        .map(|&at| {
            let cone = model.cone(&model.nodes[at].id);
            format!("\"{at}\":[{}]", numbers(&mut cone.into_iter()))
        })
        .collect();
    let rows: Vec<String> = shown_inputs(circuit.input_count())
        .iter()
        .map(|input| format!("\"{}\":\"{}\"", bits(input), bits(&values(circuit, input))))
        .collect();
    let inputs = circuit.inputs_in_order().iter();
    format!(
        "{{inputs:[{}],names:[{}],columns:[{}],outputs:[{}],cones:{{{}}},rows:{{{}}}}}",
        quoted(&mut inputs.map(|port| port.identifier.as_str())),
        quoted(&mut model.nodes.iter().map(|node| node.id.as_str())),
        numbers(&mut model.nodes.iter().map(|node| node.column)),
        numbers(&mut outputs.iter().copied()),
        cones.join(","),
        rows.join(",")
    )
}

fn document(title: &str, body: &str) -> String {
    let title = escape(title);
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{title}</title>\
         <style>{STYLE}</style></head><body>\n{body}\n</body></html>\n"
    )
}

/// The interactive viewer of one circuit.
pub fn page(title: &str, circuit: &Circuit) -> String {
    let model = layout(circuit);
    let body = format!(
        "<header><h1>{}</h1><span id=\"inputs\"></span><strong id=\"outputs\"></strong>\
         <button id=\"animate\">Animate</button><button id=\"fit\">Fit</button>\
         <span id=\"note\"></span><small>click an input to flip it, an output to see its cone; wheel zooms, drag pans</small></header>\n\
         <main>{}</main>\n<script>const DATA = {};{SCRIPT}</script>",
        escape(title),
        svg(&model),
        data(circuit, &model)
    );
    document(title, &body)
}

/// Two versions side by side, with the gates only one of them has marked.
pub fn comparison_page(title: &str, old: &Circuit, new: &Circuit) -> String {
    let (before, after) = (gate_ids(old), gate_ids(new));
    let is_gate = |node: &Node| !matches!(node.kind, NodeKind::Input | NodeKind::Output);
    let left = draw(&layout(old), &|node| {
        (is_gate(node) && !after.contains(&node.id)).then_some("removed")
    });
    let right = draw(&layout(new), &|node| {
        (is_gate(node) && !before.contains(&node.id)).then_some("added")
    });
    let body = format!(
        "<header><h1>{}</h1><span>left: {} gates, removed in red &middot; right: {} gates, new in green</span></header>\n\
         <main>{left}{right}</main>",
        escape(title),
        old.gate_count(),
        new.gate_count()
    );
    document(title, &body)
}
