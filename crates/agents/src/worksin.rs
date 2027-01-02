//! Where an agent's program is run for a turn. It came out of
//! [`crate::turns`] when that file was at its ceiling.

use std::path::{Component, Path, PathBuf};

use kernel::whole;

use crate::{Agents, Slot};

impl Agents {
    /// Where a slot's program is run: its project's directory, or `cwd`
    /// within it when a turn is to be taken somewhere of its own there.
    /// The sentence says why not, for whoever asked for the turn.
    ///
    /// One that works in no project works in the folder that is its
    /// own, and for a turn of the kept channel `kept` in the one that is
    /// its own for that channel (`crate::kept`).
    pub(crate) fn workdir(
        &self,
        slot: &Slot,
        cwd: Option<&str>,
        kept: Option<&str>,
    ) -> std::result::Result<PathBuf, String> {
        let base = match (&slot.project, kept) {
            (Some(project), _) => self
                .inner
                .studio
                .projects
                .dir_of(project)
                .ok_or_else(|| format!("its project `{project}` is gone"))?,
            (None, None) => self.inner.config.home.join(&slot.name),
            (None, Some(kept)) => {
                self.place_made(&slot.name, kept, "")?;
                self.place_for(&slot.name, kept)
            }
        };
        let Some(cwd) = cwd else { return Ok(base) };
        let Some(project) = &slot.project else {
            return Err(format!(
                "`cwd` is a directory of the agent's project, and `{}` works in none",
                slot.name
            ));
        };
        let within = Path::new(cwd).components().all(|part| matches!(part, Component::Normal(_)));
        if !within {
            return Err(format!(
                "`cwd` is a directory within the project `{project}`, written from its top, such as                  `.lanes/{project}-1`; `{cwd}` would leave it"
            ));
        }
        let dir = base.join(cwd);
        // What is there may lead out of the project all the same.
        let inside = whole::whole(&dir).ok().zip(whole::whole(&base).ok());
        match inside {
            Some((dir, base)) if dir.is_dir() && whole::within(&dir, &base) => Ok(dir),
            Some((dir, _)) if dir.is_dir() => {
                Err(format!("`cwd` is a directory within the project `{project}`; `{cwd}` leads out of it"))
            }
            _ => Err(format!("the project `{project}` has no directory `{cwd}` to work in")),
        }
    }
}
