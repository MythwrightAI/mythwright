//! A name said in words taken to be an agent's, and what came of it (card 1245): `agent.named`, said wherever what
//! somebody wrote is read for whom it asks (a channel's message, a page's or a document's reply or comment, a card's
//! comment). Asked, it is said in the write that queues the agent's turn, so that no turn is queued for a name with
//! nobody told whose name it was, and none is said to have been asked that was not; not asked, it is said with why, so
//! that a name dropped is something that happened too, which the factory's Agent requests keep as a row. Nothing is said
//! of a name that found nobody, and one of an agent whoever wrote it is not shown is such a name (`crate::found`).

use journal::Writing;
use kernel::{Result, Source};
use serde_json::{Value, json};

use crate::turns::TurnRequest;
use crate::{Agents, Slot};

/// Where a name was said, and by whom: what is said of each agent it named.
#[derive(Clone, Debug, Default)]
pub(crate) struct Named {
    /// Who said it, as an actor.
    pub by: String,
    /// `channel`, `reply`, `card`, `page`, `document`, `article` or `row`.
    pub from: &'static str,
    /// What it was said on, as a resource's address.
    pub place: String,
    /// The address of the article whose words it was said on, read beside the page that links it (card 1289).
    pub article: Option<String>,
    /// The message or comment that said it.
    pub at: String,
    /// What was said, whole: read for whom it names, and carried by nothing said of it. Whatever keeps it reads it
    /// from the event that said it (`said`, in the journal of `said_in`), so that words removed from that are removed
    /// from what keeps them too (`served::removed`), never copied where nothing clears them.
    pub words: String,
    /// The event that said it, by its number, and the project whose journal keeps it (none: the factory's).
    pub said: u64,
    pub said_in: Option<String>,
    /// The project or the workspace of where it was said, where it is one's.
    pub project: Option<String>,
    pub workspace: Option<String>,
    /// What hearing what was said takes, where it is kept (a channel kept to its members, a private table).
    pub takes: Option<String>,
}

impl Named {
    /// What is said of `slot` named here, asked with `turn` or not asked for `why`.
    fn data(&self, slot: &Slot, asked: std::result::Result<&str, &str>) -> Value {
        let mut data = json!({
            "slot": slot.name, "by": self.by, "from": self.from, "place": self.place, "at": self.at,
            "said": self.said, "asked": asked.is_ok(),
        });
        if let Some(article) = self.article.as_deref().filter(|article| !article.is_empty()) {
            data["article"] = json!(article);
        }
        if let Some(said_in) = self.said_in.as_deref().filter(|said_in| *said_in != kernel::place::FACTORY) {
            data["said_in"] = json!(said_in);
        }
        match asked {
            Ok(turn) => data["turn"] = json!(turn),
            Err(why) => data["why"] = json!(why.trim_end_matches('.')),
        }
        let said =
            [("project", &self.project), ("workspace", &self.workspace), ("agent_project", &slot.project)];
        for (key, value) in said {
            if let Some(value) = value.as_deref().filter(|value| !value.is_empty()) {
                data[key] = json!(value);
            }
        }
        data
    }

    /// Says `slot` was asked, with `turn`, in the write under way that queues it.
    pub(crate) fn asked(&self, writing: &mut Writing<'_>, slot: &Slot, turn: &str) -> rusqlite::Result<()> {
        let source = Source::actor(self.by.clone()).taking(self.takes.as_deref());
        writing.say("agent.named", source, self.data(slot, Ok(turn)))?;
        Ok(())
    }
}

impl Agents {
    /// Queues `request`, saying in the same write that `named` named its agent and asked it: its turn's id.
    pub(crate) async fn enqueue_named(&self, request: TurnRequest, named: &Named) -> Result<String> {
        let _held = self.inner.choosing.lock().await;
        self.enqueue_saying(request, Some(named.clone())).await
    }

