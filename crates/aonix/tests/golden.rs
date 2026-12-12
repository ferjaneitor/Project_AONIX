//! Recorded hash, metrics and truth table of every valid fixture. The parser,
//! simulator and evaluator can be rewritten; these results must not change.
//!
//! Rewrite the reference file only when a fixture itself changes:
//! `cargo test -p aonix --test golden -- --ignored`

use std::fmt::Write as _;
use std::path::PathBuf;

use aonix::circuit_model::Bit;
use aonix::eval::evaluate;
use aonix::format::aoncir::{hash_canonical, parse};
use aonix::simulation::simulate_exhaustive;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

fn current() -> String {
    let mut fixtures: Vec<PathBuf> = std::fs::read_dir(data())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "aoncir"))
        .collect();
    fixtures.sort();

    let mut report = String::new();
    for path in fixtures {
        let circuit = parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let name = path.file_stem().unwrap().to_string_lossy();
        writeln!(report, "== {name}").unwrap();
        writeln!(report, "{}", hash_canonical(&circuit)).unwrap();
        writeln!(report, "{:?}", evaluate(&circuit)).unwrap();
        for (input, output) in simulate_exhaustive(&circuit).unwrap() {
            let text = |bits: &[Bit]| -> String {
                bits.iter()
                    .map(|bit| if bit.is_one() { '1' } else { '0' })
                    .collect()
            };
            writeln!(
                report,
                "{} {}",
                text(input.as_slice()),
                text(output.as_slice())
            )
            .unwrap();
        }
    }
    report
}

#[test]
fn fixtures_still_simulate_and_measure_as_recorded() {
    let recorded = std::fs::read_to_string(data().join("golden.txt")).unwrap();
    assert_eq!(current(), recorded.replace("\r\n", "\n"));
}

#[test]
#[ignore = "rewrites the reference file"]
fn regenerate() {
    std::fs::write(data().join("golden.txt"), current()).unwrap();
}
