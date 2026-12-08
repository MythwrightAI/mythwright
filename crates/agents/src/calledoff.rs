//! One turn called off, its agent and what waits for it kept (card 715); who may is the door's to ask. One in hand
//! is said to be called off, by whom, in the write that puts that on its row while it is in hand; then its program
//! is stopped as stopping its agent stops it, and it ends as any turn called off ends, the next for its agent begun.
//! A daemon stopped in between finds its row saying why it ended, and so ends it without its program (`turns::run`).

use kernel::{Error, Result};
use rusqlite::params;
use serde_json::json;

use crate::together::{Unbegun, say};
use crate::{Agents, Reply, TurnInfo};

impl Agents {
    /// Calls off the turn `id` for `actor`, called `name`: one in hand is stopped where it is, one waiting ended there.
    pub async fn call_off(&self, id: &str, actor: &str, name: &str) -> Result<TurnInfo> {
        let turn = self.turn(id).await?;
        let why = format!("{name} called it off");
        let called = match turn.status.as_str() {
            "queued" => !self.call_off_unbegun(Unbegun::Turn(id.to_string()), &why).await.is_empty(),
            "running" => self.calling_off(&turn, actor, &why).await,
            _ => false,
        };
        if !called {
            let ended =
                format!("{}'s turn `{id}` has ended already, and there is nothing to call off", turn.slot);
            return Err(Error::conflict(ended));
        }
        if let Some(cancel) = self.inner.running.lock().expect("agents lock").get(id) {
            cancel.cancel();
        }
        self.notify(id);
        self.turn(id).await
    }

    /// Writes on a turn in hand why it ends, and says it is called off, in one write: whether it was in hand.
    async fn calling_off(&self, turn: &TurnInfo, actor: &str, why: &str) -> bool {
        let (id, slot, kept, by, why) =
            (turn.id.clone(), turn.slot.clone(), turn.kept.clone(), actor.to_string(), why.to_string());
        let wrote = self.keeps(turn).write(move |writing| {
            let marked = writing.transaction().execute(
                "UPDATE turns SET error = ?2 WHERE id = ?1 AND status = 'running'",
                params![id, why],
            )?;
            if marked == 1 {
                let data = json!({ "slot": slot, "turn": id, "by": by });
                say(writing, (&id, &slot, kept.as_deref()), "agent.turn.called_off", data)?;
            }
            Ok(marked == 1)
        });
        wrote.await.is_ok_and(|(marked, _)| marked)
    }

    /// What a turn called off by somebody ends with: what its row says of that, where it says it.
    pub(crate) async fn as_called_off(&self, id: &str, off: bool, ended: Ended) -> Ended {
        match off && ended.is_err() {
            true => self.turn(id).await.ok().and_then(|now| now.error).map_or(ended, Err),
            false => ended,
        }
    }
}

type Ended = std::result::Result<Reply, String>;
