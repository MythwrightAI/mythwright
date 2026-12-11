//! Something taken off a message it was attached to (card 1067), and
//! which messages attach a file of a project.
//!
//! **Who.** Whoever may change the message: whoever said it, or whoever
//! manages its channel (`crate::managed`), and either only where they may
//! write there; an archived channel is given back first, as anything said
//! there is.
//!
//! **What it does.** The attachment's row stays, marked as taken off: when,
//! by whom and, for a copy kept in the Trash, what it is there. So the
//! message goes on saying what was taken off it and by whom (its
//! `removed`), and nothing hands out the attachment as part of it again.
//! The mark and what is said of it (`channel.attachment.removed`) are one
//! write. A file of a project attached as that file is never touched:
//! only the message's naming of it goes. A copy uploaded to the message
//! goes into the Trash as anything deleted does (`kernel::trash::Kind::
//! Posted`), its row of the Trash written in the same write by whoever
//! keeps the Trash (`keep`), and then its file moved there; where the
//! factory keeps nothing deleted, it goes at once.
//!
//! **Given back** from the Trash, the copy's file comes back and the mark
//! goes, in one write with `channel.attachment.restored` and the Trash's
//! row taken out (`out`): the message carries it again.
//!
//! **Which messages attach a file** ([`Channels::attaching`]): what moving
//! a file of a project to the Trash asks first, so that whoever moves it is
//! told which messages will say it is in the Trash. Each is said as its
//! channel may be read by whoever asks; those of channels they may not
//! read are only counted.

use std::collections::HashMap;
use std::path::PathBuf;

use journal::Writing;
use kernel::trash::{Kind, Trashed};
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::json;

use crate::channels::{Channel, Channels};
use crate::door::called;
use crate::kept::{READ, WRITE, no_attachment};

/// Something that was attached to a message and was taken off it, as the
/// message keeps saying.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Removed {
    /// What was attached, by its id.
    pub id: String,
    /// What it was called.
    pub name: String,
    /// Who took it off, as an actor and by name.
    pub by: String,
    pub by_name: String,
    pub at: i64,
}

/// A message that attaches a file of a project, as whoever asked may read it.
#[derive(Clone, Debug, Serialize)]
pub struct Attaching {
    pub attachment: String,
    pub message: String,
    pub channel: String,
    /// Its channel as it is said: `#name`, or a kept one's title.
    pub called: String,
    /// Who said the message, by name, and when.
    pub author_name: String,
    pub created: i64,
    /// The file it names: the one asked about, or one in the folder asked about.
    pub path: String,
}

/// Where a copy taken off a message goes: the id its row of the Trash is
/// given, and the Trash's folder; no folder where the factory keeps
/// nothing deleted, and the copy goes at once.
pub type GoesTo = (String, Option<PathBuf>);

/// Refuses `by` where they may not change a message `author` said in
/// `channel`: whoever said it, or whoever manages the channel.
fn may_change(channel: &Channel, author: &str, by: &Principal) -> Result<()> {
    by.require(WRITE)?;
    if author == by.actor() || crate::managed::manages(channel, by) {
        return Ok(());
    }
    Err(Error::denied(format!(
        "only whoever said a message, or whoever manages {}, may take something off it",
        called(channel)
    )))
}

/// What a row taken off a message is read as.
fn removed_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<(String, Removed)> {
    Ok((
        row.get(0)?,
        Removed {
            id: row.get(1)?,
            name: row.get(2)?,
            by: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            by_name: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            at: row.get(5)?,
        },
    ))
}

impl Channels {
    /// What was taken off each of these messages, in the order it was taken off.
    pub(crate) async fn removed_of(&self, messages: &[String]) -> Result<HashMap<String, Vec<Removed>>> {
        if messages.is_empty() {
            return Ok(HashMap::new());
        }
        let messages = messages.to_vec();
        self.journal
            .db()
            .call(move |connection| {
                let mut found: HashMap<String, Vec<Removed>> = HashMap::new();
                let mut statement = connection.prepare(
                    "SELECT message, id, name, removed_by, removed_name, removed FROM attachments
                     WHERE message = ?1 AND removed IS NOT NULL ORDER BY removed, rowid",
                )?;
                for message in messages {
                    for row in statement.query_map([&message], removed_row)? {
                        let (message, removed) = row?;
                        found.entry(message).or_default().push(removed);
                    }
                }
                Ok(found)
            })
            .await
    }

