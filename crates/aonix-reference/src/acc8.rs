//! Reference 1: an accumulator machine of 8 bits, as a textbook would draw it
//! (`docs/subsistemas/computadora/referencia-1.md`).
//!
//! One memory for program and data, an accumulator `A`, a carry or borrow bit
//! `F`, a program counter. An instruction is `opcode[7:5] address[4:0]`:
//! `0 LDA`, `1 STA`, `2 ADD`, `3 SUB`, `4 JMP`, `5 JZ`, `6 JC`, `7 IO` (address
//! 0 IN, 1 OUT, 2 HALT). It boots by reading a length and that many bytes into
//! memory from address 0, then runs from 0.
//!
//! Timing under the physics of `Timed`: flip-flops change a few units after
//! the clock rises; the memory is written only while the clock is low, when
//! address and data are steady; what the world sees comes straight out of
//! flip-flops, so it never glitches.

use aonix_core::format::aoncir::CircuitDocument;

use crate::blocks::{
    Clock, Register, adder, any, decoder, equal, flip_flop, mux2, oscillator, ram, register, xor,
    zero,
};
use crate::net::{Net, Sig};

/// Units between two turns of the clock. A whole period has to hold the
/// slowest path from one flip-flop to the next: a flip-flop changes 3 or 4
/// units after the edge, then about 50 gates through the memory, the adder and
/// the loading of a register, then 3 more into the master. 64 leaves a margin.
pub const HALF_PERIOD: usize = 32;

/// The states of the control, one clock cycle each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Waiting for the length of the program.
    BootLength = 0,
    BootLengthRelease = 1,
    /// Waiting for a byte of the program; written while the clock is low.
    BootByte = 2,
    BootByteRelease = 3,
    Fetch = 4,
    Execute = 5,
    InWait = 6,
    InRelease = 7,
    OutData = 8,
    OutValid = 9,
    OutWait = 10,
    OutRelease = 11,
    Halt = 12,
}

const STATE_BITS: usize = 4;

/// `when` on every bit of `word`.
fn gate(net: &mut Net, when: Sig, word: &[Sig]) -> Vec<Sig> {
    word.iter().map(|&bit| net.and(when, bit)).collect()
}

/// The word of whichever choice is on; at most one is.
fn pick(net: &mut Net, choices: &[(Sig, &[Sig])]) -> Vec<Sig> {
    let width = choices[0].1.len();
    let gated: Vec<Vec<Sig>> = choices
        .iter()
        .map(|&(when, word)| gate(net, when, word))
        .collect();
    (0..width)
        .map(|bit| {
            let terms: Vec<Sig> = gated.iter().map(|word| word[bit]).collect();
            any(net, &terms)
        })
        .collect()
}

/// Loads `register` with the word of whichever choice is on, if any is.
fn load(net: &mut Net, register: Register, choices: &[(Sig, &[Sig])], clock: &Clock) {
    let value = pick(net, choices);
    let whens: Vec<Sig> = choices.iter().map(|&(when, _)| when).collect();
    let loading = any(net, &whens);
    register.set(net, &value, loading, clock);
}

