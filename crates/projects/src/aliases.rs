//! The ids a project had, each answering for it for a while once its id
//! was changed ([`crate::newid`]): a command, a request of the API and a
//! link that still say the old id find the project it is now, for as many
//! days as the factory keeps an alias ([`DAYS`], unless its owner said
//! otherwise: a setting, [`KEEPS`]). How long is worked out from when the
//! id was changed each time it is asked, so a setting changed holds at
//! once for every alias there is, and nothing has to look for one that
//! has run out.
//!
//! An alias is a row of the factory's own (`project_aliases`) and is held
//! in memory for the doors that ask it on every request (`api`'s
//! `aliased`), written with its row once it is kept. One that no longer
//! answers stays: what is said of an id no project has names the project
//! it is now ([`Projects::missing`]), and a card or a row keeps the id it
//! was given, which begins with the old id and is found by it for good
//! ([`Projects::former`]). So no other project is ever given an old id:
//! its cards' ids would be another's. The project itself may be given it
//! back, and then it is its id again.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use super::*;

/// The step the aliases' table is made by, the last of the projects' list.
pub const STEP: &str = "
    -- The ids a project had before its id was changed, each answering for
    -- it for as many days as the factory keeps an alias, from when it was
    -- changed (`projects::aliases`).
    CREATE TABLE project_aliases (
        alias TEXT PRIMARY KEY,
        project TEXT NOT NULL,
        at INTEGER NOT NULL,
        by TEXT NOT NULL
    );
";

/// Where how long an alias answers is kept, of the factory's small
/// durable state: it goes into a copy, with the aliases.
pub const KEEPS: &str = "projects.aliases";
const KEY: &str = "factory";
/// How many days an old id answers, unless the factory's owner said otherwise.
pub const DAYS: u32 = 30;
/// The most days that may be said: ten years.
pub const MOST_DAYS: u32 = 3650;
const DAY_MS: i64 = 86_400_000;

/// An id a project had, as it is listed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Alias {
    /// The id it had.
    pub alias: String,
    /// The project it is now.
    pub project: String,
    /// When its id was changed, in milliseconds since 1970.
    pub at: i64,
    /// Until when the old id answers for it.
    pub until: i64,
    /// Whether it answers now.
    pub answers: bool,
    /// Who changed it, as an actor.
    pub by: String,
}

/// What is held in memory of the aliases, for the doors that ask on every request.
#[derive(Default)]
pub(crate) struct Held {
    /// Each old id, with the project it is now, when and by whom.
    named: HashMap<String, (String, i64, String)>,
    /// How many days, where the owner said.
    days: Option<u32>,
}

impl Projects {
    /// Reads the aliases and how long one answers, as the projects are opened.
    pub(crate) async fn load_aliases(&self) -> Result<()> {
        let rows: Vec<(String, String, i64, String)> = self
            .journal
            .db()
            .call(|connection| {
                let mut statement =
                    connection.prepare("SELECT alias, project, at, by FROM project_aliases")?;
                let rows = statement
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?;
                rows.collect()
            })
            .await?;
        let days = self.journal.kv_get(KEEPS, KEY).await?.and_then(|kept| days_in(&kept));
        let mut held = self.aliases.lock().expect("aliases lock");
        held.days = days;
        held.named = rows.into_iter().map(|(alias, project, at, by)| (alias, (project, at, by))).collect();
        Ok(())
    }

    /// How many days an old id answers for the project it is now.
    pub fn alias_days(&self) -> u32 {
        self.aliases.lock().expect("aliases lock").days.unwrap_or(DAYS)
    }

    /// The project `id` names now, where it is an old id that still
    /// answers and no project is called it: what every door asks of an id
    /// it does not know.
    pub fn named_now(&self, id: &str) -> Option<String> {
        if self.dir_of(id).is_some() {
            return None;
        }
        let now = self.journal.now_ms();
        let held = self.aliases.lock().expect("aliases lock");
        let span = i64::from(held.days.unwrap_or(DAYS)) * DAY_MS;
        let (project, at, _) = held.named.get(id)?;
        (now < at + span).then(|| project.clone())
    }

