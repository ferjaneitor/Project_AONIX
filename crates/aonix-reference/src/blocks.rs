//! Pieces made of gates for the reference computers. Every one stores or
//! moves values without glitches under the physics of `Timed`: latches carry
//! the consensus term, and what holds a value changes only on a clock edge.

use crate::net::{Feedback, Net, Sig};

/// A value that is 0 forever: a gate that reads itself through a wire. It
/// never glitches, unlike `x AND NOT x`.
pub fn zero(net: &mut Net) -> Sig {
    let (held, feedback) = net.loop_back();
    let kept = net.and(held, held);
    feedback.close(net, kept);
    held
}

pub fn xor(net: &mut Net, a: Sig, b: Sig) -> Sig {
    let (not_a, not_b) = (net.not(a), net.not(b));
    let (left, right) = (net.and(a, not_b), net.and(not_a, b));
    net.or(left, right)
}

/// `when_0` while `select` is 0, `when_1` while it is 1.
pub fn mux2(net: &mut Net, select: Sig, when_0: Sig, when_1: Sig) -> Sig {
    let not_select = net.not(select);
    let (low, high) = (net.and(when_0, not_select), net.and(when_1, select));
    net.or(low, high)
}

fn tree(net: &mut Net, bits: &[Sig], join: fn(&mut Net, Sig, Sig) -> Sig) -> Sig {
    match bits {
        [] => panic!("a tree of nothing"),
        [one] => *one,
        _ => {
            let (left, right) = bits.split_at(bits.len() / 2);
            let (left, right) = (tree(net, left, join), tree(net, right, join));
            join(net, left, right)
        }
    }
}

/// 1 if any bit is: a balanced tree of OR.
pub fn any(net: &mut Net, bits: &[Sig]) -> Sig {
    tree(net, bits, Net::or)
}

/// 1 if every bit is: a balanced tree of AND.
pub fn all(net: &mut Net, bits: &[Sig]) -> Sig {
    tree(net, bits, Net::and)
}

/// 1 if the two words are the same.
pub fn equal(net: &mut Net, a: &[Sig], b: &[Sig]) -> Sig {
    let differences: Vec<Sig> = a.iter().zip(b).map(|(&x, &y)| xor(net, x, y)).collect();
    let differ = any(net, &differences);
    net.not(differ)
}

/// The clock and its inverse, shared by every flip-flop.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    pub high: Sig,
    pub low: Sig,
}

impl Clock {
    pub fn new(net: &mut Net, clock: Sig) -> Self {
        Self {
            high: clock,
            low: net.not(clock),
        }
    }
}

/// A latch whose value can be read before it is defined.
#[derive(Debug)]
pub struct Latch {
    /// What it holds.
    pub q: Sig,
    feedback: Feedback,
}

pub fn latch(net: &mut Net) -> Latch {
    let (q, feedback) = net.loop_back();
    Latch { q, feedback }
}

impl Latch {
    /// Follows `d` while `open` is 1 and holds while `closed` (its inverse)
    /// is 1. The term `d AND q` keeps the value steady while the two swap.
    pub fn set(self, net: &mut Net, d: Sig, open: Sig, closed: Sig) {
        let take = net.and(d, open);
        let keep = net.and(self.q, closed);
        let both = net.and(d, self.q);
        let either = net.or(take, keep);
        let held = net.or(either, both);
        self.feedback.close(net, held);
    }
}

/// A master-slave flip-flop: it takes `d` when the clock rises.
#[derive(Debug)]
pub struct FlipFlop {
    pub q: Sig,
    slave: Latch,
}

pub fn flip_flop(net: &mut Net) -> FlipFlop {
    let slave = latch(net);
    FlipFlop { q: slave.q, slave }
}

impl FlipFlop {
    pub fn set(self, net: &mut Net, d: Sig, clock: &Clock) {
        let master = latch(net);
        let held = master.q;
        master.set(net, d, clock.low, clock.high);
        self.slave.set(net, held, clock.high, clock.low);
    }
}

