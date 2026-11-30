//! What somebody changed of a shared view of a table and has not saved
//! for everybody, kept with their account, so that it follows them to
//! every window and browser they sign in to and is seen by nobody else.
//!
//! **A draft** is a whole view as its owner has it (its filter, order,
//! columns, layout and lanes), kept as the view is written, under the
//! project, the table and the name of the view it is a draft of: one row
//! of `drafted`, the factory's own and never a project's, under the
//! account it is of. What it says is not read here: the API checks it as
//! a view of its table before it is kept, and hands out only a draft of a
//! view its owner sees. Saved for everybody, the view is written as it
//! says and the draft is forgotten; Reset forgets it.
//!
//! **Whose it is.** Nothing here takes an owner from whoever asks: the
//! drafts of a request are always the asker's own, a person's
//! (`Principal::actor`, which for a key somebody made is its maker's). An
//! agent and a device keep none, and are handed none.
//!
//! **Who hears.** Every change is one write with what is said of it
//! (`drafted.kept`, the factory's for good: `journal::HERE`), which takes
//! being its owner (`member:own:<actor>`), so nobody else is told it
//! whatever they hold. One that comes to what is kept is no write.

use journal::{Journal, Writing, optional};
use kernel::principal::own;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::{Value, json};

/// The most drafts one account keeps, of every table together.
pub const MOST: usize = 1000;
/// The most bytes one draft is, as it is written.
pub const LONGEST: usize = 64 * 1024;
/// The most letters a project's, a table's or a view's name has here.
pub const LONGEST_NAME: usize = 200;

pub(crate) const SCHEMA: &[&str] = &["
    CREATE TABLE drafted (
        account TEXT NOT NULL,
        project TEXT NOT NULL,
        collection TEXT NOT NULL,
        view TEXT NOT NULL,
        draft TEXT NOT NULL,
        changed INTEGER NOT NULL,
        PRIMARY KEY (account, project, collection, view)
    ) WITHOUT ROWID;
"];

/// One draft, as its owner is handed it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Draft {
    pub project: String,
    pub collection: String,
    pub view: String,
    /// The view as its owner has it.
    pub draft: Value,
    pub changed: i64,
}

/// The account whose drafts `by`'s are: a person's, or a key's maker's;
/// nothing for an agent or a device.
fn account_of(by: &Principal) -> Option<String> {
    (by.kind == PrincipalKind::User).then(|| by.id.clone())
}

fn person(by: &Principal) -> Result<String> {
    account_of(by).ok_or_else(|| {
        Error::invalid(
            "Changes to a view that are yours until saved are kept with a person's account, and an agent or a device \
             has none: save the view for everybody, or sign in as a person.",
        )
    })
}

/// Says one of what a draft is kept under is fit to be, or why it is not.
fn named(what: &str, said: &str) -> Result<()> {
    let letters = said.chars().count();
    if said.trim().is_empty() || letters > LONGEST_NAME || said.chars().any(char::is_control) {
        return Err(Error::invalid(format!(
            "A draft is kept under its {what}'s name, one line of {LONGEST_NAME} letters at most, and this one is not."
        )));
    }
    Ok(())
}

fn said(
    writing: &mut Writing,
    by: &Principal,
    account: &str,
    at: (&str, &str, &str),
    kept: bool,
) -> rusqlite::Result<()> {
    let owner = format!("user:{account}");
    let source = Source::actor(by.actor()).taking(Some(&own(&owner)));
    let data = json!({ "owner": owner, "project": at.0, "name": at.1, "view": at.2, "kept": kept });
    writing.say_here("drafted.kept", source, data).map(|_| ())
}

/// The keeper of what everybody changed of shared views and kept to themselves.
#[derive(Clone)]
pub struct Drafted {
    journal: Journal,
}

impl Drafted {
    pub async fn open(journal: Journal) -> Result<Drafted> {
        journal.db().migrate("drafted", SCHEMA).await?;
        Ok(Drafted { journal })
    }

