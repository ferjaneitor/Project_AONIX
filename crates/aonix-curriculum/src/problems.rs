//! The problems of the computer levels (`docs/subsistemas/computadora/interno.md`).
//! Each input is a count `n` and `n` bytes.

use aonix_sim::SplitMix64;
use aonix_verify::Problem;

/// Most bytes in a list of level 13.
const LONGEST: u64 = 32;

fn list(random: &mut SplitMix64) -> Vec<u8> {
    let n = 1 + random.next_u64() % LONGEST;
    let mut input = vec![n as u8];
    input.extend((0..n).map(|_| random.next_u64() as u8));
    input
}

/// The bytes the count announces, as many as there are.
fn values(input: &[u8]) -> &[u8] {
    let rest = input.get(1..).unwrap_or_default();
    let count = input.first().map_or(0, |&n| usize::from(n));
    &rest[..count.min(rest.len())]
}

fn lists() -> Vec<Vec<u8>> {
    let with = |values: Vec<u8>| {
        let mut input = vec![values.len() as u8];
        input.extend(values);
        input
    };
    vec![
        with(vec![0]),
        with(vec![255]),
        with(vec![0; 32]),
        with(vec![255; 32]),
        with((0..32).collect()),
        with((0..32).rev().collect()),
    ]
}

fn echo(input: &[u8]) -> Vec<u8> {
    values(input).to_vec()
}

fn sum(input: &[u8]) -> Vec<u8> {
    vec![
        values(input)
            .iter()
            .fold(0u8, |sum, &value| sum.wrapping_add(value)),
    ]
}

fn maximum(input: &[u8]) -> Vec<u8> {
    vec![values(input).iter().copied().max().unwrap_or(0)]
}

type Expected = fn(&[u8]) -> Vec<u8>;

/// The problem called `name` in a catalog file.
pub(crate) fn lookup(name: &str) -> Option<Problem> {
    let (id, expected): (&'static str, Expected) = match name {
        "eco" => ("eco", echo),
        "suma" => ("suma", sum),
        "maximo" => ("maximo", maximum),
        _ => return None,
    };
    Some(Problem {
        id,
        generate: list,
        expected,
        edge_cases: lists,
    })
}
