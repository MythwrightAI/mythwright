//! A project given another id: what everything knows it by (its address,
//! its tables' and its runs' rows, its channel, the scopes of keys that
//! name it), and not only what people read it as ([`crate::renamed`]).
//!
//! The id is in a great many rows of several files, and in what the daemon
//! holds of them in memory once it has started (a project's journal by its
//! project, its conductor, its instances and the folders it keeps). So it
//! is not changed under a daemon at work. What is asked is checked and
//! written down ([`RENAMING`], with `project.id.changing`), and carried as
//! the daemon next starts, before anything is opened (`folders::renamed`,
//! which the node asks first of all, as it finishes a `repack` cut off):
//! the files carried one by one, each a write that finds it was done where
//! it is done again, and the factory's own last, in the write that says the
//! note was carried. Then, once the journals are open, the old id is made
//! an alias of the new ([`crate::aliases`]), the note taken away and
//! `project.id.changed` said, in one write ([`Projects::finish_new_ids`]);
//! and what is owed of it is said in the project's channel ([`OWED`]). A
//! daemon stopped anywhere between finds the note as it starts and goes on
//! from where it was. Whoever asks has the daemon started again at once
//! where something keeps it running (`api`'s route asks), and otherwise
//! is told it is carried at the next start.

use serde::Serialize;
use serde_json::Value;

use super::*;

/// What an id is to be changed to, by the project's id as it is, in the
/// factory's journal from when it is asked until the old id answers for
/// the new: `to`, `by`, `at`, and `carried` once the files are. No copy
/// of the factory takes it.
pub const RENAMING: &str = "project.renaming";
/// What is owed to be said in the project's channel of its id having been
/// changed, by its new id: kept in the write that makes the old an alias.
pub const OWED: &str = "project.renamed.owed";

/// A change of id that was asked, and is carried as the daemon next starts.
#[derive(Clone, Debug, Serialize)]
pub struct Noted {
    pub project: String,
    pub to: String,
    pub by: String,
    pub at: i64,
}

/// A change of id that was carried, and what came of it.
#[derive(Clone, Debug, Serialize)]
pub struct Changed {
    /// Its id now.
    pub project: String,
    /// The id it had, which answers for it until `until`.
    pub was: String,
    pub until: i64,
    /// What was carried, as `folders::renamed` counted it.
    pub carried: Value,
    /// The sentence said in its channel.
    pub said: String,
}

impl Projects {
    /// Why `to` cannot be `id`'s new id, if it cannot: an id is what a
    /// project's name comes to (`kernel::text::slug`), never one of the
    /// factory's own addresses, nor another project's, nor an old id that
    /// still answers for another.
    pub fn new_id_refused(&self, id: &str, to: &str) -> Option<String> {
        let slugged = kernel::text::slug(to);
        if to.is_empty() || slugged != to {
            let offer = if slugged.is_empty() { String::new() } else { format!(", as `{slugged}`") };
            return Some(format!(
                "`{to}` cannot be a project's id: an id is lowercase letters and digits, with single dashes \
                 between words{offer}"
            ));
        }
        if to == id {
            return Some(format!("`{id}` is its id already"));
        }
        if let Some(why) = kernel::paths::refused(to) {
            return Some(why);
        }
        if self.dir_of(to).is_some() {
            return Some(format!("there is already a project `{to}`: say another id"));
        }
        if let Some(other) = self.former(to).filter(|other| other != id) {
            return Some(taken_before(to, &other));
        }
        None
    }

