//! Two copies over the same board, and a live fleet whose stage went away.

use runner::{ProcessFilter, ProcessInfo};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, params, rig, shop};
use crate::lanes::{move_card, moved, said};

async fn live(rig: &Rig, name: &str) -> Vec<ProcessInfo> {
    rig.node()
        .app
        .engine
        .processes(ProcessFilter {
            project: Some("shop".into()),
            behaviour: Some(name.into()),
            live_only: true,
            ..Default::default()
        })
        .await
        .unwrap()
}

async fn stop(rig: &Rig, id: &str) {
    rig.send(&format!("/api/processes/{id}/stop"), json!({})).await;
}

async fn works(rig: &Rig) {
    let card = add(rig, "Add a till", &[]).await;
    move_card(rig, &card, "ready", None).await;
    moved(rig, &card, "done", 0).await;
}

async fn notice(rig: &Rig, about: &str, why: &str) -> Value {
    rig.event("inbox.told", |event| event.data["about"] == about).await;
    let inbox = rig.read("/api/inbox?all=true").await;
    let lines: Vec<_> = inbox["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["about"] == about && one["why"] == why)
        .collect();
    assert_eq!(lines.len(), 1, "{inbox}");
    assert_eq!(lines[0]["count"], 1);
    lines[0].clone()
}

#[tokio::test]
async fn stopping_a_copy_leaves_the_other_fleets_working_stage_and_shared_agents_running() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    crate::conductors::listened(&rig, "shop").await;
    let fleet = live(&rig, "std/fleet").await.remove(0);
    let working = live(&rig, "std/working").await.remove(0);
    let request = json!({"blueprint":"std/fleet","key":"fleet2","project":"shop","params":params(json!({})),"wait":true});
    let copy = rig.send("/api/apply", request).await;
    assert_eq!(copy["finished"]["status"], "ok", "{copy}");
    let line = notice(&rig, &fleet.id, "fleets").await;
    let body = line["says"].as_str().unwrap();
    assert!(body.contains("fleet2") && body.contains(&format!("Keep {}", fleet.key)), "{line}");
    stop(&rig, copy["instance"].as_str().unwrap()).await;
    let left = live(&rig, "std/working").await;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, working.id);
    works(&rig).await;
    assert!(!said(&rig).await.contains("lost std/"));
}

#[tokio::test]
async fn a_missing_working_stage_is_reported_once_and_replaced_and_ready_cards_go_on() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    crate::conductors::listened(&rig, "shop").await;
    let fleet = live(&rig, "std/fleet").await.remove(0);
    let working = live(&rig, "std/working").await.remove(0);
    let before = rig.mark();
    stop(&rig, &working.id).await;
    rig.event("fleet.arranged", |event| event.seq > before && event.data["asked"] == "apply").await;
    let now = live(&rig, "std/working").await;
    assert_eq!(now.len(), 1);
    assert_ne!(now[0].id, working.id);
    assert_eq!(now[0].parent, working.parent);
    works(&rig).await;
    assert_eq!(said(&rig).await.matches("lost std/working").count(), 1);
    let line = notice(&rig, &fleet.id, "missing").await;
    assert!(line["says"].as_str().unwrap().contains("std/working"), "{line}");
}

#[tokio::test]
async fn an_upgrade_finds_a_pool_that_was_already_missing() {
    let (mut rig, _) = crate::fleets::rig_told(|config| {
        config.conductor_at = Some(behaviours::conducts::TENTH.into());
    })
    .await;
    shop(&rig, json!({})).await;
    crate::conductors::listened(&rig, "shop").await;
    let pool = live(&rig, "std/pool").await.remove(0);
    stop(&rig, &pool.id).await;
    assert!(!live(&rig, "std/pool").await.iter().any(|one| one.key == pool.key));
    rig.config.conductor_at = None;
    rig.restart().await;
    rig.event("channel.message", |event| {
        event.data["body"].as_str().is_some_and(|body| body.contains("lost std/pool"))
    })
    .await;
    rig.event("instance.started", |event| {
        event.data["key"] == pool.key && event.source.instance.as_deref() != Some(&pool.id)
    })
    .await;
    works(&rig).await;
    assert_eq!(said(&rig).await.matches("lost std/pool").count(), 1);
}
