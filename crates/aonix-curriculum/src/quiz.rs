//! Level 0: nothing is built, the player answers. Every expected answer comes
//! from the simulator, not from the catalog.

use std::collections::BTreeSet;

use aonix_core::circuit_model::{Bit, Circuit, InputVector};
use aonix_sim::simulation::simulate;

use crate::catalog::QuizKind;
use crate::episode::{parse_bits, run};

enum Expected {
    Gates,
    Table(String),
    Kind(&'static str),
    /// Any input not used before, with the right outputs.
    Prediction,
}

struct Question {
    text: String,
    expected: Expected,
    circuit: Option<Circuit>,
}

pub(crate) struct Quiz {
    questions: Vec<Question>,
    next: usize,
    predicted: BTreeSet<Vec<bool>>,
}

pub(crate) enum Answer {
    Open(String),
    Wrong,
    Solved,
}

/// The circuit part of a `.aoncir` file: the header says nothing about it.
fn body(file: &str) -> &str {
    file.find("[[").map_or(file, |start| &file[start..])
}

/// The outputs for `input`, as a string of bits.
fn outputs(circuit: &Circuit, input: &[bool]) -> String {
    let input = InputVector::new(input.iter().copied().map(Bit).collect());
    simulate(circuit, &input)
        .expect("a didactic circuit accepts its own inputs")
        .as_slice()
        .iter()
        .map(|bit| if bit.is_one() { '1' } else { '0' })
        .collect()
}

/// The reply to an answer that is not even made of the right bits: a slip, not
/// a wrong answer.
fn expected_bits(count: usize) -> String {
    format!("expected {count} bit(s), each 0 or 1")
}

/// Every output of every row, the first input being the most significant bit.
fn table(circuit: &Circuit) -> String {
    let inputs = circuit.input_count();
    (0..1usize << inputs)
        .map(|row| {
            let input: Vec<bool> = (0..inputs).rev().map(|bit| (row >> bit) & 1 == 1).collect();
            outputs(circuit, &input)
        })
        .collect()
}

impl Quiz {
    pub(crate) fn new(kind: &QuizKind) -> Self {
        let mut questions = Vec::new();
        let mut ask = |text: String, expected, circuit: Option<&Circuit>| {
            questions.push(Question {
                text,
                expected,
                circuit: circuit.cloned(),
            });
        };
        match kind {
            QuizKind::GateTypes => ask(
                "Which gates are primitive in AONIX? answer <names>".to_string(),
                Expected::Gates,
                None,
            ),
            QuizKind::TruthTable(circuits) => {
                for (file, circuit) in circuits {
                    ask(
                        format!(
                            "{}\nGive the output of every row, from all zeros to all ones \
                             (the first input is the leftmost bit): answer <bits>",
                            body(file)
                        ),
                        Expected::Table(table(circuit)),
                        Some(circuit),
                    );
                }
            }
            QuizKind::Simulate(file, circuit) => {
                for number in 1..=4 {
                    let shown = if number == 1 { body(file) } else { "" };
                    ask(
                        format!(
                            "{shown}\nSimulation {number} of 4, on an input you have not used: \
                             predict <inputs> <outputs>"
                        ),
                        Expected::Prediction,
                        Some(circuit),
                    );
                }
            }
            QuizKind::SignalTypes(circuits) => {
                for (file, circuit) in circuits {
                    let inputs = circuit.inputs_in_order().iter();
                    let outputs = circuit.outputs_in_order().iter();
                    let names = inputs
                        .map(|port| (port.identifier.as_str(), "input"))
                        .chain(outputs.map(|port| (port.identifier.as_str(), "output")))
                        .chain(
                            circuit
                                .signals()
                                .map(|signal| (signal.identifier.as_str(), "signal")),
                        );
                    for (number, (name, kind)) in names.enumerate() {
                        let shown = if number == 0 { body(file) } else { "" };
                        ask(
                            format!("{shown}\nWhat is `{name}`? answer input|output|signal"),
                            Expected::Kind(kind),
                            Some(circuit),
                        );
                    }
                }
            }
        }
        Self {
            questions,
            next: 0,
            predicted: BTreeSet::new(),
        }
    }

    pub(crate) fn question(&self) -> &str {
        &self.questions[self.next].text
    }

    pub(crate) fn command(&mut self, verb: &str, arguments: &[&str]) -> Answer {
        let question = &self.questions[self.next];
        let open = |text: &str| Answer::Open(text.to_string());
        let right = match (&question.expected, verb, arguments) {
            (_, "help", _) => return open(&question.text),
            (_, "test", [bits]) => {
                return match &question.circuit {
                    Some(circuit) => Answer::Open(run(circuit, bits)),
                    None => open("there is no circuit to test here"),
                };
            }
            (Expected::Prediction, "predict", [inputs, predicted]) => {
                let circuit = question.circuit.as_ref().expect("a prediction shows one");
                let Some(input) =
                    parse_bits(inputs).filter(|input| input.len() == circuit.input_count())
                else {
                    return Answer::Open(expected_bits(circuit.input_count()));
                };
                if parse_bits(predicted).is_none_or(|bits| bits.len() != circuit.output_count()) {
                    return Answer::Open(expected_bits(circuit.output_count()));
                }
                if self.predicted.contains(&input) {
                    return open("you already used that input, pick another");
                }
                let right = outputs(circuit, &input) == *predicted;
                self.predicted.insert(input);
                right
            }
            (Expected::Gates, "answer", [_, ..]) => {
                // Commas and braces around the names are not part of the answer.
                let given: BTreeSet<String> = arguments
                    .iter()
                    .flat_map(|text| text.split(|c: char| !c.is_ascii_alphabetic()))
                    .filter(|word| !word.is_empty())
                    .map(str::to_lowercase)
                    .collect();
                given == BTreeSet::from(["and", "or", "not"].map(String::from))
            }
            (Expected::Table(table), "answer", [_, ..]) => {
                let given = arguments.concat();
                if parse_bits(&given).is_none_or(|bits| bits.len() != table.len()) {
                    return Answer::Open(expected_bits(table.len()));
                }
                given == *table
            }
            (Expected::Kind(kind), "answer", [given]) => {
                let kinds = ["input", "output", "signal"];
                if !kinds.iter().any(|known| given.eq_ignore_ascii_case(known)) {
                    return open("answer input, output or signal");
                }
                given.eq_ignore_ascii_case(kind)
            }
            _ => return open("unknown command (help shows the question again, quit leaves)"),
        };
        if !right {
            return Answer::Wrong;
        }
        self.next += 1;
        match self.questions.get(self.next) {
            Some(question) => open(&question.text),
            None => Answer::Solved,
        }
    }
}
