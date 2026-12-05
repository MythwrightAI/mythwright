//! What one card cost, by round and answering what is said on it, for
//! whoever may read the card.
//!
//! Laid out once here (`agents::spent`, a function of plain values with
//! its cases) for the command line and the client to write down, as a
//! comparison is. What it is read from is kept already and is asked by
//! keys: the card, its board's columns, its history, and its turns by
//! the conversations an agent holds about it. Nothing is kept for it.
//! It came out of the daemon (`api`), which asks it for its route, when
//! that crate was at its ceiling.

use agents::Agents;
use agents::spent::{self, Said};
use kernel::{Principal, Result};
use serde_json::Value;
use studio::Studio;

/// What the card `id` cost, by round and answering, as `who` may be told it: whoever
/// may read the board, and the card's table where it is kept private.
/// A turn of a channel kept to its members that `who` does not read is
/// laid out with its figures, and without what it chose.
pub async fn of(studio: &Studio, agents: &Agents, id: &str, who: &Principal) -> Result<Value> {
    who.require("board:read")?;
    let card = studio.board.get(id).await?;
    let (collection, _) = studio.collections.record(id).await?;
    collection.may_read(who)?;
    let columns = studio.board.columns(&card.project).await?;
    let said: Vec<Said> = studio
        .collections
        .history(id)
        .await?
        .into_iter()
        .map(|line| Said {
            seq: line.seq,
            topic: line.topic,
            ts: line.ts,
            who: line.who,
            said: line.said,
            data: line.data,
        })
        .collect();
    let turns = agents.card_turns(id, who).await?;
    Ok(spent::laid(id, &spent::rounds(&columns, &said, turns.clone()), &turns))
}
