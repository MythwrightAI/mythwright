//! Two projects of one id: what a factory may have from before an id in the Trash was kept from new projects
//! ([`crate::claimed`]), a second project made over one that was removed. Everything kept under the id is the two's
//! together, and nothing can tell whose each part is. So nothing is taken apart: it is said to whoever opens
//! everything, what is the first's in the Trash is theirs alone to see and to give back, and one of the two going for
//! good takes nothing of the other's with it.

use std::collections::HashMap;

use kernel::trash::{Kind, Trashed};

use super::*;

/// The projects there are, and those in the Trash, by the ids what is kept of them is under.
#[derive(Clone, Debug, Default)]
pub struct Twice {
    /// When each project there is was made, by its id.
    live: HashMap<String, i64>,
    /// Each project's entry in the Trash, the latest first: its id, the entry, and when it was removed.
    kept: Vec<(String, String, i64)>,
}

impl Twice {
    /// The entries of the Trash that are projects of the id `project`, the latest first.
    pub fn of(&self, project: &str) -> Vec<&str> {
        self.kept.iter().filter(|(id, ..)| id == project).map(|(_, entry, _)| entry.as_str()).collect()
    }

    /// What is said of the project `project` where another of its id is in the Trash: the entries (`trash`), and what
    /// that means and what to do (`said`). For whoever opens everything alone: it says that something is in the Trash.
    pub fn mixed(&self, project: &str) -> Option<serde_json::Value> {
        let kept = self.of(project);
        if kept.is_empty() || !self.live.contains_key(project) {
            return None;
        }
        let said = format!(
            "it was made over another project of its id, which is in the Trash ({}): what is kept under `{project}`, \
             the other's files, cards, tables, runs and secrets among it, is the two's together, and whoever opens \
             this one has it. See who does (`{cli} member list`), take away whoever should not (`{cli} member unname \
             {project} <who>`), and change the secrets the other had. Deleting the other for good takes nothing of \
             this one's away",
            kept.join(", "),
            cli = brand::CLI
        );
        Some(json!({ "trash": kept, "said": said }))
    }

    /// Whether what is kept under the id `project` is something's still once the entry `but` is gone: a project's
    /// there is, or another entry's.
    pub fn is_kept(&self, project: &str, but: &str) -> bool {
        self.live.contains_key(project) || self.of(project).iter().any(|entry| *entry != but)
    }

    /// Whether who opens the entry's project, by its id, does not say whose the entry is: two projects have had that
    /// id, and it may be the other's. Only whoever opens everything is shown it.
    pub fn others(&self, entry: &Trashed) -> bool {
        if entry.kind == Kind::Project {
            return self.is_kept(&entry.thing, &entry.id);
        }
        if entry.project.is_empty() {
            return false;
        }
        match self.live.get(&entry.project) {
            // Deleted before this one was made, or no later than another of its id was removed.
            Some(made) => {
                entry.at < *made
                    || self.kept.iter().any(|(id, _, at)| *id == entry.project && *at >= entry.at)
            }
            None => self.of(&entry.project).len() > 1,
        }
    }
}

impl Projects {
    /// Which ids two projects have had, as it is now.
    pub async fn twice(&self) -> Result<Twice> {
        self.journal
            .db()
            .call(|connection| {
                let mut statement = connection.prepare("SELECT id, created FROM projects")?;
                let live = statement
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                let mut under = Vec::new();
                for kept in claimed::kept(connection)? {
                    let [thing, id] = kept.ids;
                    if id != thing {
                        under.push((id, kept.entry.clone(), kept.at));
                    }
                    under.push((thing, kept.entry, kept.at));
                }
                Ok(Twice { live, kept: under })
            })
            .await
    }
}