    /// Asks for `id` to be known as `to` from the daemon's next start, as
    /// `by`: the factory's owner's to ask, since every run stops with the
    /// daemon to carry it, and every key and script that says `id` comes
    /// to say `to`. Refused where `to` cannot be its id, while another
    /// change of it waits, or while anything works in its folder (`busy`,
    /// what else whoever asks knows of: its services, its turns in hand).
    pub async fn note_new_id(&self, id: &str, to: &str, by: &Principal, busy: Vec<String>) -> Result<Noted> {
        by.require("admin")?;
        self.dir(id)?;
        if let Some(why) = self.new_id_refused(id, to) {
            return Err(Error::invalid(why));
        }
        // A project forgotten into the Trash under that id would be given back onto this one's rows.
        let sought = to.to_string();
        let trashed: Option<i64> = self
            .journal
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    "SELECT 1 FROM trash WHERE kind = 'project' AND thing = ?1",
                    [&sought],
                    |row| row.get(0),
                ))
            })
            .await
            .unwrap_or(None);
        if trashed.is_some() {
            return Err(Error::conflict(format!(
                "a project `{to}` is in the Trash, to be given back under that id: say another id, or empty it from \
                 the Trash first"
            )));
        }
        // What is over in a moment (a look over its files, git asked) is no reason: the change waits for the next start.
        let mut at_work = self.in_use_long(id);
        at_work.extend(busy);
        if !at_work.is_empty() {
            return Err(Error::conflict(format!(
                "`{id}`'s id is not changed while something works in it: {}. Change it once that is over: a turn \
                 or a step ends by itself, and a service once what started it is stopped (`{cli} stop <instance>`)",
                at_work.join("; "),
                cli = brand::CLI
            )));
        }
        let noted = self.journal.kv_list(RENAMING).await?;
        if let Some((from, value)) =
            noted.iter().find(|(from, value)| from == id || value["to"] == id || value["to"] == to)
        {
            return Err(Error::conflict(format!(
                "`{from}` is to become `{}` as the factory next starts, and that is carried first: ask again once \
                 it has started (`{cli} down`, then `{cli} up`)",
                value["to"].as_str().unwrap_or_default(),
                cli = brand::CLI
            )));
        }
        let noted =
            Noted { project: id.to_string(), to: to.to_string(), by: by.actor(), at: self.journal.now_ms() };
        let kept = json!({ "to": noted.to, "by": noted.by, "at": noted.at });
        let said = json!({ "project": id, "to": to, "by": noted.by });
        let (key, source) = (id.to_string(), Source::actor(by.actor()));
        self.journal
            .write(move |writing| {
                writing.keep(RENAMING, &key, &kept)?;
                writing.say_here("project.id.changing", source, said)?;
                Ok(())
            })
            .await?;
        Ok(noted)
    }

    /// The changes of id that wait for the daemon's next start, by the id
    /// each project has now.
    pub async fn new_ids_noted(&self) -> Vec<(String, Value)> {
        self.journal.kv_list(RENAMING).await.unwrap_or_default()
    }

    /// Makes each id whose files were carried as the daemon started an
    /// alias of the new, says so and takes its note away, one write each:
    /// what a start does once the journals are open. A note whose files
    /// were not carried is left for the next start, which carries them.
    pub async fn finish_new_ids(&self) -> Vec<Changed> {
        let mut changed = Vec::new();
        for (was, note) in self.new_ids_noted().await {
            let (Some(to), Some(carried)) = (note["to"].as_str(), note.get("carried")) else { continue };
            let (to, by, at) =
                (to.to_string(), note["by"].as_str().unwrap_or("system").to_string(), self.journal.now_ms());
            let until = at + i64::from(self.alias_days()) * 86_400_000;
            let said = sentence(&was, &to, until, carried);
            let data = json!({ "project": to, "was": was, "until": until, "by": by, "carried": carried });
            let (held, source, owed) =
                (self.aliases.clone(), Source::actor(by.clone()), json!({ "said": said }));
            let (alias, project, who) = (was.clone(), to.clone(), by.clone());
            let written = self
                .journal
                .write(move |writing| {
                    let transaction = writing.transaction();
                    transaction.execute("UPDATE project_aliases SET project = ?2 WHERE project = ?1", params![alias, project])?;
                    transaction.execute("DELETE FROM project_aliases WHERE alias = ?1", [&project])?;
                    transaction.execute(
                        "INSERT OR REPLACE INTO project_aliases (alias, project, at, by) VALUES (?1, ?2, ?3, ?4)",
                        params![alias, project, at, who],
                    )?;
                    crate::under::renamed(transaction, &alias, &project)?;
                    writing.forget(RENAMING, &alias)?;
                    writing.keep(OWED, &project, &owed)?;
                    writing.say_here("project.id.changed", source, data)?;
                    writing.once_kept(move || Projects::aliased(&held, &alias, &project, at, &who));
                    Ok(())
                })
                .await;
            if written.is_ok() {
                changed.push(Changed { project: to, was, until, carried: carried.clone(), said });
            }
        }
        changed
    }

    /// What is owed to be said in the channels of projects whose ids were
    /// changed: by project, the sentence.
    pub async fn new_ids_owed(&self) -> Vec<(String, String)> {
        let owed = self.journal.kv_list(OWED).await.unwrap_or_default();
        owed.into_iter().filter_map(|(id, said)| Some((id, said["said"].as_str()?.to_string()))).collect()
    }

    /// That what was owed of `id` was said.
    pub async fn new_id_said(&self, id: &str) {
        let _ = self.journal.kv_set(OWED, id, &Value::Null).await;
    }
}

/// Why `id` is given to no project but `other`, whose id it was.
pub fn taken_before(id: &str, other: &str) -> String {
    format!(
        "`{id}` was the id of `{other}`, whose cards and rows are still known by ids that begin with it: say \
         another id (`{cli} project aliases` lists the ids projects had)",
        cli = brand::CLI
    )
}

/// What is said in a project's channel once its id was changed.
fn sentence(was: &str, to: &str, until: i64, carried: &Value) -> String {
    let cli = brand::CLI;
    let mut said = format!(
        "This project's id is now `{to}` (it was `{was}`). `{was}` still answers for it, in commands, the API and \
         links, until {} (`{cli} project aliases`); say `{to}` from now on.",
        kernel::flags::day_of(until)
    );
    if carried["channel"] == true {
        said.push_str(&format!(" This channel is #{to} now."));
    }
    let why = match carried["channel_kept"].as_str() {
        Some("taken") => Some(format!("a channel is called #{to} already")),
        Some("another's") => Some("it belongs to another project".to_string()),
        Some("nobody's") => Some("it belongs to a workspace, not to this project".to_string()),
        _ => None,
    };
    if let Some(why) = why {
        said.push_str(&format!(
            " The channel #{was} keeps its name, as {why}: `{cli} channel rename {was} {to}` calls it by the new id."
        ));
    }
    if let Some(keys) = carried["keys"].as_u64().filter(|keys| *keys > 0) {
        said.push_str(&format!(
            " The scopes of {keys} key{} that named `{was}` name `{to}` now: the keys are the same, and a script \
             that says the topics they name says them under `{to}`.",
            if keys == 1 { "" } else { "s" }
        ));
    }
    said.push_str(&format!(
        " Cards and rows keep the ids they have, with their branches, and are found by them; new ones are numbered on under `{to}`. What was \
         said before is kept as it was said, under `{was}`."
    ));
    said
}
