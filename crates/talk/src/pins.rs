//! The tabs a channel pins to its Tools panel for everybody in it: a page
//! of the factory or a thing of a project or of the forum that whoever
//! manages the channel wants everybody there to have to hand; and the
//! messages said there that it pins (card 707), which are pins of the same
//! list, of the kind `message` (`kernel::pinned`), that the client gathers
//! as its Pinned at the channel's head and in one tab of the panel.
//!
//! **What a pin is.** What it shows (`kernel::pinned`: its kind and the
//! words that name it), known by its key, once in a channel; who pinned
//! it, by actor and by name, and when. This crate knows no table, board
//! or page: whether whoever pins it may read what it shows, and whether
//! whoever is shown the channel's pins may read each, is asked above it
//! (`agents::pins`), and one somebody may not read is left out of what
//! they are shown, never said to be there.
//!
//! **Whose.** The list is the channel's, kept with it: a row of
//! `channel_pins` a pin, taken into the Trash with the channel, given
//! back with it and gone with it for good (`crate::trashed`), kept in a
//! copy of the factory as its other tables are. Reading it is reading the
//! channel. Pinning and unpinning are its managers' (the channel's
//! details' rule, [`crate::managed::may_manage`]), refused while it is
//! archived. A tab somebody pins for themselves alone is no row here: it
//! is kept with their account (`people::arranged`).
//!
//! **One write.** Each change and what is said of it (`channel.pins`)
//! are one write, said as anything of the channel is: to whoever may read
//! channels, and of one kept to its members to its members alone. What is
//! said names the channel and who did what, never what the pin shows: a
//! member who may not read that is told nothing of it. A pin pinned again
//! and one unpinned that is not there write nothing and say nothing.

use kernel::pinned::Pinned;
use kernel::{Error, Principal, Result, Source};
use serde::Serialize;
use serde_json::json;

use crate::channels::{Channel, Channels};
use crate::door::called;
use crate::kept::Reader;
use crate::managed::may_manage;

/// The most tabs a channel pins.
pub const MOST: usize = 50;
/// The most messages a channel pins, apart from its tabs.
pub const MOST_MESSAGES: usize = 100;

/// Of the pins a key begins, the messages': what is counted apart from the tabs.
const OF_A_MESSAGE: &str = "message:";

/// A tab a channel pinned, as it is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pin {
    /// What it is known by ([`Pinned::key`]), which is how it is unpinned.
    pub key: String,
    /// What it shows.
    pub tab: Pinned,
    /// Who pinned it, as an actor and by name, and when, in milliseconds.
    pub by: String,
    pub by_name: String,
    pub added: i64,
}

/// What is said of a change to a channel's pins.
fn said_of(channel: &Channel, did: &str, key: &str, by: &Principal) -> serde_json::Value {
    let mut data = json!({ "channel": channel.id, "name": channel.name, "did": did, "by": by.actor(), "by_name": by.name });
    // A message of the channel is read by whoever is told this; a tab may show what they may not read, and is not said.
    if let Some(message) = key.strip_prefix(OF_A_MESSAGE) {
        data["message"] = json!(message);
    }
    for (key, said) in [("title", channel.title.as_deref()), ("project", channel.project.as_deref())] {
        if let Some(said) = said {
            data[key] = json!(said);
        }
    }
    data
}

fn read_pins(connection: &rusqlite::Connection, channel: &str) -> rusqlite::Result<Vec<Pin>> {
    let mut statement = connection.prepare(
        "SELECT key, tab, by, by_name, added FROM channel_pins WHERE channel = ?1 ORDER BY added, rowid",
    )?;
    let rows = statement.query_map([channel], |row| {
        let tab: String = row.get(1)?;
        Ok(Pin {
            key: row.get(0)?,
            tab: serde_json::from_str(&tab).unwrap_or_default(),
            by: row.get(2)?,
            by_name: row.get(3)?,
            added: row.get(4)?,
        })
    })?;
    rows.collect()
}