    /// Says that `named` named `slot` and did not ask it, and why.
    pub(crate) async fn say_not_asked(&self, named: &Named, slot: &Slot, why: &str) {
        let source = Source::actor(named.by.clone()).taking(named.takes.as_deref());
        let data = named.data(slot, Err(why));
        let _ = self
            .inner
            .journal
            .write(move |writing| writing.say("agent.named", source, data).map(|_| ()))
            .await;
    }

    /// Says of each agent the factory starts that a person's comment on a row of a table names, where nothing asks an
    /// agent (a table that is not a board, the pages or a library), that it was not asked, and why: a name said there
    /// is dropped, and that is kept as having happened too.
    pub(crate) async fn named_on_a_row(&self, event: &kernel::Event) {
        let said = |key: &str| event.data.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let (project, table, id, by, body) =
            (said("project"), said("collection"), said("id"), said("by"), said("body"));
        let mentioned = studio::channels::mentions(&body);
        if mentioned.is_empty() || !by.starts_with("user:") || project.is_empty() {
            return;
        }
        if project == kernel::place::FACTORY || table == studio::board::BOARD {
            return;
        }
        match self.inner.studio.collections.get(&project, &table).await {
            Ok(found) if found.store != studio::Store::Documents => {}
            _ => return,
        }
        let Ok(mut slots) = self.slots().await else { return };
        // One whoever wrote it is not shown is a name nobody has (`crate::found`).
        let unshown = self.unshown(&slots, &mentioned, &by).await;
        slots.retain(|slot| !unshown.contains(&slot.name));
        let named = Named {
            by,
            from: "row",
            place: format!("record:{project}/{table}/{id}"),
            article: None,
            at: format!("{id}#{}", event.seq),
            words: body,
            said: event.seq,
            said_in: Some(project.clone()),
            project: Some(project),
            workspace: None,
            takes: event.source.takes.clone(),
        };
        for slot in slots.iter().filter(|slot| !slot.external() && mentioned.contains(&slot.name)) {
            let why =
                "a comment on a row of a table asks no agent: name it on a card, a page or in a channel";
            self.say_not_asked(&named, slot, why).await;
        }
    }

    /// What is said of the agents a message of `channel` names: `reply` where it names nobody and asks the agent it
    /// replies to. Of the channel's project, or of the workspace it is its own of.
    pub(crate) async fn named_in_channel(
        &self,
        channel: &studio::Channel,
        event: &kernel::Event,
        reply: bool,
    ) -> Named {
        let text = |key: &str| event.data[key].as_str().unwrap_or_default().to_string();
        let workspace = match &channel.project {
            Some(_) => None,
            None => self.inner.studio.workspaces.of_channel(&channel.id).await.ok().flatten(),
        };
        Named {
            by: text("author"),
            from: if reply { "reply" } else { "channel" },
            place: format!("channel:{}", channel.id),
            article: None,
            at: text("id"),
            words: text("body"),
            said: event.seq,
            said_in: channel.project.clone(),
            project: channel.project.clone(),
            workspace,
            takes: event.source.takes.clone(),
        }
    }

    /// Says of each agent `named` names that is not up to be asked (`not_up`) that it was not asked, and why.
    pub(crate) async fn named_not_up(&self, slots: &[Slot], named: &Named) {
        let mentioned = studio::channels::mentions(&named.words);
        for slot in slots.iter().filter(|slot| mentioned.contains(&slot.name)) {
            if let Some(why) = Self::not_up(slot) {
                self.say_not_asked(named, slot, why).await;
            }
        }
    }

    /// Why `slot` named somewhere is not asked there before anything else is looked at, where it is not: it is
    /// stopped, leaving, or an agent this factory does not start.
    pub(crate) fn not_up(slot: &Slot) -> Option<&'static str> {
        match () {
            _ if slot.external() => Some(
                "it is an agent this factory does not start: what names it is put in its box, and starts nothing",
            ),
            _ if !slot.active => Some("it is stopped"),
            _ if slot.leaving => Some("it is leaving, and takes no more"),
            _ => None,
        }
    }
}
