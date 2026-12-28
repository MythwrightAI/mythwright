//! Where each channel is now, for who is told what is said of it
//! ([`crate::told`]): of a project, a workspace's own, or its people's.
//!
//! An event of a channel is asked for as its channel is. What it says of
//! itself does not answer that: a workspace's own channel says no
//! project, one from before says no workspace, and a channel moved since
//! is asked for by where it is now. So the place of every channel is kept
//! in memory, filled from the tables as the channels are opened
//! ([`Journal::channels_are`]) and changed by what says that one was made,
//! placed, renamed or opened otherwise, in the write that says it, once
//! that is kept and before anybody is told of it. One removed keeps its
//! place until the daemon stops, so that those it was there for are told
//! that it went; after that it is not known.

use std::collections::HashMap;
use std::sync::RwLock;

use kernel::topics::Place;
use serde_json::Value;

use crate::Journal;
use crate::told::Whose;

/// A channel and where it is, as its rows say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placed {
    /// What it is called: a step may have said a channel by its name.
    pub name: String,
    pub project: Option<String>,
    /// The workspace it is the own of, where it is no project's.
    pub workspace: Option<String>,
    /// A conversation is its people's wherever it is listed: what an event
    /// of it takes (`member:`) answers for it, and no workspace does.
    pub conversation: bool,
}

impl Placed {
    fn whose(&self) -> Whose {
        match (&self.project, &self.workspace) {
            (Some(project), _) => Whose::Project(project.clone()),
            (None, _) if self.conversation => Whose::Factory,
            (None, Some(workspace)) => Whose::Place(Place::Workspace(workspace.clone())),
            // Of neither, as before a factory has an owner and so a workspace: nobody was let in to it, so it is there
            // for whoever opens everything, until it is given its place (`Workspaces::settle`).
            (None, None) => Whose::Unknown,
        }
    }
}

#[derive(Default)]
struct Known {
    by_id: HashMap<String, Placed>,
    /// Those removed since the daemon started, whose names may be another's.
    gone: std::collections::HashSet<String>,
}

/// Every channel's place, held once for all the journals of a factory.
#[derive(Default)]
pub(crate) struct Channels(RwLock<Known>);

/// The events that say where a channel is, what it is called or that it went.
pub(crate) fn says_where(topic: &str) -> bool {
    matches!(
        topic,
        "channel.created" | "channel.placed" | "channel.renamed" | "channel.kept" | "channel.removed"
    )
}

impl Channels {
    /// Takes what the event `topic` says of a channel.
    pub(crate) fn learn(&self, topic: &str, data: &Value) {
        let said = |key: &str| {
            data.get(key).and_then(Value::as_str).filter(|one| !one.is_empty()).map(str::to_string)
        };
        let Some(channel) = said("channel") else { return };
        let mut known = self.0.write().expect("channels lock");
        if topic == "channel.removed" {
            known.gone.insert(channel);
            return;
        }
        if topic == "channel.created" {
            known.gone.remove(&channel);
            known.by_id.remove(&channel);
        }
        let placed = known.by_id.entry(channel).or_default();
        if let Some(name) = said("name") {
            placed.name = name;
        }
        if matches!(topic, "channel.created" | "channel.placed") {
            (placed.project, placed.workspace) = (said("project"), said("workspace"));
        }
        if let Some(conversation) = data.get("conversation").and_then(Value::as_bool) {
            placed.conversation = conversation;
        }
    }

    /// Whose the channel `named` is, by its id or by its name with or without its `#`.
    fn whose(&self, named: &str) -> Option<Whose> {
        let known = self.0.read().expect("channels lock");
        if let Some(placed) = known.by_id.get(named) {
            return Some(placed.whose());
        }
        let name = named.trim_start_matches('#');
        let called = |(id, placed): &(&String, &Placed)| placed.name == name && !known.gone.contains(*id);
        known.by_id.iter().find(called).map(|(_, placed)| placed.whose())
    }

    fn workspace(&self, channel: &str) -> Option<String> {
        self.0.read().expect("channels lock").by_id.get(channel)?.workspace.clone()
    }
}

impl Journal {
    /// Says every channel there is, by its id, with where it is: as the
    /// channels are opened, from their tables. What was known before is
    /// let go.
    pub fn channels_are(&self, all: impl IntoIterator<Item = (String, Placed)>) {
        *self.inner.told.channels.0.write().expect("channels lock") =
            Known { by_id: all.into_iter().collect(), gone: Default::default() };
    }

    /// The workspace whose own the channel of this id is, or was as it was removed.
    pub fn channels_workspace(&self, channel: &str) -> Option<String> {
        self.inner.told.channels.workspace(channel)
    }

    /// Whose the channel `named` is; [`Whose::Unknown`] for one that is not known.
    pub(crate) fn whose_channel(&self, named: &str) -> Whose {
        self.inner.told.channels.whose(named).unwrap_or(Whose::Unknown)
    }
}
