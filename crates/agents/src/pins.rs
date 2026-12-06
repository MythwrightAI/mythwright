//! The tabs a channel pins for everybody in it (`talk::pins`), as
//! somebody may see them: each one only where they may read what it
//! shows, asked here, as the page it opens would ask it.
//!
//! What a tab shows is read as its page reads it: Activity with
//! `blueprints:read`, Measurements with `fleet:read`, the API page by
//! anybody signed in; a project's thing where they read projects and the
//! project is there, a board or a table as its table lets them read it
//! (a private one only with what it is kept under), a file where its
//! folder is not kept from them, what runs with `blueprints:read`; a
//! wiki's page as the forum lets them read it; a message as its channel
//! is read, and pinned only in that channel. A pin that shows what
//! somebody may not read, or what is gone, is left out of what they are
//! shown, and nothing of it is said. Whoever pins one is held to reading
//! it, there and then ([`Agents::pin_for_everyone`]).

use kernel::pinned::{Pinned, checked};
use kernel::{Error, Principal, Result};
use serde_json::Value;
use studio::pins::Pin;

use crate::Agents;

impl Agents {
    /// Refuses `tab` to `by` unless what it shows is there and they may
    /// read it, in the sentence its page would be refused in.
    pub async fn may_open(&self, tab: &Pinned, by: &Principal) -> Result<()> {
        let studio = &self.inner.studio;
        let gone = || Error::not_found(format!("there is no `{}` to pin", tab.key()));
        match tab.kind.as_str() {
            "api" => return Ok(()),
            "activity" | "run" => return by.require("blueprints:read"),
            "metrics" => return by.require("fleet:read"),
            // A message as its channel is read: one gone, or of a channel kept from them, is not there.
            "message" => {
                let id = tab.id.as_deref().unwrap_or_default();
                return studio.channels.may_read_message(id, by).await.map(|_| ());
            }
            "topic" => {
                let keeper = topics::Topics::new(self.inner.journal.clone(), studio.clone(), None);
                return keeper.find(tab.id.as_deref().unwrap_or_default(), by).await.map(|_| ());
            }
            _ => {}
        }
        by.require("projects:read")?;
        let project = tab.project_of().unwrap_or_default();
        studio.projects.get(project).await.map_err(|_| gone())?;
        // Of a project whoever asks does not open, as of one that is not there (decision 0008, D10).
        if !by.opens(project) {
            return Err(gone());
        }
        match (tab.kind.as_str(), tab.name.as_deref(), tab.path.as_deref()) {
            ("board", ..) => studio.collections.get(project, "board").await.map_err(|_| gone())?.may_read(by),
            (_, Some(name), _) => {
                studio.collections.get(project, name).await.map_err(|_| gone())?.may_read(by)
            }
            (_, _, Some(path)) => studio.projects.may_read_path(project, path, by).await,
            ("pipelines" | "blueprints", ..) => by.require("blueprints:read"),
            _ => Ok(()),
        }
    }

    /// The tabs `channel` pins for everybody in it, those `by` may read
    /// what each shows of, in the order they were pinned.
    pub async fn pins_seen(&self, channel: &str, by: &Principal) -> Result<Vec<Pin>> {
        let channels = &self.inner.studio.channels;
        let reader = channels.may_read(channel, by).await?;
        let mut seen = Vec::new();
        for pin in channels.pins(&reader, channel).await? {
            if self.may_open(&pin.tab, by).await.is_ok() {
                seen.push(pin);
            }
        }
        Ok(seen)
    }

    /// Pins the tab `said` says to `channel`'s Tools panel for everybody
    /// in it, as `by`, who manages it and may read what it shows. Asked
    /// in that order: who may not pin there is told so before anything of
    /// what they named.
    pub async fn pin_for_everyone(&self, channel: &str, said: &Value, by: &Principal) -> Result<()> {
        let channels = &self.inner.studio.channels;
        let reader = channels.may_write(channel, by).await?;
        studio::managed::may_manage(&channels.get(&reader, channel).await?, by)?;
        let tab = checked(said).map_err(Error::invalid)?;
        self.may_open(&tab, by).await?;
        // A message is pinned in the channel it was said in, and nowhere else.
        if tab.kind == "message" {
            let said_in = channels.may_read_message(tab.id.as_deref().unwrap_or_default(), by).await?;
            if said_in.channel() != reader.channel() {
                return Err(Error::invalid(
                    "a message is pinned in the channel it was said in, and in no other",
                ));
            }
        }
        channels.pin(&reader, channel, &tab, by).await.map(|_| ())
    }

    /// Unpins the tab known as `key` from `channel` for everybody in it,
    /// as `by`, who manages it.
    pub async fn unpin_for_everyone(&self, channel: &str, key: &str, by: &Principal) -> Result<()> {
        let channels = &self.inner.studio.channels;
        let reader = channels.may_write(channel, by).await?;
        channels.unpin(&reader, channel, key.trim(), by).await.map(|_| ())
    }
}
