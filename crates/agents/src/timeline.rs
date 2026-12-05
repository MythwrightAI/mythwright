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

use deciding::spent::{self, Said};
use deciding::timed::{Line, WORKING, timed};
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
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
        "reached": timed.reached,
        "rounds": rounds,
        "worked": timed.worked,
    })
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
