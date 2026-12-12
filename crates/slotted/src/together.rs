//! How a turn came out, as its row keeps it (`Answer`), what is said of a turn in the write under way (`say`), and
//! which turns that never began are called off (`Unbegun`).

use journal::{Writing, optional};
use kernel::Source;
use rusqlite::params;
use serde_json::{Value, json};

use crate::TurnInfo;
use extensions::Reply;

/// How a turn came out, as its row keeps it.
pub struct Answer {
    pub reply: Reply,
    pub error: Option<String>,
    /// For work given a choice to end on, and for a consult: what was chosen.
    pub chosen: Option<String>,
    pub finished: i64,
}

impl Answer {
    pub fn status(&self) -> &'static str {
        if self.error.is_none() { "done" } else { "failed" }
    }

    /// Writes it on the row of `turn`, as `status`, where the turn is
    /// still in hand: how many rows that was.
    pub fn keep(
        &self,
        connection: &rusqlite::Connection,
        turn: &str,
        status: &str,
    ) -> rusqlite::Result<usize> {
        connection.execute(
            "UPDATE turns SET status = ?2, reply = ?3, error = ?4, decision = ?5, cost_usd = ?6,
                    input_tokens = ?7, output_tokens = ?8, finished = ?9, refused = ?10, cost_said = ?11,
                    helpers = ?12
             WHERE id = ?1 AND status IN ('running', 'answered')",
            params![
                turn,
                status,
                self.reply.text,
                self.error,
                self.chosen,
                self.reply.cost_usd.unwrap_or(0.0),
                self.reply.input_tokens as i64,
                self.reply.output_tokens as i64,
                self.finished,
                (!self.reply.refused.is_empty()).then(|| json!(self.reply.refused).to_string()),
                i64::from(self.reply.cost_usd.is_some()),
                (!self.reply.helpers.is_empty()).then(|| json!(self.reply.helpers).to_string()),
            ],
        )
    }
}

/// Says `topic` of the turn `id` in the write under way, as its agent,
/// with whose the turn is as its row says it there: nothing of that for
/// one that is nobody's, or whose row is gone. `kept` is the channel
/// kept to its members that the turn is of, where it is of one: what is
/// said of it is then said to that channel's members (`agents::kept`).
pub fn say(
    writing: &mut Writing<'_>,
    (id, slot, kept): (&str, &str, Option<&str>),
    topic: &str,
    mut data: Value,
) -> rusqlite::Result<()> {
    let reads = crate::apart::TURNS.reads();
    let whose: Option<Option<String>> = optional(writing.transaction().query_row(
        &format!("SELECT {reads} FROM turns kept WHERE kept.id = ?1"),
        [id],
        |row| row.get(0),
    ))?;
    if let Some(project) = whose.flatten() {
        data["project"] = json!(project);
    }
    let takes = kept.map(studio::Channels::kept_takes);
    writing.say(topic, Source::actor(format!("agent:{slot}")).taking(takes.as_deref()), data)?;
    Ok(())
}

/// Which turns that never began are called off.
pub enum Unbegun {
    /// This one, if it is still waiting.
    Turn(String),
    /// All that this slot has waiting.
    Of(String),
}

impl Answer {
    /// The same, for the write that keeps it.
    pub fn kept(&self) -> Answer {
        Answer {
            reply: self.reply.clone(),
            error: self.error.clone(),
            chosen: self.chosen.clone(),
            finished: self.finished,
        }
    }

    /// What a turn found answered by a daemon that starts came out as,
    /// read from its row.
    pub fn of(turn: &TurnInfo, now: i64) -> Answer {
        Answer {
            reply: Reply {
                text: turn.reply.clone(),
                cost_usd: turn.cost_said.then_some(turn.cost_usd),
                input_tokens: turn.input_tokens,
                output_tokens: turn.output_tokens,
                refused: turn.refused.clone(),
                helpers: turn.helpers.clone(),
                ..Reply::default()
            },
            error: turn.error.clone(),
            chosen: turn.decision.clone(),
            finished: turn.finished.unwrap_or(now),
        }
    }
}
