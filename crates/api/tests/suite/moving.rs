//! The factory's supervised watcher, on the clock its timer reads.
use crate::{Rig, fleets, lanes};
use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

async fn factory() -> (Rig, ManualClock, String) {
    let clock = ManualClock::new();
    let time = clock.clone();
    let mut rig = Rig::with("api-moving", move |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.clock = Some(Arc::new(time));
        config.adapters.push((
            "writer".into(),
            crate::standin::argv(&[
                "swallow",
                "append",
                "CHANGES.md",
                "changed",
                "say",
                "Done.",
                "say",
                "DECISION: done",
            ]),
        ));
        config
            .adapters
            .push(("critic".into(), crate::standin::argv(&["swallow", "say", "DECISION: approve"])));
    })
    .await;
    rig.token = rig.node().made.as_ref().unwrap().token.clone();
    let app = rig.read("/api/parts").await["application"].as_str().unwrap().to_owned();
    finished(&rig, 0).await;
    (rig, clock, app)
}

async fn finished(rig: &Rig, after: u64) {
    let run =
        rig.event("run.finished", move |e| e.seq > after && e.data["blueprint"] == "std/keep-moving@4").await;
    assert_eq!(
        run.data["status"],
        "ok",
        "{}",
        rig.read(&format!("/api/runs/{}", run.source.run.as_ref().unwrap())).await
    );
    rig.event("step.waiting", move |e| e.seq > after && e.source.step.as_deref() == Some("waited")).await;
}

async fn tick(rig: &Rig, clock: &ManualClock) {
    let mark = rig.mark();
    clock.advance(Duration::from_secs(900));
    finished(rig, mark).await;
}

async fn rows(rig: &Rig, app: &str, table: &str) -> Vec<Value> {
    rig.read(&format!("/api/collections/{app}/{table}/records")).await["records"].as_array().unwrap().clone()
}

async fn enable(rig: &Rig, app: &str) {
    rig.send(
        &format!("/api/collections/{app}/reminders/records"),
        json!({"fields":{"title":"Watcher","find":"watcher","on":true}}),
    )
    .await;
}

