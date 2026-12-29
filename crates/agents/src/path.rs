//! A card's path across its board as whoever may read the card is shown
//! it: where it has been, read from its history, and where it is expected
//! to go, from the project's `stages`, who is in each role of its
//! `agents` and the card's own settings (`deciding::path`). What is given
//! of the card's own review policy and where its worker's questions go is
//! tried over what the card holds, so that what a change would do is seen
//! before it is made; nothing is written. Read as it is each time it is
//! asked, and nothing is kept for it. Why the card waits now is its
//! `waits`, a word with who, which and since when, or `null` where it waits
//! for nothing; what that rests on is read in `standing`. Each stay says the agents' turns
//! taken there, as the card's cost lays them out. What `GET
//! /api/board/items/{id}/path`, `mw board path` and a card's Stages tab
//! say.

use std::collections::BTreeMap;

use deciding::path::{Ahead, Facts, ahead, answered, been, tried, waiting};
use deciding::rules::an_agent;
use deciding::spent::{self, Said, Turn};
use kernel::{Error, Principal, Result};
use runner::Engine;
use serde_json::{Map, Value, json};

use crate::Agents;
use crate::released::Keeps;
use crate::seenon::Seen;

/// The table of a board's rules, and the one of who is in each role.
const STAGES: &str = "stages";
const AGENTS: &str = "agents";

impl Agents {
    /// The path of the card `id` as `by` is shown it, with `over` tried over
    /// what it holds of how it is worked.
    pub async fn path(
        &self,
        id: &str,
        over: &Map<String, Value>,
        engine: &Engine,
        by: &Principal,
    ) -> Result<Value> {
        by.require("board:read")?;
        let studio = &self.inner.studio;
        let card = studio.board.get(id).await?;
        let (collection, _) = studio.collections.record(id).await?;
        collection.may_read(by)?;
        let project = card.project.clone();
        let columns = studio.board.columns(&project).await?;
        let rows = self.rows_of(&project, STAGES, by).await?;
        let mut roles: BTreeMap<String, i64> = BTreeMap::new();
        for (_, cells) in self.rows_of(&project, AGENTS, by).await? {
            let title = cells.get("title").and_then(Value::as_str).unwrap_or_default();
            let role = match cells.get("role").and_then(Value::as_str).filter(|role| !role.is_empty()) {
                Some(role) => role.to_string(),
                None => kernel::rows::slug(title),
            };
            let count = cells.get("count").and_then(Value::as_f64).unwrap_or(1.0).max(0.0) as i64;
            *roles.entry(role).or_default() += count;
        }
        let fields = tried(&card.card.data(), over).map_err(Error::invalid)?;
        // A move's line is written a moment after the move: unwaited for, the new column came with the old holder.
        let lines = studio.record_history(id).await?;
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
        let assignee = card.card.assignee.clone().unwrap_or_default();
        let number = |name: &str| card.card.more.get(name).and_then(Value::as_i64).unwrap_or(0);
        let turns = self.turns_in(&spent::conversations(id), by).await?;
        // Given to an agent whoever reads this is not shown, it is given to a name nobody has, but where it is on the
        // card (`crate::seenon`): a card that is worked is never said to have nobody on it.
        let seen = match an_agent(&assignee) {
            Some(name) => self.seen_on(name, id, &lines, by).await?,
            None => Seen::Whole,
        };
        let keeps = if seen == Seen::Nobody { Keeps::Gone } else { self.keeps_card(&assignee).await? };
        let current = if keeps == Keeps::Gone { "" } else { &assignee };
        // A rung of the project's chain looks at a card because it waits, and so ends no wait of its own.
        let at_work =
            turns.iter().any(|(thread, turn)| turn.status == "running" && !thread.starts_with("chain:"));
        let now = self.now_on(id, &turns, &lines, (current, by)).await?;
        let answering = self.turns_in(&[format!("{}{id}", spent::ANSWERING)], by).await?;
        let mut plans = self.card_plans(id, &assignee, &lines, turns.iter().chain(&answering)).await?;
        // A plan says the project of the agent whose it is, which is not said of one they are not shown.
        let hidden = self.hidden_from(by).await?;
        for plan in &mut plans {
            if plan["slot"].as_str().is_some_and(|slot| hidden.agent(slot)) {
                plan["project"] = json!(project);
            }
        }
        let times = crate::timeline::times_of(&columns, &lines, Self::of_card(id, turns.clone()));
        let rounds = spent::rounds(&columns, &said, Self::of_card(id, turns));
        let mut past = been(&columns, &said, &card.card.status, &assignee, &rounds);
        let mut asked = Ahead {
            bot: studio.channels.speaker.name(),
            columns: columns.clone(),
            rows,
            roles,
            card: fields,
            status: card.card.status.clone(),
            left: past.last().is_some_and(|stay| stay.column == card.card.status && stay.went == "left"),
            taken: card.card.more.get("taken").and_then(Value::as_str).unwrap_or_default().to_string(),
            assignee: current.to_string(),
            stopped: keeps == Keeps::Stopped,
            sent: number("rounds"),
            given: card.card.given as i64,
            kinds: crate::assign::kinds_of(self, &card.card.more).await,
            facts: Facts::default(),
        };
        asked.facts = self.facts(&card, &asked, at_work, engine, by).await?;
        // The turns agents took answering what was said on it, each with the stay it was asked in.
        answered(&mut past, &Self::of_card(id, answering));
        Ok(json!({
            "card": id,
            "project": project,
            "columns": columns,
            "status": card.card.status,
            "past": past,
            "plans":plans,
            "expected": ahead(&asked),
            "waits": waiting(&asked).map(|waits| waits.value()),
            "tried": over,
            "now": now,
            "times": times,
        }))
    }

