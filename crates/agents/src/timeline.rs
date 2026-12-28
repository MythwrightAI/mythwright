//! How long a card took, for every card and with no switch to turn on:
//! when it was added and when it came to the board's last column, the time
//! between, how long it was in each column (and in the one it is in, since
//! when), how often it was sent back and came to the last column, how many
//! rounds it was worked in, and who worked it. All of it is what the card's
//! history comes to (`deciding::timed`, a function of its lines with its
//! cases) and its rounds what its turns and history come to
//! (`deciding::spent`): kept from its events as they happen, and read as
//! it is each time it is asked. Nothing more is kept for it.
//!
//! A card's own times are on it, with its path (`times` of `GET
//! /api/board/items/{id}/path`, its Stages tab); the times of every card of
//! a board are a view anybody who reads the board opens (`GET
//! /api/board/{project}/times`, a window of its cards at a time, in the
//! order of their numbers; Card times on the board's Analytics; `mw board times`). It
//! counts and never scores.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use deciding::spent::{self, Said};
use deciding::timed::{Line, WORKING, timed};
use kernel::{Error, Principal, Result};
use runner::Registry;
use serde_json::{Map, Value, json};
use studio::window::{Asked, Reading};

use crate::Agents;
use crate::turns::TurnInfo;

/// The most cards a window of a board's times holds.
pub const MOST: usize = 100;

/// What each card's own row says beside its times: its title, the column it
/// is in and its labels, which a view of the times is filtered by.
const SAID: [&str; 3] = ["title", "status", "labels"];

/// What a card's history and turns come to, on a board whose columns are
/// `columns`: `lines` its history, oldest first, as the journal keeps it.
pub fn times_of(columns: &[String], lines: &[studio::history::Line], turns: Vec<spent::Turn>) -> Value {
    let read: Vec<Line> = lines
        .iter()
        .map(|line| Line {
            topic: line.topic.clone(),
            ts: line.ts,
            actor: line.actor.clone().unwrap_or_default(),
            who: line.who.clone(),
            data: line.data.clone(),
        })
        .collect();
    let said: Vec<Said> = lines
        .iter()
        .map(|line| Said {
            seq: line.seq,
            topic: line.topic.clone(),
            ts: line.ts,
            who: line.who.clone(),
            said: line.said.clone(),
            data: line.data.clone(),
        })
        .collect();
    let Ok(timed) = timed(&read, columns, WORKING) else { return Value::Null };
    if timed.came == "unread" {
        return json!({ "came": "unread" });
    }
    // Where it is now, and since when: the last line that put it anywhere.
    let since = lines
        .iter()
        .rev()
        .find(|line| matches!(line.topic.as_str(), "board.item.moved" | "board.item.created"))
        .map(|line| line.ts);
    let rounds = spent::rounds(columns, &said, turns).len();
    let spent: Vec<Value> =
        timed.spent.iter().map(|(column, ms)| json!({ "column": column, "ms": ms })).collect();
    json!({
        "came": timed.came,
        "whole": timed.whole,
        "added": timed.added,
        "done": (timed.came == "done").then_some(timed.done),
        "spent": spent,
        "since": since,
        "back": timed.back,
        "verdicts": verdicts(columns, lines),
        "reached": timed.reached,
        "rounds": rounds,
        "worked": timed.worked,
    })
}

/// What a move back's note begins with where it was no verdict on the work: put back for something else (a branch
/// behind, a hand-off), which is not counted as a verdict on it.
pub const NOT_A_VERDICT: &str = "Not a verdict:";

/// How often a card was sent back for its work: each move from a column of the board to an earlier one, as
/// `deciding::timed` counts `back`, but one whose note begins [`NOT_A_VERDICT`].
fn verdicts(columns: &[String], lines: &[studio::history::Line]) -> usize {
    let at = |column: &Value| column.as_str().and_then(|column| columns.iter().position(|one| one == column));
    lines
        .iter()
        .filter(|line| line.topic == "board.item.moved")
        .filter(|line| matches!((at(&line.data["from"]), at(&line.data["to"])), (Some(was), Some(now)) if now < was))
        .filter(|line| !line.data["note"].as_str().unwrap_or_default().trim_start().starts_with(NOT_A_VERDICT))
        .count()
}

