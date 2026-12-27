//! The role lost a worker. Look only at this stage's cards, and take
//! each decision in the same card turn as its grant. A departing agent
//! may still have a round finishing, even after its own turn is over.
use super::*;

pub(super) fn look(steps: &mut Steps) -> Option<()> {
    let project = steps.text("project");
    let column = row(steps, "column");
    let cards = steps.step("doing", "board.list", json!({"project": project, "status": "doing"}))?;
    let Some(items) = cards.at("/items").as_array() else { return Some(()) };
    let slot = heard(steps, "/data/slot").as_str().map(|name| format!("agent:{name}"));
    for (nth, item) in items.iter().enumerate() {
        if item["more"]["taken"] != column || slot.as_ref().is_some_and(|who| item["assignee"] != *who) {
            continue;
        }
        let again = &item["more"]["again"];
        if again[0] != "released" {
            if deciding::rules::an_agent(item["assignee"].as_str().unwrap_or_default()).is_none() {
                continue;
            }
            let args = json!({"id": item["id"], "role": row(steps,"role")});
            let state = steps.step(&format!("worker-{nth}"), "agent.released", args)?;
            if !state.holds("/released") || state.at("/assignee") != &item["assignee"] {
                continue;
            }
        }
        let said = json!({
            "topic": "stage.resumed", "project": project, "stage": column, "card": item["id"],
            "check": true, "assignee": item["assignee"],
        });
        steps.must(&format!("check-{nth}"), "emit", said)?;
    }
    Some(())
}

/// A new stage also checks a card whose row still says only "heard".
/// A manually stopped agent keeps that card until a person intervenes.
pub(super) fn recover(steps: &mut Steps, card: &Did, id: &str) -> Option<bool> {
    let checking = heard(steps, "/data/check") == true;
    let column = row(steps, "column");
    if card.at("/status") != "doing"
        || card.at("/more/taken") != &column
        || (checking && heard(steps, "/data/assignee") != card.at("/assignee"))
    {
        return Some(true);
    }
    let again = card.at("/more/again");
    let pending = again[0] == "released";
    let assignee = card.text_or("/assignee", "");
    if !pending && deciding::rules::an_agent(&assignee).is_none() {
        return Some(checking);
    }
    let args = json!({"id":id, "role":row(steps,"role")});
    let state = steps.step("worker", "agent.released", args)?;
    if !state.ok {
        // Resuming an interrupted round has never required agents:read.
        return Some(checking || pending);
    }
    if state.at("/assignee") != card.at("/assignee") || state.holds("/stopped") {
        return Some(true);
    }
    if !pending && !state.holds("/released") {
        return Some(checking);
    }
    if pending && !assignee.is_empty() {
        return Some(true);
    }
    let ready = staffed_now(steps) && state.holds("/staffed") && !truthy(&row(steps, "paused"));
    if pending && !ready {
        return Some(true);
    }
    let note = if pending {
        again[1].clone()
    } else {
        let why = if again[0] == "heard" { "" } else { again[1].as_str().unwrap_or_default() };
        json!(format!(
            "The previous worker ({assignee}) is gone. Continue from the changes in this worktree. {why}"
        ))
    };
    let marker = if ready { "resumed" } else { "released" };
    let change = json!({
        "id":id, "assignee":"", "fields":{"again":[marker,note]},
        "was":{"status":"doing","taken":column,"assignee":card.at("/assignee"),"again":again}
    });
    let marked = steps.step("released", "board.update", change)?;
    if !marked.ok || marked.holds("/unchanged") {
        return Some(true);
    }
    let pool = steps.text("pool");
    if !pending && !pool.is_empty() {
        steps.must("returned", "emit", json!({"topic":"pool.released","pool":pool,"as":id}))?;
    }
    if ready {
        steps.must(
            "again",
            "emit",
            json!({"topic":"stage.again","project":steps.text("project"),"stage":column,"card":id}),
        )?;
    }
    Some(true)
}
