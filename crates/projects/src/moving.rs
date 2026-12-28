//! A project's folder moved to another place on the disk, and the row
//! that says where it is with it.
//!
//! A project is known everywhere by its id, and where its folder is is
//! asked of its row each time it is needed ([`Projects::dir_of`]): the
//! runner's steps, an agent's turn and its wall, the library, the Git page
//! and what follows a project's files all ask, so a folder moved here is
//! where all of them go next. What follows a folder by its path is told
//! by `project.moved`, and follows it again where it now is.
//!
//! Nothing is moved from under what works in it: a move is refused while
//! anything holds a use of the folder (`using`), or while whoever asks
//! says something else is at work there (a service), and once it has
//! begun whatever asks for a use waits until it is over.
//!
//! What a move is to do is written down before anything is done
//! ([`MOVING`], with `project.moving`), and the row is written to say the
//! new place, with `project.moved`, in the write that takes the note away.
//! A daemon stopped anywhere between finds the note as it starts and
//! finishes the move from what is on the disk ([`Projects::finish_moves`],
//! `shifted::finish`) before anything is begun, so the row never says a
//! place the folder is not, once a start is done. Where it cannot be
//! finished, the note is taken away with `project.unmoved` and why, and
//! the row says where it was. That the folder is somewhere else is owed to
//! the project's channel ([`OWED`]), for whoever says it there.

use std::path::{Component, Path, PathBuf};

use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Projects, blocking, real};
use crate::shifted::{self, Came, Repaired};

/// What a move is to do, by the project's id, in the factory's journal
/// with the project's row, from before anything is moved until the row
/// says where it went. No copy of the factory takes it.
pub const MOVING: &str = "project.moving";
/// What is owed to be said in the project's channel of a folder that was
/// moved, by the project's id: kept in the write that says it moved, and
/// taken away by whoever says it.
pub const OWED: &str = "project.moved.owed";

/// Where a move is stopped, by a test that plays a daemon cut off there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// With what is to be done written down, and nothing done.
    Noted,
    /// With a copy whole beside the new place, not yet put there.
    Copied,
    /// With the copy in place and the old folder not yet removed.
    Placed,
    /// With the folder moved and its repository not yet told.
    Shifted,
    /// With its repository told, and the row not yet written.
    Repaired,
    /// With the row written, and nothing yet said in the channel.
    Written,
}

/// What came of a move.
#[derive(Clone, Debug, Serialize)]
pub struct Moved {
    pub project: String,
    /// Where its folder is now.
    pub path: String,
    /// Where it was.
    pub was: String,
    /// It went to another disk, and was copied there.
    pub copied: bool,
    /// What of the old folder could not be removed, and why.
    pub left: Option<String>,
    /// Its repository's worktrees, where each now is, the folder first.
    pub worktrees: Vec<String>,
    /// What git said where the worktrees could not all be told.
    pub git: Option<String>,
}

impl Moved {
    /// The sentence said in the project's channel.
    pub fn sentence(&self) -> String {
        let mut said =
            format!("The folder of `{}` is now at {} (it was at {}).", self.project, self.path, self.was);
        if self.copied {
            said.push_str(" It was on another disk, so it was copied there and the old folder removed.");
        }
        if let Some(left) = &self.left {
            said.push_str(&format!(" {left}: what is there is no longer the project's."));
        }
        if self.worktrees.len() > 1 {
            said.push_str(&format!(" Its {} worktrees were told where they are.", self.worktrees.len() - 1));
        }
        if let Some(git) = &self.git {
            said.push_str(&format!(" Git could not be told where all its worktrees are: {git}."));
        }
        said
    }

    fn said(&self, by: &str, after_a_stop: bool) -> Value {
        let mut data = json!({
            "project": self.project, "path": self.path, "was": self.was, "copied": self.copied, "by": by,
        });
        if after_a_stop {
            data["finished"] = json!(true);
        }
        data
    }
}

