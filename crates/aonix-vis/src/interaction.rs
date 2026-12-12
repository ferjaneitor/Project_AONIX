//! What the window does with the mouse and the keyboard, without the window.
//! Nothing here changes a circuit (`docs/09` §"Interacciones").

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use aonix_core::circuit_model::Circuit;

use crate::model::{NodeKind, VisualModel, gate_ids, layout, values};
use crate::scene::{Look, Mark};

/// Below this zoom the names would be noise.
const LABEL_ZOOM: f32 = 0.45;
/// Space between the two versions of a comparison, in world units.
const BETWEEN: f64 = 160.0;

/// A recorded attempt, stepped through over the circuit it ended with.
struct Replay {
    /// Each line typed, and whether it was accepted.
    steps: Vec<(String, bool)>,
    /// How many of them have happened.
    at: usize,
}

pub struct Viewer {
    /// One circuit, or the two versions being compared.
    circuits: Vec<Circuit>,
    model: VisualModel,
    /// The nodes of each circuit within the model.
    parts: Vec<Range<usize>>,
    marked: BTreeMap<usize, Mark>,
    viewport: [f32; 2],
    /// World point at the centre of the window.
    centre: [f32; 2],
    zoom: f32,
    inputs: Vec<bool>,
    shown: usize,
    animating: bool,
    cone: Option<usize>,
    /// The input paths are traced from.
    origin: Option<usize>,
    selected: Option<usize>,
    replay: Option<Replay>,
}

impl Viewer {
    pub fn new(circuit: Circuit) -> Self {
        let model = layout(&circuit);
        Self::over(vec![circuit], vec![model])
    }

    /// Two versions side by side, the gates only one of them has marked. Both
    /// take the same inputs, by position.
    pub fn comparing(old: Circuit, new: Circuit) -> Self {
        let (before, after) = (gate_ids(&old), gate_ids(&new));
        let models = vec![layout(&old), layout(&new)];
        let mut viewer = Self::over(vec![old, new], models);
        for (part, (others, mark)) in [(after, Mark::Removed), (before, Mark::Added)]
            .into_iter()
            .enumerate()
        {
            for at in viewer.parts[part].clone() {
                let node = &viewer.model.nodes[at];
                let gate = !matches!(node.kind, NodeKind::Input | NodeKind::Output);
                if gate && !others.contains(&node.id) {
                    viewer.marked.insert(at, mark);
                }
            }
        }
        viewer
    }

    /// The attempt that ended in `circuit`, starting with nothing built: each
    /// gate and output appears with the line that made it.
    pub fn replaying(circuit: Circuit, steps: Vec<(String, bool)>) -> Self {
        let mut viewer = Self::new(circuit);
        viewer.replay = Some(Replay { steps, at: 0 });
        viewer
    }

    /// One line forwards or backwards; false at either end.
    pub fn step(&mut self, forwards: bool) -> bool {
        let Some(replay) = &mut self.replay else {
            return false;
        };
        let next = if forwards {
            (replay.at < replay.steps.len()).then(|| replay.at + 1)
        } else {
            replay.at.checked_sub(1)
        };
        replay.at = next.unwrap_or(replay.at);
        next.is_some()
    }

    fn over(circuits: Vec<Circuit>, models: Vec<VisualModel>) -> Self {
        let mut all = VisualModel {
            nodes: Vec::new(),
            edges: Vec::new(),
            width: 0.0,
            height: 0.0,
        };
        let mut parts = Vec::new();
        for model in models {
            let first = all.nodes.len();
            let shift = if first == 0 { 0.0 } else { all.width + BETWEEN };
            all.nodes.extend(model.nodes.into_iter().map(|mut node| {
                node.x += shift;
                node
            }));
            all.edges.extend(model.edges.into_iter().map(|mut edge| {
                edge.from += first;
                edge.to += first;
                edge.path.iter_mut().for_each(|point| point.0 += shift);
                edge
            }));
            all.width = shift + model.width;
            all.height = all.height.max(model.height);
            parts.push(first..all.nodes.len());
        }
        let inputs = circuits.iter().map(Circuit::input_count).max().unwrap_or(0);
        let shown = all.nodes.iter().map(|node| node.column).max().unwrap_or(0);
        Self {
            circuits,
            model: all,
            parts,
            marked: BTreeMap::new(),
            viewport: [800.0, 600.0],
            centre: [0.0, 0.0],
            zoom: 1.0,
            inputs: vec![false; inputs],
            shown,
            animating: false,
            cone: None,
            origin: None,
            selected: None,
            replay: None,
        }
    }

