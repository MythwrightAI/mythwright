//! What stopping an agent does to what waits for it (card 721), as its
//! slot says (`on_stop`) or whoever stops it says for that once:
//!
//! - `fail`, what was always done: each turn waiting is failed, saying
//!   its agent was stopped;
//! - `keep`: each waits where it is, and is taken when the agent is added
//!   back (`Agents::wake`, from `ensured`); its worker takes nothing queued
//!   while it is stopped (`turns::next`), and a daemon started meanwhile
//!   finds them waiting still;
//! - `hand_on`: each goes to another agent of the same role in the same
//!   project that is at work, the one with least in hand first, in a write
//!   that says so (`agent.turn.handed`); one nobody else may take (none
//!   of the role, a kept channel it may not be asked in, an answer that
//!   agent has already) is kept. One an agent of no project was asked in a
//!   project goes only to one that works there too (`crate::placed`).
//!
//! What it has in hand is stopped where it is, whichever is said.

use kernel::queues::OnStop;
use kernel::{Principal, Result};
use rusqlite::params;
use serde_json::json;

use crate::together::{Unbegun, say};
use crate::{Agents, Slot};

/// What became of what waited for an agent as it was stopped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stopped {
    /// What was done with it: `fail`, `keep` or `hand_on`.
    pub queue: &'static str,
    /// How many were failed, kept, and handed on, each with whom.
    pub failed: usize,
    pub kept: usize,
    pub handed: Vec<(String, String)>,
}

impl Agents {
    /// Stops a slot at once, what waits for it going as `how` says, or as
    /// its slot says where nothing is said: what it was doing is stopped
    /// where it was, and its credential is revoked. Its history stays.
    /// One from outside is stopped only by whoever opens its project.
    pub async fn stop_as(&self, name: &str, how: Option<OnStop>, by: &Principal) -> Result<Stopped> {
        self.stopped(name, how, Some(by)).await
    }

    /// The same, asked of `by` where somebody asks it: the factory stops an
    /// agent by itself too, as what brought it up ends or its project is
    /// deleted for good.
    pub(crate) async fn stopped(
        &self,
        name: &str,
        how: Option<OnStop>,
        by: Option<&Principal>,
    ) -> Result<Stopped> {
        let held = self.inner.choosing.lock().await;
        let slot = self.slot(name).await?;
        if let Some(by) = by {
            crate::external::may_change(&slot, by)?;
        }
        let how = how.unwrap_or_else(|| OnStop::kept(&slot.on_stop));
        self.put_out(name).await?;
        let mut stopped = Stopped { queue: how.word(), ..Stopped::default() };
        // Handed on while nothing else is given to anybody.
        if how == OnStop::HandOn {
            stopped.handed = self.hand_on(&slot).await;
        }
        drop(held);
        let why = "its agent was stopped";
        if how == OnStop::Fail {
            let failed = self.call_off_unbegun(Unbegun::Of(name.to_string()), why).await;
            stopped.failed = failed.len();
            for id in failed {
                self.notify(&id);
            }
        } else {
            stopped.kept = self.waiting_for(name).await.len();
        }
        self.stop_at_work(name).await;
        Ok(stopped)
    }

    /// The turns waiting for `slot`, the oldest first, each with what
    /// says who may take it: its kind, the message it answers and the kept
    /// channel it is of.
    async fn waiting_for(&self, slot: &str) -> Vec<(journal::Journal, Waiting)> {
        let lookup = slot.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(
                "SELECT id, kind, reply_to, kept, nullif(project, '') FROM turns WHERE slot = ?1 AND status = 'queued' \
                 ORDER BY rowid",
            )?;
            let rows = statement.query_map([&lookup], |row| {
                let (id, kind, reply_to, kept, project) =
                    (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
                Ok(Waiting { id, kind, reply_to, kept, project })
            })?;
            rows.collect::<rusqlite::Result<Vec<Waiting>>>()
        };
        let held = self.may_hold(slot);
        let found = self.of_each(held.clone(), asked).await.unwrap_or_default();
        held.into_iter()
            .zip(found)
            .flat_map(|(journal, each)| each.into_iter().map(move |one| (journal.clone(), one)))
            .collect()
    }

