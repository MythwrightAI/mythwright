//! A line of somebody's inbox saved to come back to (card 992), beside a
//! message saved ([`crate::saved`]): any line that is no message's, a line
//! a blueprint or the conductor told, a notice, a comment on a record, a
//! page followed, kept on the Saved list as itself (who told it, its words,
//! what it opens). A line of something said is saved as its message is.
//!
//! **The line itself, not a copy.** A row of `saved_lines` (who, the line,
//! when) points at the line of `inbox` there is, which put away is still
//! there (`away` is a time, not a removal): so the list shows what the box
//! would of it, its latest words where a telling raised it since, and
//! nothing of it is kept twice. A line goes only with what it opens (a
//! channel taken away: into the Trash and back with it, here too, or gone
//! for good) or with the comment it is of ([`crate::Inbox::forget_comment`]),
//! and what was saved of it goes in the same write.
//!
//! **The same rules as a message's.** A person's alone, the asker's
//! (`Principal::actor`); saving takes `inbox:write`, listing `inbox:read`,
//! and a line its owner is not shown now (one of a record or a channel kept
//! from them since, [`crate::inbox::passed_over`]) is neither saved nor
//! listed, and is back when they may read it again. Unsaving takes
//! `inbox:write` alone. Each change is one write with `inbox.saved`, said to
//! the owner alone, with the line's id and nothing it says. At most
//! [`crate::saved::MOST`] are kept, messages and lines together.

use kernel::principal::own;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::{Value, json};

use crate::channels::Channels;
use crate::inbox::{LINE, Line, line_of, no_line, passed_over, read_line};
use crate::inboxed::{Shown, message_of};
use crate::saved::MOST;

/// The step at the end of the inbox's tables that keeps what lines were saved.
pub(crate) const STEP: &str = "
    CREATE TABLE IF NOT EXISTS saved_lines (
        owner TEXT NOT NULL,
        line TEXT NOT NULL,
        added INTEGER NOT NULL,
        PRIMARY KEY (owner, line)
    );
    CREATE INDEX IF NOT EXISTS saved_lines_line ON saved_lines (line);
";

/// A line somebody saved, as they are shown it now.
#[derive(Clone, Debug, Serialize)]
pub struct SavedLine {
    pub line: Shown,
    /// When it was saved, in milliseconds.
    pub added: i64,
}

/// What an id saved or unsaved is: a message (one given by its id, or the
/// one a line of something said is of), or a line of the asker's own.
pub(crate) enum Target {
    Message(String),
    Line(String),
}

/// What `id` is to `owner`, as the database finds it: a line of theirs that
/// is of something said is its message; any other line of theirs, the line;
/// anything else is taken for a message's id.
pub(crate) async fn target(channels: &Channels, owner: &str, id: &str) -> Result<Target> {
    let (owner, id) = (owner.to_string(), id.trim().to_string());
    let found = channels.journal.db().call(move |connection| {
        let line = line_of(connection, &owner, &id)?;
        Ok(match line {
            Some(line) => match message_of(&line) {
                Some(message) => Target::Message(message.to_string()),
                None => Target::Line(line.id),
            },
            None => Target::Message(id),
        })
    });
    found.await
}

/// How many `owner` keeps saved, messages and lines (a line gone is not counted).
pub(crate) fn held(connection: &rusqlite::Connection, owner: &str) -> rusqlite::Result<usize> {
    connection.query_row(
        "SELECT (SELECT COUNT(*) FROM saved_messages WHERE owner = ?1)
              + (SELECT COUNT(*) FROM saved_lines AS s JOIN inbox AS i ON i.id = s.line WHERE s.owner = ?1)",
        [owner],
        |row| row.get::<_, i64>(0).map(|count| count as usize),
    )
}

/// What anybody saved of the lines that open `place`, as rows to keep with
/// it in the Trash; taken away. Asked while the lines are still there.
pub(crate) fn take_of(connection: &rusqlite::Connection, place: &str) -> rusqlite::Result<Value> {
    let rows: Vec<Value> = connection
        .prepare(
            "SELECT owner, line, added FROM saved_lines
             WHERE line IN (SELECT id FROM inbox WHERE place = ?1) ORDER BY rowid",
        )?
        .query_map([place], |row| {
            Ok(json!({ "owner": row.get::<_, String>(0)?, "line": row.get::<_, String>(1)?, "added": row.get::<_, i64>(2)? }))
        })?
        .collect::<rusqlite::Result<_>>()?;
    forget_of(connection, place)?;
    Ok(Value::Array(rows))
}