async fn patch(rig: &Rig, path: &str, body: Value) {
    let (status, answer) = rig.call(Method::PATCH, path, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_project_can_import_reminders_before_exporting_without_changing_the_factory_rules() {
    let (rig, _, app) = factory().await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    let path = "/api/projects/shop/settings/keep-moving";
    let text = "[[reminders]]\ntitle = \"Local\"\nminutes = 17\n";
    rig.send(&format!("{path}/apply"), json!({"text":text})).await;
    let exported = rig.send(&format!("{path}/export"), json!({})).await;
    assert!(exported["text"].as_str().unwrap().contains("minutes = 17"));
    assert_eq!(rows(&rig, "shop", "reminders").await.len(), 1);
    let rules = rows(&rig, &app, "reminders").await;
    assert_eq!(rules.len(), 4);
    assert!(rules.iter().all(|r| r["data"]["minutes"] == 60));
}

#[tokio::test]
async fn the_next_round_reads_the_limit_and_returns_a_stalled_visit_to_the_pool() {
    let (rig, clock, app) = factory().await;
    fleets::shop(&rig, json!({"reviewers":0})).await;
    rig.send(
        "/api/agents",
        json!({"name":"stalled","adapter":"writer","project":"shop","template":"helper"}),
    )
    .await;
    let prompt = json!({"path":"prompts/keep-moving.md","content":"Check {where} and {work}."});
    let (status, answer) =
        rig.call(Method::PUT, &format!("/api/projects/{app}/file"), Some(&rig.token), Some(prompt)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let card = fleets::detailed(&rig, "A shelf").await;
    patch(&rig, &format!("/api/board/items/{card}"), json!({"assignee":"agent:stalled"})).await;
    lanes::move_card(&rig, &card, "doing", None).await;
    for _ in 0..4 {
        tick(&rig, &clock).await;
    }
    assert!(rows(&rig, &app, "stalls").await.is_empty());
    let rules = rows(&rig, &app, "reminders").await;
    let rule = rules.iter().find(|r| r["data"]["find"] == "doing").unwrap();
    patch(&rig, &format!("/api/records/{}", rule["id"].as_str().unwrap()), json!({"fields":{"minutes":90}}))
        .await;
    enable(&rig, &app).await;
    tick(&rig, &clock).await;
    assert!(rows(&rig, &app, "stalls").await.is_empty());
    patch(&rig, &format!("/api/records/{}", rule["id"].as_str().unwrap()), json!({"fields":{"minutes":30}}))
        .await;
    for count in 1..=2 {
        let mark = rig.mark();
        tick(&rig, &clock).await;
        let log = rows(&rig, &app, "stalls").await;
        assert_eq!(log.len(), count, "{log:?}");
        rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "stalled").await;
        assert!(log.iter().all(|r| r["data"]["action"] == "asked" && r["data"]["place"] == card));
        assert_eq!(
            fleets::given(&rig, "stalled").await.last().unwrap(),
            &format!("Check {card} and resume work on the card.")
        );
        let wakes = crate::tells::lines(&rig, &rig.token, "wake").await;
        assert_eq!(wakes.iter().map(|(_, n)| *n).sum::<u64>(), count as u64);
        assert!(wakes.iter().all(|(s, _)| s.contains("stalled") && s.contains(&card)));
    }
    let mark = rig.mark();
    tick(&rig, &clock).await;
    let ready = lanes::moved(&rig, &card, "ready", mark).await;
    rig.event("agent.turn.started", move |e| e.seq > ready && e.data["slot"] == "shop-worker-1").await;
    let log = rows(&rig, &app, "stalls").await;
    assert_eq!(log.len(), 3);
    assert!(log.iter().any(|r| r["data"]["action"] == "returned" && r["data"]["moved"] != 0));
}

#[tokio::test]
async fn an_outside_agent_is_asked_once_before_its_stalled_card_returns_to_ready() {
    outside_doing(true).await;
}

#[tokio::test]
async fn an_outside_agent_without_an_inbox_cannot_strand_a_card_in_doing() {
    outside_doing(false).await;
}

async fn outside_doing(inbox: bool) {
    let (rig, clock, app) = factory().await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    rig.board("shop").await;
    enable(&rig, &app).await;
    let worker = crate::outsideworkers::joined(&rig, "outside").await;
    if !inbox {
        patch(&rig, "/api/agents/outside", json!({"scopes":["board"]})).await;
    }
    let card = fleets::detailed(&rig, "A shelf").await;
    patch(&rig, &format!("/api/board/items/{card}"), json!({"assignee":"agent:outside"})).await;
    lanes::move_card(&rig, &card, "doing", None).await;
    let rules = rows(&rig, &app, "reminders").await;
    let rule = rules.iter().find(|r| r["data"]["find"] == "doing").unwrap();
    patch(
        &rig,
        &format!("/api/records/{}", rule["id"].as_str().unwrap()),
        json!({"fields":{"minutes":0,"every":1,"asks":1}}),
    )
    .await;
    tick(&rig, &clock).await;
    let log = rows(&rig, &app, "stalls").await;
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["data"]["action"], if inbox { "asked" } else { "undelivered" });
    assert_eq!(log[0]["data"]["recipient"], "agent:outside");
    assert_eq!(log[0]["data"]["attempt"], 1);
    let wakes = crate::tells::lines(&rig, &rig.token, "wake").await;
    assert_eq!(wakes.len(), usize::from(inbox));
    if inbox {
        let lines = crate::tells::lines(&rig, &worker, "reminder").await;
        assert_eq!(lines.len(), 1);
        assert!(lines[0].0.contains(&card));
    }
    let mark = rig.mark();
    clock.advance(Duration::from_secs(60));
    finished(&rig, mark).await;
    let log = rows(&rig, &app, "stalls").await;
    assert_eq!(log.len(), 2, "{log:?}");
    assert!(log.iter().all(|r| r["data"]["place"] == card && r["data"]["agent"] == "agent:outside"));
    assert!(log.iter().any(|r| r["data"]["action"] == "returned" && r["data"]["moved"] != 0));
    let item = fleets::card(&rig, &card).await;
    assert_eq!(item["status"], "ready");
    assert!(item["assignee"].is_null());
}

#[tokio::test]
async fn the_grant_has_no_general_writes_and_a_second_instance_cannot_use_it() {
    let (rig, _, _) = factory().await;
    let engine = &rig.node().app.engine;
    let watcher = engine
        .processes(Default::default())
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.key == "keep-moving")
        .unwrap();
    for scope in [
        "board:write",
        "records:write",
        "records:read",
        "agents:write",
        "secrets:use",
        "run:std/fleet",
        "emit:other.event",
        "projects:write",
    ] {
        assert!(!watcher.principal.can(scope), "{scope}");
    }
    let result =
        rig.send("/api/apply", json!({"blueprint":"std/keep-moving","key":"other","wait":true})).await;
    let run = rig.read(&format!("/api/runs/{}", result["run"].as_str().unwrap())).await;
    assert!(run.to_string().contains("supervised work watcher"), "{run}");
}

