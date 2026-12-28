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

use std::sync::Arc;

use journal::optional;
use kernel::{Error, Principal, Result};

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

fn shown_to(slot: &Slot, who: &Principal) -> bool {
    slot.shown_to(who) || slot.principal().actor() == who.actor()
}

impl Agents {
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
