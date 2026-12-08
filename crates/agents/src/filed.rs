//! Where a turn is kept, and which turn of all it is.
//!
//! A turn is its project's (`crate::apart`), and is kept in the file of
//! its project's own journal where that journal was made to keep its
//! agents' turns (`journal::keeps::TURNS`), with what is said of it: one
//! write, by that project's thread. A turn of an agent that is no
//! project's, of a project of a factory from before, and of one whose
//! journal was made keeping less, is in the factory's own. So the turns
//! of a factory are in several files, and everything here that reads or
//! writes one asks which:
//!
//! - **a turn in hand** is in the file this daemon queued it in or found
//!   it in, which is that of the project its row says
//!   ([`Agents::keeps`]);
//! - **a turn by its id** is looked for where this daemon queued or found
//!   it, and otherwise in each file ([`Agents::keeping`]): an id is a
//!   name, and says nothing of where its turn is;
//! - **an agent's turns** are in the files known to hold one of its
//!   ([`Agents::may_hold`]): the one its project's journal keeps, and
//!   whichever kept them when it was another project's, or nobody's;
//! - **a conversation's turns** may be anybody's, and are asked of every
//!   file ([`Agents::every_turns`]).
//!
//! **Which turn of all it is** ([`NTH`]) is what puts turns of different
//! files in order: where a row comes in its file says nothing of a row
//! in another, and neither does when it was written, to the millisecond.
//! Every turn is given a number as it is queued, from one count for the
//! whole factory ([`Filed::next`]), in the write that queues it and on
//! the thread that writes its file: so within a file the numbers go as
//! the rows do, and the newest row of a file is its highest number,
//! which the index finds without reading a turn. The count only goes up.
//! It is not kept anywhere but in the turns: a start reads the highest
//! number each file holds and goes on above them all, which is also
//! what a factory started from a copy does, so no number a turn has is
//! given again. A number given to a turn that was never kept (its write
//! failed, or the daemon went) may be: no turn has it. A turn from
//! before says no number and is ordered by where it came in the
//! factory's file, which is the one file such turns are in, below any
//! number given since. Nothing counts turns by it.
//!
//! The journal's own giver of numbers is not asked for it. An event's
//! number is drawn a run at a time by each journal, so of two events of
//! two journals the later may have the lesser: it says no other event
//! has it, and nothing of order across files, which is all this number
//! is for.

use journal::{Journal, keeps};
use kernel::Result;
use rusqlite::Connection;

use crate::{Agents, TurnInfo};

pub(crate) use slotted::filed::{Filed, Given, NTH, read};
use slotted::filed::{every, held, own};

impl Agents {
    /// The journal whose file keeps the turns of an agent of `project`:
    /// the project's own where it was made to keep them, and the
    /// factory's otherwise, and for an agent that is nobody's.
    pub(crate) fn turns_of(&self, project: Option<&str>) -> Journal {
        self.inner.journal.kept_at(project.filter(|project| !project.is_empty()), keeps::TURNS)
    }

    /// The journal that keeps `turn`: the one this daemon queued it in
    /// or found it in, while it is in hand, and otherwise its
    /// project's, as its row says.
    pub(crate) fn keeps(&self, turn: &TurnInfo) -> Journal {
        let known = self.inner.filed.at.lock().expect("agents lock").get(&turn.id).cloned();
        known.unwrap_or_else(|| self.turns_of(turn.project.as_deref()))
    }

    /// Notes that the turn `id`, in hand, was found in `journal`.
    pub(crate) fn found_in(&self, id: &str, journal: &Journal) {
        self.inner.filed.at.lock().expect("agents lock").insert(id.to_string(), journal.clone());
    }

    /// Every journal that keeps turns, the factory's own first.
    pub fn every_turns(&self) -> Vec<Journal> {
        every(&self.inner.journal)
    }

    /// The journals that may hold a turn of `slot`: those known to hold
    /// one, and every one for an agent nothing is known of.
    pub(crate) fn may_hold(&self, slot: &str) -> Vec<Journal> {
        let known = self.inner.filed.held.lock().expect("agents lock").get(slot).cloned();
        known.unwrap_or_else(|| self.every_turns())
    }

    /// Notes that the turn `id` of `slot` was queued in `journal`.
    pub(crate) fn queued_in(&self, slot: &str, id: &str, journal: &Journal) {
        self.inner.filed.holds(slot, journal);
        self.inner.filed.at.lock().expect("agents lock").insert(id.to_string(), journal.clone());
    }

    /// Forgets where a turn that has ended was kept: it is found again
    /// by asking.
    pub(crate) fn ended_in(&self, id: &str) {
        self.inner.filed.at.lock().expect("agents lock").remove(id);
    }

    /// The journals to look for the turn `id` in: the one this daemon
    /// queued or found it in, or every one.
    pub(crate) fn may_keep(&self, id: &str) -> Vec<Journal> {
        let known = self.inner.filed.at.lock().expect("agents lock").get(id).cloned();
        known.map_or_else(
            || {
                let every = self.every_turns();
                let more = every.len().saturating_sub(1) as f64;
                self.inner.journal.measure(TURN_LOOKED_UP, &[], more, true);
                every
            },
            |journal| vec![journal],
        )
    }

    /// Asks each of `journals` the same thing, and gives what each
    /// answered, in their order.
    pub(crate) async fn of_each<T, F>(&self, journals: Vec<Journal>, ask: F) -> Result<Vec<T>>
    where
        T: Send + 'static,
        F: Fn(&mut Connection) -> rusqlite::Result<T> + Clone + Send + 'static,
    {
        let mut answers = Vec::with_capacity(journals.len());
        for journal in journals {
            answers.push(journal.db().call(ask.clone()).await?);
        }
        Ok(answers)
    }

    /// Counts again what each agent was given, from the turns there are
    /// in every file: where turns were taken away. The count their
    /// numbers are given from is left where it is.
    pub(crate) async fn count_given(&self) -> Result<()> {
        let mut given = Given::new();
        for (_, _, counted) in self.of_each(self.every_turns(), held).await? {
            for (slot, count, nth) in counted {
                let (all, last) = given.entry(slot).or_insert((0, 0));
                (*all, *last) = (*all + count, (*last).max(nth));
            }
        }
        own(&self.inner.journal, &self.every_turns(), &mut given).await?;
        *self.inner.given.lock().expect("agents lock") = given;
        Ok(())
    }
}

/// What each asking for a turn by its id is measured as that is not
/// known to be in hand and so goes to every file that keeps turns, by how
/// many files more than one it asks (`_count`): a turn is forgotten from
/// where it was kept as it ends, so whether one is asked of every file
/// goes by whether it had ended in that moment, and what one piece of
/// work cost the factory is read without them (`costed.rs` in the API
/// suite).
pub const TURN_LOOKED_UP: &str = "agent.turn_looked_up_count";

/// What each reading of a turn is measured as by whoever waits for it to
/// end: it is read as the wait begins and again each time whoever waits
/// is woken by something said of it, and whether a turn is waited for at
/// all (a council's seat that has ended as the council first looks is
/// not), and how many times it is read before it has ended, go by how
/// the work about it fell (`costed.rs` in the API suite).
pub const TURN_WAITED: &str = "agent.turn_waited_count";