/// The computer with `memory_bytes` bytes of memory (a power of two, at least
/// 32: the instructions reach the first 32).
pub fn computer(memory_bytes: usize) -> CircuitDocument {
    assert!(
        memory_bytes.is_power_of_two() && memory_bytes >= 32,
        "memory of 2^n bytes, n >= 5"
    );
    let address_bits = memory_bytes.trailing_zeros() as usize;
    let mut net = Net::new();

    // The world.
    let in_data: Vec<Sig> = (0..8)
        .map(|bit| net.input(&format!("in_data_{bit}")))
        .collect();
    let in_valid = net.input("in_valid");
    let out_ack = net.input("out_ack");

    let zero = zero(&mut net);
    let one = net.not(zero);
    let ticking = oscillator(&mut net, HALF_PERIOD);
    let clock = Clock::new(&mut net, ticking);

    // Every flip-flop exists before the logic that feeds it.
    let state = register(&mut net, STATE_BITS);
    let a = register(&mut net, 8);
    let f = register(&mut net, 1);
    let pc = register(&mut net, address_bits);
    let ir = register(&mut net, 8);
    let length = register(&mut net, address_bits + 1);
    let index = register(&mut net, address_bits + 1);
    let out_data = register(&mut net, 8);
    let ack = flip_flop(&mut net);
    let out_valid = flip_flop(&mut net);
    let done = flip_flop(&mut net);
    let valid_seen = flip_flop(&mut net);
    let ack_seen = flip_flop(&mut net);
    let (valid, acked) = (valid_seen.q, ack_seen.q);
    valid_seen.set(&mut net, in_valid, &clock);
    ack_seen.set(&mut net, out_ack, &clock);
    let not_valid = net.not(valid);
    let not_acked = net.not(acked);

    let lines = decoder(&mut net, &state.q);
    let on = |s: State| lines[s as usize];

    // What the instruction says.
    let ops = decoder(&mut net, &ir.q[5..8]);
    let (lda, sta, add, sub) = (ops[0], ops[1], ops[2], ops[3]);
    let (jmp, jz, jc, io) = (ops[4], ops[5], ops[6], ops[7]);
    let (not_ir0, not_ir1) = (net.not(ir.q[0]), net.not(ir.q[1]));
    let is_in = net.and(not_ir0, not_ir1);
    let is_out = net.and(ir.q[0], not_ir1);
    let is_halt = net.and(not_ir0, ir.q[1]);
    let mut operand: Vec<Sig> = ir.q[..5].to_vec();
    operand.resize(address_bits, zero);

    // The memory: the program counter while fetching, the operand while
    // executing, the boot index otherwise.
    let (fetch, execute) = (on(State::Fetch), on(State::Execute));
    let either = net.or(fetch, execute);
    let other = net.not(either);
    let address = pick(
        &mut net,
        &[
            (fetch, &pc.q),
            (execute, &operand),
            (other, &index.q[..address_bits]),
        ],
    );
    let boot_byte = on(State::BootByte);
    let written: Vec<Sig> = (0..8)
        .map(|bit| mux2(&mut net, boot_byte, a.q[bit], in_data[bit]))
        .collect();
    let booting = net.and(boot_byte, valid);
    let storing = net.and(execute, sta);
    let stores = net.or(booting, storing);
    let writes = net.and(stores, clock.low);
    let memory = ram(&mut net, &address, &written, writes);

    // Arithmetic.
    let operand_bits: Vec<Sig> = memory.iter().map(|&bit| xor(&mut net, bit, sub)).collect();
    let (sum, carry) = adder(&mut net, &a.q, &operand_bits, sub);
    let new_f = xor(&mut net, carry, sub);
    let a_some = any(&mut net, &a.q);
    let a_zero = net.not(a_some);
    let zeros = vec![zero; address_bits + 1];
    let (pc_next, _) = adder(&mut net, &pc.q, &zeros[..address_bits], one);
    let (index_next, _) = adder(&mut net, &index.q, &zeros, one);
    let last_byte = equal(&mut net, &index_next, &length.q);
    let length_some = any(&mut net, &length.q);
    let empty = net.not(length_some);

    // Transitions, each one condition that includes its state.
    let mut moves: Vec<(Sig, State)> = Vec::new();
    let mut when = |net: &mut Net, from: State, condition: Sig, to: State| {
        let fired = net.and(on(from), condition);
        moves.push((fired, to));
        fired
    };
    let length_taken = when(&mut net, State::BootLength, valid, State::BootLengthRelease);
    when(&mut net, State::BootLength, not_valid, State::BootLength);
    let not_empty = net.not(empty);
    let first_byte_ready = net.and(not_valid, not_empty);
    let nothing_to_load = net.and(not_valid, empty);
    let length_released = when(
        &mut net,
        State::BootLengthRelease,
        first_byte_ready,
        State::BootByte,
    );
    let program_empty = when(
        &mut net,
        State::BootLengthRelease,
        nothing_to_load,
        State::Fetch,
    );
    when(
        &mut net,
        State::BootLengthRelease,
        valid,
        State::BootLengthRelease,
    );
    let byte_taken = when(&mut net, State::BootByte, valid, State::BootByteRelease);
    when(&mut net, State::BootByte, not_valid, State::BootByte);
    let not_last = net.not(last_byte);
    let more = net.and(not_valid, not_last);
    let finished = net.and(not_valid, last_byte);
    let next_byte = when(&mut net, State::BootByteRelease, more, State::BootByte);
    let boot_done = when(&mut net, State::BootByteRelease, finished, State::Fetch);
    when(
        &mut net,
        State::BootByteRelease,
        valid,
        State::BootByteRelease,
    );
    when(&mut net, State::Fetch, one, State::Execute);
    let plain = any(&mut net, &[lda, sta, add, sub, jmp, jz, jc]);
    let known_io = any(&mut net, &[is_in, is_out, is_halt]);
    let unknown_io = net.not(known_io);
    let other_io = net.and(io, unknown_io);
    let memory_op = net.or(plain, other_io);
    when(&mut net, State::Execute, memory_op, State::Fetch);
    let io_in = net.and(io, is_in);
    let io_out = net.and(io, is_out);
    let io_halt = net.and(io, is_halt);
    when(&mut net, State::Execute, io_in, State::InWait);
    when(&mut net, State::Execute, io_out, State::OutData);
    when(&mut net, State::Execute, io_halt, State::Halt);
    let input_taken = when(&mut net, State::InWait, valid, State::InRelease);
    when(&mut net, State::InWait, not_valid, State::InWait);
    let input_released = when(&mut net, State::InRelease, not_valid, State::Fetch);
    when(&mut net, State::InRelease, valid, State::InRelease);
    when(&mut net, State::OutData, one, State::OutValid);
    when(&mut net, State::OutValid, one, State::OutWait);
    let output_taken = when(&mut net, State::OutWait, acked, State::OutRelease);
    when(&mut net, State::OutWait, not_acked, State::OutWait);
    when(&mut net, State::OutRelease, not_acked, State::Fetch);
    when(&mut net, State::OutRelease, acked, State::OutRelease);
    when(&mut net, State::Halt, one, State::Halt);
    let next_state: Vec<Sig> = (0..STATE_BITS)
        .map(|bit| {
            let firing: Vec<Sig> = moves
                .iter()
                .filter(|(_, to)| (*to as usize >> bit) & 1 == 1)
                .map(|&(fired, _)| fired)
                .collect();
            any(&mut net, &firing)
        })
        .collect();
    state.set(&mut net, &next_state, one, &clock);

    // What each register takes, and when.
    let (a_q, out_q) = (a.q.clone(), out_data.q.clone());
    let loads_memory = net.and(execute, lda);
    let add_or_sub = net.or(add, sub);
    let arithmetic = net.and(execute, add_or_sub);
    load(
        &mut net,
        a,
        &[
            (loads_memory, &memory),
            (arithmetic, &sum),
            (input_taken, &in_data),
        ],
        &clock,
    );
    let f_q = f.q[0];
    load(&mut net, f, &[(arithmetic, &[new_f])], &clock);
    let if_zero = net.and(jz, a_zero);
    let if_carry = net.and(jc, f_q);
    let any_jump = any(&mut net, &[jmp, if_zero, if_carry]);
    let jumps = net.and(execute, any_jump);
    load(
        &mut net,
        pc,
        &[(fetch, &pc_next), (jumps, &operand)],
        &clock,
    );
    load(&mut net, ir, &[(fetch, &memory)], &clock);
    // The length is one byte: past 128 bytes of memory its top bits are 0.
    let mut length_in = in_data.clone();
    length_in.resize(address_bits + 1, zero);
    load(&mut net, length, &[(length_taken, &length_in)], &clock);
    let index_cleared = net.or(length_released, program_empty);
    load(
        &mut net,
        index,
        &[(index_cleared, &zeros), (next_byte, &index_next)],
        &clock,
    );
    load(&mut net, out_data, &[(on(State::OutData), &a_q)], &clock);

    // The handshake, straight from flip-flops.
    let ack_q = ack.q;
    let raise_ack = any(&mut net, &[length_taken, byte_taken, input_taken]);
    let drop_ack = any(
        &mut net,
        &[
            length_released,
            program_empty,
            next_byte,
            boot_done,
            input_released,
        ],
    );
    let not_drop = net.not(drop_ack);
    let ack_kept = net.and(ack_q, not_drop);
    let ack_next = net.or(raise_ack, ack_kept);
    ack.set(&mut net, ack_next, &clock);
    let valid_q = out_valid.q;
    let not_taken = net.not(output_taken);
    let valid_kept = net.and(valid_q, not_taken);
    let valid_next = net.or(on(State::OutValid), valid_kept);
    out_valid.set(&mut net, valid_next, &clock);
    let done_q = done.q;
    let done_next = net.or(on(State::Halt), done_q);
    done.set(&mut net, done_next, &clock);

    net.output("in_ack", ack_q);
    for (bit, &value) in out_q.iter().enumerate() {
        net.output(&format!("out_data_{bit}"), value);
    }
    net.output("out_valid", valid_q);
    net.output("done", done_q);
    net.finish()
}