/// Flip-flops that take a new word only when told to.
#[derive(Debug)]
pub struct Register {
    pub q: Vec<Sig>,
    bits: Vec<FlipFlop>,
}

pub fn register(net: &mut Net, width: usize) -> Register {
    let bits: Vec<FlipFlop> = (0..width).map(|_| flip_flop(net)).collect();
    Register {
        q: bits.iter().map(|bit| bit.q).collect(),
        bits,
    }
}

impl Register {
    /// Takes `d` at the next rising edge if `load` is 1 then.
    pub fn set(self, net: &mut Net, d: &[Sig], load: Sig, clock: &Clock) {
        assert_eq!(d.len(), self.bits.len(), "one value per bit");
        for (bit, &value) in self.bits.into_iter().zip(d) {
            let next = mux2(net, load, bit.q, value);
            bit.set(net, next, clock);
        }
    }
}

/// `a + b + carry`, least significant bit first, and the carry out.
pub fn adder(net: &mut Net, a: &[Sig], b: &[Sig], carry: Sig) -> (Vec<Sig>, Sig) {
    let mut carry = carry;
    let mut sum = Vec::with_capacity(a.len());
    for (&x, &y) in a.iter().zip(b) {
        let half = xor(net, x, y);
        sum.push(xor(net, half, carry));
        let (both, passed) = (net.and(x, y), net.and(half, carry));
        carry = net.or(both, passed);
    }
    (sum, carry)
}

/// One line per value of `address` (bit 0 first); line `v` is 1 when the
/// address is `v`.
pub fn decoder(net: &mut Net, address: &[Sig]) -> Vec<Sig> {
    let inverted: Vec<Sig> = address.iter().map(|&bit| net.not(bit)).collect();
    (0..1usize << address.len())
        .map(|value| {
            let terms: Vec<Sig> = (0..address.len())
                .map(|bit| {
                    if (value >> bit) & 1 == 1 {
                        address[bit]
                    } else {
                        inverted[bit]
                    }
                })
                .collect();
            all(net, &terms)
        })
        .collect()
}

/// A memory of `2^address.len()` words of latches. While `write` is 1 the
/// word at `address` follows `data`, so `write` must only rise once address
/// and data are steady. Returns the word at `address`.
pub fn ram(net: &mut Net, address: &[Sig], data: &[Sig], write: Sig) -> Vec<Sig> {
    let lines = decoder(net, address);
    let mut reads: Vec<Vec<Sig>> = vec![Vec::new(); data.len()];
    for &line in &lines {
        let open = net.and(write, line);
        let closed = net.not(open);
        for (bit, &value) in data.iter().enumerate() {
            let cell = latch(net);
            let held = cell.q;
            cell.set(net, value, open, closed);
            reads[bit].push(net.and(line, held));
        }
    }
    reads.iter().map(|bit| any(net, bit)).collect()
}

/// A clock that turns every `half_period` units: a ring of one NOT and
/// `half_period - 1` buffers.
pub fn oscillator(net: &mut Net, half_period: usize) -> Sig {
    assert!(half_period >= 1, "a ring needs a gate");
    let (clock, feedback) = net.loop_back();
    let mut value = net.not(clock);
    for _ in 1..half_period {
        value = net.and(value, value);
    }
    feedback.close(net, value);
    clock
}

#[cfg(test)]
mod tests {
    use super::*;
    use aonix_core::format::aoncir::CircuitDocument;
    use aonix_sim::SplitMix64;
    use aonix_sim::simulation::Timed;

    fn start(document: &CircuitDocument) -> Timed {
        let wires = document
            .temporal
            .as_ref()
            .map(|temporal| temporal.wires())
            .unwrap_or_default();
        let mut timed = Timed::new(&document.circuit, &wires).unwrap();
        timed.settle(10_000).unwrap();
        timed
    }

    /// Sets the inputs by position and waits for calm.
    fn apply(timed: &mut Timed, inputs: &[(usize, bool)]) {
        for &(input, value) in inputs {
            timed.set_input(input, value);
        }
        timed.settle(10_000).unwrap();
    }

