//! The factory's own emoji (card 1253): those people add beside the
//! built-in ones (`crates/emojis/shipped/emoji.ts`), each a short name (`shipit`) and a
//! small picture, written where people write as `:shipit:` and reacted with
//! by that name.
//!
//! **Kept for everybody**, as the factory's other shared things are (the
//! themes offered to everybody, the workspaces): a row each of `emoji` in
//! the factory's own database, whatever project anybody is in. The picture
//! is kept in its row, not as a file beside it as an attachment is: it is
//! at most [`MOST_BYTES`], so its name, its picture and what is said of it
//! are one write, and the Trash and a copy of the factory carry it with no
//! file to move.
//!
//! **Who.** Seeing them, and their pictures, takes `emoji:read`; adding one
//! takes `emoji:write`, which a member holds and an agent does not until it
//! is given it. Removing one takes `emoji:write` and being whoever added
//! it, or `admin`. Written by name, as `:shipit:`, an emoji takes nothing:
//! whoever reads what was written and may not see the factory's emoji, or
//! reads it after one was removed, reads the name as it was written.
//!
//! **Removed into the Trash** (`kernel::trash::Kind::Emoji`): its row stays,
//! marked with the Trash's row, which is written in the same write by
//! whoever keeps the Trash (`keep`); while it is there its name is not
//! given to another, and it is given back by whoever could have removed it.
//! Where the factory keeps nothing deleted, it goes at once.
//!
//! **One write.** Each change and what is said of it (`emoji.added`,
//! `emoji.removed`, `emoji.restored`) are one write, heard by whoever holds
//! `emoji:read`.

pub mod events;
mod pictured;
pub mod shipped;

use journal::{Journal, Writing};
use kernel::trash::{Kind, Trashed};
use kernel::{Error, Principal, Result, Source};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use serde_json::json;

pub use pictured::{MOST_BYTES, kind_of};

/// What seeing the factory's own emoji takes.
pub const READ: &str = "emoji:read";
/// What adding one takes, and removing one's own.
pub const WRITE: &str = "emoji:write";

/// The table's steps, as each was laid. A step is only ever added at the end.
pub const SCHEMA: &[&str] = &["
    CREATE TABLE emoji (
        name TEXT PRIMARY KEY,
        picture BLOB NOT NULL,
        kind TEXT NOT NULL,
        bytes INTEGER NOT NULL,
        actor TEXT NOT NULL,
        by_name TEXT NOT NULL,
        at INTEGER NOT NULL,
        removed INTEGER,
        removed_by TEXT,
        trash TEXT
    );
"];

/// What the table is migrated under, with how many steps this build knows
/// of it: a line of `folders::studio_copy::KNOWS`.
pub const KNOWS: (&str, usize) = ("emoji", SCHEMA.len());

/// One of the factory's own emoji, as whoever may see it is told of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Emoji {
    /// What it is called, written between colons where it is used.
    pub name: String,
    /// What its picture is: `image/png`, `image/gif`, `image/webp` or `image/svg+xml`.
    pub kind: String,
    /// How big its picture is.
    pub bytes: usize,
    /// Who added it, as an actor and by the name they had.
    pub by: String,
    pub by_name: String,
    /// When, in milliseconds since 1970.
    pub at: i64,
}

const COLUMNS: &str = "name, kind, bytes, actor, by_name, at";

fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Emoji> {
    Ok(Emoji {
        name: row.get(0)?,
        kind: row.get(1)?,
        bytes: row.get::<_, i64>(2)? as usize,
        by: row.get(3)?,
        by_name: row.get(4)?,
        at: row.get(5)?,
    })
}

/// The sentence for a name that is no emoji of the factory's own now.
fn none_called(name: &str) -> Error {
    Error::not_found(format!(
        "the factory has no emoji of its own called `:{name}:`; `emoji list` says those it has"
    ))
}

/// Whether the reaction `emoji` (as `kernel::emoji::reacted` keeps it) may
/// be put on something now, asked inside the write that puts it there: an
/// emoji written as itself always, one of the factory's own while it has
/// it and it is not in the Trash. The sentence it is refused in, where not.
pub fn refused_in(connection: &rusqlite::Connection, emoji: &str) -> rusqlite::Result<Option<Error>> {
    let Some(name) = kernel::emoji::own_of(emoji) else { return Ok(None) };
    let there: Option<i64> = connection
        .query_row("SELECT 1 FROM emoji WHERE name = ?1 AND removed IS NULL", [name], |row| row.get(0))
        .optional()?;
    Ok(there.is_none().then(|| none_called(name)))
}

/// Whether `by` may remove, or give back, the emoji `added_by` added.
fn may_remove(added_by: &str, by: &Principal) -> Result<()> {
    by.require(WRITE)?;
    if added_by == by.actor() || by.can("admin") {
        return Ok(());
    }
    Err(Error::denied(format!(
        "{} may not remove an emoji somebody else added: whoever added it may, and whoever manages the factory \
         (`admin`)",
        by.name
    )))
}

