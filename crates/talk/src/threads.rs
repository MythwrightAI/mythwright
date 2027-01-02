//! A notice line owns the state of its thread. Only opening it reads the messages.
//! The line keeps the latest notice so the box can still show and silence its kind.

use crate::inbox::{Inbox, Kind, Line, READ, WRITE, no_line};
use kernel::{Principal, Result};
use rusqlite::params;
use serde_json::{Value, json};

/// Older lines kept only their last words. Keep those in order, carry saved
/// references and replay keys over to the newest line, then join the counts.
pub(crate) const STEP: &str = "
    ALTER TABLE inbox ADD COLUMN fresh INTEGER NOT NULL DEFAULT 0;
    DROP INDEX inbox_one;
    CREATE UNIQUE INDEX inbox_one ON inbox(owner,kind,about,why)
        WHERE about <> '' AND kind <> 'notice';
    UPDATE inbox SET about='notice:' || id WHERE kind='notice' AND about='';
    CREATE TABLE notice_messages (
        id TEXT PRIMARY KEY, line TEXT NOT NULL, author TEXT NOT NULL,
        why TEXT NOT NULL, body TEXT NOT NULL, at INTEGER NOT NULL,
        takes TEXT, hears TEXT, channel TEXT
    );
    CREATE INDEX notice_conversation ON notice_messages(channel) WHERE channel IS NOT NULL;
    CREATE INDEX notice_by_line ON notice_messages(line);
    CREATE TEMP TABLE joining_notices AS
        SELECT id, first_value(id) OVER (
            PARTITION BY owner,ifnull(project,''),about ORDER BY raised DESC,rowid DESC
        ) AS root FROM inbox WHERE kind='notice';
    CREATE INDEX joining_by_id ON joining_notices(id);
    CREATE INDEX joining_by_root ON joining_notices(root);
    INSERT INTO notice_messages
        SELECT i.id,j.root,came_from,why,ifnull(says,''),raised,takes,hears,NULL
        FROM inbox i JOIN joining_notices j ON j.id=i.id ORDER BY raised,i.rowid;
    INSERT OR IGNORE INTO saved_lines
        SELECT owner,root,added FROM saved_lines JOIN joining_notices ON line=id;
    INSERT OR IGNORE INTO inbox_raised
        SELECT root,said_by FROM inbox_raised JOIN joining_notices ON line=id;
    INSERT OR IGNORE INTO inbox_raised
        SELECT root,said_by FROM inbox JOIN joining_notices USING(id) WHERE said_by IS NOT NULL;
    DELETE FROM saved_lines WHERE line IN (SELECT id FROM joining_notices WHERE id<>root);
    DELETE FROM inbox_raised WHERE line IN (SELECT id FROM joining_notices WHERE id<>root);
    UPDATE inbox AS target SET (count,created,fresh,read,away) = (
        SELECT sum(i.count),min(i.created),sum(i.read IS NULL AND i.away IS NULL),
               CASE WHEN sum(i.read IS NULL AND i.away IS NULL)=0 THEN target.read END,
               CASE WHEN count(i.away)=count(*) THEN target.away END
        FROM joining_notices j JOIN inbox i ON i.id=j.id WHERE root=target.id
    ) WHERE id IN (SELECT root FROM joining_notices);
    DELETE FROM inbox WHERE id IN (SELECT id FROM joining_notices WHERE id<>root);
    DROP TABLE joining_notices;
    CREATE UNIQUE INDEX notice_subject ON inbox(owner,ifnull(project,''),about) WHERE kind='notice';
    CREATE TRIGGER forget_thread AFTER DELETE ON inbox WHEN old.kind='notice' BEGIN
        DELETE FROM notice_messages WHERE line=old.id;
    END;
";

pub(crate) fn append(c: &rusqlite::Connection, id: &str, now: i64) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO notice_messages
         SELECT ?2,id,came_from,why,ifnull(says,''),raised,takes,hears,NULL FROM inbox WHERE id=?1",
        params![id, kernel::id::new("news", now)],
    )?;
    c.execute("UPDATE inbox SET fresh=fresh+1 WHERE id=?1", [id])?;
    Ok(())
}

