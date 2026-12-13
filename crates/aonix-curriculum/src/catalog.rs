//! Levels and tasks, read from the TOML files in `catalog/`
//! (`docs/subsistemas/curriculo/20-catalogo-tareas-0-5.md`).

use std::collections::{BTreeMap, BTreeSet};

use aonix_core::circuit_model::{
    Circuit, GroupIdentifier, Port, PortIdentifier, PortRole, SemanticGroup,
    SemanticGroupIdentifier, SemanticGroupKind, SemanticGroupMember, SemanticTag, SignalIdentifier,
};
use aonix_core::format::aoncir;
use aonix_verify::{Limits, MachineStep, Problem, ReferenceFunction, Specification, TruthTable};
use serde::Deserialize;

use crate::{machine, problems, reference};

/// A catalog file that cannot be used. Loading is all or nothing.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct CatalogError(pub String);

pub struct Catalog {
    pub levels: Vec<Level>,
}

pub struct Level {
    pub id: u8,
    pub name: String,
    pub version: String,
    /// Tasks that must be mastered to pass the level.
    pub required: usize,
    pub max_invalid_percent: Option<u64>,
    /// Gates a solution may use, as a percentage of the best known.
    pub gate_factor_percent: Option<usize>,
    /// Solutions that must share a signal between two outputs.
    pub sharing_required: usize,
    pub tasks: Vec<Task>,
    reference: Option<&'static ReferenceFiles>,
}

/// The files of a human reference computer, compiled in
/// (`crates/aonix-curriculum/reference/`, written by `aonix-reference`).
struct ReferenceFiles {
    computer: &'static str,
    programs: &'static [(&'static str, &'static [u8])],
}

static REFERENCES: [(u8, ReferenceFiles); 1] = [(
    13,
    ReferenceFiles {
        computer: include_str!("../reference/level-13/computer.aoncir"),
        programs: &[
            (
                "eco",
                include_bytes!("../reference/level-13/programs/eco.bin"),
            ),
            (
                "suma",
                include_bytes!("../reference/level-13/programs/suma.bin"),
            ),
            (
                "maximo",
                include_bytes!("../reference/level-13/programs/maximo.bin"),
            ),
        ],
    },
)];

/// A computer made by people, and its programs: what an agent is compared
/// with. Never shown to an agent.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    pub computer: aoncir::CircuitDocument,
    /// By problem id.
    pub programs: BTreeMap<String, Vec<u8>>,
}

impl Level {
    /// The reference computer of this level, if it has one. Read on each
    /// call: it is large and seldom needed.
    pub fn reference(&self) -> Option<Reference> {
        let files = self.reference?;
        let computer = aoncir::parse_document(files.computer)
            .expect("the saved reference is checked by aonix-reference");
        let programs = files
            .programs
            .iter()
            .map(|&(id, bytes)| (id.to_string(), bytes.to_vec()))
            .collect();
        Some(Reference { computer, programs })
    }
}

pub struct Task {
    pub id: String,
    pub name: String,
    pub kind: TaskKind,
}

pub enum TaskKind {
    Build(Box<BuildTask>),
    Quiz(QuizKind),
    /// A problem the whole computer of the agent solves (level 13 on).
    Computer(Box<ComputerTask>),
}

/// Most bytes of a program, on every computer problem for now.
pub const PROGRAM_BYTES: usize = 1024;
/// Most gates of a computer, by cost of simulation: the reference with 256
/// bytes of memory has 18 320 and runs at some 300 000 units a second; with
/// 1 KiB, 70 464 gates and 50 000 (`docs/subsistemas/computadora/interno.md`).
pub const GATES: usize = 20_000;

/// A problem of the computer levels (`docs/proyecto/diseno-computadora.md` §8).
pub struct ComputerTask {
    pub problem: Problem,
    /// What goes in and what must come out, in words.
    pub goal: String,
    pub time_weight: f64,
    pub energy_weight: f64,
    pub limits: Limits,
}

