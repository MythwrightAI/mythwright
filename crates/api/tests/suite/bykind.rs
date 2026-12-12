//! Who works a card and which stages it goes through, by what it is
//! (cards 1146 and 1145): a rule's `gives_to` gives a card by its kind, by
//! the word it ships as or what the board now calls it, with nothing more
//! said of how; an automation that gives a card by its kind has it worked by
//! that agent; a stage whose row skips a kind passes such a card through its
//! column untouched, said in its history, while any other is the stage's as
//! before; a card that says it skips a stage that merges is merged and
//! passed on, nobody asked to look; and a stage changed to skip what waits
//! in it passes that through. Played with the stand-ins of the fleet's suite.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{card, change, given, rig, row, shop, shop_with};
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

/// Changes a card's fields beyond its own, as its owner does.
async fn set(rig: &Rig, id: &str, fields: Value) {
    let path = format!("/api/board/items/{id}");
    let (status, answer) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": fields }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// Waits for a card to be said to have passed through a stage: what was said.
async fn passed(rig: &Rig, id: &str) -> Value {
    let card = id.to_string();
    rig.event("stage.passed", move |event| event.data["card"] == card.as_str()).await.data.clone()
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

#[tokio::test]
async fn a_stage_that_skips_a_kind_passes_such_a_card_through_untouched_and_plans_any_other() {
    let (rig, _) = rig().await;
    let agents = json!([
        { "title": "architect", "role": "architect", "count": 1, "adapter": "writer" },
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic" },
    ]);
    let stages = json!([
        { "title": "design", "column": "design", "does": "plan", "role": "architect", "pass": "ready", "skip": ["kind:bug"] },
        { "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review", "asks_first": "channel" },
        { "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done" },
    ]);
    let columns = ["draft", "design", "ready", "doing", "review", "done"];
    shop_with(&rig, &columns, json!({ "agents": agents, "stages": stages })).await;
    let bug = row(&rig, "kinds", "Bug").await;
    let task = row(&rig, "kinds", "Task").await;

    let fix = of_kind(&rig, "Fix the till's screen", &bug, json!({})).await;
    move_card(&rig, &fix, "design", None).await;
    let said = passed(&rig, &fix).await;
    assert_eq!(
        (&said["stage"], &said["to"], &said["why"], &said["by"]),
        (&json!("design"), &json!("ready"), &json!("the stage skips cards of kind bug"), &json!("row"))
    );
    history(&rig, &fix, "Shop conductor moved it from design to ready, saying: it passed through Design: the stage skips cards of kind bug").await;
    // Worked from Ready, as any card there is; the architect was never asked.
    moved(&rig, &fix, "review", 0).await;
    assert!(given(&rig, "shop-architect-1").await.is_empty());

    // A card of another kind is the stage's: put to the architect, and kept in Design.
    let paint = of_kind(&rig, "Paint the door", &task, json!({})).await;
    move_card(&rig, &paint, "design", None).await;
    let asked = "shop-architect-1".to_string();
    rig.event("agent.turn.queued", move |event| event.data["slot"] == asked.as_str()).await;
    assert_eq!(card(&rig, &paint).await["status"], "design");

    // The rule says it.
    let rules = rig.read("/api/board/shop/rules").await;
    let design =
        rules["columns"].as_array().unwrap().iter().find(|one| one["column"] == "design").unwrap().clone();
    let says = design["rules"][0]["says"].as_str().unwrap();
    assert!(says.ends_with("Cards of kind bug pass through to Ready."), "{says}");
}

#[tokio::test]
async fn a_card_that_says_it_skips_a_stage_that_merges_is_merged_and_passed_on_with_nobody_asked_to_look() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let id = crate::fleets::add(&rig, "Write the readme", &[]).await;
    set(&rig, &id, json!({ "skips": ["review"] })).await;
    move_card(&rig, &id, "ready", None).await;
    let said = passed(&rig, &id).await;
    assert_eq!(
        (&said["stage"], &said["to"], &said["by"]),
        (&json!("review"), &json!("done"), &json!("card"))
    );
    assert_eq!(said["why"], "the card says it skips Review");
    // Merged by what merges a passed card there, then moved on.
    let key = format!("merge-{id}-");
    let merged = rig
        .event("instance.finished", move |event| {
            event.data["key"].as_str().is_some_and(|one| one.starts_with(&key))
        })
        .await;
    assert_eq!(merged.data["outputs"]["merged"], "merged", "{}", merged.data);
    moved(&rig, &id, "done", 0).await;
    assert!(given(&rig, "shop-reviewer-1").await.is_empty(), "nobody looked");
    // Where it is expected to have gone, as the path lays it out from where it is now: finished.
    let path = rig.read(&format!("/api/board/items/{id}/path")).await;
    assert_eq!(path["status"], "done", "{path}");
}

#[tokio::test]
async fn a_stage_changed_to_skip_what_waits_in_it_passes_that_through_and_leaves_the_rest() {
    let (rig, _) = rig().await;
    let stages = json!([
        { "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review", "asks_first": "channel" },
        { "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done", "merge": false },
    ]);
    shop(&rig, json!({ "reviewers": 0, "stages": stages })).await;
    let docs = rig.send("/api/board/shop/items", json!({ "title": "Fix a typo", "labels": ["docs"] })).await;
    let docs = docs["id"].as_str().unwrap().to_string();
    let other = crate::fleets::add(&rig, "Count the till", &[]).await;
    for id in [&docs, &other] {
        let mark = rig.mark();
        move_card(&rig, id, "review", None).await;
        let card_id = id.to_string();
        rig.event("card.waits", move |event| event.seq > mark && event.data["card"] == card_id.as_str())
            .await;
    }
    // Nothing says which cards it is for: both wait for a person, as ever.
    assert_eq!(card(&rig, &docs).await["status"], "review");

    change(&rig, "stages", "review", json!({ "skip": ["label:docs"] })).await;
    let said = passed(&rig, &docs).await;
    assert_eq!(said["why"], "the stage skips cards labelled docs");
    moved(&rig, &docs, "done", 0).await;
    assert_eq!(card(&rig, &other).await["status"], "review");

    // A card that says it goes through the stage whatever its row says is the stage's.
    let more =
        rig.send("/api/board/shop/items", json!({ "title": "Fix another typo", "labels": ["docs"] })).await;
    let more = more["id"].as_str().unwrap().to_string();
    set(&rig, &more, json!({ "through": ["review"] })).await;
    let mark = rig.mark();
    move_card(&rig, &more, "review", None).await;
    let card_id = more.clone();
    rig.event("card.waits", move |event| event.seq > mark && event.data["card"] == card_id.as_str()).await;
    assert_eq!(card(&rig, &more).await["status"], "review");
}