    pub fn model(&self) -> &VisualModel {
        &self.model
    }

    pub fn inputs(&self) -> &[bool] {
        &self.inputs
    }

    pub fn viewport(&self) -> [f32; 2] {
        self.viewport
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Whether the zoom is close enough for names.
    pub fn labels(&self) -> bool {
        self.zoom >= LABEL_ZOOM
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.viewport = [width.max(1.0), height.max(1.0)];
    }

    /// Shows the whole circuit.
    pub fn fit(&mut self) {
        let (width, height) = (self.model.width as f32, self.model.height as f32);
        self.centre = [width / 2.0, height / 2.0];
        // Room for the panel at the bottom.
        let usable = [self.viewport[0], (self.viewport[1] - 70.0).max(1.0)];
        self.zoom = (usable[0] / width.max(1.0))
            .min(usable[1] / height.max(1.0))
            .clamp(0.01, 4.0);
    }

    pub fn to_screen(&self, world: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| (world[axis] - self.centre[axis]) * self.zoom + self.viewport[axis] / 2.0)
    }

    pub fn to_world(&self, screen: [f32; 2]) -> [f32; 2] {
        [0, 1]
            .map(|axis| (screen[axis] - self.viewport[axis] / 2.0) / self.zoom + self.centre[axis])
    }

    /// Scale and offset that take a world point to clip space, `y` upwards.
    pub fn transform(&self) -> [f32; 4] {
        let scale = [
            2.0 * self.zoom / self.viewport[0],
            -2.0 * self.zoom / self.viewport[1],
        ];
        [
            scale[0],
            scale[1],
            -self.centre[0] * scale[0],
            -self.centre[1] * scale[1],
        ]
    }

    /// Moves the drawing by `delta` screen units.
    pub fn pan(&mut self, delta: [f32; 2]) {
        for (centre, moved) in self.centre.iter_mut().zip(delta) {
            *centre -= moved / self.zoom;
        }
    }

    /// Zooms by `factor`, leaving what is under `point` where it is.
    pub fn zoom_at(&mut self, point: [f32; 2], factor: f32) {
        let held = self.to_world(point);
        self.zoom = (self.zoom * factor).clamp(0.01, 20.0);
        let now = self.to_world(point);
        for axis in [0, 1] {
            self.centre[axis] += held[axis] - now[axis];
        }
    }

    /// The node under a screen point.
    pub fn hit(&self, point: [f32; 2]) -> Option<usize> {
        let [x, y] = self.to_world(point);
        self.model
            .nodes
            .iter()
            .position(|node| (x - node.x as f32).abs() <= 30.0 && (y - node.y as f32).abs() <= 18.0)
    }

    /// Which input vector position an input node is.
    fn input_of(&self, at: usize) -> Option<usize> {
        (self.model.nodes[at].kind == NodeKind::Input).then(|| {
            let part = self.parts.iter().find(|part| part.contains(&at));
            at - part.expect("every node is in a part").start
        })
    }

    /// Traces from the input there, or stops doing it: what it can reach, and
    /// with an output cone shown, only the paths between the two.
    pub fn mark_from(&mut self, point: [f32; 2]) -> bool {
        let before = self.origin;
        let at = self.hit(point).filter(|&at| self.input_of(at).is_some());
        self.origin = if at == before { None } else { at };
        self.origin != before
    }

    /// Selects what is there; an input also flips and an output shows its cone.
    pub fn click(&mut self, point: [f32; 2]) -> bool {
        let before = (self.selected, self.cone, self.origin);
        let Some(at) = self.hit(point) else {
            (self.selected, self.cone, self.origin) = (None, None, None);
            return before != (None, None, None);
        };
        self.selected = Some(at);
        if let Some(input) = self.input_of(at) {
            return self.toggle(input);
        }
        if self.model.nodes[at].kind == NodeKind::Output {
            self.cone = if self.cone == Some(at) {
                None
            } else {
                Some(at)
            };
        }
        true
    }

    /// Flips input number `input`; false if there is no such input.
    pub fn toggle(&mut self, input: usize) -> bool {
        let Some(bit) = self.inputs.get_mut(input) else {
            return false;
        };
        *bit = !*bit;
        true
    }

    /// Sets the whole input vector; false if it has another length.
    pub fn set_inputs(&mut self, inputs: &[bool]) -> bool {
        let fits = inputs.len() == self.inputs.len();
        if fits {
            self.inputs.copy_from_slice(inputs);
        }
        fits
    }

    /// Starts showing the values column by column.
    pub fn animate(&mut self) {
        (self.shown, self.animating) = (0, true);
    }

