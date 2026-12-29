//! What is being done with a card now, as the stage it is in on its
//! Stages tab says it (`now` of `GET /api/board/items/{id}/path`): each
//! agent's turn on it that is not over, waiting in that agent's queue
//! (with how many of the agent's turns are ahead of it) or in hand (since
//! when, and the last thing it reported); and whoever still holds it, with
//! the last thing they said on it, which is all there is to say of
//! somebody outside the factory's turns (an agent the factory does not
//! start, or a person).
//!
//! The last thing a turn reported is the later of two: the last line its
//! program printed as it worked (`agent.output`, a step such as "running
//! the tests" where its package says one), and the last thing its agent
//! said on the card since the turn began. So that the first is there for
//! a page opened after it was printed, each line a turn's program prints
//! is kept as it is said, in a log of the turn's own beside the logs of
//! runs' steps (`turn.<id>`): let go of with them where the factory's
//! owner said how long those are kept, and read whole as the turn's log
//! (`GET /api/board/items/{id}/turns/{turn}/log`), which pressing the
//! stage opens. Nothing else is kept for any of it, and nothing here
//! decides anything: it is read as it is each time it is asked.

use deciding::spent;
use journal::logs::RUNS;
use journal::{LogLine, Logs};
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
use studio::history::Line;

use crate::Agents;
use crate::turns::TurnInfo;

/// The most lines of a turn's log handed at once.
const AT_ONCE: usize = 2000;

/// What a turn's log is called among the logs of runs' steps: let go of
/// with them, by what its file is called (`journal::Logs::let_go_before`).
pub fn log_of(turn: &str) -> String {
    format!("turn.{turn}")
}

/// Leaving Doing ends possession even though the assignment stays for
/// a send-back. A return to Doing or a new assignment puts it in hand again.
fn handed_back(lines: &[Line]) -> bool {
    for line in lines.iter().rev() {
        match line.topic.as_str() {
            "board.item.moved" if line.data["to"] == "doing" => return false,
            "board.item.moved" if line.data["from"] == "doing" => return true,
            "board.item.updated"
                if line.data["changed"]
                    .as_array()
                    .is_some_and(|fields| fields.iter().any(|f| f == "assignee")) =>
            {
                return false;
            }
            _ => {}
        }
    }
    false
}

/// The last thing said on a card by `actor` at or after `since`, from its
/// history: its words and when.
fn said_by(lines: &[Line], actor: &str, since: i64) -> Option<Value> {
    let line = lines.iter().rev().find(|line| {
        line.topic == studio::records::COMMENTED && line.actor.as_deref() == Some(actor) && line.ts >= since
    })?;
    let words = line.data.get("body").and_then(Value::as_str).unwrap_or_default().trim();
    (!words.is_empty()).then(|| json!({ "words": words, "at": line.ts }))
}

/// The later of two things reported, each as `{ words, at }`.
fn later(one: Option<Value>, other: Option<Value>) -> Option<Value> {
    match (one, other) {
        (Some(one), Some(other)) => {
            Some(if other["at"].as_i64() >= one["at"].as_i64() { other } else { one })
        }
        (one, other) => one.or(other),
    }
}

impl Agents {
    /// The logs the runner writes, once it is known.
    fn logs(&self) -> Option<Logs> {
        let engine = self.inner.engine.get().and_then(runner::Downgraded::upgrade)?;
        Some(engine.logs().clone())
    }