/// The factory's own emoji.
#[derive(Clone)]
pub struct Emojis {
    journal: Journal,
}

impl Emojis {
    /// Opens them in the factory's own database, `journal`'s.
    pub async fn open(journal: Journal) -> Result<Emojis> {
        journal.db().migrate("emoji", SCHEMA).await?;
        Ok(Emojis { journal })
    }

    /// Every one the factory has and that is not in the Trash, by name, for whoever may see them.
    pub async fn list(&self, by: &Principal) -> Result<Vec<Emoji>> {
        by.require(READ)?;
        let asked = format!("SELECT {COLUMNS} FROM emoji WHERE removed IS NULL ORDER BY name");
        self.journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(&asked)?;
                let rows = statement.query_map([], read_row)?;
                rows.collect()
            })
            .await
    }

    /// The one called `name` (with or without its colons) and its picture,
    /// for whoever may see it; one in the Trash is not there.
    pub async fn picture(&self, name: &str, by: &Principal) -> Result<(Emoji, Vec<u8>)> {
        by.require(READ)?;
        let name = name.trim().trim_matches(':').to_string();
        let asked = name.clone();
        let found = self.journal.db().call(move |connection| {
            connection
                .query_row(
                    &format!("SELECT {COLUMNS}, picture FROM emoji WHERE name = ?1 AND removed IS NULL"),
                    [&asked],
                    |row| Ok((read_row(row)?, row.get::<_, Vec<u8>>(6)?)),
                )
                .optional()
        });
        found.await?.ok_or_else(|| none_called(&name))
    }

    /// Whether the reaction `emoji` may be put on something now, as
    /// [`refused_in`] says, asked of the factory's database apart from the
    /// write that puts it, where that is another database (a comment's).
    pub async fn usable(&self, emoji: &str) -> Result<()> {
        let emoji = emoji.to_string();
        match self.journal.db().call(move |connection| refused_in(connection, &emoji)).await? {
            Some(refused) => Err(refused),
            None => Ok(()),
        }
    }

    /// Adds one called `name` with `picture`, as `by`, who holds
    /// `emoji:write`: refused where the name is not one an emoji may be
    /// called, is taken (by one in the Trash too), or the picture is not
    /// a small picture.
    pub async fn add(&self, name: &str, picture: Vec<u8>, by: &Principal) -> Result<Emoji> {
        by.require(WRITE)?;
        let name = kernel::emoji::own_name(name, shipped::names()).map_err(Error::invalid)?;
        let kind = kind_of(&picture).map_err(Error::invalid)?;
        let emoji = Emoji {
            name: name.clone(),
            kind: kind.to_string(),
            bytes: picture.len(),
            by: by.actor(),
            by_name: by.name.clone(),
            at: self.journal.now_ms(),
        };
        let data = json!({
            "name": emoji.name, "kind": emoji.kind, "bytes": emoji.bytes, "by": emoji.by, "by_name": emoji.by_name,
        });
        let row = emoji.clone();
        let wrote = self.journal.write(move |writing| {
            let had: Option<Option<i64>> = writing
                .transaction()
                .query_row("SELECT removed FROM emoji WHERE name = ?1", [&row.name], |row| row.get(0))
                .optional()?;
            match had {
                Some(None) => {
                    return Ok(Err(Error::conflict(format!(
                        "the factory has an emoji called `:{}:` already; give this one another name",
                        row.name
                    ))));
                }
                Some(Some(_)) => {
                    return Ok(Err(Error::conflict(format!(
                        "an emoji called `:{}:` is in the Trash: give it back from there, or delete it for good \
                         there first, or give this one another name",
                        row.name
                    ))));
                }
                None => {}
            }
            writing.transaction().execute(
                "INSERT INTO emoji (name, picture, kind, bytes, actor, by_name, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![row.name, picture, row.kind, row.bytes as i64, row.by, row.by_name, row.at],
            )?;
            writing.say("emoji.added", Source::actor(&row.by), data)?;
            Ok(Ok(()))
        });
        wrote.await?.0?;
        Ok(emoji)
    }

    /// The live one called `name`, without its picture.
    async fn live(&self, name: &str) -> Result<Emoji> {
        let name = name.trim().trim_matches(':').to_string();
        let asked = name.clone();
        let found = self.journal.db().call(move |connection| {
            connection
                .query_row(
                    &format!("SELECT {COLUMNS} FROM emoji WHERE name = ?1 AND removed IS NULL"),
                    [&asked],
                    read_row,
                )
                .optional()
        });
        found.await?.ok_or_else(|| none_called(&name))
    }

    /// Removes the one called `name`, for `by`, who added it or holds
    /// `admin`: into the Trash as its row `trash` (an id the Trash gave),
    /// written by `keep` in the write that marks it, or at once where there
    /// is no Trash to keep it. Gives back what it was, and its id in the Trash.
    pub async fn remove(
        &self,
        name: &str,
        by: &Principal,
        trash: Option<String>,
        keep: impl FnOnce(&mut Writing<'_>, &Trashed) -> rusqlite::Result<()> + Send + 'static,
    ) -> Result<(Emoji, Option<String>)> {
        by.require(WRITE)?;
        by.require(READ)?;
        let emoji = self.live(name).await?;
        may_remove(&emoji.by, by)?;
        let (actor, now) = (by.actor(), self.journal.now_ms());
        let entry = trash.map(|id| {
            let mut entry = Trashed::new(id, Kind::Emoji, &emoji.name, "", &actor, now);
            entry.called = format!(":{}:", emoji.name);
            entry.reads = Some(READ.to_string());
            entry.kept = json!({ "name": emoji.name, "by": emoji.by, "by_name": emoji.by_name });
            entry
        });
        let mut data = json!({ "name": emoji.name, "by": actor, "by_name": by.name, "added_by": emoji.by });
        if let Some(entry) = &entry {
            data["trash"] = json!(entry.id);
        }
        let (called, kept) = (emoji.name.clone(), entry.clone());
        let wrote = self.journal.write(move |writing| {
            let changed = match &kept {
                Some(kept) => writing.transaction().execute(
                    "UPDATE emoji SET removed = ?1, removed_by = ?2, trash = ?3 WHERE name = ?4 AND removed IS NULL",
                    params![now, actor, kept.id, called],
                )?,
                None => writing
                    .transaction()
                    .execute("DELETE FROM emoji WHERE name = ?1 AND removed IS NULL", [&called])?,
            };
            if changed != 1 {
                return Ok(Err(none_called(&called)));
            }
            if let Some(kept) = &kept {
                keep(writing, kept)?;
            }
            writing.say("emoji.removed", Source::actor(&actor), data)?;
            Ok(Ok(()))
        });
        wrote.await?.0?;
        Ok((emoji, entry.map(|entry| entry.id)))
    }

    /// Who added the one in the Trash as `entry`, which is its row there.
    async fn trashed(&self, entry: &Trashed) -> Result<String> {
        let (name, id) = (entry.thing.clone(), entry.id.clone());
        let found = self.journal.db().call(move |connection| {
            connection
                .query_row("SELECT actor FROM emoji WHERE name = ?1 AND trash = ?2", [&name, &id], |row| {
                    row.get(0)
                })
                .optional()
        });
        found.await?.ok_or_else(|| {
            Error::not_found(format!("`:{}:` is no longer in the Trash to be given back", entry.thing))
        })
    }

    /// Whether `by` may give back, or delete for good, the one in the
    /// Trash as `entry`: whoever could have removed it.
    pub async fn may_put_back(&self, entry: &Trashed, by: &Principal) -> Result<()> {
        may_remove(&self.trashed(entry).await?, by)
    }

    /// Gives back the one in the Trash as `entry`, for `by`, who could have
    /// removed it: the mark taken off in one write with what is said of it
    /// and the Trash's row taken out (`out`).
    pub async fn put_back(
        &self,
        entry: &Trashed,
        by: &Principal,
        out: impl FnOnce(&mut Writing<'_>) -> rusqlite::Result<()> + Send + 'static,
    ) -> Result<()> {
        let added_by = self.trashed(entry).await?;
        may_remove(&added_by, by)?;
        let (name, id, actor) = (entry.thing.clone(), entry.id.clone(), by.actor());
        let data =
            json!({ "name": name, "by": actor, "by_name": by.name, "added_by": added_by, "trash": id });
        let wrote = self.journal.write(move |writing| {
            let changed = writing.transaction().execute(
                "UPDATE emoji SET removed = NULL, removed_by = NULL, trash = NULL WHERE name = ?1 AND trash = ?2",
                [&name, &id],
            )?;
            if changed != 1 {
                return Ok(Err(Error::not_found(format!("`:{name}:` is no longer in the Trash to be given back"))));
            }
            out(writing)?;
            writing.say("emoji.restored", Source::actor(&actor), data)?;
            Ok(Ok(()))
        });
        wrote.await?.0
    }
}

/// Takes away for good, in the write that takes `entry` out of the Trash,
/// the one it is the row of: its picture with it.
pub fn forget_in(writing: &mut Writing<'_>, entry: &Trashed) -> rusqlite::Result<()> {
    writing
        .transaction()
        .execute("DELETE FROM emoji WHERE name = ?1 AND trash = ?2", [&entry.thing, &entry.id])?;
    Ok(())
}