    /// `by`'s drafts of the tables of `project`, or of every project:
    /// none for an agent or a device, which keep none.
    pub async fn of(&self, by: &Principal, project: Option<&str>) -> Result<Vec<Draft>> {
        let Some(account) = account_of(by) else { return Ok(Vec::new()) };
        let project = project.map(str::to_string);
        self.journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT project, collection, view, draft, changed FROM drafted
                     WHERE account = ?1 AND (?2 IS NULL OR project = ?2) ORDER BY project, collection, view",
                )?;
                let rows = statement.query_map(params![account, project], |row| {
                    Ok(Draft {
                        project: row.get(0)?,
                        collection: row.get(1)?,
                        view: row.get(2)?,
                        draft: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or(Value::Null),
                        changed: row.get(4)?,
                    })
                })?;
                rows.collect()
            })
            .await
    }

    /// `by`'s draft of the view `view` of `project`'s `collection`, where they keep one.
    pub async fn one(
        &self,
        by: &Principal,
        project: &str,
        collection: &str,
        view: &str,
    ) -> Result<Option<Value>> {
        let Some(account) = account_of(by) else { return Ok(None) };
        let at = (project.to_string(), collection.to_string(), view.to_string());
        let draft: Option<String> = self
            .journal
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    "SELECT draft FROM drafted WHERE account = ?1 AND project = ?2 AND collection = ?3 AND view = ?4",
                    params![account, at.0, at.1, at.2],
                    |row| row.get(0),
                ))
            })
            .await?;
        Ok(draft.and_then(|draft| serde_json::from_str(&draft).ok()))
    }

    /// Keeps `draft` as `by`'s own of the view `view` of `project`'s
    /// `collection`, whole, in place of any they kept of it.
    pub async fn keep(
        &self,
        by: &Principal,
        project: &str,
        collection: &str,
        view: &str,
        draft: &Value,
    ) -> Result<()> {
        let account = person(by)?;
        named("project", project)?;
        named("table", collection)?;
        named("view", view)?;
        let written = serde_json::to_string(draft).unwrap_or_default();
        if written.len() > LONGEST {
            return Err(Error::invalid(format!(
                "A draft of a view is {LONGEST} bytes at most as it is written, and this one is {}.",
                written.len()
            )));
        }
        let (by, now) = (by.clone(), self.journal.now_ms());
        let at = (project.to_string(), collection.to_string(), view.to_string());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let was: Option<String> = optional(transaction.query_row(
                "SELECT draft FROM drafted WHERE account = ?1 AND project = ?2 AND collection = ?3 AND view = ?4",
                params![account, at.0, at.1, at.2],
                |row| row.get(0),
            ))?;
            if was.as_deref() == Some(written.as_str()) {
                return Ok(Ok(()));
            }
            let kept: i64 =
                transaction.query_row("SELECT count(*) FROM drafted WHERE account = ?1", [&account], |row| row.get(0))?;
            if was.is_none() && kept as usize >= MOST {
                return Ok(Err(Error::conflict(format!(
                    "{MOST} views at most are kept changed and unsaved for one person: save some of them for everybody, \
                     or reset them, before changing another"
                ))));
            }
            transaction.execute(
                "INSERT INTO drafted (account, project, collection, view, draft, changed) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (account, project, collection, view) DO UPDATE
                 SET draft = excluded.draft, changed = excluded.changed",
                params![account, at.0, at.1, at.2, written, now],
            )?;
            said(writing, &by, &account, (&at.0, &at.1, &at.2), true)?;
            Ok(Ok(()))
        });
        wrote.await?.0
    }

    /// Forgets `by`'s draft of the view `view` of `project`'s
    /// `collection`: the view is as it is saved for them again. Whether
    /// there was one.
    pub async fn forget(&self, by: &Principal, project: &str, collection: &str, view: &str) -> Result<bool> {
        let Some(account) = account_of(by) else { return Ok(false) };
        let (by, at) = (by.clone(), (project.to_string(), collection.to_string(), view.to_string()));
        let wrote = self.journal.write(move |writing| {
            let gone = writing.transaction().execute(
                "DELETE FROM drafted WHERE account = ?1 AND project = ?2 AND collection = ?3 AND view = ?4",
                params![account, at.0, at.1, at.2],
            )?;
            if gone > 0 {
                said(writing, &by, &account, (&at.0, &at.1, &at.2), false)?;
            }
            Ok(gone > 0)
        });
        Ok(wrote.await?.0)
    }

    /// Everybody's drafts of a view that was taken away (`now` nothing),
    /// or called something else (`now`, its new name, which they follow).
    /// Each owner is told of their own.
    pub async fn moved(
        &self,
        by: &Principal,
        project: &str,
        collection: &str,
        view: &str,
        now: Option<&str>,
    ) -> Result<()> {
        let (by, at) = (by.clone(), (project.to_string(), collection.to_string(), view.to_string()));
        let now = now.map(str::to_string);
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let owners: Vec<String> = {
                let mut owners = transaction
                    .prepare("SELECT account FROM drafted WHERE project = ?1 AND collection = ?2 AND view = ?3")?;
                owners.query_map(params![at.0, at.1, at.2], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?
            };
            match &now {
                // A draft kept already under the new name is the one that stands.
                Some(now) => transaction.execute(
                    "UPDATE OR IGNORE drafted SET view = ?4 WHERE project = ?1 AND collection = ?2 AND view = ?3",
                    params![at.0, at.1, at.2, now],
                )?,
                None => 0,
            };
            transaction.execute(
                "DELETE FROM drafted WHERE project = ?1 AND collection = ?2 AND view = ?3",
                params![at.0, at.1, at.2],
            )?;
            for account in owners {
                said(writing, &by, &account, (&at.0, &at.1, now.as_deref().unwrap_or(&at.2)), now.is_some())?;
            }
            Ok(())
        });
        wrote.await?;
        Ok(())
    }
}
