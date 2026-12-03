//! A link whose channel or page is **gone for good**: deleted, and out of
//! the Trash too (emptied, or deleted there). Nobody may read it, so it
//! is left out of what everybody is handed as any link they may not read
//! is ([`crate::Outlines::read`]), and nothing would ever take it out of
//! the outline: unlinking names a link, which is refused for one its
//! asker may not read. So whoever may arrange the project (`projects:write`)
//! is told which of its links are gone for good, by their keys alone (there
//! is nothing left to name), and may take each out by `unlink`.
//!
//! What is merely kept from somebody is not gone: a private channel they
//! are not in, an archived one, a conversation, a page they may not read
//! or one in the Trash is there, and its link stays hidden from them and
//! kept, refused when named in the words said of one that is not there.

use std::collections::HashSet;

use kernel::{ErrorKind, Result};
use studio::trash::{Kind, rows};

use crate::{CHANNEL, Outlines, PAGE};

impl Outlines {
    /// Of `links` (keys an outline names), those whose channel or page is
    /// gone for good: not there for anybody, and not in the Trash.
    pub(crate) async fn gone_for_good(&self, links: &[String]) -> Result<HashSet<String>> {
        let mut gone = HashSet::new();
        let mut trashed: Option<HashSet<String>> = None;
        for key in links {
            let (there, id) = if let Some(id) = key.strip_prefix(CHANNEL) {
                let own = studio::Channels::daemon("whether a channel a project links to is there at all");
                (self.studio.channels.get(&own, id).await.map(|_| ()), id)
            } else if let Some(id) = key.strip_prefix(PAGE) {
                (self.studio.collections.record(id).await.map(|_| ()), id)
            } else {
                continue;
            };
            // Only "checked, and it is not there" is gone: what could not be checked is kept.
            match there {
                Err(error) if error.kind == ErrorKind::NotFound => {}
                _ => continue,
            }
            if trashed.is_none() {
                trashed = Some(self.in_the_trash().await?);
            }
            if !trashed.as_ref().is_some_and(|trashed| trashed.contains(id)) {
                gone.insert(key.clone());
            }
        }
        Ok(gone)
    }

    /// The ids of every channel and record in the Trash, with the pages
    /// that went in under a page, which come back with it.
    async fn in_the_trash(&self) -> Result<HashSet<String>> {
        let mut trashed = HashSet::new();
        for journal in self.journal.every_records() {
            for entry in rows(&journal, None).await? {
                if !matches!(entry.kind, Kind::Channel | Kind::Record) {
                    continue;
                }
                if entry.with > 0 {
                    for whole in rows(&journal, Some(entry.id.clone())).await? {
                        let with = whole.kept["with"].as_array().cloned().unwrap_or_default();
                        trashed.extend(with.iter().filter_map(|one| one["id"].as_str().map(str::to_string)));
                    }
                }
                trashed.insert(entry.thing);
            }
        }
        Ok(trashed)
    }
}