impl Inbox {
    /// Check ownership and current access in the same database call as the read.
    pub async fn thread(&self, by: &Principal, id: &str) -> Result<(Line, Vec<Value>)> {
        by.require(READ)?;
        let (inbox, owner, held, key) = (self.clone(), by.actor(), by.scopes.clone(), id.to_owned());
        let found = self.journal.db().call(move |c| {
            let Some(line) = inbox.theirs(c, &owner, &held, &key)?.filter(|line| line.kind == Kind::Notice)
            else {
                return Ok(None);
            };
            let channels = inbox.memory.reads_as(true, true, &owner, &held);
            let mut query = c.prepare(
                "SELECT n.id, n.author, n.why, coalesce(m.body,n.body), n.at
                 FROM notice_messages n LEFT JOIN messages m ON m.id=n.id AND m.channel=n.channel
                 WHERE n.line=?1 AND (n.channel IS NULL OR (m.id IS NOT NULL AND ?2 AND EXISTS (
                     SELECT 1 FROM channel_members WHERE channel=n.channel AND member=?3
                 ))) ORDER BY n.rowid",
            )?;
            let rows = query.query_map(params![key, channels, owner], |row| {
                Ok(json!({
                    "id": row.get::<_, String>(0)?, "from": row.get::<_, String>(1)?,
                    "why": row.get::<_, String>(2)?, "says": row.get::<_, String>(3)?,
                    "at": row.get::<_, i64>(4)?
                }))
            })?;
            Ok(Some((line, rows.collect::<rusqlite::Result<Vec<_>>>()?)))
        });
        found.await?.ok_or_else(|| no_line(id))
    }

    /// Writing a reply does not make one's own box unread.
    pub async fn reply(&self, by: &Principal, id: &str, body: &str) -> Result<String> {
        by.require(READ)?;
        by.require(WRITE)?;
        let body = crate::Channels::may_say(body, &[])?;
        let (inbox, owner, held, key) = (self.clone(), by.actor(), by.scopes.clone(), id.to_owned());
        let (now, body) = (self.journal.now_ms(), body.to_owned());
        self.journal
            .write(move |writing| {
                let c = writing.transaction();
                let Some(line) =
                    inbox.theirs(c, &owner, &held, &key)?.filter(|line| line.kind == Kind::Notice)
                else {
                    return Ok(None);
                };
                let message = kernel::id::new("reply", now);
                c.execute(
                    "INSERT INTO notice_messages(id,line,author,why,body,at) VALUES(?1,?2,?3,'reply',?4,?5)",
                    params![message, key, owner, body, now],
                )?;
                c.execute("UPDATE inbox SET raised=?2 WHERE id=?1", params![key, now])?;
                inbox.said_of(writing, "inbox.replied", &owner, &[key], Some(&line.place))?;
                Ok(Some(message))
            })
            .await?
            .0
            .ok_or_else(|| no_line(id))
    }
}

/// Only the words explicitly addressed to agents travel in the kept
/// conversation. The thread references those messages, so removal or loss of
/// channel membership also removes their words from the thread.
pub(crate) fn addressed(
    writing: &mut journal::Writing<'_>,
    inbox: &Inbox,
    line: &str,
    message: &crate::Message,
    held: &[String],
) -> rusqlite::Result<bool> {
    let Some(line) = inbox
        .theirs(writing.transaction(), &message.author, held, line)?
        .filter(|line| line.kind == Kind::Notice)
    else {
        return Ok(false);
    };
    keep(writing, inbox, &line.owner, &line.id, message)?;
    Ok(true)
}

fn keep(
    writing: &mut journal::Writing<'_>,
    inbox: &Inbox,
    owner: &str,
    line: &str,
    message: &crate::Message,
) -> rusqlite::Result<()> {
    let c = writing.transaction();
    c.execute(
        "INSERT INTO notice_messages(id,line,author,why,body,at,channel) VALUES(?1,?2,?3,'reply','',?4,?5)",
        params![message.id, line, message.author, message.created, message.channel],
    )?;
    if owner == message.author {
        c.execute("UPDATE inbox SET raised=?2 WHERE id=?1", params![line, message.created])?;
    } else {
        c.execute(
            "UPDATE inbox SET raised=?2, fresh=fresh+1, read=NULL, away=NULL WHERE id=?1",
            params![line, message.created],
        )?;
    }
    inbox.said_of(writing, "inbox.replied", owner, &[line.to_owned()], None)
}

pub(crate) fn answer(
    writing: &mut journal::Writing<'_>,
    inbox: &Inbox,
    owner: &str,
    message: &crate::Message,
) -> rusqlite::Result<bool> {
    let line: Option<String> = journal::optional(writing.transaction().query_row(
        "SELECT n.line FROM notice_messages n JOIN inbox i ON i.id=n.line WHERE n.channel=?1 AND i.owner=?2 LIMIT 1",
        params![message.channel, owner], |r| r.get(0),
    ))?;
    let Some(line) = line else { return Ok(false) };
    keep(writing, inbox, owner, &line, message)?;
    Ok(true)
}
