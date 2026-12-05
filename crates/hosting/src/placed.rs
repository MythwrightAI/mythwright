//! The command-line client an agent's program finds first on its path: the
//! product's command name in the folder `agents::Config::bin`, leading to the
//! program the daemon was started from.
//!
//! It is put there as each daemon starts, and in one step. A program that
//! outlived the daemon before goes on calling it: a wall shows that folder
//! as it is now, not as it was, so a client taken away and then made again
//! would be missing to it for that moment.

use std::path::Path;

/// Puts the client in `bin`, leading to `program`: a link made beside and
/// renamed over the one there; where links are not given out freely, a copy
/// made beside and renamed over, and where one in use cannot be written over
/// (Windows), that one moved aside first, as an install moves a program.
/// Nothing is put where there is no program to lead to.
pub fn place(bin: &Path, program: &Path) {
    if !program.is_file() || std::fs::create_dir_all(bin).is_err() {
        return;
    }
    let name = format!("{}{}", brand::CLI, std::env::consts::EXE_SUFFIX);
    let (at, new, old) =
        (bin.join(&name), bin.join(format!(".{name}.new")), bin.join(format!(".{name}.old")));
    let _ = std::fs::remove_file(&new);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(program, &new);
    #[cfg(not(unix))]
    let made = std::fs::copy(program, &new).map(|_| ());
    if made.is_err() {
        return;
    }
    if std::fs::rename(&new, &at).is_ok() {
        // What was moved aside by a start before, once nothing runs it.
        let _ = std::fs::remove_file(&old);
        return;
    }
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(&at, &old).is_ok() {
        let _ = std::fs::rename(&new, &at);
    }
}