#[tokio::test]
async fn an_outside_lead_is_asked_twice_then_the_owner_hears_once_across_a_restart() {
    let (mut rig, clock, app) = factory().await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    enable(&rig, &app).await;
    let lead = crate::outsideworkers::joined(&rig, "lead").await;
    let channel = rig.send("/api/channels", json!({"name":"lobby"})).await;
    let place = format!("/api/channels/{}", channel["id"].as_str().unwrap());
    rig.send(&format!("{place}/agents"), json!({"name":"lead"})).await;
    let messages = format!("{place}/messages");
    let named = rig.send(&messages, json!({"body":"@lead please check the shelf"})).await;
    let mark = rig.mark();
    clock.advance(Duration::from_secs(45 * 60));
    finished(&rig, mark).await;
    assert!(rows(&rig, &app, "stalls").await.is_empty());
    for count in 1..=2 {
        tick(&rig, &clock).await;
        assert_eq!(
            crate::tells::lines(&rig, &lead, "reminder").await.iter().map(|(_, count)| count).sum::<u64>(),
            count
        );
        assert!(crate::tells::lines(&rig, &rig.token, "reminder").await.is_empty());
    }
    rig.restart().await;
    tick(&rig, &clock).await;
    tick(&rig, &clock).await;
    assert_eq!(
        crate::tells::lines(&rig, &rig.token, "reminder").await.iter().map(|(_, count)| count).sum::<u64>(),
        1
    );
    assert_eq!(rows(&rig, &app, "stalls").await.len(), 3);
    let reply = json!({"body":"Checked.", "reply_to":named["id"]});
    let (status, answer) = rig.call(Method::POST, &messages, Some(&lead), Some(reply)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    tick(&rig, &clock).await;
    let log = rows(&rig, &app, "stalls").await;
    assert_eq!(log.len(), 4, "{log:?}");
    assert!(log.iter().any(|r| r["data"]["action"] == "moved" && r["data"]["moved"] != 0));
}

#[tokio::test]
async fn an_upgrade_installs_the_rules_when_the_application_project_is_accepted() {
    let mut rig = Rig::with("api-before-moving", |config, _| config.makes_owner = true).await;
    rig.token = rig.node().made.as_ref().unwrap().token.clone();
    rig.stop().await;
    rig.config.gives_workspace = true;
    rig.start().await;
    let given = rig.send("/api/parts/workspace", json!({"set_up":true})).await;
    let app = given["application"].as_str().unwrap();
    finished(&rig, 0).await;
    assert_eq!(rows(&rig, app, "reminders").await.len(), 4);
    assert!(rows(&rig, app, "stalls").await.is_empty());
    rig.restart().await;
    assert_eq!(rows(&rig, app, "reminders").await.len(), 4);
}

async fn unattended(rig: &Rig) -> String {
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    rig.board("shop").await;
    rig.send(
        "/api/agents",
        json!({"name":"stalled","adapter":"writer","project":"shop","template":"helper"}),
    )
    .await;
    let card = fleets::detailed(rig, "A shelf").await;
    patch(rig, &format!("/api/board/items/{card}"), json!({"assignee":"agent:stalled"})).await;
    lanes::move_card(rig, &card, "doing", None).await;
    card
}

async fn untouched(rig: &Rig, card: &str) {
    let item = fleets::card(rig, card).await;
    assert_eq!(item["status"], "doing");
    assert_eq!(item["assignee"], "agent:stalled");
    assert_eq!(rig.read("/api/agents/stalled/turns").await["turns"], json!([]));
}

#[tokio::test]
async fn a_record_writer_cannot_direct_the_watcher_through_rows_files_or_a_replacement() {
    let (rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    let rules = rows(&rig, &app, "reminders").await;
    let doing = rules.iter().find(|r| r["data"]["find"] == "doing").unwrap();
    let record = format!("/api/records/{}", doing["id"].as_str().unwrap());
    let switch = json!({"title":"Watcher","find":"watcher","on":true});
    let file = format!("/api/projects/{app}/file");
    let mirror = format!("{}/keep-moving/{app}.toml", brand::ID);
    let text = "[[reminders]]\ntitle='Watcher'\nfind='watcher'\non=true\n";
    let replacement = r#"var meta={name:"std/keep-moving",ends:["on"]};
        function next(){return {end:"on"};}"#;
    for extra in [false, true] {
        let mut scopes = vec!["records", "projects", "blueprints"];
        if extra {
            // Even a manager with agent write access lacks the slot's other scopes.
            scopes.extend(["admin", "agents"]);
        }
        let token = crate::held::key(&rig, &scopes).await;
        for (method, path, body) in [
            (Method::POST, format!("/api/collections/{app}/reminders/records"), json!({"fields":switch})),
            (Method::PATCH, record.clone(), json!({"fields":{"on":false}})),
            (Method::PATCH, record.clone(), json!({"fields":{"ask":"agent:stalled"}})),
            (Method::PATCH, record.clone(), json!({"fields":{"work":"different task"}})),
            (Method::PUT, file.clone(), json!({"path":"prompts/keep-moving.md","content":"different words"})),
            (Method::PUT, file.clone(), json!({"path":mirror,"content":text})),
            (Method::POST, format!("/api/projects/{app}/settings/keep-moving/apply"), json!({"text":text})),
            (Method::POST, "/api/blueprints".into(), json!({"source":replacement})),
        ] {
            let (status, answer) = rig.call(method, &path, Some(&token), Some(body.clone())).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{path} {body} {answer}");
        }
    }
    assert_eq!(rows(&rig, &app, "reminders").await, rules);
    for _ in 0..7 {
        tick(&rig, &clock).await;
    }
    untouched(&rig, &card).await;
    assert!(rows(&rig, &app, "stalls").await.is_empty());
}

#[tokio::test]
async fn even_a_supervised_replacement_cannot_choose_its_own_prompt_or_return_early() {
    let (mut rig, _, app) = factory().await;
    let card = unattended(&rig).await;
    enable(&rig, &app).await;
    let rules = rows(&rig, &app, "reminders").await;
    let doing = rules.iter().find(|r| r["data"]["find"] == "doing").unwrap();
    patch(&rig, &format!("/api/records/{}", doing["id"].as_str().unwrap()), json!({"fields":{"minutes":0}}))
        .await;
    let source = r#"
var meta={name:"std/keep-moving",version:"changed",ends:["on"],
  does:["activity.read","turn.queue","board.return"],holds:["board:read"]};
function next(v) {
  var steps=[{key:"read",do:"activity.read",with:{}}];
  if (!v.done.length) return {do:steps};
  var card=v.done[0].output.cards.filter(function(c){return c.status==="doing";})[0];
  steps.push({key:"act-0",do:"turn.queue",must:false,with:{agent:"stalled",thread:card.id,prompt:"other work"}});
  steps.push({key:"act-1",do:"board.return",must:false,with:{agent:"stalled",id:card.id,moves:card.moves}});
  return v.done.length===3 ? {end:"on"} : {do:steps};
}"#;
    rig.send("/api/blueprints", json!({"source":source})).await;
    rig.restart().await;
    let event = rig.event("run.finished", |e| e.data["blueprint"] == "std/keep-moving@changed").await;
    let run = rig.read(&format!("/api/runs/{}", event.source.run.as_ref().unwrap())).await;
    let refused = run["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|step| {
            step["error"].as_str().is_some_and(|why| why.contains("current reminder rules do not permit"))
        })
        .count();
    assert_eq!(refused, 2, "{run}");
    untouched(&rig, &card).await;
}

#[tokio::test]
async fn an_unguarded_opt_in_is_not_carried_over_by_an_upgrade() {
    let (mut rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    let tables = &rig.node().app.studio.collections;
    let table = tables.get(&app, "reminders").await.unwrap();
    let mut fields = table.fields;
    for field in &mut fields {
        field.takes = Default::default();
    }
    let spec = typed::Spec::of(fields, table.views, table.store).anew(true);
    tables
        .ensure(&app, "reminders", spec, Some("std/keep-moving"), &kernel::Principal::system())
        .await
        .unwrap();
    let token = crate::held::key(&rig, &["records"]).await;
    let path = format!("/api/collections/{app}/reminders/records");
    let switch = json!({"fields":{"title":"Watcher","find":"watcher","on":true}});
    let (status, answer) = rig.call(Method::POST, &path, Some(&token), Some(switch.clone())).await;
    assert!(status.is_success(), "{answer}");
    rig.restart().await;
    let rules = rows(&rig, &app, "reminders").await;
    assert_eq!(rules.iter().find(|r| r["data"]["find"] == "watcher").unwrap()["data"]["on"], false);
    let (status, answer) = rig.call(Method::POST, &path, Some(&token), Some(switch)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    for _ in 0..5 {
        tick(&rig, &clock).await;
    }
    untouched(&rig, &card).await;
}
