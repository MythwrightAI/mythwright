//! A fleet handed over and the authority its stages run with.
//! A key that applied a fleet, withdrawn while the fleet has a card in
//! hand: what the key applied is stopped as a person stopping it would
//! stop it (its agents with it, their turns called off), and what it did
//! stays done: the card is where it was.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Listening;
use crate::fleets::{add, card, params};
use crate::lanes::{git, move_card};
use crate::reapplied::{WORKER, began, stand_ins};

/// Everything alive that is the project's: its behaviour and the key it runs as.
async fn alive_in_shop(rig: &crate::Rig) -> Vec<(String, Option<String>)> {
    processes(rig).await.into_iter().map(|one| (one.behaviour, one.principal.key)).collect()
}

async fn processes(rig: &crate::Rig) -> Vec<runner::ProcessInfo> {
    let filter = runner::ProcessFilter {
        live_only: true,
        project: Some("shop".into()),
        limit: 1000,
        ..Default::default()
    };
    rig.node().app.engine.processes(filter).await.unwrap()
}

#[tokio::test]
async fn withdrawing_the_key_that_applied_a_fleet_stops_it_and_calls_its_turn_off_and_leaves_the_card_where_it_is()
 {
    let (rig, at) = stand_ins("api-keyed").await;
    let mut there = Listening::at(&at.join("began"));
    crate::hold(&at.join(format!("hold-{WORKER}")));
    // The board is the owner's; the fleet is applied with a key of theirs.
    board(&rig).await;
    // Holding what its maker does, and the commands a fleet runs, asked for by name.
    let unsaid: Value = rig.send("/api/credentials", json!({ "name": "deploys" })).await;
    let mut scopes = unsaid["scopes"].as_array().unwrap().clone();
    scopes.push(json!("shell"));
    let key: Value = rig.send("/api/credentials", json!({ "name": "deploys", "scopes": scopes })).await;
    let (id, token) = (key["id"].as_str().unwrap(), key["token"].as_str().unwrap());
    let fleet =
        json!({ "blueprint": "std/fleet", "project": "shop", "params": params(json!({})), "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(fleet)).await;
    assert_eq!((status, &applied["finished"]["status"]), (StatusCode::OK, &json!("ok")), "{applied}");
    let fleet_id = applied["instance"].as_str().unwrap().to_string();

    // A card in hand, its worker's program there and held.
    let card_id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &card_id, "ready", None).await;
    began(&mut there, WORKER).await;
    assert_eq!(card(&rig, &card_id).await["status"], "doing");
    let from = rig.mark();

    // Asked first, the fleet is what withdrawing would stop.
    let look = rig.read(&format!("/api/credentials/{id}/withdrawing")).await;
    let named: Vec<&str> =
        look["running"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(named, [fleet_id.as_str()], "{look}");

    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/credentials/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let stopped: Vec<&str> =
        gone["stopped"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(stopped, [fleet_id.as_str()], "{gone}");

    // Nothing the key applied is alive, the board and what looks after
    // its cards, which are the owner's, are, and its worker's turn was
    // called off, which is no failure of the agent's.
    let left = alive_in_shop(&rig).await;
    assert!(left.iter().all(|(_, key)| key.as_deref() != Some(id)), "{left:?}");
    assert!(left.iter().any(|(behaviour, _)| behaviour == "std/board@29"), "{left:?}");
    let ended =
        rig.event("agent.turn.finished", |event| event.seq > from && event.data["slot"] == WORKER).await;
    assert_eq!(ended.data["called_off"], true, "{:?}", ended.data);
    // What it did stays done: the card is where the fleet put it.
    assert_eq!(card(&rig, &card_id).await["status"], "doing");
}

async fn board(rig: &crate::Rig) {
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = std::path::PathBuf::from(project["path"].as_str().unwrap());
    for args in [
        &["init", "--quiet", "."][..],
        &["config", "user.name", "Ada"],
        &["config", "user.email", "ada@example.com"],
        &["add", "-A"],
        &["commit", "--quiet", "-m", "first"],
    ] {
        git(&dir, args);
    }
    let columns = ["draft", "ready", "doing", "review", "done"];
    let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": columns }, "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

fn request() -> Value {
    json!({ "blueprint": "std/fleet", "project": "shop", "key": "fleet",
            "params": params(json!({})), "wait": true, "force": true })
}

async fn helper(rig: &crate::Rig, emit: bool) -> String {
    let mut scopes = kernel::principal::MEMBER_SCOPES.to_vec();
    scopes.retain(|scope| emit || *scope != "emit");
    scopes.push("shell");
    let invited =
        rig.send("/api/agent/invite", json!({ "name": "helper", "project": "shop", "scopes": scopes })).await;
    let invitation = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(invitation)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn fleet_handover_reaches_the_stages_and_the_next_card() {
    let (mut rig, _) = crate::fleets::rig().await;
    board(&rig).await;
    let token = helper(&rig, true).await;
    let (_, first) = rig.call(Method::POST, "/api/apply", Some(&token), Some(request())).await;
    assert_eq!(first["finished"]["status"], "ok", "{first}");
    // Recreate what a factory that let an agent start a fleet without emit left behind.
    let before: Vec<_> =
        processes(&rig).await.into_iter().filter(|one| one.principal.name == "helper").collect();
    for stage in ["std/working@", "std/reviewing@", "std/pool@"] {
        assert!(before.iter().any(|one| one.behaviour.starts_with(stage)), "{stage}");
    }
    rig.stop().await;
    for one in &before {
        let at = one.principal.scopes.iter().position(|scope| scope == "emit").unwrap();
        let edit = format!("principal = json_remove(principal, '$.scopes[{at}]')");
        assert!(crate::upgraded::left_as(&rig, &one.key, &edit) > 0);
    }
    rig.start().await;
    for one in processes(&rig).await {
        if before.iter().any(|old| old.id == one.id) {
            assert_eq!(one.principal.name, "helper");
            assert!(!one.principal.can("emit:pool.asked"));
        }
    }
    let mark = rig.mark();
    let applied = rig.send("/api/apply", request()).await;
    assert_eq!(applied["instance"], first["instance"]);
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // A stage carries its settings over once its handlers have settled.
    for one in &before {
        rig.event("instance.updated", |event| {
            event.seq > mark && event.source.instance.as_ref() == Some(&one.id)
        })
        .await;
    }
    let after = processes(&rig).await;
    for one in before {
        let current = after.iter().find(|now| now.id == one.id).unwrap();
        assert_eq!(current.principal.name, "Ada", "{}", one.behaviour);
    }
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "done", 0).await;
}

#[tokio::test]
async fn fleet_handover_without_the_stage_scopes_is_refused_before_anything_changes() {
    let (rig, _) = crate::fleets::rig().await;
    board(&rig).await;
    let token = helper(&rig, false).await;
    for existing in [false, true] {
        if existing {
            assert_eq!(rig.send("/api/apply", request()).await["finished"]["status"], "ok");
        }
        let (status, answer) = rig.call(Method::POST, "/api/apply", Some(&token), Some(request())).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
        for scope in [
            "emit:pool.asked",
            "emit:pool.released",
            "emit:stage.tidy",
            "emit:card.marked",
            "emit:card.routed",
            "emit:later.over",
        ] {
            assert!(answer["error"]["message"].as_str().unwrap().contains(scope), "{answer}");
        }
        let after = processes(&rig).await;
        assert!(after.iter().all(|one| one.principal.name != "helper"));
        assert_eq!(after.iter().any(|one| one.behaviour.starts_with("std/fleet@")), existing);
    }
}

#[tokio::test]
async fn fleet_handover_accepts_a_key_holding_only_the_named_topics_and_needs_no_force() {
    let (rig, _) = crate::fleets::rig().await;
    board(&rig).await;
    let first = rig.send("/api/apply", request()).await;
    assert_eq!(first["finished"]["status"], "ok", "{first}");
    let meta = behaviours::fleet::behaviour().meta;
    let mut scopes = kernel::principal::MEMBER_SCOPES.to_vec();
    scopes.retain(|scope| *scope != "emit");
    scopes.push("shell");
    scopes.extend(meta.requires.iter().filter(|scope| scope.starts_with("emit:")).map(String::as_str));
    let token = crate::kept::key(&rig, &rig.token, &scopes).await;
    let mut asked = request();
    asked["force"] = json!(false);
    let (_, applied) = rig.call(Method::POST, "/api/apply", Some(&token), Some(asked.clone())).await;
    assert_eq!(applied["instance"], first["instance"]);
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let (_, again) = rig.call(Method::POST, "/api/apply", Some(&token), Some(asked)).await;
    assert_eq!(again["changed"], false, "{again}");
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "done", 0).await;
    let after = alive_in_shop(&rig).await;
    for stage in ["std/working@", "std/reviewing@", "std/pool@"] {
        assert!(after.iter().any(|(name, key)| name.starts_with(stage) && key.is_some()), "{after:?}");
    }
}
