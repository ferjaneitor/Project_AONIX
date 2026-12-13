//! The world a computer runs in (`docs/subsistemas/computadora/interno.md`):
//! it is powered on, takes its program and then the problem byte by byte
//! through a four-phase handshake, gives bytes back the same way and raises
//! `done`. Time and energy are counted from the first byte of the problem.

use aonix_core::format::aoncir::CircuitDocument;
use aonix_sim::SplitMix64;
use aonix_sim::simulation::{TemporalError, Timed};
use thiserror::Error;

/// How much a run may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Units until the first byte of the problem is offered.
    pub boot_ticks: u64,
    /// Units from then until `done`.
    pub run_ticks: u64,
    pub program_bytes: usize,
    pub gates: usize,
}

/// What a finished run gave and cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub output: Vec<u8>,
    /// Units from the first byte of the problem to `done`.
    pub time: u64,
    /// Gate changes in that window.
    pub energy: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RunError {
    #[error("not a computer: {0}")]
    Interface(String),
    #[error(transparent)]
    Temporal(#[from] TemporalError),
    #[error("the program has {given} bytes, at most {most}")]
    ProgramTooLarge { given: usize, most: usize },
    #[error("the computer has {given} gates, at most {most}")]
    TooManyGates { given: usize, most: usize },
    #[error("the program was not taken within {0} units")]
    BootTimeout(u64),
    #[error("done came before the problem started")]
    DoneDuringBoot,
    #[error("not done within {limit} units of the problem; output so far {output:?}")]
    RunTimeout { limit: u64, output: Vec<u8> },
}

/// Where the interface ports are.
struct Ports {
    in_data: [usize; 8],
    in_valid: usize,
    out_ack: usize,
    in_ack: usize,
    out_data: [usize; 8],
    out_valid: usize,
    done: usize,
}

fn named<const N: usize>(prefix: &str) -> [String; N] {
    std::array::from_fn(|bit| format!("{prefix}{bit}"))
}

impl Ports {
    fn find(computer: &CircuitDocument, timed: &Timed) -> Result<Self, RunError> {
        let circuit = &computer.circuit;
        let input = |name: &str| {
            circuit
                .inputs_in_order()
                .iter()
                .position(|port| port.identifier.as_str() == name)
                .ok_or_else(|| RunError::Interface(format!("there is no input port {name}")))
        };
        let output = |name: &str| {
            circuit
                .outputs_in_order()
                .iter()
                .position(|port| port.identifier.as_str() == name)
                .ok_or_else(|| RunError::Interface(format!("there is no output port {name}")))
        };
        let in_names = named::<8>("in_data_");
        let out_names = named::<8>("out_data_");
        let mut in_data = [0; 8];
        let mut out_data = [0; 8];
        for bit in 0..8 {
            in_data[bit] = input(&in_names[bit])?;
            out_data[bit] = output(&out_names[bit])?;
        }
        let ports = Self {
            in_data,
            in_valid: input("in_valid")?,
            out_ack: input("out_ack")?,
            in_ack: output("in_ack")?,
            out_data,
            out_valid: output("out_valid")?,
            done: output("done")?,
        };
        // The world drives exactly its inputs; wires drive every other one.
        let world: Vec<usize> = ports
            .in_data
            .iter()
            .copied()
            .chain([ports.in_valid, ports.out_ack])
            .collect();
        for &external in timed.external_ports() {
            if !world.contains(&external) {
                let name = circuit.inputs_in_order()[external].identifier.as_str();
                return Err(RunError::Interface(format!(
                    "input port {name} has no wire and is not part of the interface"
                )));
            }
        }
        for &port in &world {
            if !timed.external_ports().contains(&port) {
                let name = circuit.inputs_in_order()[port].identifier.as_str();
                return Err(RunError::Interface(format!(
                    "input port {name} belongs to the world, not to a wire"
                )));
            }
        }
        Ok(ports)
    }
}

/// Where the world is in handing over a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offer {
    /// The data is in place; `valid` goes up next.
    Placed(usize),
    /// `valid` is up; waiting for `ack`.
    Valid(usize),
    /// `valid` is down; waiting for `ack` to go down.
    Released(usize),
    /// Nothing left.
    Done,
}

