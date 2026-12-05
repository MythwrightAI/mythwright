//! Cards already routed when the routing rule of the stage that routed
//! them changes, as its row's `reroute` says: only cards routed from now
//! (`new`), also those not yet in a train (`waiting`), also those in trains
//! still gathering (`unlanded`); one in a train whose gates run asked again
//! once it lands, or once its train is cancelled (`board train cancel`).

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::card;
use crate::merging::{cards, chain, go, said_of, stage, work};

/// Cancels the train of the stage `stage` in `shop`, saying why.
async fn cancel(rig: &Rig, stage: &str, why: &str) -> (reqwest::StatusCode, Value) {
    let path = format!("/api/board/shop/trains/{stage}/cancel");
    rig.call(reqwest::Method::POST, &path, Some(&rig.token), Some(json!({ "why": why }))).await
}

/// The gates `gate` holds until it is let go, as a train's gates.
pub(crate) fn held_gates(gate: &std::path::Path) -> String {
    format!("'{}' held '{}' gates", crate::STANDIN, gate.display())
}

#[tokio::test]
async fn a_train_cancelled_while_its_gates_run_cuts_them_off_and_its_cards_go_back_to_gathering_and_land_in_the_next()
 {
    let (rig, at) = crate::merging::rig().await;
    let gate = at.join("hold-gates");
    crate::hold(&gate);
    let cells = json!({ "merges": "std/merge-train", "size": 2, "wait": "1h", "gates": held_gates(&gate) });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    // Nothing gates yet: nothing is cancelled, and it says why.
    let (status, refused) = cancel(&rig, "review", "").await;
    assert_eq!(status, reqwest::StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("has no gates running"), "{refused}");

    let ids = cards(&rig, &["One", "Two"]).await;
    rig.event("step.started", |event| event.data["target"] == "shell").await;
    let (status, cancelled) = cancel(&rig, "review", "the rule changed").await;
    assert!(status.is_success(), "{cancelled}");
    assert_eq!(cancelled["cards"], json!(ids), "{cancelled}");
    for id in &ids {
        let back = id.clone();
        let said = rig.event("train.back", move |event| event.data["card"] == back.as_str()).await;
        assert!(said.data["said"].as_str().unwrap().contains("the rule changed"), "{:?}", said.data);
    }
    // Its gates were cut off: the child that ran them was cancelled, and
    // nothing of the train is on the project's branch.
    let branch = crate::lanes::git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert!(crate::merging::holds(&dir, &branch).is_empty());
    let said = said_of(&rig).await;
    for id in &ids {
        assert_eq!(said[id], ["train.back train-review"], "{said:?}");
        assert_eq!(card(&rig, id).await["status"], "review");
    }
    // Back to gathering, the next train takes them and lands them.
    crate::pass(&gate, 1);
    go(&rig, "review").await;
    for id in &ids {
        crate::lanes::moved(&rig, id, "done", 0).await;
    }
    assert_eq!(crate::merging::holds(&dir, &branch), ids);
    let said = said_of(&rig).await;
    for id in &ids {
        assert_eq!(said[id], ["train.back train-review", "train.landed train-review"], "{said:?}");
    }
}

/// Asked again before the gates it cut off have ended (a person whose
/// answer was lost, as when the daemon stops just after the cancel is
/// heard and the gates end once it is back), a train is not cancelled
/// twice: the cancel is said once, and every other asking is refused,
/// saying it was cancelled already or that no gates run now.
#[tokio::test]
async fn a_train_asked_to_be_cancelled_again_while_its_cut_off_gates_end_is_cancelled_once() {
    let (rig, at) = crate::merging::rig().await;
    let gate = at.join("hold-gates");
    crate::hold(&gate);
    let cells = json!({ "merges": "std/merge-train", "size": 1, "gates": held_gates(&gate) });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let id = cards(&rig, &["One"]).await.remove(0);
    rig.event("step.started", |event| event.data["target"] == "shell").await;
    // Asked three times at once, each looks while the gates still run.
    let asked = tokio::join!(
        cancel(&rig, "review", "the rule changed"),
        cancel(&rig, "review", "the rule changed"),
        cancel(&rig, "review", "the rule changed"),
    );
    let answers = [asked.0, asked.1, asked.2];
    let back = id.clone();
    rig.event("train.back", move |event| event.data["card"] == back.as_str()).await;
    // And once more after: the gates it cut off may not have ended yet.
    let (status, again) = cancel(&rig, "review", "the rule changed").await;
    assert_eq!(status, reqwest::StatusCode::CONFLICT, "{again}");
    let query = journal::EventQuery { topics: "train.cancel".into(), limit: 1000, ..Default::default() };
    assert_eq!(rig.said(query).await.len(), 1, "{answers:?}");
    let done: Vec<&Value> =
        answers.iter().filter(|(status, _)| status.is_success()).map(|(_, said)| said).collect();
    assert_eq!(done.len(), 1, "{answers:?}");
    assert_eq!(done[0]["cards"], json!([id]), "{answers:?}");
    for (status, refused) in answers.iter().filter(|(status, _)| !status.is_success()) {
        assert_eq!(*status, reqwest::StatusCode::CONFLICT, "{refused}");
        let message = refused["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("cancelled already") || message.contains("has no gates running"),
            "{refused}"
        );
    }
    assert_eq!(said_of(&rig).await[&id], ["train.back train-review"]);
}

