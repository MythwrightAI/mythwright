//! A private note somebody keeps on a member of the factory (a person or
//! an agent), seen by nobody but whoever wrote it.
//!
//! **A note** is text, of a few lines, that its writer keeps about one
//! member: one row of `notes`, the factory's own and never a project's,
//! under the writer and the member, each as an actor (`user:<id>`,
//! `agent:<name>`). One writer keeps one note on a member; two writers'
//! notes on the same member are two rows, each its own writer's. A copy of
//! the factory keeps them, as it keeps the accounts.
//!
//! **Whose it is.** Nothing here takes a writer from whoever asks: the
//! notes of a request are always the asker's own, a person's
//! (`Principal::actor`, which for a key somebody made is its maker's) or an
//! agent's, and reading and changing them take [`READ`] and [`WRITE`] of
//! what the asker holds. Nobody's scope reaches another's note, `admin`
//! and the factory's owner included: there is no way here to name a
//! writer, so there is none to read somebody else's, nor to learn that
//! they keep one. The member it is about is never told of it either. A
//! device, a bot and the factory itself keep none.
//!
//! **Cleared, it is gone**: a note emptied is deleted in the write, and
//! never goes through the Trash. It is what its writer typed in a field of
//! their own and saved as they typed, as a draft of a view is
//! (`drafted`): emptying the field is how it is cleared, and a Trash entry
//! would be a second place its words were kept, listed by rules that are
//! not its writer's alone.
//!
//! **Who hears.** Every change is one write with what is said of it
//! (`note.kept`, the factory's for good: `journal::HERE`), which takes
//! being its writer (`member:own:<actor>`), so nobody else is told it
//! whatever they hold. It says which member and whether a note is kept,
//! never the words: another open page of the writer's reads them again,
//! and the journal, which keeps events for days and goes into a copy,
//! holds no word of a note. One that comes to what is kept is no write.

use journal::{Journal, Writing, optional};
use kernel::principal::own;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::json;

/// What reading one's own notes takes.
pub const READ: &str = "notes:read";
/// What keeping, changing and clearing one takes.
pub const WRITE: &str = "notes:write";
/// The most letters one note has.
pub const LONGEST: usize = 4000;
/// The most notes one writer keeps.
pub const MOST: usize = 10_000;
/// The most letters a member's actor has here.
const LONGEST_ACTOR: usize = 200;

pub(crate) const SCHEMA: &[&str] = &["
    CREATE TABLE notes (
        writer TEXT NOT NULL,
        member TEXT NOT NULL,
        note TEXT NOT NULL,
        nth INTEGER NOT NULL,
        changed INTEGER NOT NULL,
        PRIMARY KEY (writer, member)
    ) WITHOUT ROWID;
"];

/// One note, as its writer is handed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Note {
    /// Whom it is about, as an actor.
    pub member: String,
    /// What it says: nothing where none is kept.
    pub note: Option<String>,
    /// How many times it was written, which grows with each write: what a
    /// page that hears of two tells the later by.
    pub nth: i64,
    /// When it was last written.
    pub changed: Option<i64>,
}

/// Whose notes `by`'s are: a person's, a key's maker's or an agent's.
fn writer_of(by: &Principal) -> Result<String> {
    match by.kind {
        PrincipalKind::User | PrincipalKind::Agent => Ok(by.actor()),
        _ => Err(Error::invalid(
            "A private note is kept by a person or an agent, about another: sign in as one to keep one.",
        )),
    }
}

/// Says `member` is a member a note may be about, a person or an agent as an actor, or why it is not.
pub fn member_fits(member: &str) -> Result<()> {
    let named = member.strip_prefix("user:").or_else(|| member.strip_prefix("agent:"));
    let fits = named.is_some_and(|name| {
        !name.trim().is_empty()
            && member.chars().count() <= LONGEST_ACTOR
            && !name.chars().any(char::is_control)
    });
    if fits {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "A private note is about a person or an agent, `user:<id>` or `agent:<name>`, and `{member}` is neither."
        )))
    }
}

/// Says `note` is fit to be kept, or why it is not.
fn note_fits(note: &str) -> Result<()> {
    let letters = note.chars().count();
    if letters > LONGEST {
        return Err(Error::invalid(format!(
            "A private note is {LONGEST} letters at most, and this one is {letters}: make it shorter."
        )));
    }
    if note.chars().any(|c| c.is_control() && c != '\n' && c != '\t' && c != '\r') {
        return Err(Error::invalid("A private note is lines of text, and this one holds something else."));
    }
    Ok(())
}

fn kept_of(connection: &rusqlite::Connection, writer: &str, member: &str) -> rusqlite::Result<Note> {
    let row: Option<(String, i64, i64)> = optional(connection.query_row(
        "SELECT note, nth, changed FROM notes WHERE writer = ?1 AND member = ?2",
        params![writer, member],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ))?;
    Ok(match row {
        Some((note, nth, changed)) => {
            Note { member: member.to_string(), note: Some(note), nth, changed: Some(changed) }
        }
        None => Note { member: member.to_string(), note: None, nth: 0, changed: None },
    })
}