impl Channels {
    /// The tabs the channel `reader` is leave to read pins for everybody
    /// in it, in the order they were pinned: every one of them, which
    /// whoever shows them leaves out where the one looking may not read it.
    pub async fn pins(&self, reader: &Reader, channel: &str) -> Result<Vec<Pin>> {
        let found = self.get(reader, channel).await?;
        self.journal.db().call(move |connection| read_pins(connection, &found.id)).await
    }

    /// Pins `tab` to the Tools panel of the channel `reader` is leave to
    /// write in, for everybody in it, as `by`, who manages it. Whether it
    /// was not pinned and is now.
    pub async fn pin(&self, reader: &Reader, channel: &str, tab: &Pinned, by: &Principal) -> Result<bool> {
        self.change_pin(reader, channel, tab.key(), Some(tab.clone()), by).await
    }

    /// Unpins the tab known as `key` from the channel `reader` is leave to
    /// write in, for everybody in it, as `by`, who manages it. Whether it
    /// was pinned.
    pub async fn unpin(&self, reader: &Reader, channel: &str, key: &str, by: &Principal) -> Result<bool> {
        self.change_pin(reader, channel, key.to_string(), None, by).await
    }

    async fn change_pin(
        &self,
        reader: &Reader,
        channel: &str,
        key: String,
        tab: Option<Pinned>,
        by: &Principal,
    ) -> Result<bool> {
        reader.writing()?;
        let found = self.get(reader, channel).await?;
        may_manage(&found, by)?;
        if found.archived.is_some() {
            return Err(Error::conflict(format!(
                "{} is archived, and nothing is pinned to it or unpinned: whoever may write in it gives it back \
                 first (`{} channel unarchive {}`)",
                called(&found),
                brand::CLI,
                found.name
            )));
        }
        let key_of_a_message = key.starts_with(OF_A_MESSAGE);
        let (row, by_now, now) = (found, by.clone(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let changed = match &tab {
                Some(tab) => {
                    // Messages and tabs are counted apart, each against its own most.
                    let of_a_message = key.starts_with(OF_A_MESSAGE);
                    let held: i64 = transaction.query_row(
                        "SELECT COUNT(*) FROM channel_pins WHERE channel = ?1 AND (substr(key, 1, 8) = ?2) = ?3",
                        rusqlite::params![row.id, OF_A_MESSAGE, of_a_message],
                        |one| one.get(0),
                    )?;
                    let there: i64 = transaction.query_row(
                        "SELECT COUNT(*) FROM channel_pins WHERE channel = ?1 AND key = ?2",
                        rusqlite::params![row.id, key],
                        |one| one.get(0),
                    )?;
                    if there == 0 && held as usize >= if of_a_message { MOST_MESSAGES } else { MOST } {
                        return Ok(None);
                    }
                    transaction.execute(
                        "INSERT OR IGNORE INTO channel_pins (channel, key, tab, by, by_name, added)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        rusqlite::params![
                            row.id,
                            key,
                            serde_json::to_string(tab).unwrap_or_default(),
                            by_now.actor(),
                            by_now.name,
                            now
                        ],
                    )?
                }
                None => transaction.execute(
                    "DELETE FROM channel_pins WHERE channel = ?1 AND key = ?2",
                    rusqlite::params![row.id, key],
                )?,
            };
            if changed == 1 {
                let source = Source::actor(by_now.actor()).taking(row.takes(&[]).as_deref());
                let did = if tab.is_some() { "pinned" } else { "unpinned" };
                writing.say_here("channel.pins", source, said_of(&row, did, &key, &by_now))?;
            }
            Ok(Some(changed == 1))
        });
        let what = match key_of_a_message {
            true => format!("{MOST_MESSAGES} messages"),
            false => format!("{MOST} tabs"),
        };
        match wrote.await?.0 {
            Some(changed) => Ok(changed),
            None => Err(Error::conflict(format!(
                "a channel pins {what} at most for everybody in it: unpin one before another is pinned"
            ))),
        }
    }
}
