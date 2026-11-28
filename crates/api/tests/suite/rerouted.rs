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
fn held_gates(gate: &std::path::Path) -> String {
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