/// Takes away what was saved of the lines that open `place`, which go with it for good.
pub(crate) fn forget_of(connection: &rusqlite::Connection, place: &str) -> rusqlite::Result<usize> {
    connection
        .execute("DELETE FROM saved_lines WHERE line IN (SELECT id FROM inbox WHERE place = ?1)", [place])
}

impl Channels {
    /// Saves the line `id` of `owner`'s box (asked by `by`), where they are shown it.
    pub(crate) async fn save_line(&self, owner: String, id: String, by: &Principal) -> Result<bool> {
        let (inbox, actor, held_now, now) =
            (self.inbox.clone(), by.actor(), by.scopes.clone(), self.journal.now_ms());
        let lookup = id.clone();
        // Whether it changed anything; or, refused, whether for being full (else no line of theirs they are shown).
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let Some(line) = line_of(transaction, &owner, &lookup)? else { return Ok(Err(false)) };
            if !passed_over(transaction, &inbox.memory, &owner, &held_now, std::slice::from_ref(&line.id))?
                .is_empty()
            {
                return Ok(Err(false));
            }
            let there: i64 = transaction.query_row(
                "SELECT COUNT(*) FROM saved_lines WHERE owner = ?1 AND line = ?2",
                params![owner, line.id],
                |row| row.get(0),
            )?;
            if there > 0 {
                return Ok(Ok(false));
            }
            if held(transaction, &owner)? >= MOST {
                return Ok(Err(true));
            }
            transaction.execute(
                "INSERT INTO saved_lines (owner, line, added) VALUES (?1, ?2, ?3)",
                params![owner, line.id, now],
            )?;
            let said = json!({ "owner": owner, "line": line.id, "saved": true });
            writing.say_here("inbox.saved", Source::actor(actor).taking(Some(&own(&owner))), said)?;
            Ok(Ok(true))
        });
        match wrote.await?.0 {
            Ok(changed) => Ok(changed),
            Err(false) => Err(no_line(&id)),
            Err(true) => Err(Error::conflict(format!(
                "{MOST} are saved already, which is the most kept: unsave one before another is saved"
            ))),
        }
    }

    /// Takes the line `id` off `owner`'s list (asked by `by`). Whether it was on it.
    pub(crate) async fn unsave_line(&self, owner: String, id: String, by: &Principal) -> Result<bool> {
        let actor = by.actor();
        let wrote = self.journal.write(move |writing| {
            let gone = writing
                .transaction()
                .execute("DELETE FROM saved_lines WHERE owner = ?1 AND line = ?2", params![owner, id])?;
            if gone == 0 {
                return Ok(false);
            }
            let said = json!({ "owner": owner, "line": id, "saved": false });
            writing.say_here("inbox.saved", Source::actor(actor).taking(Some(&own(&owner))), said)?;
            Ok(true)
        });
        Ok(wrote.await?.0)
    }

    /// The lines `owner` saved that `by` is shown now, the latest saved first.
    pub(crate) async fn saved_lines(&self, owner: String, by: &Principal) -> Result<Vec<SavedLine>> {
        let (memory, held_now) = (self.inbox.memory.clone(), by.scopes.clone());
        let rows: Vec<(Line, i64)> = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare(&format!(
                    "SELECT {LINE}, (SELECT added FROM saved_lines WHERE owner = ?1 AND line = inbox.id) AS saved
                     FROM inbox WHERE owner = ?1 AND id IN (SELECT line FROM saved_lines WHERE owner = ?1)
                     ORDER BY saved DESC, rowid DESC"
                ))?;
                let rows: Vec<(Line, i64)> = statement
                    .query_map([&owner], |row| Ok((read_line(row)?, row.get(18)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                let ids: Vec<String> = rows.iter().map(|(line, _)| line.id.clone()).collect();
                let over = passed_over(connection, &memory, &owner, &held_now, &ids)?;
                Ok(rows.into_iter().filter(|(line, _)| !over.contains(&line.id)).collect())
            })
            .await?;
        let added: Vec<(String, i64)> = rows.iter().map(|(line, added)| (line.id.clone(), *added)).collect();
        // Shown as the box shows a line: one whose words they may no longer read is left out there too.
        let shown = self.shown_to(by, rows.into_iter().map(|(line, _)| line).collect()).await?;
        Ok(shown
            .into_iter()
            .filter_map(|line| {
                let added = added.iter().find(|(id, _)| *id == line.line.id)?.1;
                Some(SavedLine { line, added })
            })
            .collect())
    }
}