/// Says that `writer`'s note on `member` was kept (`kept`) or is gone, to `writer` alone.
fn said(
    writing: &mut Writing,
    by: Source,
    writer: &str,
    member: &str,
    kept: bool,
    nth: i64,
) -> rusqlite::Result<()> {
    let source = by.taking(Some(&own(writer)));
    let data = json!({ "owner": writer, "member": member, "kept": kept, "nth": nth });
    writing.say_here("note.kept", source, data).map(|_| ())
}

/// Forgets every note `actor` wrote and every note kept on them, in the
/// write that takes them away: a later agent of the name is neither their
/// writer nor whom they were about. Each writer is told of their own.
pub fn forget_actor(writing: &mut Writing<'_>, actor: &str, by: Source) -> rusqlite::Result<usize> {
    let gone: Vec<(String, String, i64)> = {
        let mut statement = writing
            .transaction()
            .prepare("SELECT writer, member, nth FROM notes WHERE writer = ?1 OR member = ?1")?;
        statement
            .query_map([actor], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    writing.transaction().execute("DELETE FROM notes WHERE writer = ?1 OR member = ?1", [actor])?;
    for (writer, member, nth) in &gone {
        said(writing, by.clone(), writer, member, false, nth + 1)?;
    }
    Ok(gone.len())
}

/// The keeper of everybody's private notes on members.
#[derive(Clone)]
pub struct Noted {
    journal: Journal,
}

impl Noted {
    pub async fn open(journal: Journal) -> Result<Noted> {
        journal.db().migrate("notes", SCHEMA).await?;
        Ok(Noted { journal })
    }

    /// `by`'s note on `member`: nothing in it where they keep none.
    pub async fn of(&self, by: &Principal, member: &str) -> Result<Note> {
        by.require(READ)?;
        let writer = writer_of(by)?;
        member_fits(member)?;
        let member = member.to_string();
        self.journal.db().call(move |connection| kept_of(connection, &writer, &member)).await
    }

    /// Every note `by` keeps, by the member each is about.
    pub async fn all(&self, by: &Principal) -> Result<Vec<Note>> {
        by.require(READ)?;
        let writer = writer_of(by)?;
        self.journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT member, note, nth, changed FROM notes WHERE writer = ?1 ORDER BY member",
                )?;
                let rows = statement.query_map([&writer], |row| {
                    Ok(Note {
                        member: row.get(0)?,
                        note: Some(row.get(1)?),
                        nth: row.get(2)?,
                        changed: Some(row.get(3)?),
                    })
                })?;
                rows.collect()
            })
            .await
    }

    /// Keeps `note` as `by`'s own on `member`, whole, as it was written;
    /// one that is nothing but spaces clears it. The answer is what is
    /// kept from then.
    pub async fn keep(&self, by: &Principal, member: &str, note: &str) -> Result<Note> {
        by.require(WRITE)?;
        let writer = writer_of(by)?;
        member_fits(member)?;
        if note.trim().is_empty() {
            return self.clear(by, member).await.map(|(note, _)| note);
        }
        note_fits(note)?;
        let (source, now) = (Source::actor(by.actor()), self.journal.now_ms());
        let (member, note) = (member.to_string(), note.to_string());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let was = kept_of(transaction, &writer, &member)?;
            if was.note.as_deref() == Some(note.as_str()) {
                return Ok(Ok(was));
            }
            if was.note.is_none() {
                let kept: i64 =
                    transaction.query_row("SELECT count(*) FROM notes WHERE writer = ?1", [&writer], |row| row.get(0))?;
                if kept as usize >= MOST {
                    return Ok(Err(Error::conflict(format!(
                        "{MOST} private notes at most are kept by one writer: clear some before keeping another"
                    ))));
                }
            }
            transaction.execute(
                "INSERT INTO notes (writer, member, note, nth, changed) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (writer, member) DO UPDATE
                 SET note = excluded.note, nth = excluded.nth, changed = excluded.changed",
                params![writer, member, note, was.nth + 1, now],
            )?;
            said(writing, source, &writer, &member, true, was.nth + 1)?;
            Ok(Ok(kept_of(writing.transaction(), &writer, &member)?))
        });
        wrote.await?.0
    }

    /// Clears `by`'s note on `member`: deleted, not put in the Trash. What
    /// is kept from then (nothing), and whether there was one.
    pub async fn clear(&self, by: &Principal, member: &str) -> Result<(Note, bool)> {
        by.require(WRITE)?;
        let writer = writer_of(by)?;
        member_fits(member)?;
        let (source, member) = (Source::actor(by.actor()), member.to_string());
        let wrote = self.journal.write(move |writing| {
            let was = kept_of(writing.transaction(), &writer, &member)?;
            if was.note.is_none() {
                return Ok((was, false));
            }
            writing
                .transaction()
                .execute("DELETE FROM notes WHERE writer = ?1 AND member = ?2", params![writer, member])?;
            said(writing, source, &writer, &member, false, was.nth + 1)?;
            Ok((Note { member: member.clone(), note: None, nth: 0, changed: None }, true))
        });
        Ok(wrote.await?.0)
    }
}