/// A circuit to construct: its interface and the table it must compute.
pub struct BuildTask {
    pub inputs: Vec<Port>,
    pub outputs: Vec<Port>,
    pub groups: Vec<SemanticGroup>,
    pub spec: TaskSpec,
    /// The definition in words, for tasks too wide to show as a table.
    pub goal: Option<String>,
    pub best_gates: usize,
}

pub enum TaskSpec {
    Table(TruthTable),
    Reference(fn(&[bool]) -> Vec<bool>),
    /// A sequential task: feedback wires and the machine it must behave as.
    Sequential {
        wires: Vec<(String, String)>,
        /// Leading outputs the machine says something about.
        observed: usize,
        machine: MachineStep,
    },
}

impl BuildTask {
    /// What the outputs must be for `input`, in a combinational task.
    ///
    /// # Panics
    ///
    /// If `input` does not hold one value per input port, or the task is
    /// sequential.
    pub fn expected(&self, input: &[bool]) -> Vec<bool> {
        match &self.spec {
            TaskSpec::Table(table) => table
                .expected(input)
                .cloned()
                .expect("a catalog table is complete"),
            TaskSpec::Reference(function) => function(input),
            TaskSpec::Sequential { .. } => panic!("a sequential task has no table"),
        }
    }

    /// The same, for the combinational verifier; `None` for a sequential task.
    pub fn specification(&self) -> Option<Specification> {
        match &self.spec {
            TaskSpec::Table(table) => Some(Specification::TruthTable(table.clone())),
            TaskSpec::Reference(function) => Some(Specification::ReferenceFunction(
                ReferenceFunction::new(self.inputs.len(), self.outputs.len(), *function),
            )),
            TaskSpec::Sequential { .. } => None,
        }
    }
}

/// A level-0 task. Each circuit comes with the `.aoncir` text the player reads.
pub enum QuizKind {
    GateTypes,
    TruthTable(Vec<(String, Circuit)>),
    Simulate(String, Circuit),
    SignalTypes(Vec<(String, Circuit)>),
}

const LEVELS: [&str; 14] = [
    include_str!("../catalog/level-0.toml"),
    include_str!("../catalog/level-1.toml"),
    include_str!("../catalog/level-2.toml"),
    include_str!("../catalog/level-3.toml"),
    include_str!("../catalog/level-4.toml"),
    include_str!("../catalog/level-5.toml"),
    include_str!("../catalog/level-6.toml"),
    include_str!("../catalog/level-7.toml"),
    include_str!("../catalog/level-8.toml"),
    include_str!("../catalog/level-9.toml"),
    include_str!("../catalog/level-10.toml"),
    include_str!("../catalog/level-11.toml"),
    include_str!("../catalog/level-12.toml"),
    include_str!("../catalog/level-13.toml"),
];

const DIDACTIC: [(&str, &str); 6] = [
    (
        "inverter",
        include_str!("../catalog/didactic/inverter.aoncir"),
    ),
    (
        "two_input_and",
        include_str!("../catalog/didactic/two_input_and.aoncir"),
    ),
    (
        "two_input_or",
        include_str!("../catalog/didactic/two_input_or.aoncir"),
    ),
    (
        "two_pairs",
        include_str!("../catalog/didactic/two_pairs.aoncir"),
    ),
    (
        "neither_but_c",
        include_str!("../catalog/didactic/neither_but_c.aoncir"),
    ),
    (
        "allowed",
        include_str!("../catalog/didactic/allowed.aoncir"),
    ),
];

impl Catalog {
    /// The catalog compiled into the program.
    ///
    /// # Errors
    ///
    /// Only if a file of the crate is wrong, which the tests rule out.
    pub fn builtin() -> Result<Self, CatalogError> {
        let mut levels = LEVELS
            .iter()
            .map(|text| parse_level(text))
            .collect::<Result<Vec<_>, _>>()?;
        for (id, files) in &REFERENCES {
            levels[usize::from(*id)].reference = Some(files);
        }
        let mut ids = BTreeSet::new();
        for (number, level) in levels.iter().enumerate() {
            if usize::from(level.id) != number {
                return Err(CatalogError(format!("level {} is out of order", level.id)));
            }
            if let Some(task) = level.tasks.iter().find(|task| !ids.insert(&task.id)) {
                return Err(CatalogError(format!("task {} appears twice", task.id)));
            }
        }
        Ok(Self { levels })
    }