    /// Whether any old id answers just now: a door asks nothing more of a
    /// request while none does.
    pub fn any_alias_answers(&self) -> bool {
        let now = self.journal.now_ms();
        let held = self.aliases.lock().expect("aliases lock");
        let span = i64::from(held.days.unwrap_or(DAYS)) * DAY_MS;
        held.named.values().any(|(_, at, _)| now < at + span)
    }

    /// Every id a project had, newest first, answering or not.
    pub fn aliases(&self) -> Vec<Alias> {
        let now = self.journal.now_ms();
        let held = self.aliases.lock().expect("aliases lock");
        let span = i64::from(held.days.unwrap_or(DAYS)) * DAY_MS;
        let mut listed: Vec<Alias> = held
            .named
            .iter()
            .map(|(alias, (project, at, by))| Alias {
                alias: alias.clone(),
                project: project.clone(),
                at: *at,
                until: at + span,
                answers: now < at + span && self.dir_of(alias).is_none(),
                by: by.clone(),
            })
            .collect();
        listed.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.alias.cmp(&b.alias)));
        listed
    }

    /// The project `id` was the id of, answering or not, where no project
    /// is called it: what a card's or a row's id that began with it is
    /// found by, for good (`studio::Collections::record`), since those keep
    /// the ids they were given.
    pub fn former(&self, id: &str) -> Option<String> {
        if self.dir_of(id).is_some() {
            return None;
        }
        self.aliases.lock().expect("aliases lock").named.get(id).map(|(project, ..)| project.clone())
    }

    /// Every id `project` had, answering or not.
    pub fn formers_of(&self, project: &str) -> Vec<String> {
        let held = self.aliases.lock().expect("aliases lock");
        let mut formers: Vec<String> =
            held.named.iter().filter(|(_, (of, ..))| of == project).map(|(alias, _)| alias.clone()).collect();
        formers.sort();
        formers
    }

    /// The alias `id` is, answering or not, where no project is called it.
    pub fn was(&self, id: &str) -> Option<Alias> {
        self.aliases().into_iter().find(|alias| alias.alias == id && self.dir_of(id).is_none())
    }

    /// Says how many days an old id answers for the project it is now,
    /// from when its id was changed: the factory's owner's to say. It
    /// holds at once for every alias there is, as it is worked out each
    /// time one is asked.
    pub async fn keep_aliases_for(&self, days: u32, by: &Principal) -> Result<u32> {
        by.require("admin")?;
        if days > MOST_DAYS {
            return Err(Error::invalid(format!(
                "an old id answers for {MOST_DAYS} days at most; say fewer than {days}"
            )));
        }
        let (held, source, data) =
            (self.aliases.clone(), Source::actor(by.actor()), json!({ "days": days, "by": by.actor() }));
        self.journal
            .write(move |writing| {
                writing.keep(KEEPS, KEY, &json!({ "days": days }))?;
                writing.say_here("project.aliases.kept", source, data)?;
                writing.once_kept(move || held.lock().expect("aliases lock").days = Some(days));
                Ok(())
            })
            .await?;
        Ok(days)
    }

    /// Has `alias` answer for `project` from `at`, in memory, once the row
    /// that says so is kept; and every old id of `alias` answer for
    /// `project` too, as their rows were written to.
    pub(crate) fn aliased(held: &Arc<Mutex<Held>>, alias: &str, project: &str, at: i64, by: &str) {
        let mut held = held.lock().expect("aliases lock");
        for (named, ..) in held.named.values_mut() {
            if named == alias {
                *named = project.to_string();
            }
        }
        // A project given back an id it had has no alias of it: the id is its own again.
        held.named.remove(project);
        held.named.insert(alias.to_string(), (project.to_string(), at, by.to_string()));
    }
}

fn days_in(kept: &Value) -> Option<u32> {
    kept.get("days").and_then(Value::as_u64).and_then(|days| u32::try_from(days).ok())
}
