//! What a card shows of an agent, asked as whoever reads the card.
//!
//! A card may be given to any name, one of an agent its giver is not shown
//! among them, and is taken without a word (`studio::assigned`). So what
//! the card then says of the name must not tell such an agent from a name
//! nobody has: its Members and its path answer as for the second.
//!
//! Somebody who is shown the agent may rightly put it on a card whose other
//! readers are not: the factory's owner gives a card of one project to an
//! agent of another, and it works there. Those readers see it at work, since
//! the card would otherwise say that nobody is on it: its name, what it does
//! there and what it spent there. Of the agent itself (the program that runs
//! it, its model, the models it could have, what it holds, its project, what
//! its program prints) they are shown nothing.

use std::collections::HashSet;

use deciding::spent;
use kernel::{Principal, Result};
use studio::history::Line;

use crate::found::{shown_as, shown_to};
use crate::{Agents, Slot, TurnInfo};

/// What whoever reads a card is shown of a name on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// All there is: they are shown the agent, or nobody has the name.
    Whole,
    /// That it is on this card and what it does there, and nothing else of it.
    Here,
    /// Nothing: to them it is a name nobody has.
    Nobody,
}

/// The agents somebody is not shown, for what a card says of each of its turns: what each did there, and nothing else
/// of it.
pub(crate) struct HiddenFrom<'a> {
    names: HashSet<String>,
    by: &'a Principal,
}

impl HiddenFrom<'_> {
    pub(crate) fn agent(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// Whether `turn` is one of such an agent's, or of one that was taken away since, by whose its row says it is.
    pub(crate) fn turn(&self, turn: &TurnInfo) -> bool {
        let project = turn.project.as_deref().filter(|project| !project.is_empty());
        self.agent(&turn.slot) || project.is_some_and(|project| !self.by.opens(project))
    }
}

impl Agents {
    /// What `by`, who may read `card`, is shown of the agent `name` there. One they are not shown is there for them
    /// where it had a turn on the card or did anything with it, or where somebody who is shown it put it there, as
    /// `lines`, the card's history, says.
    pub async fn seen_on(&self, name: &str, card: &str, lines: &[Line], by: &Principal) -> Result<Seen> {
        let Some(slot) = self.find(name).await?.filter(|slot| !shown_to(slot, by)) else {
            return Ok(Seen::Whole);
        };
        if self.is_on(&slot, lines).await {
            return Ok(Seen::Here);
        }
        let asked = [spent::conversations(card), vec![format!("{}{card}", spent::ANSWERING)]].concat();
        let turns = self.turns_in(&asked, &Principal::system()).await?;
        Ok(if turns.iter().any(|(_, turn)| turn.slot == name) { Seen::Here } else { Seen::Nobody })
    }

    /// Whether `slot`'s agent is on the record whose history is `lines`, for whoever reads it: it did something there, or
    /// was put there by somebody who is shown it.
    pub(crate) async fn is_on(&self, slot: &Slot, lines: &[Line]) -> bool {
        let actor = slot.principal().actor();
        for (_, putter) in studio::done::there(lines).into_iter().filter(|(one, _)| *one == actor) {
            let Some(putter) = putter else { return true };
            if shown_as(slot, &putter, &self.opens_of(&putter).await) {
                return true;
            }
        }
        false
    }

    /// The agents `by` is not shown.
    pub(crate) async fn hidden_from<'a>(&self, by: &'a Principal) -> Result<HiddenFrom<'a>> {
        // Whoever opens everything is shown them all, and nothing is read for it.
        let slots = if by.opens.every() { Vec::new() } else { self.slots().await? };
        let hidden = slots.into_iter().filter(|slot| !shown_to(slot, by));
        Ok(HiddenFrom { names: hidden.map(|slot| slot.name).collect(), by })
    }
}
