//! The one way the platform replaces a file. It lives here because this is the
//! lowest crate that writes any.

use std::io;
use std::path::Path;
use std::time::Duration;

/// Renames `from` onto `to`. Windows refuses while some program holds `to` open
/// without sharing deletion, as antivirus and indexers do for an instant, so a
/// refusal is tried again for a second before it is believed (H-31).
pub fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..100 {
        match std::fs::rename(from, to) {
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                std::thread::sleep(Duration::from_millis(10));
            }
            done => return done,
        }
    }
    std::fs::rename(from, to)
}