/// Powers `computer` on, gives it `program` and then `input`, and collects
/// what it gives back until it raises `done`.
///
/// # Errors
///
/// A circuit that is not a computer or is too big, a program too big, a loop
/// that means nothing, or a computer that does not finish in time.
pub fn run(
    computer: &CircuitDocument,
    program: &[u8],
    input: &[u8],
    limits: &Limits,
) -> Result<Run, RunError> {
    let gates = computer.circuit.gate_count();
    if gates > limits.gates {
        return Err(RunError::TooManyGates {
            given: gates,
            most: limits.gates,
        });
    }
    if program.len() > limits.program_bytes {
        return Err(RunError::ProgramTooLarge {
            given: program.len(),
            most: limits.program_bytes,
        });
    }
    let wires = computer
        .temporal
        .as_ref()
        .map(|temporal| temporal.wires())
        .unwrap_or_default();
    let mut timed = Timed::new(&computer.circuit, &wires)?;
    let ports = Ports::find(computer, &timed)?;

    let bytes: Vec<u8> = program.iter().chain(input).copied().collect();
    let problem = program.len();
    let place = |timed: &mut Timed, byte: u8| {
        for (bit, &port) in ports.in_data.iter().enumerate() {
            timed.set_input(port, (byte >> bit) & 1 == 1);
        }
    };
    let mut offer = if bytes.is_empty() {
        Offer::Done
    } else {
        place(&mut timed, bytes[0]);
        Offer::Placed(0)
    };
    // When the problem started, and the energy spent until then.
    let mut window: Option<(u64, u64)> = None;
    if problem == bytes.len() && problem == 0 {
        window = Some((0, 0));
    }
    let mut output = Vec::new();
    let mut acknowledged = false;

    loop {
        timed.tick();
        let now = timed.time();
        if timed.output(ports.done) {
            let Some((start, energy)) = window else {
                return Err(RunError::DoneDuringBoot);
            };
            return Ok(Run {
                output,
                time: now - start,
                energy: timed.energy() - energy,
            });
        }

        let ack = timed.output(ports.in_ack);
        offer = match offer {
            Offer::Placed(at) => {
                timed.set_input(ports.in_valid, true);
                if at == problem && window.is_none() {
                    window = Some((now, timed.energy()));
                }
                Offer::Valid(at)
            }
            Offer::Valid(at) if ack => {
                timed.set_input(ports.in_valid, false);
                Offer::Released(at)
            }
            Offer::Released(at) if !ack => {
                let next = at + 1;
                if next < bytes.len() {
                    place(&mut timed, bytes[next]);
                    Offer::Placed(next)
                } else {
                    if window.is_none() {
                        window = Some((now, timed.energy()));
                    }
                    Offer::Done
                }
            }
            unchanged => unchanged,
        };

        let valid = timed.output(ports.out_valid);
        if valid && !acknowledged {
            let byte = (ports.out_data.iter().enumerate())
                .filter(|&(_, &port)| timed.output(port))
                .fold(0u8, |byte, (bit, _)| byte | 1 << bit);
            output.push(byte);
            timed.set_input(ports.out_ack, true);
            acknowledged = true;
        } else if !valid && acknowledged {
            timed.set_input(ports.out_ack, false);
            acknowledged = false;
        }

        match window {
            None if now >= limits.boot_ticks => {
                return Err(RunError::BootTimeout(limits.boot_ticks));
            }
            Some((start, _)) if now - start >= limits.run_ticks => {
                return Err(RunError::RunTimeout {
                    limit: limits.run_ticks,
                    output,
                });
            }
            _ => {}
        }
    }
}

/// A problem of the computer levels: what goes in and what must come out.
/// The concrete ones live in the curriculum.
#[derive(Debug, Clone, Copy)]
pub struct Problem {
    pub id: &'static str,
    /// One random input.
    pub generate: fn(&mut SplitMix64) -> Vec<u8>,
    /// What must come out for an input.
    pub expected: fn(&[u8]) -> Vec<u8>,
    /// Inputs always tried, before the random ones.
    pub edge_cases: fn() -> Vec<Vec<u8>>,
}

/// Random inputs tried on every verification.
pub const RANDOM_TESTS: usize = 32;

/// The edge cases and then [`RANDOM_TESTS`] random inputs drawn from `seed`.
pub fn inputs(problem: &Problem, seed: u64) -> Vec<Vec<u8>> {
    let mut random = SplitMix64::new(seed);
    let mut all = (problem.edge_cases)();
    all.extend((0..RANDOM_TESTS).map(|_| (problem.generate)(&mut random)));
    all
}

/// The first input that came out wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub input: Vec<u8>,
    pub expected: Vec<u8>,
    /// The bytes it gave, or why it gave none.
    pub got: String,
}

/// How a computer did on one problem.
#[derive(Debug, Clone, PartialEq)]
pub struct ProblemReport {
    pub passed: bool,
    pub failure: Option<Failure>,
    /// Over every input; 0 when it failed.
    pub mean_time: f64,
    pub max_time: u64,
    pub mean_energy: f64,
}

/// Runs `computer` with `program` on every input of [`inputs`]`(problem,
/// seed)` and reports the first, in their order, that comes out wrong. The
/// runs are independent, so they share the cores; the result does not depend
/// on how many there are.
pub fn verify_problem(
    computer: &CircuitDocument,
    program: &[u8],
    problem: &Problem,
    seed: u64,
    limits: &Limits,
) -> ProblemReport {
    let all = inputs(problem, seed);
    let threads = std::thread::available_parallelism().map_or(1, |cores| cores.get());
    let per_thread = all.len().div_ceil(threads).max(1);
    let runs: Vec<Result<Run, RunError>> = std::thread::scope(|scope| {
        let handles: Vec<_> = all
            .chunks(per_thread)
            .map(|chunk| {
                scope.spawn(move || {
                    let ran: Vec<_> = (chunk.iter())
                        .map(|input| run(computer, program, input, limits))
                        .collect();
                    ran
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("a run does not panic"))
            .collect()
    });
    let (mut time, mut energy, mut max_time) = (0u64, 0u64, 0u64);
    for (input, ran) in all.iter().zip(runs) {
        let expected = (problem.expected)(input);
        let got = match ran {
            Ok(done) if done.output == expected => {
                time += done.time;
                energy += done.energy;
                max_time = max_time.max(done.time);
                continue;
            }
            Ok(done) => format!("{:?}", done.output),
            Err(error) => error.to_string(),
        };
        return ProblemReport {
            passed: false,
            failure: Some(Failure {
                input: input.clone(),
                expected,
                got,
            }),
            mean_time: 0.0,
            max_time: 0,
            mean_energy: 0.0,
        };
    }
    let count = all.len().max(1) as f64;
    ProblemReport {
        passed: true,
        failure: None,
        mean_time: time as f64 / count,
        max_time,
        mean_energy: energy as f64 / count,
    }
}