/// A router the team wrote, called `name`, that sends every card to `to`
/// (its stage's `pass` where `to` is empty).
pub(crate) fn router(name: &str, to: &str) -> String {
    let to = if to.is_empty() { "view.about.pass".to_string() } else { format!("{to:?}") };
    format!(
        r#"
var meta = {{
  name: "{name}",
  takes: [
    {{ name: "project", kind: "text" }}, {{ name: "item", kind: "text" }},
    {{ name: "here", kind: "text", default: "" }}, {{ name: "pass", kind: "text", default: "" }},
    {{ name: "card", kind: "table" }}, {{ name: "stages", kind: "list", default: [] }}
  ],
  ends: ["on"]
}};
function next(view) {{ return {{ end: "on", said: {{ to: {to} }} }}; }}
"#
    )
}

async fn load(rig: &Rig, name: &str, to: &str) {
    let loaded = rig
        .send("/api/blueprints", json!({ "source": router(name, to), "file": format!("{name}.js") }))
        .await;
    assert_eq!(loaded["name"], name, "{loaded}");
}

/// A chain whose first stage, `c`, routes by `routes` and re-routes as
/// `reroute` says; `b` is merged as `b` says, and `a` merges each card.
async fn rerouting(rig: &Rig, routes: &str, reroute: &str, b: Value) -> std::path::PathBuf {
    let first =
        json!({ "merges": "std/merge-each", "into": "train/c", "routes": routes, "reroute": reroute });
    let stages = json!([
        work("c"),
        stage("c", "b", first),
        stage("b", "a", b),
        stage("a", "done", json!({ "merges": "std/merge-each" })),
    ]);
    chain(rig, &["draft", "ready", "doing", "c", "b", "a", "done"], stages).await
}

/// A stage `b` whose role has nobody in it: a card routed there waits for a
/// person, routed and in no train.
fn nobody() -> Value {
    json!({ "role": "auditor", "merges": "std/merge-each", "into": "train/b" })
}

/// A stage `b` whose cards gather into a train of `size`, gated by `gates`.
fn trained(size: u64, gates: &str) -> Value {
    json!({ "merges": "std/merge-train", "size": size, "wait": "1h", "into": "train/b", "gates": gates })
}

async fn waits_in_b(rig: &Rig, id: &str) {
    let waits = id.to_string();
    rig.event("card.waits", move |event| event.data["card"] == waits.as_str() && event.data["stage"] == "b")
        .await;
}

async fn joined(rig: &Rig, id: &str) {
    let card = id.to_string();
    rig.event("train.joined", move |event| event.data["card"] == card.as_str()).await;
}

/// Waits for the re-routing begun for the change to have asked of every card.
async fn rerouted(rig: &Rig) -> Value {
    let ended = rig
        .event("run.finished", |event| {
            event.data["blueprint"].as_str().is_some_and(|one| one.starts_with("std/reroute@"))
        })
        .await;
    assert_eq!(ended.data["status"], "ok", "{:?}", ended.data);
    ended.data.clone()
}

/// What `card.routed` was said of `id`, in order: each `why` and `to`.
async fn routed_of(rig: &Rig, id: &str) -> Vec<String> {
    let query = journal::EventQuery { topics: "card.routed".into(), limit: 1000, ..Default::default() };
    rig.said(query)
        .await
        .iter()
        .filter(|event| event.data["card"] == id)
        .map(|event| {
            format!(
                "{} {}",
                event.data["why"].as_str().unwrap_or_default(),
                event.data["to"].as_str().unwrap_or_default()
            )
        })
        .collect()
}

