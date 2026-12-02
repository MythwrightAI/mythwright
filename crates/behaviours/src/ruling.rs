//! What `std/working` does as the rule of the bot's its row is
//! (`deciding::rules`): whether a card is taken from the column now, a
//! person's change of whom a card is given to, and a card a person moved
//! into hand where the rule's cards are moved on by hand. Handlers and
//! steps of the stage's own runs, under the names it hears them by.

use serde_json::json;

use crate::stage::{heard, heard_or, row, row_or, row_text};
use crate::stepped::{Did, Steps, truthy};
use crate::working::{card_said, due_said, staffed_now};

/// Whether the rule the row is takes the card from its column now
/// (`rules.takes`): where it does not, why is said on the card, once while
/// it says the same, at the step `key`.
pub(crate) fn taking(steps: &mut Steps, card: &Did, key: &str) -> Option<bool> {
    let asked = json!({
        "driven": row_text(steps, "driven"),
        "paused": truthy(&row(steps, "paused")),
        "gives": row_text(steps, "gives"),
        "assignee": card.text_or("/assignee", ""),
        "column": row_text(steps, "column"),
    });
    let takes = steps.decided("takes", "rules.takes", asked)?;
    if takes.text_or("/came", "take") == "take" {
        return Some(true);
    }
    let why = takes.text_or("/why", "");
    // Said once while it says the same (`std/cards` words it as what it waits for).
    if !card.text_or("/more/waiting", "").ends_with(&why) {
        let said = json!({
            "topic": "pool.waiting", "pool": steps.text("pool"), "project": steps.text("project"),
            "about": card.at("/id"), "limit": 1, "why": why,
        });
        steps.must(key, "emit", said)?;
    }
    Some(false)
}

/// Somebody gave a card in the column to somebody else, or took it from
/// whom it was given to: it is due again, for the rule to take it or not.
/// What the bot's own steps change is not heard.
pub(crate) fn assigned(steps: &mut Steps) -> Option<()> {
    if !heard(steps, "/data/through").is_null() || !changed_assignee(steps) || !staffed_now(steps) {
        return Some(());
    }
    due_said(steps, "/data/id", json!(""), false)
}

fn changed_assignee(steps: &Steps) -> bool {
    heard(steps, "/data/changed").as_array().is_some_and(|all| all.iter().any(|one| one == "assignee"))
}

/// Somebody gave a card that was taken from here to another agent while
/// its agent was at it: its round is stopped, as one moved away is where
/// the row says so (`moved_away`), and the card is taken up by whom it is
/// given to now as soon as the round has let it go. Given to a person, it
/// is theirs, and is left for them.
pub(crate) fn regiven(steps: &mut Steps) -> Option<()> {
    if !heard(steps, "/data/through").is_null() || !changed_assignee(steps) {
        return Some(());
    }
    if row_or(steps, "moved_away", json!("stop")) == "finish" {
        return Some(());
    }
    let id = card_said(steps, "/data/id");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let in_hand = card.at("/more/again/0") == "heard";
    if !card.ok || card.at("/more/taken") != &row(steps, "column") || !in_hand {
        return Some(());
    }
    let assignee = card.text_or("/assignee", "");
    let again = if deciding::rules::an_agent(&assignee).is_some() {
        // What the agent it is given to now is told, in words a person may change.
        let told =
            steps.must("regiven-told", "text.put", json!({ "parts": [{ "from": "working/regiven.md" }] }))?;
        json!(["given", told.text_or("/text", "")])
    } else if deciding::rules::a_person(&assignee) {
        json!(["left", "it was given to a person while its agent was at it"])
    } else {
        return Some(());
    };
    steps.step("kept", "board.update", json!({ "id": id, "fields": { "again": again } }))?;
    steps.must("stopped", "stop", json!({ "instance": format!("round-{id}"), "missing_ok": true }))?;
    Some(())
}

/// Where the rule's cards are moved on by hand (`driven`), a card somebody
/// moved from the column into hand is the stage's, as one it took: it is
/// given to an agent and worked, told what was said as it was moved. Not
/// while the rule is paused, not one given to a person, and not a round's
/// own taking of it.
pub(crate) fn by_hand(steps: &mut Steps) -> Option<()> {
    let driver = deciding::rules::Driver::of(&row_text(steps, "driven"));
    if !heard(steps, "/data/through").is_null() || driver == deciding::rules::Driver::Bot {
        return Some(());
    }
    if truthy(&row(steps, "paused")) || !staffed_now(steps) {
        return Some(());
    }
    let id = card_said(steps, "/data/id");
    // One given to a person is theirs, wherever they put it.
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if deciding::rules::a_person(&card.text_or("/assignee", "")) {
        return Some(());
    }
    let note = heard_or(steps, "/data/note", json!(""));
    let fields = json!({ "taken": row(steps, "column"), "again": ["hand", note] });
    let kept = steps.step("hand", "board.update", json!({ "id": id, "fields": fields }))?;
    if kept.ok {
        let said = json!({ "topic": "stage.again", "card": id, "project": steps.text("project"), "stage": row(steps, "column") });
        steps.must("again", "emit", said)?;
    }
    Some(())
}