impl Agents {
    /// The times of a board's cards, a window at a time from `after` (a
    /// window's cursor), as `by` may read them.
    pub async fn board_times(
        &self,
        project: &str,
        after: Option<String>,
        limit: usize,
        by: &Principal,
    ) -> Result<Value> {
        by.require("board:read")?;
        let studio = &self.inner.studio;
        let table = studio.collections.get(project, studio::board::BOARD).await?;
        table.may_read(by)?;
        let columns = studio.board.columns(project).await?;
        if columns.len() < 2 {
            return Err(Error::invalid(format!(
                "how long a card took is read for a board of two columns or more; `{project}`'s has {}",
                columns.len()
            )));
        }
        let asked = Asked {
            reading: after.map_or(Reading::Start, Reading::After),
            limit: limit.clamp(1, MOST),
            fields: Some(SAID.iter().map(|field| field.to_string()).collect()),
            ..Asked::default()
        };
        let window = studio.collections.window(&table, &asked, by).await?;
        let mut cards = Vec::with_capacity(window.rows.len());
        for row in &window.rows {
            let id = row["id"].as_str().unwrap_or_default();
            let lines = studio.collections.history(id).await?;
            let turns: Vec<(String, TurnInfo)> = self.turns_in(&spent::conversations(id), by).await?;
            let mut times = times_of(&columns, &lines, Self::of_card(id, turns));
            if let Some(said) = times.as_object_mut() {
                said.insert("card".into(), json!(id));
                said.insert("number".into(), row["number"].clone());
                said.extend(SAID.iter().map(|field| (field.to_string(), row["data"][*field].clone())));
            }
            cards.push(times);
        }
        Ok(json!({ "project": project, "columns": columns, "cards": cards, "after": window.after }))
    }
}

impl Agents {
    /// What one card came to, as `by` may be told it (card 915): what `board cost` and `board activity --times` say
    /// of it, flat, for a pipeline to keep as a row. What its turns cost and took, how many rounds it was worked in,
    /// how often it was sent back and how often that was a verdict, and how long it was in each column.
    pub async fn measures(&self, id: &str, by: &Principal) -> Result<Value> {
        by.require("board:read")?;
        let studio = &self.inner.studio;
        let card = studio.board.get(id).await?;
        studio.collections.record(id).await?.0.may_read(by)?;
        let columns = studio.board.columns(&card.project).await?;
        // Asked as the card comes to Done, and kept: so its last move is waited for. Where the history cannot catch
        // up, what is written is said, since a card that is done must not have its step fail for this.
        let lines = match studio.record_history(id).await {
            Ok(lines) => lines,
            Err(_) => studio.collections.history(id).await?,
        };
        let said: Vec<Said> = lines
            .iter()
            .map(|line| Said {
                seq: line.seq,
                topic: line.topic.clone(),
                ts: line.ts,
                who: line.who.clone(),
                said: line.said.clone(),
                data: line.data.clone(),
            })
            .collect();
        // Its cost as `board cost` lays it out, and its times as `board activity --times` does, of the same turns.
        let turns = self.card_turns(id, by).await?;
        let cost = spent::laid(id, &spent::rounds(&columns, &said, turns.clone()), &turns);
        let worked = Self::of_card(id, self.turns_in(&spent::conversations(id), by).await?);
        let times = times_of(&columns, &lines, worked);
        let spent = &cost["spent"];
        let mut in_column = Map::new();
        for one in times["spent"].as_array().into_iter().flatten() {
            if let Some(column) = one["column"].as_str() {
                in_column.insert(column.to_string(), one["ms"].clone());
            }
        }
        let whole = match (times["added"].as_i64(), times["done"].as_i64()) {
            (Some(added), Some(done)) => json!(done - added),
            _ => Value::Null,
        };
        Ok(json!({
            "card": id, "project": card.project, "title": card.card.title, "column": card.card.status,
            "cost_usd": spent["cost_usd"], "cost_unsaid": spent["cost_unsaid"], "turns": spent["turns"],
            "sent": spent["sent"], "wrote": spent["wrote"], "work_ms": spent["took_ms"],
            "rounds": times["rounds"], "back": times["back"], "verdicts": times["verdicts"],
            "added": times["added"], "done": times["done"], "whole_ms": whole, "columns": in_column,
            "worked": times["worked"], "helpers": spent["helpers"], "helper_tokens": spent["helper_tokens"],
        }))
    }
}

/// `board.measures`: what one card came to, for a board's behaviour to say as the card is done.
pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    crate::actions::add(
        registry,
        agents,
        ActionSpec::new(
            "board.measures",
            "Read what one card came to: what its turns cost and took, its rounds, how often it was sent back and how \
             often that was a verdict, and how long it was in each column, as `board cost` and `board activity \
             --times` say them.",
        )
        .required("id", T::String, "the card")
        .capability("board:read")
        .output("cost_usd", "what its turns cost, of those that said")
        .output("turns", "how many turns it took")
        .output("work_ms", "how long its agents' programs were at work on it")
        .output("rounds", "how many rounds it was worked in")
        .output("back", "how often it was sent back")
        .output("verdicts", "how often that was a verdict, not a move back whose note begins `Not a verdict:`")
        .output("columns", "how long it was in each column, by the column's name, in milliseconds")
        .output("whole_ms", "from when it was added to when it came to the board's last column")
        .output("helpers", "how many helpers its agents' programs said they started, where their packages say how they tell")
        .output("helper_tokens", "the tokens those helpers took, of those whose programs said")
        .idempotent(),
        |agents, cx, args| async move {
            let id = crate::actions::text(&args, "id").unwrap_or_default();
            Ok(agents.measures(&id, cx.principal()).await?)
        },
    );
}