    /// The first `count` outputs: the ones the test asked for.
    fn first(timed: &Timed, count: usize) -> Vec<bool> {
        timed.outputs()[..count].to_vec()
    }

    fn number(bits: &[bool]) -> u32 {
        bits.iter().rev().fold(0, |n, &bit| n << 1 | u32::from(bit))
    }

    #[test]
    fn zero_is_zero_forever_and_xor_and_equal_are_what_they_say() {
        let mut net = Net::new();
        let (a, b) = (net.input("a"), net.input("b"));
        let zero = zero(&mut net);
        let x = xor(&mut net, a, b);
        let same = equal(&mut net, &[a], &[b]);
        net.output("zero", zero);
        net.output("x", x);
        net.output("same", same);
        let mut timed = start(&net.finish());
        for (va, vb) in [(false, false), (false, true), (true, false), (true, true)] {
            apply(&mut timed, &[(0, va), (1, vb)]);
            assert_eq!(first(&timed, 3), [false, va != vb, va == vb]);
        }
    }

    #[test]
    fn a_latch_follows_while_open_and_holds_when_closed() {
        let mut net = Net::new();
        let (d, open) = (net.input("d"), net.input("open"));
        let closed = net.not(open);
        let latch = latch(&mut net);
        let q = latch.q;
        latch.set(&mut net, d, open, closed);
        net.output("q", q);
        let mut timed = start(&net.finish());
        let q = |timed: &Timed| timed.outputs()[0];
        apply(&mut timed, &[(0, true), (1, true)]);
        assert!(q(&timed));
        apply(&mut timed, &[(1, false)]);
        apply(&mut timed, &[(0, false)]);
        assert!(q(&timed), "closed: d does not reach q");
        apply(&mut timed, &[(1, true)]);
        assert!(!q(&timed));
    }

    #[test]
    fn a_flip_flop_takes_d_at_the_rising_edge_and_not_after() {
        let mut net = Net::new();
        let (d, c) = (net.input("d"), net.input("clock"));
        let clock = Clock::new(&mut net, c);
        let flip_flop = flip_flop(&mut net);
        let q = flip_flop.q;
        flip_flop.set(&mut net, d, &clock);
        net.output("q", q);
        let mut timed = start(&net.finish());
        let q = |timed: &Timed| timed.outputs()[0];
        apply(&mut timed, &[(0, true)]);
        assert!(!q(&timed), "nothing before the edge");
        apply(&mut timed, &[(1, true)]);
        assert!(q(&timed));
        // d moves one unit after the edge: too late to get in.
        timed.set_input(1, false);
        apply(&mut timed, &[]);
        apply(&mut timed, &[(0, false)]);
        timed.set_input(1, true);
        timed.tick();
        timed.set_input(0, true);
        apply(&mut timed, &[]);
        assert!(!q(&timed), "the edge took the old d");
        apply(&mut timed, &[(1, false)]);
        assert!(!q(&timed), "the falling edge changes nothing");
    }

    #[test]
    fn a_register_keeps_its_value_unless_loaded() {
        let mut net = Net::new();
        let d: Vec<Sig> = (0..4).map(|bit| net.input(&format!("d{bit}"))).collect();
        let (load, c) = (net.input("load"), net.input("clock"));
        let clock = Clock::new(&mut net, c);
        let register = register(&mut net, 4);
        let q = register.q.clone();
        register.set(&mut net, &d, load, &clock);
        for (bit, &value) in q.iter().enumerate() {
            net.output(&format!("q{bit}"), value);
        }
        let mut timed = start(&net.finish());
        let mut random = SplitMix64::new(4);
        let mut held = 0;
        for _ in 0..40 {
            let value = random.next_u64() as u32 & 15;
            let loading = random.next_u64() % 2 == 1;
            let mut inputs: Vec<(usize, bool)> =
                (0..4).map(|bit| (bit, (value >> bit) & 1 == 1)).collect();
            inputs.push((4, loading));
            apply(&mut timed, &inputs);
            apply(&mut timed, &[(5, true)]);
            apply(&mut timed, &[(5, false)]);
            if loading {
                held = value;
            }
            assert_eq!(number(&first(&timed, 4)), held);
        }
    }