#[tokio::test]
async fn with_reroute_new_a_card_routed_before_the_rule_changed_stays_and_one_routed_after_follows_the_new_rule()
 {
    let (rig, _) = crate::merging::rig().await;
    load(&rig, "to-done", "done").await;
    rerouting(&rig, "std/next-column", "new", nobody()).await;
    let first = cards(&rig, &["Add a cart"]).await.remove(0);
    waits_in_b(&rig, &first).await;
    crate::fleets::change(&rig, "stages", "c", json!({ "routes": "to-done" })).await;
    let second = cards(&rig, &["Add a till"]).await.remove(0);
    crate::lanes::moved(&rig, &second, "done", 0).await;
    assert_eq!(
        crate::merging::rig_moves(&rig, crate::merging::moves(), &second).await,
        ["ready", "doing", "c", "done"]
    );
    assert_eq!(card(&rig, &first).await["status"], "b");
    assert!(routed_of(&rig, &first).await.is_empty());
    // Nothing was asked again.
    let instances = rig.read("/api/processes?limit=500").await;
    let asked = instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"].as_str().unwrap_or_default().starts_with("reroute-"))
        .count();
    assert_eq!(asked, 0, "{instances}");
}

#[tokio::test]
async fn with_reroute_waiting_a_card_routed_and_in_no_train_is_asked_the_new_rule_and_sent_where_it_says_once()
 {
    let (rig, _) = crate::merging::rig().await;
    load(&rig, "to-done", "done").await;
    rerouting(&rig, "std/next-column", "waiting", nobody()).await;
    let first = cards(&rig, &["Add a cart"]).await.remove(0);
    waits_in_b(&rig, &first).await;
    crate::fleets::change(&rig, "stages", "c", json!({ "routes": "to-done" })).await;
    let came = rerouted(&rig).await;
    crate::lanes::moved(&rig, &first, "done", 0).await;
    assert_eq!(
        crate::merging::rig_moves(&rig, crate::merging::moves(), &first).await,
        ["ready", "doing", "c", "b", "done"],
        "{came:?}"
    );
    assert_eq!(routed_of(&rig, &first).await, ["rule changed done"]);
    // The keeper of histories writes the route's line as it reads the journal: it is waited for.
    rig.event("collection.history", |event| {
        event.data["record"] == first.as_str()
            && event.data["said"]
                .as_str()
                .is_some_and(|said| said.contains("routed to done: the rule of c changed"))
    })
    .await;
    let history = rig.read(&format!("/api/records/{first}/history")).await;
    let lines: Vec<&str> =
        history["history"].as_array().unwrap().iter().filter_map(|line| line["said"].as_str()).collect();
    assert!(lines.iter().any(|line| line.contains("routed to done: the rule of c changed")), "{lines:?}");
}

#[tokio::test]
async fn with_reroute_waiting_a_card_in_a_train_still_gathering_stays_in_it_and_with_unlanded_it_is_taken_out_and_sent_on()
 {
    for (mode, meant) in [("waiting", "b"), ("unlanded", "done")] {
        let (rig, _) = crate::merging::rig().await;
        load(&rig, "to-done", "done").await;
        rerouting(&rig, "std/next-column", mode, trained(3, "")).await;
        let first = cards(&rig, &["Add a cart"]).await.remove(0);
        joined(&rig, &first).await;
        crate::fleets::change(&rig, "stages", "c", json!({ "routes": "to-done" })).await;
        rerouted(&rig).await;
        if mode == "unlanded" {
            crate::lanes::moved(&rig, &first, "done", 0).await;
            let left = first.clone();
            rig.event("train.left", move |event| {
                event.data["card"] == left.as_str() && event.data["why"] == "moved"
            })
            .await;
            assert_eq!(routed_of(&rig, &first).await, ["rule changed done"], "{mode}");
        } else {
            assert!(routed_of(&rig, &first).await.is_empty(), "{mode}");
            assert_eq!(said_of(&rig).await.get(&first).cloned().unwrap_or_default(), Vec::<String>::new());
        }
        assert_eq!(card(&rig, &first).await["status"], meant, "{mode}");
    }
}