/// What a move notes before it does anything.
#[derive(Clone, Debug)]
struct Note {
    from: PathBuf,
    /// `from` as the system had it, its links followed, for what git says.
    real: PathBuf,
    to: PathBuf,
    copy: bool,
    by: String,
}

impl Note {
    fn value(&self) -> Value {
        json!({
            "from": self.from.to_string_lossy(), "real": self.real.to_string_lossy(),
            "to": self.to.to_string_lossy(), "copy": self.copy, "by": self.by,
        })
    }

    fn read(value: &Value) -> Option<Note> {
        let path = |name: &str| value[name].as_str().map(PathBuf::from);
        Some(Note {
            from: path("from")?,
            real: path("real").or_else(|| path("from"))?,
            to: path("to")?,
            copy: value["copy"].as_bool().unwrap_or(false),
            by: value["by"].as_str().unwrap_or("system").to_string(),
        })
    }
}

/// Lets new uses of a project's folder in again however a move ends,
/// unless it stopped where a test said, as a daemon cut off would.
struct Reopened<'a> {
    projects: &'a Projects,
    project: String,
    kept: bool,
}

impl Drop for Reopened<'_> {
    fn drop(&mut self) {
        if !self.kept {
            self.projects.uses.open(&self.project);
        }
    }
}

fn stopped(at: Stop) -> Error {
    Error::internal(format!("the move was stopped at {at:?}, where a test said"))
}

impl Projects {
    /// From now on a folder moved here is copied, as it would be to
    /// another disk, wherever it goes: for a test, where every folder it
    /// has is on one disk.
    pub fn moves_by_copying(&self, copy: bool) {
        self.copies_moves.store(copy, std::sync::atomic::Ordering::SeqCst);
    }

    /// Moves the folder of `id` to `to`, as `by`, and has its row say so.
    ///
    /// `to` is a whole path that is not there, or is an empty folder; it is
    /// not inside the project, nor where the factory keeps its own data.
    /// Into the folder the factory keeps its projects in it takes
    /// `projects:write`; anywhere else `admin`, as taking up a folder
    /// that is somewhere does. Refused while anything holds a use of the
    /// folder, or while `running` (asked once the folder is closed to new
    /// uses) says something is at work there, naming each.
    pub async fn move_to<F, Fut>(
        &self,
        id: &str,
        to: &Path,
        by: &Principal,
        running: F,
        stop: Option<Stop>,
    ) -> Result<Moved>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Vec<String>>,
    {
        by.require("projects:write")?;
        let from = self.dir(id)?;
        let to = self.destination(id, &from, to, by).await?;
        if let Err(held) = self.uses.close(id) {
            return Err(in_use(id, &held));
        }
        let mut reopened = Reopened { projects: self, project: id.to_string(), kept: false };
        if let Err(held) = self.uses.drained(id).await {
            return Err(in_use(id, &held));
        }
        let running = running().await;
        if !running.is_empty() {
            return Err(in_use(id, &running));
        }
        if let Some(holdings) = self.holdings() {
            let at = to.clone();
            blocking(move || holdings.take(&at)).await?;
        }
        let copy = self.copies_moves.load(std::sync::atomic::Ordering::SeqCst);
        let note = Note { real: real(&from), from, to, copy, by: by.actor() };
        let (project, kept, source) = (id.to_string(), note.value(), Source::actor(by.actor()));
        let said = json!({
            "project": id, "path": note.to.to_string_lossy(), "was": note.from.to_string_lossy(), "by": by.actor(),
        });
        self.journal
            .write(move |writing| {
                writing.keep(MOVING, &project, &kept)?;
                writing.say_here("project.moving", source, said)?;
                Ok(())
            })
            .await?;
        if stop == Some(Stop::Noted) {
            reopened.kept = true;
            return Err(stopped(Stop::Noted));
        }
        let (from, to) = (note.from.clone(), note.to.clone());
        let came = blocking(move || shifted::shift(&from, &to, copy, stop)).await;
        let came = match came {
            Ok(Came::Moved { copied, left }) => (copied, left),
            Ok(Came::Stopped) => {
                reopened.kept = true;
                return Err(stopped(stop.unwrap_or(Stop::Copied)));
            }
            Err(why) => {
                self.unmoved(id, &note, &why.message).await;
                return Err(why);
            }
        };
        if stop == Some(Stop::Shifted) {
            reopened.kept = true;
            return Err(stopped(Stop::Shifted));
        }
        let moved = self.settle_move(id, &note, came, stop, false).await;
        // Stopped where a test said, it is left as a daemon cut off there leaves it.
        reopened.kept = stop.is_some() && moved.is_err();
        drop(reopened);
        moved
    }