    pub fn animating(&self) -> bool {
        self.animating
    }

    /// One more column; false once there is nothing left to show.
    pub fn tick(&mut self) -> bool {
        let last = self.model.nodes.iter().map(|node| node.column).max();
        if !self.animating || self.shown >= last.unwrap_or(0) {
            self.animating = false;
            return false;
        }
        self.shown += 1;
        true
    }

    /// The nodes that node `at` feeds, itself included.
    fn reached_from(&self, at: usize) -> BTreeSet<usize> {
        let mut pending = vec![at];
        let mut reached = BTreeSet::new();
        while let Some(node) = pending.pop() {
            if reached.insert(node) {
                let fed = self.model.edges.iter().filter(|edge| edge.from == node);
                pending.extend(fed.map(|edge| edge.to));
            }
        }
        reached
    }

    /// The nodes that exist after the lines replayed so far.
    fn built(&self, replay: &Replay) -> BTreeSet<usize> {
        let mut names = BTreeSet::new();
        for (line, accepted) in &replay.steps[..replay.at] {
            let mut words = line.split_whitespace();
            let verb = words.next().unwrap_or_default().to_ascii_lowercase();
            let Some(name) = words.next().filter(|_| *accepted) else {
                continue;
            };
            match verb.as_str() {
                "and" | "or" | "not" | "out" => names.insert(name),
                "del-gate" => names.remove(name),
                _ => false,
            };
        }
        (0..self.model.nodes.len())
            .filter(|&at| {
                let node = &self.model.nodes[at];
                node.kind == NodeKind::Input || names.contains(node.id.as_str())
            })
            .collect()
    }

    /// What is lit: all the restrictions there are, at once.
    fn lit(&self) -> Option<BTreeSet<usize>> {
        [
            self.cone
                .map(|at| self.model.cone_of(at).into_iter().collect()),
            self.origin.map(|at| self.reached_from(at)),
            self.replay.as_ref().map(|replay| self.built(replay)),
        ]
        .into_iter()
        .flatten()
        .reduce(|all: BTreeSet<usize>, one| all.intersection(&one).copied().collect())
    }

    fn values(&self) -> Vec<bool> {
        self.circuits
            .iter()
            .flat_map(|circuit| values(circuit, &self.inputs[..circuit.input_count()]))
            .collect()
    }

    pub fn look(&self) -> Look {
        Look {
            values: self.values(),
            shown: self.shown,
            cone: self.lit(),
            selected: self.selected,
            marked: self.marked.clone(),
            labels: self.labels(),
        }
    }

    /// The lines of the panel: the vector being simulated and the selection.
    pub fn status(&self) -> String {
        let values = self.values();
        let listed = |kind| {
            // The first circuit speaks for both versions.
            self.parts[0]
                .clone()
                .filter(|&at| self.model.nodes[at].kind == kind)
                .map(|at| format!("{}={}", self.model.nodes[at].id, u8::from(values[at])))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut text = format!("{} | {}", listed(NodeKind::Input), listed(NodeKind::Output));
        match self.selected {
            Some(at) => {
                let node = &self.model.nodes[at];
                let kind = format!("{:?}", node.kind).to_lowercase();
                text.push_str(&format!(
                    "\n{} ({kind}) = {}, column {}{}{}",
                    node.id,
                    u8::from(values[at]),
                    node.column,
                    if node.critical { ", critical path" } else { "" },
                    if node.dead { ", unused" } else { "" }
                ));
            }
            None => text.push_str("\nclick a node | wheel zoom | drag pan | f fit | space animate"),
        }
        if let Some(from) = self.origin {
            let name = &self.model.nodes[from].id;
            match self.cone {
                Some(to) => {
                    let gates = self.lit().unwrap_or_default().into_iter().filter(|&at| {
                        let kind = self.model.nodes[at].kind;
                        !matches!(kind, NodeKind::Input | NodeKind::Output)
                    });
                    let to = &self.model.nodes[to].id;
                    text.push_str(&format!("\npath {name} -> {to}: {} gate(s)", gates.count()));
                }
                None => text.push_str(&format!(
                    "\nfrom {name}: click an output for the paths to it"
                )),
            }
        }
        if let Some(replay) = &self.replay {
            let line = match replay.at.checked_sub(1).map(|at| &replay.steps[at]) {
                Some((line, true)) => line.clone(),
                Some((line, false)) => format!("{line} (refused)"),
                None => "left and right arrows".to_string(),
            };
            text.push_str(&format!(
                "\nstep {}/{}: {line}",
                replay.at,
                replay.steps.len()
            ));
        }
        text
    }
}
