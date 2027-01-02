//! One turn called off, its agent and what waits for it kept (card 715), by whoever may stop the agent (which the door
//! says) or whoever asked it in a channel, and nobody else. Of an agent not shown to them there is none, nor is there
//! one asked in a project they do not open or a channel they do not read (`crate::kept::opened`). One in hand
//! is said to be called off, by whom, in the write that puts that on its row while it is in hand; then its program
//! is stopped as stopping its agent stops it, and it ends as any turn called off ends, the next for its agent begun.
//! A daemon stopped in between finds its row saying why it ended, and so ends it without its program (`turns::run`).

use kernel::{Error, Principal, Result};
use rusqlite::params;
use serde_json::json;

use crate::kept::Leave;
use crate::together::{Unbegun, say};
use crate::{Agents, Reply, TurnInfo};

impl Agents {
    /// A stopped project cannot hear the removal until Start. End its queued
    /// work now, even if the card is given back before then.
    pub async fn card_removed(&self, card: &str) {
        let system = Principal::system();
        let name = format!("removal of card `{card}`");
        let Ok(turns) = self.on_cards(&system).await else { return };
        for held in turns.into_iter().filter(|held| held.card == card) {
            let _ = self.call_off(&held.turn, &system, &name, true).await;
        }
    }

    /// Calls off the turn `id` for `who`, called `name`, who `may_stop` its agent or asked it: one in hand is stopped
    /// where it is, one waiting ended there.
    pub async fn call_off(&self, id: &str, who: &Principal, name: &str, may_stop: bool) -> Result<TurnInfo> {
        let turn = self.turn(id).await?;
        // Asked before anything is said of it: of one that is not there for them, not even that it has ended.
        let agent = self.find(&turn.slot).await?.filter(|slot| slot.shown_to(who));
        if agent.is_none() || !self.there_for(&turn, agent.as_ref(), who, &mut Leave::new()).await {
            return Err(Error::not_found(format!("there is no turn `{id}`")));
        }
        if !may_stop && !self.asked_by(&turn, who).await {
            return Err(Error::denied(format!(
                "a turn is called off by whoever asked it, or by whoever may stop {} (`agents:write`), and you are \
                 neither",
                turn.slot
            )));
        }
        let why = format!("{name} called it off");
        let called = match turn.status.as_str() {
            "queued" => !self.call_off_unbegun(Unbegun::Turn(id.to_string()), &why).await.is_empty(),
            "running" => self.calling_off(&turn, &who.actor(), &why).await,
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

    /// Whether `who` asked `turn`: wrote the message in a channel it answers, which they still read.
    async fn asked_by(&self, turn: &TurnInfo, who: &Principal) -> bool {
        let (Some(channel), Some(message)) = (&turn.channel, &turn.reply_to) else { return false };
        let channels = &self.inner.studio.channels;
        let Ok(reader) = channels.may_read(channel, who).await else { return false };
        channels.message(&reader, message).await.is_ok_and(|said| said.author == who.actor())
    }

    /// What a turn called off by somebody ends with: what its row says of that, where it says it.
    pub(crate) async fn as_called_off(&self, id: &str, off: bool, ended: Ended) -> Ended {
        match off && ended.is_err() {
            true => self.turn(id).await.ok().and_then(|now| now.error).map_or(ended, |why| Err(why.into())),
            false => ended,
        }
    }
}

type Ended = std::result::Result<Reply, crate::Failure>;
