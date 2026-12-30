//! An agent found by a name somebody gave it: the one finder of every
//! door that is handed such a name.
//!
//! An agent of a project somebody does not open is nobody to them
//! (decision 0012), so who asks is asked for with the name, and an agent
//! they are not shown ([`Slot::shown_to`]) is answered word for word as a
//! name nobody has. A refusal that lists who there is lists those they
//! are shown and no other. An agent is always shown to itself.
//!
//! [`Agents::find`], [`Agents::slot`] and [`Agents::slots`] hide nobody:
//! they are for what the factory does by itself, and for a door that
//! takes `admin`, where nothing is hidden ([`Agents::somebody_of_all`]).
//!
//! What knows no slot asks the same through what is handed to it:
//! `talk`, whom a word names (`talk::telling::Hides`).
//!
//! **Named in words** (`@name` in a channel, on a page or on a card), an
//! agent is looked up as whoever wrote them ([`Agents::unshown`]): one
//! they are not shown is taken for no name, so nothing is asked, told,
//! brought in or said back. Each listener asks it before it does anything
//! with the names, and leaves out of it only an agent whose name the
//! writer reads there: one in the channel already, or whose message
//! theirs answers; and on a page or a card, one that did something there
//! or was put there by somebody who is shown it (`crate::seenon`).

use std::sync::Arc;

use journal::optional;
use kernel::{Error, Event, Opens, Principal, Result};
use studio::history::Line;
use tokio::sync::OnceCell;

use crate::{Agents, Slot};

/// Hands `studio`'s channels what says whether an agent is kept from
/// somebody, asked of the same rule as [`Slot::shown_to`].
pub(crate) fn install(studio: &studio::Studio) {
    studio.channels.hides_with(Arc::new(|connection, name, opens| {
        let project: Option<Option<String>> =
            optional(
                connection.query_row("SELECT project FROM slots WHERE name = ?1", [name], |row| row.get(0)),
            )?;
        Ok(project.is_some_and(|project| !slotted::slot::shown(project.as_deref(), opens)))
    }));
}

/// What a name nobody has is answered with, and one kept from whoever asks.
pub(crate) fn no_agent(name: &str) -> Error {
    Error::not_found(format!("there is no agent called `{name}`"))
}

pub(crate) fn shown_to(slot: &Slot, who: &Principal) -> bool {
    shown_as(slot, &who.actor(), &who.opens)
}

/// Whether `slot`'s agent is shown to `actor`, who opens `opens`.
pub(crate) fn shown_as(slot: &Slot, actor: &str, opens: &Opens) -> bool {
    slotted::slot::shown(slot.project.as_deref(), opens) || slot.principal().actor() == actor
}

impl Agents {
    /// Those of `names`, said in words by `writer` (an actor), that are agents of `slots` the writer is not shown: to
    /// them each is a name nobody has.
    pub(crate) async fn unshown(&self, slots: &[Slot], names: &[String], writer: &str) -> Vec<String> {
        let named: Vec<&Slot> = slots.iter().filter(|slot| names.contains(&slot.name)).collect();
        if named.is_empty() {
            return Vec::new();
        }
        let opens = self.opens_of(writer).await;
        let hidden = named.into_iter().filter(|slot| !shown_as(slot, writer, &opens));
        hidden.map(|slot| slot.name.clone()).collect()
    }

    /// [`Agents::unshown`] of words said on the record `id`, but for those whose names the writer reads there: each
    /// that did something with it or was rightly put on it (`crate::seenon`), and each of `spoke`, the actors of what
    /// was said there. `history` is that record's, read here once it is needed ([`Agents::lines_of`]) and kept in it
    /// for whoever asks of several of its comments.
    pub(crate) async fn unshown_on(
        &self,
        (id, history): (&str, &OnceCell<Vec<Line>>),
        slots: &[Slot],
        (names, writer): (&[String], &str),
        spoke: &[&str],
    ) -> Vec<String> {
        let mut unshown = self.unshown(slots, names, writer).await;
        if unshown.is_empty() {
            return unshown;
        }
        let lines = history.get_or_init(|| self.lines_of(id)).await;
        for slot in slots {
            if !unshown.contains(&slot.name) {
                continue;
            }
            if spoke.contains(&slot.principal().actor().as_str()) || self.is_on(slot, lines).await {
                unshown.retain(|name| *name != slot.name);
            }
        }
        unshown
    }