    pub fn find(&self, id: &str) -> Option<(&Level, &Task)> {
        self.levels.iter().find_map(|level| {
            let task = level.tasks.iter().find(|task| task.id == id)?;
            Some((level, task))
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LevelFile {
    level: Header,
    #[serde(default)]
    task: Vec<TaskFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    id: u8,
    name: String,
    version: String,
    required: usize,
    max_invalid_percent: Option<u64>,
    gate_factor_percent: Option<usize>,
    #[serde(default)]
    sharing_required: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskFile {
    id: String,
    name: String,
    quiz: Option<String>,
    #[serde(default)]
    circuits: Vec<String>,
    #[serde(default)]
    inputs: Vec<PortFile>,
    #[serde(default)]
    outputs: Vec<PortFile>,
    #[serde(default)]
    groups: Vec<GroupFile>,
    truth: Option<BTreeMap<String, String>>,
    reference: Option<String>,
    width: Option<usize>,
    goal: Option<String>,
    machine: Option<String>,
    #[serde(default)]
    feedback: Vec<(String, String)>,
    best_gates: Option<usize>,
    computer: Option<String>,
    time_weight: Option<f64>,
    energy_weight: Option<f64>,
    run_ticks: Option<u64>,
    boot_ticks: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PortFile {
    name: String,
    tag: Option<String>,
    group: Option<String>,
    bit: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupFile {
    id: String,
    kind: String,
}

/// Reads one level file.
///
/// # Errors
///
/// An unknown field, a repeated task, a malformed name or a truth table that
/// does not cover exactly the outputs and every input combination.
pub fn parse_level(text: &str) -> Result<Level, CatalogError> {
    let file: LevelFile = toml::from_str(text).map_err(|error| CatalogError(error.to_string()))?;
    let mut ids = BTreeSet::new();
    let mut tasks = Vec::with_capacity(file.task.len());
    for task in file.task {
        if !ids.insert(task.id.clone()) {
            return Err(CatalogError(format!("task {} appears twice", task.id)));
        }
        tasks.push(parse_task(task)?);
    }
    let header = file.level;
    Ok(Level {
        id: header.id,
        name: header.name,
        version: header.version,
        required: header.required,
        max_invalid_percent: header.max_invalid_percent,
        gate_factor_percent: header.gate_factor_percent,
        sharing_required: header.sharing_required,
        tasks,
        reference: None,
    })
}

fn parse_task(file: TaskFile) -> Result<Task, CatalogError> {
    let fail = |detail: &str| CatalogError(format!("task {}: {detail}", file.id));
    // The id names files in memory and in the progress record.
    SignalIdentifier::new(file.id.clone()).map_err(|_| fail("the id is not snake_case"))?;
    let kind = match &file.quiz {
        None if file.computer.is_some() => TaskKind::Computer(Box::new(
            parse_computer(&file).map_err(|error| fail(&error.0))?,
        )),
        Some(quiz) => {
            if !file.inputs.is_empty()
                || !file.outputs.is_empty()
                || file.truth.is_some()
                || file.reference.is_some()
                || file.machine.is_some()
            {
                return Err(fail("a quiz has no interface or table"));
            }
            TaskKind::Quiz(parse_quiz(quiz, &file.circuits).map_err(|error| fail(&error.0))?)
        }
        None => {
            if !file.circuits.is_empty() {
                return Err(fail("only a quiz shows circuits"));
            }
            TaskKind::Build(Box::new(
                parse_build(&file).map_err(|error| fail(&error.0))?,
            ))
        }
    };
    Ok(Task {
        id: file.id,
        name: file.name,
        kind,
    })
}

fn parse_computer(file: &TaskFile) -> Result<ComputerTask, CatalogError> {
    let wrong = |detail: &str| CatalogError(detail.to_string());
    if !file.inputs.is_empty()
        || !file.outputs.is_empty()
        || file.truth.is_some()
        || file.reference.is_some()
        || file.machine.is_some()
        || file.best_gates.is_some()
        || !file.circuits.is_empty()
    {
        return Err(wrong("a computer problem has no ports, table or best size"));
    }
    let name = file.computer.as_deref().unwrap_or_default();
    let problem = problems::lookup(name).ok_or_else(|| wrong("unknown computer problem"))?;
    let (Some(goal), Some(time_weight), Some(energy_weight), Some(run_ticks), Some(boot_ticks)) = (
        file.goal.clone(),
        file.time_weight,
        file.energy_weight,
        file.run_ticks,
        file.boot_ticks,
    ) else {
        return Err(wrong(
            "a computer problem needs goal, time_weight, energy_weight, run_ticks and boot_ticks",
        ));
    };
    let weights_fit = time_weight >= 0.0
        && energy_weight >= 0.0
        && (time_weight + energy_weight - 1.0).abs() < 1e-9;
    if !weights_fit {
        return Err(wrong("the weights are not two shares of 1"));
    }
    Ok(ComputerTask {
        problem,
        goal,
        time_weight,
        energy_weight,
        limits: Limits {
            boot_ticks,
            run_ticks,
            program_bytes: PROGRAM_BYTES,
            gates: GATES,
        },
    })
}

fn parse_build(file: &TaskFile) -> Result<BuildTask, CatalogError> {
    let wrong = |detail: &str| CatalogError(detail.to_string());
    let port = |port: &PortFile, role| -> Result<Port, CatalogError> {
        let convert =
            |error: aonix_core::circuit_model::AonixError| CatalogError(error.to_string());
        Ok(Port::new(
            PortIdentifier::new(port.name.clone()).map_err(convert)?,
            role,
            port.tag
                .as_deref()
                .map(SemanticTag::from_canonical_name)
                .transpose()
                .map_err(convert)?,
            port.group
                .clone()
                .map(GroupIdentifier::new)
                .transpose()
                .map_err(convert)?,
            port.bit,
        ))
    };
    let inputs = file
        .inputs
        .iter()
        .map(|file| port(file, PortRole::Input))
        .collect::<Result<Vec<_>, _>>()?;
    let outputs = file
        .outputs
        .iter()
        .map(|file| port(file, PortRole::Output))
        .collect::<Result<Vec<_>, _>>()?;

    let mut groups = Vec::new();
    for group in &file.groups {
        let members = file
            .inputs
            .iter()
            .chain(&file.outputs)
            .filter(|port| port.group.as_ref() == Some(&group.id))
            .map(|port| SemanticGroupMember::new(port.name.clone()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| CatalogError(error.to_string()))?;
        groups.push(SemanticGroup::new(
            SemanticGroupIdentifier::new(group.id.clone())
                .map_err(|error| CatalogError(error.to_string()))?,
            SemanticGroupKind::from_canonical_name(&group.id, &group.kind)
                .map_err(|error| CatalogError(error.to_string()))?,
            members.clone(),
            members.len() as u32,
        ));
    }

    if inputs.is_empty() || outputs.is_empty() {
        return Err(wrong("needs inputs and outputs"));
    }
    if file.machine.is_none() && !file.feedback.is_empty() {
        return Err(wrong("only a machine has feedback"));
    }
    let spec = match (&file.truth, &file.reference) {
        (None, None) if file.machine.is_some() => parse_machine(file)?,
        (Some(truth), None) if file.machine.is_none() => {
            TaskSpec::Table(parse_table(truth, &file.outputs, inputs.len())?)
        }
        (None, Some(name)) if file.machine.is_none() => {
            let found = file
                .width
                .and_then(|width| reference::lookup(name, width))
                .ok_or_else(|| wrong("unknown reference function or width"))?;
            if (found.inputs, found.outputs) != (inputs.len(), outputs.len()) {
                return Err(wrong("the reference function has other ports"));
            }
            if file.goal.is_none() {
                return Err(wrong("a reference needs a goal in words"));
            }
            TaskSpec::Reference(found.function)
        }
        _ => return Err(wrong("needs one of: a truth table, a reference, a machine")),
    };

    Ok(BuildTask {
        inputs,
        outputs,
        groups,
        spec,
        goal: file.goal.clone(),
        best_gates: file.best_gates.ok_or_else(|| wrong("missing best_gates"))?,
    })
}

fn parse_machine(file: &TaskFile) -> Result<TaskSpec, CatalogError> {
    let wrong = |detail: &str| CatalogError(detail.to_string());
    let (observed, step) = file
        .machine
        .as_deref()
        .and_then(machine::lookup)
        .ok_or_else(|| wrong("unknown machine"))?;
    let named = |ports: &[PortFile], name: &str| ports.iter().any(|port| port.name == name);
    let fits = file
        .feedback
        .iter()
        .all(|(from, to)| named(&file.outputs, from) && named(&file.inputs, to));
    if !fits || file.feedback.is_empty() || observed > file.outputs.len() || file.goal.is_none() {
        return Err(wrong("a machine needs a goal and wires between its ports"));
    }
    Ok(TaskSpec::Sequential {
        wires: file.feedback.clone(),
        observed,
        machine: step,
    })
}

fn parse_table(
    truth: &BTreeMap<String, String>,
    outputs: &[PortFile],
    inputs: usize,
) -> Result<TruthTable, CatalogError> {
    let wrong = |detail: &str| CatalogError(detail.to_string());
    // Keeps 2^inputs from overflowing; wider tasks name a reference.
    if inputs > 16 {
        return Err(wrong("a table holds at most 16 inputs"));
    }
    let rows = 1usize << inputs;
    let mut columns = Vec::with_capacity(outputs.len());
    for output in outputs {
        let column = truth
            .get(&output.name)
            .ok_or_else(|| wrong("an output has no truth table"))?;
        if column.len() != rows || !column.bytes().all(|byte| byte == b'0' || byte == b'1') {
            return Err(wrong("a truth table is not 2^inputs bits"));
        }
        columns.push(column.as_bytes());
    }
    if truth.len() != outputs.len() {
        return Err(wrong("a truth table belongs to no output"));
    }
    // Row order: the first input is the most significant bit.
    TruthTable::from_rows(
        inputs,
        outputs.len(),
        (0..rows).map(|row| {
            let input = (0..inputs).rev().map(|bit| (row >> bit) & 1 == 1).collect();
            let output = columns.iter().map(|column| column[row] == b'1').collect();
            (input, output)
        }),
    )
    .map_err(|error| CatalogError(error.to_string()))
}

fn parse_quiz(kind: &str, circuits: &[String]) -> Result<QuizKind, CatalogError> {
    let circuits = circuits
        .iter()
        .map(|name| {
            let (_, text) = DIDACTIC
                .iter()
                .find(|(known, _)| known == name)
                .ok_or_else(|| CatalogError(format!("unknown didactic circuit {name}")))?;
            let circuit = aoncir::parse(text).map_err(|error| CatalogError(error.to_string()))?;
            Ok((text.to_string(), circuit))
        })
        .collect::<Result<Vec<_>, CatalogError>>()?;
    match (kind, circuits.as_slice()) {
        ("gate_types", []) => Ok(QuizKind::GateTypes),
        ("truth_table", [_, ..]) => Ok(QuizKind::TruthTable(circuits)),
        ("simulate", [(text, circuit)]) => Ok(QuizKind::Simulate(text.clone(), circuit.clone())),
        ("signal_types", [_, ..]) => Ok(QuizKind::SignalTypes(circuits)),
        _ => Err(CatalogError(format!(
            "unknown quiz {kind:?} or wrong circuits"
        ))),
    }
}