    /// Takes the attachment `id` off `message`, for `by`, who may change
    /// the message. A copy goes into the Trash as `into` says, its row
    /// written by `keep` in the write that takes it off; a file of a
    /// project is left as it is. Gives back what the message says of it
    /// now, and what it is in the Trash, where it is there.
    pub async fn unattach(
        &self,
        message: &str,
        id: &str,
        by: &Principal,
        (entry, folder): GoesTo,
        keep: impl FnOnce(&mut Writing<'_>, &Trashed) -> rusqlite::Result<()> + Send + 'static,
    ) -> Result<(Removed, Option<String>)> {
        by.require(WRITE)?;
        let channel = self.where_attached(id, by).await?;
        let (reader, channel) = self.writable(&channel, by).await?;
        let (found, on) = self.attachment_in(&reader, id).await?;
        if on != message {
            return Err(no_attachment(id));
        }
        let said = self.message(&reader, message).await?;
        may_change(&channel, &said.author, by)?;
        let now = self.journal.now_ms();
        let copy = found.file.is_none();
        let trashed = (copy && folder.is_some()).then(|| {
            let mut row = Trashed::new(entry, Kind::Posted, id, "", &by.actor(), now);
            let were: Vec<&str> = channel.members.iter().map(|member| member.actor.as_str()).collect();
            row.called = found.name.clone();
            row.reads = Some(channel.takes(&were).unwrap_or_else(|| READ.to_string()));
            row.kept = json!({ "channel": channel.id, "message": message, "name": found.name });
            row
        });
        let removed = Removed {
            id: id.to_string(),
            name: found.name.clone(),
            by: by.actor(),
            by_name: by.name.clone(),
            at: now,
        };
        let mut data = json!({
            "channel": channel.id, "name": channel.name, "message": message, "attachment": id,
            "file_name": found.name, "by": by.actor(), "by_name": by.name,
        });
        if let Some(title) = &channel.title {
            data["title"] = json!(title);
        }
        if let Some(file) = &found.file {
            (data["project"], data["path"]) = (json!(file.project), json!(file.path));
        }
        if let Some(trashed) = &trashed {
            data["trash"] = json!(trashed.id);
        }
        let source = Source::actor(by.actor()).taking(channel.takes(&[]).as_deref());
        let (row, kept) = (removed.clone(), trashed.clone());
        let wrote = self.journal.write(move |writing| {
            let channel = crate::door::as_it_is(writing.transaction(), channel)?;
            if channel.archived.is_some() {
                return Ok(Err(crate::archived::refused(&channel)));
            }
            let changed = writing.transaction().execute(
                "UPDATE attachments SET removed = ?1, removed_by = ?2, removed_name = ?3, removed_trash = ?4
                 WHERE id = ?5 AND message = ?6 AND removed IS NULL",
                params![
                    row.at,
                    row.by,
                    row.by_name,
                    kept.as_ref().map(|kept| &kept.id),
                    row.id,
                    data["message"].as_str()
                ],
            )?;
            if changed != 1 {
                return Ok(Err(Error::conflict("that was taken off the message already")));
            }
            if let Some(kept) = &kept {
                keep(writing, kept)?;
            }
            writing.say_here("channel.attachment.removed", source, data)?;
            Ok(Ok(()))
        });
        wrote.await?.0?;
        if copy {
            let file = self.attachments.path(id);
            match (&trashed, &folder) {
                (Some(trashed), Some(folder)) => {
                    let held = folder.join(&trashed.id);
                    std::fs::create_dir_all(&held)?;
                    let _ = std::fs::rename(&file, held.join(kernel::trash::KEPT));
                }
                _ => drop(std::fs::remove_file(&file)),
            }
        }
        Ok((removed, trashed.map(|trashed| trashed.id)))
    }

    /// Whether `by` may give back, or delete for good, a copy taken off a
    /// message that is in the Trash (`entry`): whoever may change the
    /// message, as taking it off asked.
    pub async fn may_put_back(&self, entry: &Trashed, by: &Principal) -> Result<()> {
        let text = |name: &str| entry.kept[name].as_str().unwrap_or_default().to_string();
        let (channel, message) = (text("channel"), text("message"));
        let (reader, channel) = self.writable(&channel, by).await?;
        let said = self.message(&reader, &message).await?;
        may_change(&channel, &said.author, by)
    }

    /// Gives back to its message a copy taken off it that went into the
    /// Trash (`entry`, its row there), for `by`, who may change the
    /// message: its file moved back from the Trash's `folder`, and then
    /// the mark taken off in one write with what is said of it and the
    /// Trash's row taken out (`out`).
    pub async fn put_back_posted(
        &self,
        entry: &Trashed,
        folder: Option<PathBuf>,
        by: &Principal,
        out: impl FnOnce(&mut Writing<'_>) -> rusqlite::Result<()> + Send + 'static,
    ) -> Result<()> {
        let (id, trash) = (entry.thing.clone(), entry.id.clone());
        let asked = (id.clone(), trash.clone());
        let found: Option<(String, String, String)> = self
            .journal
            .db()
            .call(move |connection| {
                journal::optional(connection.query_row(
                    "SELECT channel, message, name FROM attachments WHERE id = ?1 AND removed_trash = ?2",
                    [&asked.0, &asked.1],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                ))
            })
            .await?;
        let (channel, message, name) = found.ok_or_else(|| {
            Error::conflict(format!(
                "`{}` was taken off a message that is not there: it is given back once its channel is",
                entry.called
            ))
        })?;
        let (reader, channel) = self.writable(&channel, by).await?;
        let said = self.message(&reader, &message).await?;
        may_change(&channel, &said.author, by)?;
        let file = self.attachments.path(&id);
        let held = folder.map(|folder| folder.join(&trash));
        if let Some(kept) =
            held.as_ref().map(|held| held.join(kernel::trash::KEPT)).filter(|kept| kept.exists())
        {
            std::fs::rename(kept, &file)?;
        }
        if !file.exists() {
            return Err(Error::not_found(format!("the file of `{name}` is no longer kept")));
        }
        let mut data = json!({
            "channel": channel.id, "name": channel.name, "message": message, "attachment": id,
            "file_name": name, "by": by.actor(), "by_name": by.name,
        });
        if let Some(title) = &channel.title {
            data["title"] = json!(title);
        }
        let source = Source::actor(by.actor()).taking(channel.takes(&[]).as_deref());
        let wrote = self.journal.write(move |writing| {
            let channel = crate::door::as_it_is(writing.transaction(), channel)?;
            if channel.archived.is_some() {
                return Ok(Err(crate::archived::refused(&channel)));
            }
            writing.transaction().execute(
                "UPDATE attachments SET removed = NULL, removed_by = NULL, removed_name = NULL,
                 removed_trash = NULL WHERE id = ?1 AND removed_trash = ?2",
                params![id, trash],
            )?;
            writing.say_here("channel.attachment.restored", source, data)?;
            out(writing)?;
            Ok(Ok(()))
        });
        wrote.await?.0?;
        if let Some(held) = held {
            let _ = std::fs::remove_dir_all(held);
        }
        Ok(())
    }

    /// Takes away the file of a copy taken off a message that went from
    /// the Trash for good, where it is still beside the database, a stop
    /// having come before it was moved into the Trash's folder (which goes
    /// by itself). The row stays: the message still says it was taken off.
    pub fn forget_posted(&self, entry: &Trashed) {
        if !entry.thing.is_empty() && !entry.thing.contains(['/', '\\', '.']) {
            let _ = std::fs::remove_file(self.attachments.path(&entry.thing));
        }
    }

    /// The messages that attach the file of `project` at `path`, or any
    /// file in the folder at `path`, the latest first, as `by` may read
    /// them; and how many more there are in channels they may not read.
    pub async fn attaching(
        &self,
        project: &str,
        path: &str,
        by: &Principal,
    ) -> Result<(Vec<Attaching>, usize)> {
        let (of, at) = (project.to_string(), path.trim_matches('/').to_string());
        let rows: Vec<(String, String, String, String, String, i64)> = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare(
                    "SELECT a.id, a.message, a.channel, a.path, m.author_name, m.created
                     FROM attachments AS a JOIN messages AS m ON m.id = a.message
                     WHERE a.project = ?1 AND a.removed IS NULL
                     AND (a.path = ?2 OR ?2 = '' OR substr(a.path, 1, length(?2) + 1) = ?2 || '/')
                     ORDER BY m.created DESC, a.rowid",
                )?;
                let rows = statement.query_map([&of, &at], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
                })?;
                rows.collect()
            })
            .await?;
        let (mut seen, mut unread) = (Vec::new(), 0);
        let mut channels: HashMap<String, Option<Channel>> = HashMap::new();
        for (attachment, message, channel, path, author_name, created) in rows {
            if !channels.contains_key(&channel) {
                let found = match by.require(READ) {
                    Ok(()) => self.found(&channel, by).await.ok(),
                    Err(_) => None,
                };
                channels.insert(channel.clone(), found);
            }
            match &channels[&channel] {
                Some(found) => seen.push(Attaching {
                    attachment,
                    message,
                    called: match &found.title {
                        Some(title) if found.kept => title.clone(),
                        _ => format!("#{}", found.name),
                    },
                    channel,
                    author_name,
                    created,
                    path,
                }),
                None => unread += 1,
            }
        }
        Ok((seen, unread))
    }
}
