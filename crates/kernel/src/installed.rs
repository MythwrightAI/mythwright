//! Where an installed copy is put, and where its commands are.
//!
//! One source file read by two programs: the application, as
//! `kernel::installed` (`mw install` puts the package for Windows there, and
//! `mw desktop` looks there for the window), and the tooling, by its path
//! (`cargo xtask install`, which stands on the standard library alone and so
//! cannot have this crate). Written once, the two cannot come to name two
//! places. It is the standard library alone, and asks nothing of the
//! system: what the environment says is handed in.

use std::ffi::OsString;
use std::path::PathBuf;

/// The folder a copy goes in when nobody says where: a folder of the
/// product's own among the user's programs, and never among its data.
/// `%LOCALAPPDATA%\Programs\<id>` on Windows, `~/.local/lib/<id>` elsewhere.
/// `None` where what it is made from (`LOCALAPPDATA`, `HOME`) is not set.
pub fn copy_folder(
    windows: bool,
    local: Option<OsString>,
    home: Option<OsString>,
    id: &str,
) -> Option<PathBuf> {
    match windows {
        true => Some(PathBuf::from(local.filter(|local| !local.is_empty())?).join("Programs").join(id)),
        false => {
            Some(PathBuf::from(home.filter(|home| !home.is_empty())?).join(".local").join("lib").join(id))
        }
    }
}

/// Where the commands go: the same place under a person's own folder on
/// every system, `~/.local/bin` (`%USERPROFILE%\.local\bin` on Windows).
pub fn bin_folder(home: Option<OsString>) -> Option<PathBuf> {
    Some(PathBuf::from(home.filter(|home| !home.is_empty())?).join(".local").join("bin"))
}

/// A person's own folder: `HOME`, and where a system has none, what it says
/// in its place (`USERPROFILE`). Asked of `var`, which reads the
/// environment.
pub fn home(var: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    var("HOME").filter(|home| !home.is_empty()).or_else(|| var("USERPROFILE"))
}
