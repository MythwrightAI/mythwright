//! What an agent has in hand and what waits for it, as it is handed out (`Hand`, `Held`).

use serde::Serialize;

use crate::TurnInfo;

/// A turn not over, as it is handed out: where it was asked and what
/// it answers, and when it was asked and begun.
#[derive(Clone, Debug, Serialize)]
pub struct Held {
    pub turn: String,
    pub kind: String,
    pub channel: Option<String>,
    pub thread: String,
    pub reply_to: Option<String>,
    /// The card its conversation is about, where it is about one.
    pub card: Option<String>,
    pub created: i64,
    pub started: Option<i64>,
}

/// What an agent has in hand, and what waits for it in the order it is taken.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Hand {
    pub working: Option<Held>,
    pub waiting: Vec<Held>,
}

impl Held {
    /// `turn` as it is handed out, on `card`: which card a conversation is
    /// about is the agents' rule to say (`agents::holding::card_in`).
    pub fn of(turn: &TurnInfo, card: Option<&str>) -> Held {
        Held {
            turn: turn.id.clone(),
            kind: turn.kind.clone(),
            channel: turn.channel.clone(),
            thread: turn.thread.clone(),
            reply_to: turn.reply_to.clone(),
            card: card.map(str::to_string),
            created: turn.created,
            started: turn.started,
        }
    }
}