    /// The turns agents took on the card `id`, by the conversations an agent
    /// holds about it and what is said on it, as `by` may be told them: its cost's.
    pub async fn card_turns(&self, id: &str, by: &Principal) -> Result<Vec<Turn>> {
        let asked = [spent::conversations(id), vec![format!("{}{id}", spent::ANSWERING)]].concat();
        Ok(Self::of_card(id, self.turns_in(&asked, by).await?))
    }

    /// The turns of the card `id`, as its cost and its path lay them out.
    pub(crate) fn of_card(id: &str, turns: Vec<(String, crate::turns::TurnInfo)>) -> Vec<Turn> {
        turns
            .into_iter()
            .filter_map(|(thread, turn)| {
                let (does, way) = (spent::does(&thread, id)?, spent::way(&thread, id));
                let took = turn.started.zip(turn.finished).map(|(began, ended)| ended - began);
                let (nth, begun) =
                    (turn.nth(), spent::begun_by(turn.asking.as_deref(), turn.asked_by.as_deref()));
                Some(Turn {
                    id: turn.id,
                    model: turn.labels.get("model").cloned(),
                    agent: turn.slot,
                    does,
                    status: turn.status,
                    chose: turn.decision,
                    sent: turn.input_tokens,
                    wrote: turn.output_tokens,
                    cost_usd: turn.cost_usd,
                    cost_said: turn.cost_said,
                    asked: turn.created,
                    nth,
                    begun,
                    took_ms: took,
                    kept_from: turn.kept_from,
                    way,
                    helpers: turn.helpers.len(),
                    helper_tokens: turn.helpers.iter().filter_map(|helper| helper.tokens).sum(),
                })
            })
            .collect()
    }

    /// The rows of one of `project`'s tables, each its id and cells, where
    /// the project has it and `by` may read it; none where it has not.
    async fn rows_of(
        &self,
        project: &str,
        table: &str,
        by: &Principal,
    ) -> Result<Vec<(String, Map<String, Value>)>> {
        let studio = &self.inner.studio;
        Ok(match studio.collections.get(project, table).await {
            Ok(kept) if kept.may_read(by).is_ok() => {
                studio.collections.records(&kept).await?.into_iter().map(|row| (row.id, row.data)).collect()
            }
            _ => Vec::new(),
        })
    }
}
