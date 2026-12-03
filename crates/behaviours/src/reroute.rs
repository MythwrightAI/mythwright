//! `std/reroute`: the cards a stage already routed, asked its routing
//! rule again because the rule changed (its row's `routes`, or a new
//! version of the router it names), as its row's `reroute` says.
//!
//! - `new` (where nothing is said): nothing is asked again; only cards
//!   routed from now follow the new rule.
//! - `waiting`: each card the stage routed that is not yet in a train is
//!   asked again, and where the rule now says another stage it is sent
//!   there.
//! - `unlanded`: also each in a train still gathering, which is taken out
//!   of it; and each in a train whose gates run is never moved in the
//!   middle of them, but told (`card.routed` with `rule`), so that its own
//!   instance asks the rule again once its train lands, or once its train
//!   is cancelled and it gathers again ([`crate::merge_train`]).
//!
//! The stage starts it as a child of its own, keyed by the change, once
//! for each change it takes in. Which cards are the stage's is what their
//! rows say of how they came where they are: moved from the stage by what
//! it runs (`moved`), or sent on again by this, saying the stage's rule
//! ([`marked`]). Each card is a few steps keyed by it, one after another
//! (the rule asked, where the card is read, `card.routed` said and the
//! move, each one write with its event), so a stop anywhere takes the run
//! up where it was and nothing is asked or moved twice.

use behaviour::{Behaviour, Failed, Meta, View};
use serde_json::{Value, json};

use crate::merging::{self, Asking, cell, column_of};
use crate::plan::{Plan, end, setting, text_at, view_of};

pub const NAME: &str = "std/reroute";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "Asks a stage's routing rule again for the cards it already routed, once the rule changes.";
pub const VERSION: &str = "1";

/// What a card sent on by this says as it is moved: that the rule of the
/// stage of `here` changed. What [`marked`] knows it again by.
pub fn note(to: &str, here: &str) -> String {
    format!("routed to {to}: the rule of {here} changed")
}

/// Whether a move said `said` was one of these, of the stage of `here`.
pub fn marked(said: &str, here: &str) -> bool {
    said.starts_with("routed to ") && said.ends_with(&format!(": the rule of {here} changed"))
}

pub struct Reroute {
    meta: Meta,
}

impl Default for Reroute {
    fn default() -> Reroute {
        let meta = Meta {
            name: NAME.into(),
            version: VERSION.into(),
            description: DESCRIPTION.into(),
            takes: vec![
                setting("project", "text", None, "The project it works in."),
                setting("here", "text", None, "The column of the stage whose routing rule changed."),
            ],
            does: ["record.list", "board.list", "board.get", "board.move", "place.changed", "instance.live"]
                .map(str::to_string)
                .to_vec(),
            ends: vec!["on".into()],
            ..Meta::default()
        };
        Reroute { meta }
    }
}

impl Behaviour for Reroute {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        Ok(next(&view_of(view)?))
    }
}

/// What became of one card asked again.
fn outcome(card: &str, came: &str, to: &str) -> Value {
    json!({ "card": card, "came": came, "to": to })
}

/// What is next for the cards of one change of the rule.
pub fn next(view: &View) -> Value {
    let mut plan = Plan::new(view);
    match all(&mut plan) {
        Some(came) => end("on", json!({ "cards": came })),
        None => plan.answer(),
    }
}

fn all(plan: &mut Plan<'_>) -> Option<Vec<Value>> {
    let (project, here) = (plan.text("project").to_string(), plan.text("here").to_string());
    let read = plan.needed("row", "record.list", json!({ "collection": "stages" }))?;
    let rows: Vec<Value> = read
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|one| one.get("data").cloned().unwrap_or(one.clone()))
        .collect();
    let stage = rows.iter().find(|row| column_of(row) == here).cloned().unwrap_or(Value::Null);
    let mode = match cell(&stage, "reroute") {
        "" => "new",
        said => said,
    }
    .to_string();
    if mode != "waiting" && mode != "unlanded" {
        return Some(Vec::new());
    }
    let fail = cell(&stage, "fail").to_string();
    let columns: Vec<String> = rows.iter().map(column_of).collect();
    let board = plan.needed("board", "board.list", json!({ "project": project }))?;
    let mut cards: Vec<(String, String)> = board
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| (text_at(item, "/id").to_string(), text_at(item, "/status").to_string()))
        .filter(|(_, status)| *status != here && *status != fail && columns.contains(status))
        .collect();
    // One after another in one order, however the board was read.
    cards.sort_by_key(|(card, _)| (card.len(), card.clone()));
    let merging = merging::of_rows(&rows, &here);
    let pass = cell(&stage, "pass").to_string();
    let mut came = Vec::new();
    for (card, _) in cards {
        came.push(one(plan, &merging, (&here, &pass), &card, &mode)?);
    }
    Some(came.into_iter().flatten().collect())
}