    /// What keeps each line the program of the turn `turn` prints, as it
    /// is shown: in the turn's log. Nothing is kept before the runner is
    /// known, and a line that cannot be written is let go, as a step's is.
    pub(crate) fn printing(&self, turn: &str) -> impl Fn(&str) + Send + Sync + 'static {
        let (logs, id, journal) = (self.logs(), log_of(turn), self.inner.journal.clone());
        move |text: &str| {
            if let Some(logs) = &logs {
                logs.append(RUNS, &id, journal.now_ms(), 'o', text);
            }
        }
    }

    /// The last line the program of `turn` printed, with when.
    fn printed_last(&self, turn: &str) -> Option<Value> {
        let line = self.logs()?.tail(RUNS, &log_of(turn), 1).pop()?;
        let words = line.text.trim().lines().last().unwrap_or_default().trim().to_string();
        (!words.is_empty()).then(|| json!({ "words": words, "at": line.ts }))
    }

    /// How many turns of `slot` wait in its queue ahead of the one written `nth`.
    async fn ahead_of(&self, slot: &str, nth: i64) -> Result<i64> {
        let slot = slot.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            connection
                .prepare_cached(
                    "SELECT count(*) FROM turns WHERE slot = ?1 AND status = 'queued' AND coalesce(nth, rowid) < ?2",
                )?
                .query_row(rusqlite::params![slot, nth], |row| row.get::<_, i64>(0))
        };
        Ok(self.of_each(self.every_turns(), asked).await?.into_iter().sum())
    }

    /// The agent's turn that has the card `card` in hand now, where one has
    /// (running: one waiting in its agent's queue is not), with
    /// when it began and what it does there (`works`, `looks`, ...): what
    /// taking the card away is refused for where whoever asks says so
    /// (`mw board remove`, card 1341). Read of every turn, as whoever keeps
    /// the factory: a turn of a channel kept from the asker still has it.
    pub async fn holding_card(&self, card: &str) -> Result<Option<Value>> {
        let turns = self.turns_in(&spent::conversations(card), &Principal::system()).await?;
        let held = turns.iter().find(|(_, turn)| turn.status == "running");
        Ok(held.map(|(thread, turn)| {
            json!({
                "turn": turn.id,
                "slot": turn.slot,
                "does": spent::does(thread, card).map(|does| does.word()),
                "since": turn.started.unwrap_or(turn.created),
            })
        }))
    }

    /// What is being done with the card `card` now: its turns not over,
    /// of `turns` (the card's, as `by` is shown them), in hand first, and
    /// whoever still holds it (`assignee`, an actor), each with the last
    /// thing they reported or said on it, read from `lines`, its history. Of
    /// an agent `by` is not shown, only what it said there (`crate::seenon`).
    pub(crate) async fn now_on(
        &self,
        card: &str,
        turns: &[(String, TurnInfo)],
        lines: &[Line],
        (assignee, by): (&str, &Principal),
    ) -> Result<Value> {
        let hidden = self.hidden_from(by).await?;
        let mut going = Vec::new();
        for (thread, turn) in turns.iter().filter(|(_, turn)| !turn.is_finished()) {
            let waiting = turn.status == "queued";
            let since = if waiting { turn.created } else { turn.started.unwrap_or(turn.created) };
            let ahead = if waiting { self.ahead_of(&turn.slot, turn.nth()).await? } else { 0 };
            // Words of a channel kept from whoever reads are none of theirs.
            let unread = waiting || turn.kept_from || hidden.turn(turn);
            let printed = if unread { None } else { self.printed_last(&turn.id) };
            let said = said_by(lines, &format!("agent:{}", turn.slot), since);
            going.push(json!({
                "turn": turn.id,
                "slot": turn.slot,
                "does": spent::does(thread, card).map(|does| does.word()),
                "waiting": waiting,
                "ahead": ahead,
                "since": since,
                "last": later(printed, said),
            }));
        }
        going.sort_by_key(|one| one["waiting"].as_bool());
        let holder = match assignee.is_empty() || handed_back(lines) {
            true => Value::Null,
            false => {
                let source = kernel::Source::actor(assignee.to_string());
                let who = studio::history::who(&self.inner.studio.identity, &source).await;
                json!({ "actor": assignee, "who": who, "last": said_by(lines, assignee, 0) })
            }
        };
        Ok(json!({ "turns": going, "holder": holder }))
    }

    /// The log of the turn `turn` on the card `card`, from the line after
    /// `after`: what its program printed as it worked, as `by` may read
    /// it. Whoever may read the card reads the logs of its turns, as they
    /// read what the turns cost, but for one of a channel kept to its
    /// members they do not read, and one of an agent they are not shown.
    pub async fn turn_log(&self, card: &str, turn: &str, after: u64, by: &Principal) -> Result<Vec<LogLine>> {
        by.require("board:read")?;
        let studio = &self.inner.studio;
        studio.board.get(card).await?;
        studio.collections.record(card).await?.0.may_read(by)?;
        let turns = self.turns_in(&spent::conversations(card), by).await?;
        let Some((_, found)) = turns.iter().find(|(_, one)| one.id == turn) else {
            return Err(Error::not_found(format!(
                "{card} has no turn `{turn}`: its turns are in its Stages tab"
            )));
        };
        if found.kept_from {
            return Err(Error::denied(format!(
                "the turn `{turn}` is of a channel kept to its members, and what its program printed is theirs to read"
            )));
        }
        if self.hidden_from(by).await?.turn(found) {
            return Err(Error::denied(format!(
                "what the program of `{}` printed is read by whoever opens the project it is of: what it said on \
                 {card} is there",
                found.slot
            )));
        }
        Ok(self.logs().map(|logs| logs.read(RUNS, &log_of(turn), after, AT_ONCE)).unwrap_or_default())
    }
}