    /// Tells the repository where it is, writes the row, and has every
    /// lookup say the new place: the rest of a move once the folder is
    /// there, after a stop too.
    async fn settle_move(
        &self,
        id: &str,
        note: &Note,
        (copied, left): (bool, Option<String>),
        stop: Option<Stop>,
        after_a_stop: bool,
    ) -> Result<Moved> {
        let (from, real, to) = (note.from.clone(), note.real.clone(), note.to.clone());
        let Repaired { worktrees, said } = blocking(move || Ok(shifted::repair(&from, &real, &to))).await?;
        if stop == Some(Stop::Repaired) {
            return Err(stopped(Stop::Repaired));
        }
        let moved = Moved {
            project: id.to_string(),
            path: note.to.to_string_lossy().into_owned(),
            was: note.from.to_string_lossy().into_owned(),
            copied,
            left,
            worktrees,
            git: said,
        };
        let (project, row, source) = (id.to_string(), moved.clone(), Source::actor(note.by.clone()));
        let data = moved.said(&note.by, after_a_stop);
        let owed = json!({ "said": moved.sentence() });
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                transaction
                    .execute("UPDATE projects SET path = ?2 WHERE id = ?1", params![project, row.path])?;
                // What is there is this project's now, whatever was being made there once.
                crate::claimed::made(transaction, &project, &row.path)?;
                writing.forget(MOVING, &project)?;
                writing.keep(OWED, &project, &owed)?;
                writing.say_here("project.moved", source, data)?;
                Ok(())
            })
            .await?;
        if stop == Some(Stop::Written) {
            return Err(stopped(Stop::Written));
        }
        self.dirs.lock().expect("projects lock").insert(id.to_string(), note.to.clone());
        if let Some(holdings) = self.holdings() {
            let (was, now) = (note.from.clone(), note.to.clone());
            let _ = blocking(move || {
                holdings.give_back(&was);
                // Taken before the move began, and again for a start that finished one.
                holdings.take(&now)
            })
            .await;
        }
        Ok(moved)
    }

    /// Takes the note of a move that could not be made away, saying why:
    /// the folder is where it was, and the row says so.
    async fn unmoved(&self, id: &str, note: &Note, why: &str) {
        let (project, source) = (id.to_string(), Source::actor(note.by.clone()));
        let data = json!({ "project": id, "path": note.from.to_string_lossy(), "why": why });
        let _ = self
            .journal
            .write(move |writing| {
                writing.forget(MOVING, &project)?;
                writing.say_here("project.unmoved", source, data)?;
                Ok(())
            })
            .await;
        if let Some(holdings) = self.holdings() {
            let to = note.to.clone();
            let _ = blocking(move || {
                holdings.give_back(&to);
                Ok(())
            })
            .await;
        }
    }

    /// Finishes every move a daemon was stopped in the middle of, from
    /// what is on the disk: what a start does before anything is begun.
    /// Each that cannot be finished is taken away, saying why, and its
    /// folder is where its row says.
    pub async fn finish_moves(&self) -> Vec<Moved> {
        let Ok(noted) = self.journal.kv_list(MOVING).await else { return Vec::new() };
        let mut finished = Vec::new();
        for (id, value) in noted {
            let Some(note) = Note::read(&value) else { continue };
            if self.dir_of(&id).is_none() {
                let _ = self.journal.kv_set(MOVING, &id, &Value::Null).await;
                continue;
            }
            let (from, to, copy) = (note.from.clone(), note.to.clone(), note.copy);
            match blocking(move || shifted::finish(&from, &to, copy)).await {
                Ok(Came::Moved { copied, left }) => {
                    if let Ok(moved) = self.settle_move(&id, &note, (copied, left), None, true).await {
                        finished.push(moved);
                    }
                }
                Ok(Came::Stopped) => {}
                Err(why) => self.unmoved(&id, &note, &why.message).await,
            }
        }
        finished
    }

    /// What is owed to be said in the channels of the projects whose
    /// folders were moved: by project, the sentence.
    pub async fn moves_owed(&self) -> Vec<(String, String)> {
        let owed = self.journal.kv_list(OWED).await.unwrap_or_default();
        owed.into_iter().filter_map(|(id, said)| Some((id, said["said"].as_str()?.to_string()))).collect()
    }

    /// That what was owed of `id` was said.
    pub async fn move_said(&self, id: &str) {
        let _ = self.journal.kv_set(OWED, id, &Value::Null).await;
    }

    /// `to` as a place `id`'s folder may go, or why not.
    async fn destination(&self, id: &str, from: &Path, to: &Path, by: &Principal) -> Result<PathBuf> {
        let plain = to
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::RootDir | Component::Prefix(_)));
        if !to.is_absolute() || !plain {
            return Err(Error::invalid(format!(
                "say where the folder is to go as a whole path, from the top, with no `.` or `..` in it: {} is not one",
                to.display()
            )));
        }
        let (whole_to, whole_from) = (real(to), real(from));
        if kernel::whole::within(&whole_to, &whole_from) {
            return Err(Error::invalid(format!(
                "{} is inside `{id}`'s own folder ({}), and a folder cannot be moved into itself. Say a place outside it",
                to.display(),
                from.display()
            )));
        }
        if kernel::whole::within(&whole_from, &whole_to) {
            return Err(Error::invalid(format!(
                "{} holds `{id}`'s own folder ({}): say the folder it is to become, such as {}",
                to.display(),
                from.display(),
                to.join(id).display()
            )));
        }
        // Into the factory's own folder of projects is the factory's to
        // arrange; anywhere else is somewhere on the device, as a folder
        // taken up as a project is.
        let made = real(&self.root);
        if !(kernel::whole::within(&whole_to, &made) && whole_to != made) {
            by.require("admin")?;
        }
        self.outside_the_factory(to)?;
        if to.is_file() {
            return Err(Error::invalid(format!(
                "{} is a file: say a folder that is not there yet, or one that is empty",
                to.display()
            )));
        }
        if shifted::holds_anything(to) {
            return Err(Error::invalid(format!(
                "{} has something in it already, and a project's folder is moved to a place of its own, never \
                 into another folder's: say a folder that is not there yet, or one that is empty",
                to.display()
            )));
        }
        let taken = self.list().await?.into_iter().find(|project| {
            project.id != id && kernel::whole::same(&real(Path::new(&project.path)), &whole_to)
        });
        if let Some(other) = taken {
            return Err(Error::conflict(format!(
                "{} is where `{}` is kept: say another place",
                to.display(),
                other.id
            )));
        }
        // Somewhere the factory may write: the folder above is made, or
        // what stops it is said, before anything is moved.
        if let Some(above) = to.parent() {
            let above = above.to_path_buf();
            blocking(move || {
                std::fs::create_dir_all(&above).map_err(|err| {
                    Error::invalid(format!(
                        "the folder cannot go to {}: {err}. Say a place this factory may write in",
                        above.display()
                    ))
                })
            })
            .await?;
        }
        Ok(to.to_path_buf())
    }
}

/// Why a folder is not moved while something works in it.
fn in_use(id: &str, held: &[String]) -> Error {
    Error::conflict(format!(
        "`{id}`'s folder is not moved while something works in it: {}. Move it once that is over: a turn or a \
         step ends by itself, and a service once what started it is stopped (`{cli} stop <instance>`)",
        held.join("; "),
        cli = brand::CLI
    ))
}
