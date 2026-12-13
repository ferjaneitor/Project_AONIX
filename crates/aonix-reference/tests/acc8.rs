//! The reference computer of level 13 (`docs/subsistemas/computadora/referencia-1.md`).

use std::path::PathBuf;

use aonix_core::format::aoncir::write_document;
use aonix_curriculum::{Catalog, TaskKind};
use aonix_reference::{acc8, programs};
use aonix_verify::verify_problem;

/// Where the catalog reads the reference from.
fn saved() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../aonix-curriculum/reference/level-13")
}

fn programs() -> [(&'static str, Vec<u8>); 3] {
    [
        ("eco", programs::eco()),
        ("suma", programs::suma()),
        ("maximo", programs::maximo()),
    ]
}

#[test]
fn the_reference_solves_level_13_on_several_seeds() {
    let computer = acc8::computer(32);
    let catalog = Catalog::builtin().unwrap();
    for (id, program) in programs() {
        let (_, task) = catalog.find(id).unwrap();
        let TaskKind::Computer(task) = &task.kind else {
            panic!("{id} is a computer problem");
        };
        for seed in [1, 2] {
            let report = verify_problem(&computer, &program, &task.problem, seed, &task.limits);
            assert!(report.passed, "{id}, seed {seed}: {:?}", report.failure);
        }
    }
}

/// Past 128 bytes the length register is wider than the length byte.
#[test]
fn a_larger_memory_still_runs_the_programs() {
    use aonix_verify::{Limits, run};

    let limits = Limits {
        boot_ticks: 1_000_000,
        run_ticks: 2_000_000,
        program_bytes: 1024,
        gates: usize::MAX,
    };
    let computer = acc8::computer(256);
    let ran = run(&computer, &programs::suma(), &[3, 1, 2, 3], &limits).unwrap();
    assert_eq!(ran.output, [6]);
}

#[test]
fn the_saved_reference_is_the_generated_one() {
    let text = std::fs::read_to_string(saved().join("computer.aoncir")).unwrap();
    assert_eq!(
        text.replace("\r\n", "\n"),
        write_document(&acc8::computer(32))
    );
    for (id, program) in programs() {
        let bytes = std::fs::read(saved().join(format!("programs/{id}.bin"))).unwrap();
        assert_eq!(bytes, program, "{id}");
    }
    // And it is what the catalog hands out.
    let reference = Catalog::builtin().unwrap().levels[13].reference().unwrap();
    assert_eq!(reference.computer, acc8::computer(32));
    assert_eq!(reference.programs["suma"], programs::suma());
}

/// `cargo test -p aonix-reference --test acc8 -- --ignored`
#[test]
#[ignore = "writes the files of the reference"]
fn regenerate() {
    std::fs::create_dir_all(saved().join("programs")).unwrap();
    std::fs::write(
        saved().join("computer.aoncir"),
        write_document(&acc8::computer(32)),
    )
    .unwrap();
    for (id, program) in programs() {
        std::fs::write(saved().join(format!("programs/{id}.bin")), program).unwrap();
    }
}