/// One card that may be the stage's, asked again where it is: what became
/// of it, or nothing for a card that is not the stage's.
fn one(
    plan: &mut Plan<'_>,
    merging: &merging::Merging,
    (here, pass): (&str, &str),
    card: &str,
    mode: &str,
) -> Option<Option<Value>> {
    let read = plan.tried(&format!("card-{card}"), "board.get", json!({ "id": card }))?;
    let Ok(read) = read.cloned() else { return Some(None) };
    let status = text_at(&read, "/status").to_string();
    let moved: Vec<String> = read
        .get("moved")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|one| one.as_str().map(str::to_string))
        .collect();
    let [from, by, said, _] = moved.as_slice() else { return Some(None) };
    let ours = by == "blueprint" && (from == here || marked(said, here));
    if !ours {
        return Some(None);
    }
    let asking = Asking { here, pass, card: &read, tag: card, tests: false };
    let to = merging::route_with(plan, card, merging, &asking)?.unwrap_or_else(|| pass.to_string());
    if to == status {
        return Some(Some(outcome(card, "there", &to)));
    }
    // Where it is now: in a train of the stage there, and how far; under
    // way in a merge of its own there; or neither.
    let live =
        plan.needed(&format!("live-{card}"), "instance.live", json!({ "key": format!("merge-{card}-") }))?;
    let merges: Vec<String> = live
        .get("instances")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|one| text_at(one, "/blueprint").to_string())
        .collect();
    let train = format!("train-{status}");
    let in_train = merges.iter().any(|one| one.starts_with(crate::merge_train::NAME));
    let (riding, gathering) = match in_train {
        false => (false, false),
        true => {
            let kept = plan.needed(&format!("train-{card}"), "instance.live", json!({ "key": train }))?;
            let kept = kept
                .get("instances")
                .and_then(Value::as_array)
                .and_then(|all| all.iter().find(|one| one["key"] == train.as_str()))
                .and_then(|one| one.get("kept"))
                .cloned()
                .unwrap_or(Value::Null);
            let has = |list: &str| {
                kept.get(list)
                    .and_then(Value::as_array)
                    .is_some_and(|all| all.iter().any(|one| one["card"] == card))
            };
            (has("riding"), has("waiting"))
        }
    };
    // Being merged there by itself, or landed and not yet sent on: it goes
    // as that stage's own rule says, and is not moved under it.
    if !merges.is_empty() && !riding && !gathering {
        return Some(Some(outcome(card, "merging", &to)));
    }
    if (riding || gathering) && mode != "unlanded" {
        return Some(Some(outcome(card, "in a train", &to)));
    }
    let title = merging
        .rows
        .iter()
        .find(|row| column_of(row) == to)
        .map(|row| cell(row, "title").to_string())
        .unwrap_or_else(|| to.clone());
    let routed = json!({
        "topic": "card.routed", "project": plan.text("project"), "card": card,
        "train": if in_train { train } else { String::new() }, "to": to, "stage": title,
        "why": crate::merge_train::RULE_CHANGED, "rule": here,
    });
    plan.needed(&format!("routed-{card}"), "emit", routed)?;
    // Riding a train whose gates run, it is not moved: its own instance
    // asks the rule again once the train lands, or is cancelled.
    if riding {
        return Some(Some(outcome(card, "held", &to)));
    }
    let moved = json!({ "id": card, "to": to, "note": note(&to, here) });
    plan.needed(&format!("moved-{card}"), "board.move", moved)?;
    Some(Some(outcome(card, "moved", &to)))
}
