//! The reference machines of levels 11 and 12. Each starts with its state at
//! 0, returns what its observable outputs must show after a step, and `None`
//! for an input the definition forbids. Master-slave behaviour: the master
//! follows while `clock` is 0, the output takes it while `clock` is 1.
//!
//! A step moves the data first and the clock (or the enable) after it, each
//! until calm (`docs/subsistemas/simulador/temporal.md`), so the machines
//! remember the clock or enable of the step before, in the top bit.

use aonix_verify::MachineStep;

fn bit(state: u64, at: usize) -> bool {
    (state >> at) & 1 == 1
}

fn number(bits: &[bool]) -> u64 {
    bits.iter()
        .rev()
        .fold(0, |number, &bit| number << 1 | u64::from(bit))
}

/// Where a machine keeps the clock or enable of the previous step.
const PREVIOUS: u64 = 1 << 63;

fn word(number: u64, width: usize) -> Vec<bool> {
    (0..width).map(|at| bit(number, at)).collect()
}

/// s, r. Both at once is not defined.
fn sr_latch(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let (set, reset) = (input[0], input[1]);
    if set && reset {
        return None;
    }
    *state = u64::from((*state == 1 || set) && !reset);
    Some(word(*state, 1))
}

/// d, enable. The new d reaches q if the enable was on before or is on now:
/// it moves after the data.
fn d_latch(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let mut held = *state & 1;
    if input[1] || *state & PREVIOUS != 0 {
        held = u64::from(input[0]);
    }
    *state = held | if input[1] { PREVIOUS } else { 0 };
    Some(word(held, 1))
}

/// One master-slave bank of `width` bits: the master is the low half of the
/// state and the output the high half. The new data reaches the master while
/// the old clock is still 0; then the clock moves.
fn clocked(state: &mut u64, clock: bool, width: usize, next: impl Fn(u64) -> u64) -> u64 {
    let mask = (1u64 << width) - 1;
    let (mut master, mut output) = (*state & mask, (*state >> width) & mask);
    if *state & PREVIOUS == 0 {
        master = next(output) & mask;
    }
    if clock {
        output = master;
    } else {
        master = next(output) & mask;
    }
    *state = output << width | master | if clock { PREVIOUS } else { 0 };
    output
}

/// d, clock
fn d_flip_flop(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let output = clocked(state, input[1], 1, |_| u64::from(input[0]));
    Some(word(output, 1))
}

/// d, clock, reset
fn d_flip_flop_reset(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let output = clocked(state, input[1], 1, |_| u64::from(input[0] && !input[2]));
    Some(word(output, 1))
}

/// d0..d3, load, clock
fn register_4bit(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let output = clocked(state, input[5], 4, |held| {
        if input[4] { number(&input[..4]) } else { held }
    });
    Some(word(output, 4))
}

/// d0, d1, address, write, clock: two registers of two bits.
fn register_bank_2x2(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let shift = 2 * usize::from(input[2]);
    let output = clocked(state, input[4], 4, |held| {
        if input[3] {
            held & !(0b11 << shift) | number(&input[..2]) << shift
        } else {
            held
        }
    });
    Some(word(output >> shift, 2))
}

/// d, a0, a1, write, clock: four words of one bit.
fn memory_4x1(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let address = number(&input[1..3]);
    let output = clocked(state, input[4], 4, |held| {
        if input[3] {
            held & !(1 << address) | u64::from(input[0]) << address
        } else {
            held
        }
    });
    Some(word(output >> address, 1))
}

/// clock, reset
fn program_counter(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let output = clocked(
        state,
        input[0],
        2,
        |held| {
            if input[1] { 0 } else { held + 1 }
        },
    );
    Some(word(output, 2))
}

/// op0, op1, imm0..imm3, clock: keep, load, add or subtract.
fn accumulator(state: &mut u64, input: &[bool]) -> Option<Vec<bool>> {
    let immediate = number(&input[2..6]);
    let output = clocked(state, input[6], 4, |held| match number(&input[..2]) {
        1 => immediate,
        2 => held + immediate,
        3 => held.wrapping_sub(immediate),
        _ => held,
    });
    Some(word(output, 4))
}

/// How many leading outputs the machine called `name` describes, and its step.
pub(crate) fn lookup(name: &str) -> Option<(usize, MachineStep)> {
    Some(match name {
        "sr_latch" => (1, sr_latch),
        "d_latch" => (1, d_latch),
        "d_flip_flop" => (1, d_flip_flop),
        "d_flip_flop_reset" => (1, d_flip_flop_reset),
        "register_4bit" => (4, register_4bit),
        "register_bank_2x2" => (2, register_bank_2x2),
        "memory_4x1" => (1, memory_4x1),
        "program_counter" => (2, program_counter),
        "accumulator" => (4, accumulator),
        _ => return None,
    })
}