    /// The history of the record `id` with all that has happened to it by now, which is waited for: its keeper writes
    /// each line a moment after the event, and an agent given a card just before it was named there was taken for a
    /// name nobody has, with nothing said of it (card 1948). Where the keeper cannot catch up, what is written.
    async fn lines_of(&self, id: &str) -> Vec<Line> {
        let studio = &self.inner.studio;
        match studio.record_history(id).await {
            Ok(lines) => lines,
            Err(_) => studio.collections.history(id).await.unwrap_or_default(),
        }
    }

    /// Who wrote the message `said`, as an actor: whoever said it, or, for one a behaviour's step said, whoever its
    /// instance runs as. What the factory says by itself is the factory's.
    pub(crate) async fn writer_of(&self, said: &Event) -> String {
        let engine = self.inner.engine.get().and_then(runner::Downgraded::upgrade);
        if let (Some(engine), Some(instance)) = (engine, said.data["said_by"]["instance"].as_str())
            && let Ok(instance) = engine.process(instance).await
        {
            return instance.principal.actor();
        }
        match said.data["author_kind"].as_str() {
            Some("user" | "agent") => said.data["author"].as_str().unwrap_or_default().to_string(),
            _ => Principal::system().actor(),
        }
    }

    /// The agents `who` is shown.
    pub async fn slots_for(&self, who: &Principal) -> Result<Vec<Slot>> {
        Ok(self.slots().await?.into_iter().filter(|slot| shown_to(slot, who)).collect())
    }

    /// The agent called `name`, where there is one that `who` is shown.
    pub async fn find_for(&self, name: &str, who: &Principal) -> Result<Option<Slot>> {
        Ok(self.find(name).await?.filter(|slot| shown_to(slot, who)))
    }

    /// [`Agents::find_for`], refused where there is none in the words of
    /// [`Agents::slot`].
    pub async fn slot_for(&self, name: &str, who: &Principal) -> Result<Slot> {
        self.find_for(name, who).await?.ok_or_else(|| no_agent(name))
    }

    /// The agent `said` of the work a door is about to have begun, asked
    /// before anything of it is: refused where it names (by its name or as
    /// `agent:<name>`) none that `who` is shown. What is said empty is
    /// whichever is free, which nothing is asked of here.
    pub async fn may_name(&self, said: &str, who: &Principal) -> Result<()> {
        let said = said.trim();
        if !said.is_empty() {
            self.slot_for(said.strip_prefix("agent:").unwrap_or(said), who).await?;
        }
        Ok(())
    }

    /// Whom `word` names, as a card's assignee is found
    /// (`people::handle::assignee`), among the agents `who` is shown and
    /// the people here.
    pub async fn somebody(&self, word: &str, who: &Principal) -> Result<String> {
        self.among(word, self.slots_for(who).await?).await
    }

    /// [`Agents::somebody`] among every agent there is, for a door that
    /// takes `admin`: whoever holds it manages who opens what, and names
    /// agents of projects they do not open themselves.
    pub async fn somebody_of_all(&self, word: &str, who: &Principal) -> Result<String> {
        who.require("admin")?;
        self.among(word, self.slots().await?).await
    }

    async fn among(&self, word: &str, slots: Vec<Slot>) -> Result<String> {
        let agents: Vec<String> = slots.into_iter().map(|slot| slot.name).collect();
        let accounts = self.inner.studio.identity.accounts().await?;
        studio::handle::assignee(word, &agents, &accounts).map_err(Error::invalid)
    }
}
