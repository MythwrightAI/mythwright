//! A project's own behaviours saved as files of its folder: what was last
//! made of each file, so that a file is loaded once for each text it is
//! saved with, and one that does not load is said once.
//!
//! Following the folder is the node's (`api::filed`); loading what is
//! found there is [`Kept::load_in`], as `behaviour load --project` loads.
//! What is kept here is only what of each file was looked at last: the
//! hash of its text and its words, and the version it loaded as or why it
//! did not. A file saved again with the text it had is passed over, so a
//! version somebody made current by hand since is left as they made it.

use journal::Journal;
use kernel::{Result, Source};
use serde_json::{Value, json};

use crate::kept::Kept;

/// Where what was last made of each file is kept, by its project and
/// where the file is in the project (`shop <product>/behaviours/greet.js`).
pub const FILES: &str = "behaviours.files";

fn key(project: &str, path: &str) -> String {
    format!("{project} {path}")
}

impl Kept {
    /// What was last made of the file `path` of `project`: `{ hash,
    /// version }` where it loaded, `{ hash, why }` where it did not.
    pub async fn filed(&self, project: &str, path: &str) -> Option<Value> {
        self.journal.kv_get(FILES, &key(project, path)).await.ok().flatten()
    }

    /// Keeps that the file `path` of `project`, whose text and words hash
    /// to `hash`, loaded as `version`.
    pub async fn file_loaded(&self, project: &str, path: &str, hash: &str, version: &str) -> Result<()> {
        let (at, kept) = (key(project, path), json!({ "hash": hash, "version": version }));
        self.journal.write(move |writing| writing.keep(FILES, &at, &kept)).await.map(|_| ())
    }

    /// Keeps that the file did not load, and says why, in one write
    /// (`behaviour.refused`): what was current for the project before is
    /// current still.
    pub async fn file_refused(&self, refused: Refused<'_>) -> Result<()> {
        let Refused { project, path, name, hash, why, by } = refused;
        let at = key(project, path);
        let kept = json!({ "hash": hash, "why": why });
        let said = json!({ "project": project, "path": path, "name": name, "why": why, "by": by });
        let source = Source::actor(by.to_string());
        write(&self.journal, at, kept, said, source).await
    }
}

/// A file of a project's own behaviour that did not load.
pub struct Refused<'a> {
    pub project: &'a str,
    pub path: &'a str,
    /// What it was to be called, from where it is.
    pub name: &'a str,
    pub hash: &'a str,
    pub why: &'a str,
    /// Who it would have been loaded as, as an actor.
    pub by: &'a str,
}

async fn write(journal: &Journal, at: String, kept: Value, said: Value, source: Source) -> Result<()> {
    journal
        .write(move |writing| {
            writing.keep(FILES, &at, &kept)?;
            writing.say("blueprint.refused", source, said).map(|_| ())
        })
        .await
        .map(|_| ())
}
