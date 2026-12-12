//! The closed set of reference functions a task may name when its table cannot
//! be written out. Buses are given bit 0 (the least significant) first, in the
//! order of the ports.

/// A reference function and the number of ports it expects.
pub(crate) struct Reference {
    pub(crate) inputs: usize,
    pub(crate) outputs: usize,
    pub(crate) function: fn(&[bool]) -> Vec<bool>,
}

fn number(bits: &[bool]) -> u64 {
    bits.iter()
        .rev()
        .fold(0, |number, &bit| number << 1 | u64::from(bit))
}

fn word(number: u64, width: usize) -> impl Iterator<Item = bool> {
    (0..width).map(move |bit| (number >> bit) & 1 == 1)
}

fn operands<const W: usize>(input: &[bool]) -> (u64, u64) {
    (number(&input[..W]), number(&input[W..2 * W]))
}

/// carry_out sum = a + b + carry_in
fn add<const W: usize>(input: &[bool]) -> Vec<bool> {
    let (a, b) = operands::<W>(input);
    word(a + b + u64::from(input[2 * W]), W + 1).collect()
}

/// diff = a - b, borrow
fn sub<const W: usize>(input: &[bool]) -> Vec<bool> {
    let (a, b) = operands::<W>(input);
    word(a.wrapping_sub(b), W).chain([a < b]).collect()
}

/// eq, gt, lt
fn compare<const W: usize>(input: &[bool]) -> Vec<bool> {
    let (a, b) = operands::<W>(input);
    vec![a == b, a > b, a < b]
}

/// y = s ? b : a
fn bus_mux<const W: usize>(input: &[bool]) -> Vec<bool> {
    let from = if input[2 * W] { W } else { 0 };
    input[from..from + W].to_vec()
}

/// y = the bus numbered by the two select bits
fn bus_select<const W: usize>(input: &[bool]) -> Vec<bool> {
    let from = number(&input[4 * W..4 * W + 2]) as usize * W;
    input[from..from + W].to_vec()
}

/// low = d when s is 0, high = d when s is 1
fn bus_demux<const W: usize>(input: &[bool]) -> Vec<bool> {
    let select = input[W];
    let low = input[..W].iter().map(|&bit| bit && !select);
    low.chain(input[..W].iter().map(|&bit| bit && select))
        .collect()
}

fn zero<const W: usize>(input: &[bool]) -> Vec<bool> {
    vec![number(&input[..W]) == 0]
}

/// The result, then carry (or borrow), zero, signed overflow and negative.
fn with_flags<const W: usize>(result: u64, carry: bool, overflow: bool) -> Vec<bool> {
    let negative = (result >> (W - 1)) & 1 == 1;
    word(result, W)
        .chain([carry, result == 0, overflow, negative])
        .collect()
}

fn top<const W: usize>(number: u64) -> bool {
    (number >> (W - 1)) & 1 == 1
}

fn addition<const W: usize>(a: u64, b: u64) -> (u64, bool, bool) {
    let full = a + b;
    let result = full & ((1 << W) - 1);
    let overflow = top::<W>(a) == top::<W>(b) && top::<W>(a) != top::<W>(result);
    (result, full != result, overflow)
}

fn subtraction<const W: usize>(a: u64, b: u64) -> (u64, bool, bool) {
    let result = a.wrapping_sub(b) & ((1 << W) - 1);
    let overflow = top::<W>(a) != top::<W>(b) && top::<W>(a) != top::<W>(result);
    (result, a < b, overflow)
}

fn add_flags<const W: usize>(input: &[bool]) -> Vec<bool> {
    let (a, b) = operands::<W>(input);
    let (result, carry, overflow) = addition::<W>(a, b);
    with_flags::<W>(result, carry, overflow)
}

fn sub_flags<const W: usize>(input: &[bool]) -> Vec<bool> {
    let (a, b) = operands::<W>(input);
    let (result, borrow, overflow) = subtraction::<W>(a, b);
    with_flags::<W>(result, borrow, overflow)
}

/// is_and, is_or, is_not, is_add, is_sub for a 3-bit operation code.
fn opcodes<const W: usize>(input: &[bool]) -> Vec<bool> {
    let code = number(&input[..3]);
    (0..5).map(|each| code == each).collect()
}

/// `op`: 0 AND, 1 OR, 2 NOT a, 3 add, 4 subtract; 5 to 7 give zero.
fn alu<const W: usize>(input: &[bool]) -> Vec<bool> {
    let (a, b) = operands::<W>(input);
    let (result, carry, overflow) = match number(&input[2 * W..2 * W + 3]) {
        0 => (a & b, false, false),
        1 => (a | b, false, false),
        2 => (!a & ((1 << W) - 1), false, false),
        3 => addition::<W>(a, b),
        4 => subtraction::<W>(a, b),
        _ => (0, false, false),
    };
    with_flags::<W>(result, carry, overflow)
}

/// The function called `name` for buses of `width` bits.
pub(crate) fn lookup(name: &str, width: usize) -> Option<Reference> {
    macro_rules! sized {
        ($function:ident) => {
            match width {
                1 => $function::<1> as fn(&[bool]) -> Vec<bool>,
                2 => $function::<2>,
                4 => $function::<4>,
                8 => $function::<8>,
                16 => $function::<16>,
                32 => $function::<32>,
                _ => return None,
            }
        };
    }
    let w = width;
    let (function, inputs, outputs) = match name {
        "add" => (sized!(add), 2 * w + 1, w + 1),
        "sub" => (sized!(sub), 2 * w, w + 1),
        "compare" => (sized!(compare), 2 * w, 3),
        "bus_mux" => (sized!(bus_mux), 2 * w + 1, w),
        "bus_select" => (sized!(bus_select), 4 * w + 2, w),
        "bus_demux" => (sized!(bus_demux), w + 1, 2 * w),
        "zero" => (sized!(zero), w, 1),
        "add_flags" => (sized!(add_flags), 2 * w, w + 4),
        "sub_flags" => (sized!(sub_flags), 2 * w, w + 4),
        "opcodes" => (sized!(opcodes), 3, 5),
        "alu" => (sized!(alu), 2 * w + 3, w + 4),
        _ => return None,
    };
    Some(Reference {
        inputs,
        outputs,
        function,
    })
}
