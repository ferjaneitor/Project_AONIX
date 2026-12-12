//! Windows refuses to replace a file while some program holds it open without
//! sharing deletion, as antivirus and indexers do for an instant (H-31).
#![cfg(windows)]

use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::thread::JoinHandle;
use std::time::Duration;

use aonix::curriculum::{Catalog, Progress};

const SHARE_READ: u32 = 1;

/// Holds `file` open for a moment, from another thread.
fn hold(file: &Path) -> JoinHandle<()> {
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(file)
        .unwrap();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        drop(held);
    })
}

#[test]
fn a_record_held_open_for_an_instant_is_still_saved() {
    let data = std::env::temp_dir().join(format!("aonix_held_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let catalog = Catalog::builtin().unwrap();
    Progress::update(&data, "yo", &catalog, |_| {}).unwrap();

    let release = hold(&data.join("progress/yo.toml"));
    let saved = Progress::update(&data, "yo", &catalog, |progress| {
        progress.levels[0].proposed = 7;
    });
    release.join().unwrap();
    saved.unwrap();
    let text = std::fs::read_to_string(data.join("progress/yo.toml")).unwrap();
    assert!(text.contains("proposed = 7"), "{text}");
    let _ = std::fs::remove_dir_all(&data);
}
