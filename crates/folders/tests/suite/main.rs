//! What is done to a factory's files as files, where no daemon is needed to
//! see it. The rest of this crate is played through the daemon, by the API
//! suite.

mod kinds;
mod renamed;

use std::path::PathBuf;

/// A folder of a test's own, gone with it.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fresh one under the build's own target directory, never the system's
/// temp directory: on the machines this runs on that is RAM.
fn scratch(name: &str) -> Scratch {
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("folders-{name}-{}", kernel::id::secret()));
    std::fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}
