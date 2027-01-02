//! What holds a card where it is that neither its board's rules nor its own
//! fields say, read for its path (`deciding::path::Facts`): whether its
//! project's work is stopped and by whom, the cards it is behind, what its
//! column holds it for, and the places of its column.
//!
//! Each is read where it is kept, as it is now, and nothing is kept here: a
//! project whose work goes on again says so with no write to its cards. A
//! card it is behind that whoever asks may not read is counted and never
//! named, as everywhere a card names another board's (`studio::withheld`);
//! one of those that has the places of its column is left out.

use deciding::ahead::AheadCame;
use deciding::path::{Ahead, Facts, Halted, Holder, Places, ToPress};
use deciding::rules::{Ruled, an_agent};
use kernel::cards::Kept;
use kernel::pool::{Abouts, about_of};
use kernel::pressed::Pressed;
use kernel::{ErrorKind, Principal, Result};
use runner::{Engine, ProcessFilter, Stands};
use serde_json::{Value, json};
use studio::Item;

use crate::Agents;

/// The column where cards are in hand while they are worked.
const DOING: &str = "doing";

/// Another card as its path names it, and whether whoever asks may read it.
struct Other {
    card: Item,
    read: bool,
    done: bool,
}

impl Agents {
    /// What holds `card` where `asked` says it is, as `by` may be told it;
    /// `at_work` is whether an agent's turn on it is under way. What the
    /// person it is given to is called is not looked up: a card's own path
    /// adds it (`Agents::path`), and what looks at many cards needs no name.
    pub(crate) async fn facts(
        &self,
        card: &Item,
        asked: &Ahead,
        at_work: bool,
        engine: &Engine,
        by: &Principal,
    ) -> Result<Facts> {
        let halted = engine.hold_of(&card.project).filter(|hold| hold.stands != Stands::GoingOn);
        let mut facts = Facts {
            halted: halted.map(|hold| Halted {
                by: hold.by,
                by_name: hold.by_name,
                since: hold.since,
                until: hold.until,
            }),
            at_work,
            ..Facts::default()
        };
        for id in Kept::of(&asked.status, &asked.card).after {
            match self.other(&id, by).await? {
                Some(other) if other.done => {}
                Some(other) if other.read => facts.after.push(id),
                Some(_) => facts.unread += 1,
                // One that is gone is waited on by nobody.
                None => {}
            }
        }
        for id in self.unmerged(card, asked).await? {
            match self.other(&id, by).await? {
                Some(other) if other.read => facts.unmerged.push(id),
                Some(_) => facts.unread += 1,
                None => {}
            }
        }
        facts.press = self.to_press(card).await?;
        facts.places = self.places(card, asked, engine, by).await?;
        Ok(facts)
    }

    async fn other(&self, id: &str, by: &Principal) -> Result<Option<Other>> {
        let board = &self.inner.studio.board;
        let (theirs, record) = match board.card(id).await {
            Ok(found) => found,
            Err(gone) if gone.kind == ErrorKind::NotFound => return Ok(None),
            Err(other) => return Err(other),
        };
        let read = theirs.may_read_row(id, &record.data, by).is_ok();
        let card = studio::board::item(record);
        let done = board.columns(&card.project).await?.last() == Some(&card.card.status);
        Ok(Some(Other { card, read, done }))
    }

    /// The cards worked from its column before it and not merged, where its
    /// rule takes the next only once they are: what `std/working` asks.
    async fn unmerged(&self, card: &Item, asked: &Ahead) -> Result<Vec<String>> {
        let rule =
            asked.rows.iter().map(|(id, cells)| Ruled::of(id, cells)).find(|rule| {
                rule.column == asked.status && rule.does == "work" && rule.next_after == "merged"
            });
        let Some(rule) = rule else { return Ok(Vec::new()) };
        let items = self.inner.studio.board.list(&card.project).await?;
        let came = deciding::ahead::ahead(&deciding::ahead::Ahead {
            item: card.id.clone(),
            status: asked.status.clone(),
            here: rule.column,
            doing: DOING.into(),
            hands_to: rule.pass,
            done: asked.columns.last().cloned().unwrap_or_default(),
            next_after: rule.next_after,
            items: items
                .iter()
                .map(|one| {
                    let taken = one.card.more.get("taken");
                    json!({ "id": one.id, "status": one.card.status, "more": { "taken": taken } })
                })
                .collect(),
            waiting: String::new(),
        });
        Ok(match came {
            Ok(AheadCame::Behind { ids, .. }) => ids,
            _ => Vec::new(),
        })
    }

    /// What its column holds it for that is not pressed at this coming of it.
    async fn to_press(&self, card: &Item) -> Result<Vec<ToPress>> {
        let board = &self.inner.studio.board;
        let (table, _) = board.card(&card.id).await?;
        let actions = board.actions_of(&table).await?;
        let coming = studio::models::Moved::read(&card.card.moved).map_or(0, |moved| moved.count);
        let pressed = Pressed::read(&card.card.pressed);
        Ok(kernel::pressed::waits(&actions, &card.card.status, &pressed, coming)
            .into_iter()
            .map(|action| ToPress { action: action.name.clone(), title: action.title.clone() })
            .collect())
    }

    /// The places of its column, or in hand of the column it was taken from,
    /// from the pool its cards take turns in (`std/pool`, called after the
    /// project and the column), as it is written: waited for by nothing
    /// that is starting.
    async fn places(&self, card: &Item, asked: &Ahead, engine: &Engine, by: &Principal) -> Result<Places> {
        let column = if asked.status == DOING { &asked.taken } else { &asked.status };
        let filter = ProcessFilter {
            project: Some(card.project.clone()),
            behaviour: Some("std/pool".into()),
            live_only: true,
            limit: 100_000,
            ..Default::default()
        };
        let called = format!("{}/{column}", card.project);
        let pools = engine.processes_written(filter).await?;
        let Some(pool) = pools
            .iter()
            .filter(|pool| pool.params.get("name").and_then(Value::as_str) == Some(called.as_str()))
            .max_by_key(|pool| pool.updated)
        else {
            return Ok(Places::default());
        };
        let abouts = pool.state.get("abouts").cloned();
        let abouts: Abouts = abouts.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default();
        // Whoever asked for a place says which card it is about, or is called after it.
        let cards = |kept: &str| -> Vec<String> {
            let names = pool.state.get(kept).and_then(Value::as_array).into_iter().flatten();
            let about = names.filter_map(Value::as_str).map(|who| about_of(&abouts, who).to_string());
            about.filter(|id| !id.is_empty()).collect()
        };
        let mut held = Vec::new();
        let mut has_one = false;
        for id in cards("held") {
            if id == card.id {
                has_one = true;
                continue;
            }
            if let Some(other) = self.other(&id, by).await?.filter(|other| other.read) {
                let agent = other.card.card.assignee.as_deref().and_then(an_agent).unwrap_or_default().into();
                held.push(Holder { card: id, agent });
            }
        }
        Ok(Places {
            limit: pool.params.get("limit").and_then(Value::as_i64).unwrap_or(0),
            held,
            paused: pool.state.get("paused").and_then(Value::as_str).unwrap_or_default().to_string(),
            queued: !has_one && cards("waiting").contains(&card.id),
        })
    }
}