    /// Each turn waiting for `slot` given to another agent of its role in
    /// its project that is at work, where one may take it: who each went
    /// to. Whoever calls holds `choosing`.
    async fn hand_on(&self, slot: &Slot) -> Vec<(String, String)> {
        let others: Vec<Slot> = match self.slots().await {
            Ok(all) => all
                .into_iter()
                .filter(|other| {
                    other.name != slot.name && other.active && !other.leaving && !other.external()
                })
                .filter(|other| {
                    !slot.role.is_empty() && other.role == slot.role && other.project == slot.project
                })
                .collect(),
            Err(_) => return Vec::new(),
        };
        if others.is_empty() {
            return Vec::new();
        }
        let mut load = self.in_hand(others.iter().map(|other| other.name.as_str())).await.unwrap_or_default();
        let mut handed = Vec::new();
        for (journal, turn) in self.waiting_for(&slot.name).await {
            // Placed in a project, it is worked there, by one that works where it is asked.
            let there =
                |other: &Slot| turn.project.as_deref().is_none_or(|place| self.can_work_in(other, place));
            let mut takers: Vec<&Slot> = others
                .iter()
                .filter(|other| self.may_ask(other, turn.kept.as_deref()).is_ok() && there(other))
                .collect();
            takers.sort_by_key(|other| (load.get(&other.name).copied().unwrap_or(0), other.name.clone()));
            for taker in takers {
                if self.handed_to(&journal, &turn, &slot.name, &taker.name).await {
                    *load.entry(taker.name.clone()).or_default() += 1;
                    self.queued_in(&taker.name, &turn.id, &journal);
                    self.wake(&taker.name);
                    handed.push((turn.id.clone(), taker.name.clone()));
                    break;
                }
            }
        }
        handed
    }

    /// One turn written as `to`'s and said to be, in one write: whether it
    /// was. One `to` answers already (the same message) stays where it was.
    async fn handed_to(&self, journal: &journal::Journal, turn: &Waiting, from: &str, to: &str) -> bool {
        let (id, kind, reply_to, kept) =
            (turn.id.clone(), turn.kind.clone(), turn.reply_to.clone(), turn.kept.clone());
        let (from, to) = (from.to_string(), to.to_string());
        let wrote = journal.write(move |writing| {
            if kind == "message" {
                let answers: i64 = writing.transaction().query_row(
                    "SELECT count(*) FROM turns WHERE slot = ?1 AND reply_to = ?2 AND kind = 'message'",
                    params![to, reply_to],
                    |row| row.get(0),
                )?;
                if answers > 0 {
                    return Ok(false);
                }
            }
            let moved = writing
                .transaction()
                .execute("UPDATE turns SET slot = ?2 WHERE id = ?1 AND status = 'queued'", params![id, to])?;
            if moved == 1 {
                let mut data = json!({ "slot": to, "turn": id, "from": from, "kind": kind });
                // What it answers, for whatever marked it as taken by the agent it was handed from (card 1204).
                if let Some(asked) = &reply_to {
                    data["reply_to"] = json!(asked);
                }
                say(writing, (&id, &to, kept.as_deref()), "agent.turn.handed", data)?;
            }
            Ok(moved == 1)
        });
        // One that could not be written stays where it was, as one nobody may take does.
        wrote.await.is_ok_and(|(moved, _)| moved)
    }
}

/// A turn waiting, as handing it on reads it.
struct Waiting {
    id: String,
    kind: String,
    reply_to: Option<String>,
    kept: Option<String>,
    /// The project it was asked in, where it says one.
    project: Option<String>,
}
