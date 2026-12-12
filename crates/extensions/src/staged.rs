//! Packages installed as one step on disk: each new copy written whole
//! beside the installed ones (under [`STAGED`] in the folder they are kept
//! in), then put in place of the old ones together, so that a daemon
//! stopped anywhere leaves the old copies in place, or every new one, and
//! never some of each.
//!
//! The step is decided by one small file written whole and renamed into
//! place (`decided.json`, saying which packages and by whom). Before it,
//! what is staged is nobody's and is taken away as the daemon starts
//! ([`finish`]), and the old copies are where they were. After it, every
//! new copy goes in place, by the step itself or by the daemon starting
//! after a stop. Each goes in by renames of whole folders: the old copy
//! aside, then the new one where it was. The old copy's manifest is kept
//! in the new one as a copy replaced always kept it (`extension.was.yaml`),
//! written as the new copy is staged.
//!
//! The staging folder's name begins with a dot and holds no manifest of its
//! own, so reading the installed packages ([`crate::brought::load_all`])
//! never takes it for one.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The folder beside the installed packages that a step's new copies are written in.
pub const STAGED: &str = ".staged";
/// The new copies, each in a folder of its package's name.
const NEW: &str = "new";
/// The old copies, moved aside as the new ones are put in place.
const OLD: &str = "old";
/// What decides the step, written whole and renamed into place.
const DECIDED: &str = "decided.json";

/// Where a step is stopped, by a test that plays a daemon cut off there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// With every new copy written beside the old ones, and nothing decided.
    Staged,
    /// With the step decided, and no copy put in place.
    Decided,
    /// With the first package's old copy moved aside, and its new one not yet in its place.
    Aside,
    /// With the first package's new copy in place, and the others not.
    Placed,
}

/// What a step decided: the packages put in place together, in the order
/// they are put, and who asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decided {
    pub packages: Vec<String>,
    pub by: String,
}

/// Begins a step in the folder `dir` the packages are kept in: what an
/// earlier step left is finished or taken away first ([`finish`]), and the
/// folder the new copies are written in is made, empty. Each new copy is
/// written whole into [`new_copy`] of it before [`put_in_place`].
pub fn begin(dir: &Path) -> std::io::Result<()> {
    finish(dir)?;
    std::fs::create_dir_all(dir.join(STAGED).join(NEW))
}

/// The folder the new copy of `name` is written in, in a step begun in `dir`.
pub fn new_copy(dir: &Path, name: &str) -> PathBuf {
    dir.join(STAGED).join(NEW).join(name)
}

/// Decides the step and puts every new copy in place of the old one of its
/// name (or where none was), in `decided`'s order; then takes the old
/// copies and the staging folder away. Stopped where a test said (`stop`),
/// it is left as a daemon cut off there leaves it, and says where.
pub fn put_in_place(dir: &Path, decided: &Decided, stop: Option<Stop>) -> std::io::Result<Option<Stop>> {
    let staged = dir.join(STAGED);
    if stop == Some(Stop::Staged) {
        return Ok(stop);
    }
    let part = staged.join(format!("{DECIDED}.part"));
    std::fs::write(&part, serde_json::to_vec(decided)?)?;
    std::fs::File::open(&part)?.sync_all()?;
    std::fs::rename(&part, staged.join(DECIDED))?;
    if stop == Some(Stop::Decided) {
        return Ok(stop);
    }
    for (at, name) in decided.packages.iter().enumerate() {
        let first = at == 0;
        aside(dir, name)?;
        if first && stop == Some(Stop::Aside) {
            return Ok(stop);
        }
        placed(dir, name)?;
        if first && stop == Some(Stop::Placed) {
            return Ok(stop);
        }
    }
    let _ = std::fs::remove_dir_all(&staged);
    Ok(None)
}

/// Finishes what a step left in `dir`, as the daemon starts (and as
/// another step begins): one that was decided has every new copy put in
/// place, and is given back; one that was not has what it staged taken
/// away, leaving the old copies where they are.
pub fn finish(dir: &Path) -> std::io::Result<Option<Decided>> {
    let staged = dir.join(STAGED);
    if !staged.exists() {
        return Ok(None);
    }
    // Renamed into place whole, it is there and readable, or not there.
    let decided: Option<Decided> =
        std::fs::read(staged.join(DECIDED)).ok().and_then(|text| serde_json::from_slice(&text).ok());
    if let Some(decided) = &decided {
        for name in &decided.packages {
            aside(dir, name)?;
            placed(dir, name)?;
        }
    }
    std::fs::remove_dir_all(&staged)?;
    Ok(decided)
}

/// Moves the copy of `name` that is installed aside, where its new one is
/// still staged: while that is so, what is in its place is the old copy.
fn aside(dir: &Path, name: &str) -> std::io::Result<()> {
    let here = dir.join(name);
    if !new_copy(dir, name).exists() || !here.exists() {
        return Ok(());
    }
    let old = dir.join(STAGED).join(OLD);
    std::fs::create_dir_all(&old)?;
    std::fs::rename(&here, old.join(name))
}

/// Puts the staged new copy of `name` where its old copy was, once that is aside.
fn placed(dir: &Path, name: &str) -> std::io::Result<()> {
    let new = new_copy(dir, name);
    if !new.exists() {
        return Ok(());
    }
    std::fs::rename(new, dir.join(name))
}
