//! Where an agent of no project works (card 870, A3).
//!
//! An agent of a project works in that project whatever it is asked
//! about. One of no project is the factory's, and its slot says where it
//! works (`works`): `own`, its own folder whatever it is asked about, as
//! every agent of no project did before; or `asked`, the project of what
//! each turn is about, its place. Whoever asks reads the place from the
//! row of what is asked about (the run's instance, the card, the channel,
//! the page), never from what a request hands in, and no route takes one.
//! It is written as the turn's `project` in the write that queues it
//! (`crate::apart`), so all that follows a turn's project follows it: the
//! journal it is kept in, the folder held while it works, a move of the
//! project apart, a card's cost.
//!
//! A placed turn is worked as one of that project's own agents' would be:
//! in its folder or a card's worktree, walled to it with what its tables
//! keep private from the agent hidden, told it works there, with the
//! project in its environment. Nothing more is held by it: its scopes are
//! its slot's, it opens what its rows say (decision 0012), it works under
//! none of the place's environments and is handed no measuring key of it.
//! It is placed only in a project it opens, and its turn there is refused
//! once it opens that no longer.

use std::collections::BTreeSet;

use kernel::{Error, Result};

use crate::{Agents, Slot};

/// The word of a slot of no project that works where it is asked.
pub const ASKED: &str = "asked";
/// And of one that works in its own folder whatever it is asked about.
pub const OWN: &str = "own";

/// `said` as where an agent works, or why it is not one.
pub(crate) fn works(said: &str) -> Result<String> {
    match said {
        OWN | ASKED => Ok(said.to_string()),
        other => Err(Error::invalid(format!(
            "`{other}` is not where an agent works: say `own` (its own folder, whatever it is asked about) or \
             `asked` (the project of what it is asked about, where it is of no project)"
        ))),
    }
}

impl Slot {
    /// This slot as it works a turn kept as of `place`: with that as its
    /// project, where it is of none. The turn's row says the place, and
    /// it is worked there whatever the slot says of `works` since.
    pub(crate) fn at(mut self, place: Option<&str>) -> Slot {
        if self.project.is_none()
            && let Some(place) = place.filter(|place| !place.is_empty())
        {
            self.project = Some(place.to_string());
            self.placed = true;
        }
        self
    }
}

impl Agents {
    /// Where `slot` works what is asked about something of `place`: there,
    /// where it is of no project, works where it is asked and opens it;
    /// otherwise where it always works.
    pub(crate) fn placed(&self, slot: Slot, place: Option<&str>) -> Slot {
        let asked = slot.project.is_none() && slot.works == ASKED && !slot.external();
        let place = place.filter(|place| asked && self.opens_place(&slot, place));
        slot.at(place)
    }

    /// Whether `slot` works in `place`'s folder when asked about something
    /// there: as of it, or placed there.
    pub(crate) fn can_work_in(&self, slot: &Slot, place: &str) -> bool {
        slot.project.as_deref() == Some(place) || self.placed(slot.clone(), Some(place)).placed
    }

    /// `slot` as it works a turn whose row says `place`: refused where it
    /// was placed in a project it opens no longer.
    pub(crate) fn as_placed(&self, slot: Slot, place: Option<&str>) -> std::result::Result<Slot, String> {
        let slot = slot.at(place);
        match slot.project.as_deref() {
            // One that is gone (in the Trash) is said so by `workdir`, as for its own agents.
            Some(place) if slot.placed && !self.opens_place(&slot, place) && self.is_there(place) => {
                Err(format!(
                    "`{}` was asked this in `{place}`, which it opens no longer: ask again where it may work",
                    slot.name
                ))
            }
            _ => Ok(slot),
        }
    }

    fn opens_place(&self, slot: &Slot, place: &str) -> bool {
        self.is_there(place) && self.principal_of(slot).opens(place)
    }

    fn is_there(&self, place: &str) -> bool {
        self.inner.studio.projects.dir_of(place).is_some()
    }

    /// The turns placed in `project` of agents of no project that wait or
    /// are at work, by id with whether each is at work.
    pub(crate) async fn placed_in(&self, project: &str) -> Result<Vec<(String, bool)>> {
        let none: BTreeSet<String> = self
            .slots()
            .await?
            .into_iter()
            .filter(|slot| slot.project.is_none())
            .map(|slot| slot.name)
            .collect();
        let place = project.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(
                "SELECT id, slot, status FROM turns WHERE project = ?1 AND status IN ('queued', 'running')",
            )?;
            let rows = statement.query_map([&place], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        };
        let found = self.of_each(self.every_turns(), asked).await?.into_iter().flatten();
        Ok(found
            .filter(|(_, slot, _)| none.contains(slot))
            .map(|(id, _, status)| (id, status == "running"))
            .collect())
    }
}