#[tokio::test]
async fn with_reroute_unlanded_a_card_whose_train_gates_run_is_not_moved_and_is_asked_again_once_the_train_lands()
 {
    let (rig, at) = crate::merging::rig().await;
    let gate = at.join("hold-gates");
    crate::hold(&gate);
    load(&rig, "to-done", "done").await;
    let dir = rerouting(&rig, "std/next-column", "unlanded", trained(1, &held_gates(&gate))).await;
    let first = cards(&rig, &["Add a cart"]).await.remove(0);
    rig.event("step.started", |event| event.data["target"] == "shell").await;
    crate::fleets::change(&rig, "stages", "c", json!({ "routes": "to-done" })).await;
    rerouted(&rig).await;
    assert_eq!(card(&rig, &first).await["status"], "b", "not moved while its train's gates run");
    assert_eq!(routed_of(&rig, &first).await, ["rule changed done"]);
    crate::let_go("the train's gates to be running", &gate).await;
    crate::lanes::moved(&rig, &first, "done", 0).await;
    // It landed with its train, and went where the rule says now, not to `a`.
    assert_eq!(
        crate::merging::rig_moves(&rig, crate::merging::moves(), &first).await,
        ["ready", "doing", "c", "b", "done"]
    );
    assert_eq!(crate::merging::holds(&dir, "train/b"), std::slice::from_ref(&first));
}

#[tokio::test]
async fn with_reroute_unlanded_a_card_whose_train_is_cancelled_while_its_gates_run_is_asked_again_and_sent_on_then()
 {
    let (rig, at) = crate::merging::rig().await;
    let gate = at.join("hold-gates");
    crate::hold(&gate);
    load(&rig, "to-done", "done").await;
    let dir = rerouting(&rig, "std/next-column", "unlanded", trained(1, &held_gates(&gate))).await;
    let first = cards(&rig, &["Add a cart"]).await.remove(0);
    rig.event("step.started", |event| event.data["target"] == "shell").await;
    crate::fleets::change(&rig, "stages", "c", json!({ "routes": "to-done" })).await;
    rerouted(&rig).await;
    let (status, cancelled) = cancel(&rig, "b", "the rule changed").await;
    assert!(status.is_success(), "{cancelled}");
    crate::lanes::moved(&rig, &first, "done", 0).await;
    assert_eq!(
        crate::merging::rig_moves(&rig, crate::merging::moves(), &first).await,
        ["ready", "doing", "c", "b", "done"]
    );
    assert!(crate::merging::holds(&dir, "train/b").is_empty(), "it never landed in b's train");
    // Moved out of b as it gathered again, its train gives it up.
    let left = first.clone();
    rig.event("train.left", move |event| event.data["card"] == left.as_str() && event.data["why"] == "moved")
        .await;
    let said = said_of(&rig).await;
    assert_eq!(said[&first], ["train.back train-b", "train.left train-b"], "{said:?}");
}

#[tokio::test]
async fn a_new_version_of_the_router_a_stage_names_is_a_change_of_its_rule_and_cards_already_routed_are_asked_it()
 {
    let (rig, _) = crate::merging::rig().await;
    load(&rig, "rule", "").await;
    rerouting(&rig, "rule", "waiting", nobody()).await;
    let first = cards(&rig, &["Add a cart"]).await.remove(0);
    waits_in_b(&rig, &first).await;
    load(&rig, "rule", "done").await;
    rerouted(&rig).await;
    crate::lanes::moved(&rig, &first, "done", 0).await;
    assert_eq!(routed_of(&rig, &first).await, ["rule changed done"]);
}

#[tokio::test]
async fn the_boards_file_says_how_a_stage_reroutes_applies_a_change_of_it_and_refuses_a_way_there_is_not() {
    let (rig, _) = crate::merging::rig().await;
    rerouting(&rig, "std/next-column", "waiting", nobody()).await;
    let shown = rig.send("/api/projects/shop/settings/board/export", json!({})).await;
    let text = shown["text"].as_str().unwrap().to_string();
    assert!(text.contains("reroute = \"waiting\""), "{text}");
    let apply = |text: String| {
        let body = json!({ "text": text, "over": false });
        let rig = &rig;
        async move {
            rig.call(
                reqwest::Method::POST,
                "/api/projects/shop/settings/board/apply",
                Some(&rig.token),
                Some(body),
            )
            .await
        }
    };
    let (status, refused) = apply(text.replacen("reroute = \"waiting\"", "reroute = \"later\"", 1)).await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{refused}");
    let (status, applied) = apply(text.replacen("reroute = \"waiting\"", "reroute = \"unlanded\"", 1)).await;
    assert!(status.is_success(), "{applied}");
    let rows = rig.read("/api/collections/shop/stages/records").await;
    let row =
        rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "c").cloned().unwrap();
    assert_eq!(row["data"]["reroute"], "unlanded");
}
