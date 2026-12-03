//! What a card's own Members say of an agent there (`kernel::members`),
//! where its turns are on that card: which model they run on, whether it
//! has had as much there as it may, and whether it follows what is said.
//!
//! Read from the card as it is when each turn is queued or begun, so a
//! setting changed takes from the next turn on, and nothing is kept for it.
//! Words of stopping said to one its Members set to follow set it not to
//! follow there ([`Agents::stopped_on`]). What an agent set to read and
//! comment only may not do to the card is
//! refused by the board itself (`studio::board`), and what it is told it
//! may do is `carded`'s.

use kernel::members::{self, Member};
use kernel::{Principal, Result};

use crate::Agents;
use crate::holding::card_in;

impl Agents {
    /// Who a card says is on it, and what each is to do there: nobody,
    /// where it is no card.
    pub async fn members_of(&self, card: &str) -> Vec<Member> {
        match self.inner.studio.board.get(card).await {
            Ok(item) => members::read(&item.card.members),
            Err(_) => Vec::new(),
        }
    }

    /// What `slot` is on the card a turn of `thread` is on, where it is
    /// on one and the card says anything of it.
    async fn member_on(&self, slot: &str, thread: &str) -> Option<(String, Member)> {
        let card = card_in(thread)?.to_string();
        let all = self.members_of(&card).await;
        let member = members::of(&all, &format!("agent:{slot}")).cloned()?;
        Some((card, member))
    }

    /// The model `slot`'s turn of `thread` runs on, where the card it is on
    /// says one for it.
    pub(crate) async fn model_on(&self, slot: &str, thread: &str) -> Option<String> {
        self.member_on(slot, thread).await?.1.model
    }

    /// How many turns `slot` has had on `card` and what they cost: every
    /// one it was asked there, in any of the card's conversations, but one
    /// called off before it began.
    pub async fn spent_on(&self, slot: &str, card: &str) -> Result<(u64, f64)> {
        let mut conversations = deciding::spent::conversations(card);
        conversations.push(format!("{}{card}", crate::carded::THREAD));
        let turns = self.turns_in(&conversations, &Principal::system()).await?;
        let (mut count, mut cost) = (0, 0.0);
        for (_, turn) in turns.iter().filter(|(_, turn)| turn.slot == slot) {
            if turn.status == "failed" && turn.started.is_none() {
                continue;
            }
            count += 1;
            cost += turn.cost_usd;
        }
        Ok((count, cost))
    }

    /// Why `slot` is asked nothing more on the card a turn of `thread`
    /// would be on, where it has had as much there as its Members allow:
    /// the card, and the sentence.
    pub(crate) async fn stops_on(&self, slot: &str, thread: &str) -> Option<(String, String)> {
        let (card, member) = self.member_on(slot, thread).await?;
        if member.turns.is_none() && member.cost.is_none() {
            return None;
        }
        let (turns, cost) = self.spent_on(slot, &card).await.ok()?;
        let why = members::spent(Some(&member), turns, cost)?;
        Some((card, why))
    }

    /// Says on `card`, as the factory, that an agent stops there, once for
    /// the same words: said again only where something changed what it says.
    pub(crate) async fn say_stopped(&self, card: &str, why: &str) {
        let Ok(item) = self.inner.studio.board.get(card).await else { return };
        let system = Principal::system();
        let said = self.comments(card, &item.project, u64::MAX).await;
        if said.iter().any(|one| one.by == system.actor() && (one.removed || one.body.trim() == why.trim())) {
            return;
        }
        let _ = self.inner.studio.records.reply(card, why, None, &system, None).await;
    }

    /// Words of stopping said on `card` by `by` to `stopped`: each its
    /// Members set to follow, by its own say or its role, is set there not
    /// to follow, as whoever said the words where they may change the card
    /// and else as the factory, which its history says. Nobody is stopped
    /// from stopping an agent by words.
    pub(crate) async fn stopped_on(&self, card: &str, by: &str, stopped: &[String], on: &[Member]) {
        let held = self.inner.studio.identity.holder(by).await.ok().flatten();
        let as_whom = match held {
            Some(held) if held.can("board:write") => held,
            _ => Principal::system(),
        };
        for name in stopped {
            let actor = format!("agent:{name}");
            if !members::follows(members::of(on, &actor), false).0 {
                continue;
            }
            let change = studio::Membered {
                actor,
                name: name.clone(),
                set: serde_json::Map::from_iter([("follows".to_string(), serde_json::Value::Bool(false))]),
                taken: false,
            };
            if self.inner.studio.board.set_members(card, change.clone(), &as_whom).await.is_err() {
                let _ = self.inner.studio.board.set_members(card, change, &Principal::system()).await;
            }
        }
    }
}
