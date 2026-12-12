//! Who works a card by what it is: a rule's `gives_to` gives a card by its
//! kind, by the word it ships as or what the board now calls it, with
//! nothing more said of how; and an automation that gives a card by its
//! kind has it worked by that agent. Played with the stand-ins of the
//! fleet's suite.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{card, given, rig, row, shop};
use crate::lanes::{history, move_card, moved};

/// Two workers, a reviewer row of nobody, and a rule for Ready that says
/// `more`.
fn two(more: Value) -> Value {
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 2, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic" },
    ]);
    let mut work = json!({
        "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review",
        "asks_first": "channel",
    });
    work.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let review = json!({ "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done" });
    json!({ "agents": agents, "stages": [work, review] })
}

/// A card of `kind` (a row of the board's kinds, by its id) added to Draft: its id.
async fn of_kind(rig: &Rig, title: &str, kind: &str, more: Value) -> String {
    let mut fields = json!({ "kind": kind });
    fields.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
    let added = rig.send("/api/board/shop/items", json!({ "title": title, "fields": fields })).await;
    added["id"].as_str().unwrap_or_else(|| panic!("{added}")).to_string()
}

#[tokio::test]
async fn a_rule_gives_a_card_by_its_kind_as_the_board_now_calls_it_with_nothing_said_of_how() {
    let (rig, _) = rig().await;
    // Only the line: `gives` says nothing, and is `role`, which reads it.
    shop(&rig, two(json!({ "gives_to": ["kind:Defect=shop-worker-2"] }))).await;
    // The kind that ships as Bug, called Defect on this board.
    let bug = row(&rig, "kinds", "Bug").await;
    let path = format!("/api/records/{bug}");
    let renamed = json!({ "fields": { "title": "Defect" } });
    let (status, answer) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(renamed)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");

    let id = of_kind(&rig, "Fix the till's screen", &bug, json!({})).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-2");
    history(&rig, &id, "Shop conductor assigned it to shop-worker-2 · by the rule for Ready").await;
    assert!(given(&rig, "shop-worker-1").await.is_empty());

    // The rule says so, by its kind.
    let rules = rig.read("/api/board/shop/rules").await;
    assert!(
        rules.to_string().contains(
            "gives it to whom its labels and kind say (a Defect to shop-worker-2), else to a worker"
        ),
        "{rules}"
    );
}

#[tokio::test]
async fn a_rule_that_gives_by_labels_gives_a_card_by_the_word_its_kind_ships_as() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({ "gives": "labels", "gives_to": ["kind:bug=shop-worker-2"] }))).await;
    let bug = row(&rig, "kinds", "Bug").await;
    let task = row(&rig, "kinds", "Task").await;
    let fix = of_kind(&rig, "Fix the till's screen", &bug, json!({})).await;
    move_card(&rig, &fix, "ready", None).await;
    moved(&rig, &fix, "review", 0).await;
    assert_eq!(card(&rig, &fix).await["assignee"], "agent:shop-worker-2");
    // A card of another kind is given as the role is.
    let paint = of_kind(&rig, "Paint the door", &task, json!({})).await;
    move_card(&rig, &paint, "ready", None).await;
    moved(&rig, &paint, "review", 0).await;
    assert_eq!(card(&rig, &paint).await["assignee"], "agent:shop-worker-1");
}

#[tokio::test]
async fn an_automation_that_gives_a_card_by_its_kind_has_it_worked_by_that_agent() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({}))).await;
    let bug = row(&rig, "kinds", "Bug").await;
    let when = json!({
        "title": "Bugs to the second worker", "table": "board", "when": "added",
        "if": json!([{ "field": "kind", "is": "any", "value": [bug] }]).to_string(),
        "then": json!([{ "do": "set", "field": "assignee", "to": "agent:shop-worker-2" }]).to_string(),
    });
    rig.send("/api/projects/shop/automations", when).await;

    let mark = rig.mark();
    let id = of_kind(&rig, "Fix the till's screen", &bug, json!({})).await;
    let card_id = id.clone();
    let acted = rig
        .event("automation.acted", move |event| event.seq > mark && event.data["record"] == card_id.as_str())
        .await;
    assert_eq!(acted.data["came"], "", "{}", acted.data);
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-2");
    // The rule gives it to whom it names, and nothing is given again.
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(given(&rig, "shop-worker-2").await.len(), 1);
    assert!(given(&rig, "shop-worker-1").await.is_empty());
}