    #[test]
    fn the_adder_adds_every_pair_of_four_bits() {
        let mut net = Net::new();
        let a: Vec<Sig> = (0..4).map(|bit| net.input(&format!("a{bit}"))).collect();
        let b: Vec<Sig> = (0..4).map(|bit| net.input(&format!("b{bit}"))).collect();
        let carry = net.input("carry");
        let (sum, out) = adder(&mut net, &a, &b, carry);
        for (bit, &value) in sum.iter().enumerate() {
            net.output(&format!("s{bit}"), value);
        }
        net.output("c", out);
        let mut timed = start(&net.finish());
        for va in 0..16u32 {
            for vb in 0..16u32 {
                for vc in 0..2u32 {
                    let mut inputs: Vec<(usize, bool)> = (0..4)
                        .flat_map(|bit| {
                            [(bit, (va >> bit) & 1 == 1), (4 + bit, (vb >> bit) & 1 == 1)]
                        })
                        .collect();
                    inputs.push((8, vc == 1));
                    apply(&mut timed, &inputs);
                    assert_eq!(number(&first(&timed, 5)), va + vb + vc, "{va}+{vb}+{vc}");
                }
            }
        }
    }

    #[test]
    fn the_decoder_raises_one_line() {
        let mut net = Net::new();
        let address: Vec<Sig> = (0..3).map(|bit| net.input(&format!("a{bit}"))).collect();
        for (line, &value) in decoder(&mut net, &address).iter().enumerate() {
            net.output(&format!("l{line}"), value);
        }
        let mut timed = start(&net.finish());
        for value in 0..8usize {
            let inputs: Vec<(usize, bool)> =
                (0..3).map(|bit| (bit, (value >> bit) & 1 == 1)).collect();
            apply(&mut timed, &inputs);
            let lines = first(&timed, 8);
            assert_eq!(lines.iter().filter(|&&line| line).count(), 1);
            assert!(lines[value]);
        }
    }

    #[test]
    fn the_memory_reads_what_was_written() {
        let mut net = Net::new();
        let address: Vec<Sig> = (0..3).map(|bit| net.input(&format!("a{bit}"))).collect();
        let data: Vec<Sig> = (0..4).map(|bit| net.input(&format!("d{bit}"))).collect();
        let write = net.input("write");
        let read = ram(&mut net, &address, &data, write);
        for (bit, &value) in read.iter().enumerate() {
            net.output(&format!("r{bit}"), value);
        }
        let mut timed = start(&net.finish());
        let mut model = [0u32; 8];
        let mut random = SplitMix64::new(9);
        for _ in 0..120 {
            let at = (random.next_u64() % 8) as usize;
            let value = random.next_u64() as u32 & 15;
            let mut inputs: Vec<(usize, bool)> =
                (0..3).map(|bit| (bit, (at >> bit) & 1 == 1)).collect();
            inputs.extend((0..4).map(|bit| (3 + bit, (value >> bit) & 1 == 1)));
            apply(&mut timed, &inputs);
            if random.next_u64() % 2 == 1 {
                apply(&mut timed, &[(7, true)]);
                apply(&mut timed, &[(7, false)]);
                model[at] = value;
            }
            assert_eq!(number(&first(&timed, 4)), model[at], "word {at}");
        }
    }

    #[test]
    fn the_oscillator_turns_every_half_period() {
        let mut net = Net::new();
        let clock = oscillator(&mut net, 5);
        net.output("clock", clock);
        let document = net.finish();
        let wires = document.temporal.as_ref().unwrap().wires();
        let mut timed = Timed::new(&document.circuit, &wires).unwrap();
        let mut turns = Vec::new();
        let mut last = timed.output(0);
        for _ in 0..60 {
            timed.tick();
            if timed.output(0) != last {
                last = timed.output(0);
                turns.push(timed.time());
            }
        }
        let gaps: Vec<u64> = turns.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(
            gaps.len() > 4 && gaps.iter().all(|&gap| gap == 5),
            "{turns:?}"
        );
    }
}
