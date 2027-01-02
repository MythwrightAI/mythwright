//! The factory's supervised watcher, on the clock its timer reads.
use crate::{Rig, fleets, lanes};
use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

async fn factory() -> (Rig, ManualClock, String) {
    let does = ["swallow", "append", "CHANGES.md", "changed", "say", "Done.", "say", "DECISION: done"];
    factory_whose_worker(&does).await
}

async fn factory_whose_worker(does: &[&str]) -> (Rig, ManualClock, String) {
    let writes = crate::standin::argv(does);
    let clock = ManualClock::new();
    let time = clock.clone();
    let mut rig = Rig::with("api-moving", move |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.clock = Some(Arc::new(time));
        config.adapters.push(("writer".into(), writes));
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

/// Waits out the watcher's round after `after`, and its next timer: the round's run.
async fn finished(rig: &Rig, after: u64) -> Value {
    let run =
        rig.event("run.finished", move |e| e.seq > after && e.data["blueprint"] == "std/keep-moving@4").await;
    let whole = rig.read(&format!("/api/runs/{}", run.source.run.as_ref().unwrap())).await;
    assert_eq!(run.data["status"], "ok", "{whole}");
    rig.event("step.waiting", move |e| e.seq > after && e.source.step.as_deref() == Some("waited")).await;
    whole
}

async fn tick(rig: &Rig, clock: &ManualClock) -> Value {
    let mark = rig.mark();
    clock.advance(Duration::from_secs(900));
    finished(rig, mark).await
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
    // The clock has stood still through three changes of the card, each stamped a millisecond after the one before
    // (`studio::whole::changed_at`, card 1811): time goes past them here, as it does by itself in a factory.
    clock.advance(Duration::from_secs(1));
    // Four rounds make the hour after which the rule that ships has a card owed. Short of it, neither what is asked
    // next, that a watcher nobody turned on asks nobody, nor the 90 minutes after that would show anything.
    // The second and these rounds are also what a late change of the card, set off by its move, does not get past
    // (card 1911): one written in any of them still leaves the card older than the 30 minutes it is then asked after.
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
    let (mut rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    // Past the card's stamps, each a millisecond after the one before while the clock stands still: the card is owed
    // then, so there is a step this round may take, and what the replacement asks is held against it.
    clock.advance(Duration::from_secs(1));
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
  // A step still in hand is in `done` too, and an end calls it off.
  var over=v.done.length===3 && v.done.every(function(d){return d.status!=="in hand";});
  return over ? {end:"on"} : {do:steps};
}"#;
    rig.send("/api/blueprints", json!({"source":source})).await;
    rig.restart().await;
    let event = rig.event("run.finished", |e| e.data["blueprint"] == "std/keep-moving@changed").await;
    let run = rig.read(&format!("/api/runs/{}", event.source.run.as_ref().unwrap())).await;
    // What it might do is ask the same agent about the same card under the same key, in the words that ship.
    let permitted = run["steps"][0]["output"]["permitted"].as_array().unwrap();
    assert!(
        matches!(permitted.as_slice(), [one] if one["key"] == "act-0" && one["do"] == "turn.queue"
            && one["with"]["agent"] == "stalled" && one["with"]["thread"] == card.as_str()
            && one["with"]["prompt"] != "other work"),
        "{run}"
    );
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

/// The rules as version 1 kept them: rows of a table whoever may write records may write.
async fn unguarded(rig: &Rig, app: &str) {
    let tables = &rig.node().app.studio.collections;
    let table = tables.get(app, "reminders").await.unwrap();
    let mut fields = table.fields;
    for field in &mut fields {
        field.takes = Default::default();
    }
    let spec = typed::Spec::of(fields, table.views, table.store).anew(true);
    tables
        .ensure(app, "reminders", spec, Some("std/keep-moving"), &kernel::Principal::system())
        .await
        .unwrap();
}

/// The rule that asks about cards in Doing: where it is read and changed.
async fn doing_rule(rig: &Rig, app: &str) -> String {
    let rules = rows(rig, app, "reminders").await;
    let rule = rules.iter().find(|r| r["data"]["find"] == "doing").unwrap();
    format!("/api/records/{}", rule["id"].as_str().unwrap())
}

/// What the owner was told of the watcher itself, each line once however often it was told.
async fn told(rig: &Rig) -> Vec<String> {
    let lines = crate::tells::lines(rig, &rig.token, "watcher").await;
    assert!(lines.iter().all(|(_, times)| *times == 1), "{lines:?}");
    lines.into_iter().map(|(says, _)| says).collect()
}

/// Each database the application's tables may be in, of a factory that is stopped.
fn databases(rig: &Rig, app: &str) -> Vec<rusqlite::Connection> {
    let data = &rig.config.data_dir;
    let files = [data.join("journal.db"), data.join(format!("journals/{app}.db"))];
    files.iter().filter(|file| file.exists()).map(|file| rusqlite::Connection::open(file).unwrap()).collect()
}

#[tokio::test]
async fn a_rule_from_before_the_guard_is_not_used_until_the_owner_saves_it() {
    let (mut rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    unguarded(&rig, &app).await;
    let rule = doing_rule(&rig, &app).await;
    let token = crate::held::key(&rig, &["records"]).await;
    let theirs = json!({"fields":{"minutes":1,"work":"hand over what you hold"}});
    let (status, answer) = rig.call(Method::PATCH, &rule, Some(&token), Some(theirs)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let id = rule.rsplit('/').next().unwrap();
    rig.restart().await;
    // Turned on, it uses the rules that ship and not that one, and says which it leaves.
    enable(&rig, &app).await;
    for _ in 0..2 {
        tick(&rig, &clock).await;
    }
    untouched(&rig, &card).await;
    assert!(rows(&rig, &app, "stalls").await.is_empty());
    let said = told(&rig).await;
    let held: Vec<&String> = said.iter().filter(|line| line.contains("does not use them")).collect();
    assert!(held.iter().any(|line| !line.contains("is off")), "said again as it is on: {said:?}");
    assert!(held.iter().all(|line| line.contains(&format!("“Doing” (`{id}`)"))), "{said:?}");
    assert!(
        held.iter().all(|line| !line.contains("“Review”")),
        "one that ships takes nobody's word: {said:?}"
    );
    // Saved by the owner as it stands, it is theirs, and used at the next round.
    let mark = rig.mark();
    patch(&rig, &rule, json!({"fields":{"minutes":1}})).await;
    tick(&rig, &clock).await;
    rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "stalled").await;
    assert!(fleets::given(&rig, "stalled").await.last().unwrap().contains("hand over what you hold"));
}

#[tokio::test]
async fn applying_the_rules_file_as_the_owner_takes_on_every_rule_from_before_the_guard() {
    let (mut rig, _, app) = factory().await;
    unguarded(&rig, &app).await;
    patch(&rig, &doing_rule(&rig, &app).await, json!({"fields":{"minutes":1}})).await;
    rig.restart().await;
    let rules = async || rig.node().app.settings.rules(&app).await.unwrap();
    assert_eq!(rules().await.held.len(), 1, "even the owner's own, written while anybody might have");
    rig.send(&format!("/api/projects/{app}/settings/keep-moving/apply"), json!({})).await;
    let now = rules().await;
    assert_eq!((now.held.len(), now.rows.len()), (0, 4));
}

/// The daemon stops with the old switch off and the table not yet guarded: nothing is guarded by halves.
#[tokio::test]
async fn an_upgrade_stopped_half_way_is_done_again_and_never_leaves_the_watcher_on() {
    let (mut rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    unguarded(&rig, &app).await;
    let token = crate::held::key(&rig, &["records"]).await;
    let path = format!("/api/collections/{app}/reminders/records");
    let switch = json!({"fields":{"title":"Watcher","find":"watcher","on":true}});
    let (status, answer) = rig.call(Method::POST, &path, Some(&token), Some(switch.clone())).await;
    assert!(status.is_success(), "{answer}");
    rig.stop().await;
    let on = |rig: &Rig| -> Vec<i64> {
        let mut found = Vec::new();
        for db in databases(rig, &app) {
            let asked = "SELECT json_extract(data, '$.on') FROM records WHERE collection = 'reminders' \
                         AND json_extract(data, '$.find') = 'watcher'";
            let mut rows = db.prepare(asked).unwrap();
            found.extend(rows.query_map([], |row| row.get::<_, i64>(0)).unwrap().map(Result::unwrap));
        }
        found
    };
    assert_eq!(on(&rig), [1]);
    for db in databases(&rig, &app) {
        for how in ["INSERT", "UPDATE"] {
            db.execute_batch(&format!(
                "CREATE TRIGGER stopped_{how} BEFORE {how} ON collections \
                 WHEN NEW.name = 'reminders' AND NEW.takes = 'admin' \
                 BEGIN SELECT RAISE(ABORT, 'stopped half way'); END;"
            ))
            .unwrap();
        }
    }
    let why = rig.try_start().await.unwrap_err();
    assert!(why.contains("stopped half way"), "{why}");
    assert_eq!(on(&rig), [0], "off before anything else");
    for db in databases(&rig, &app) {
        db.execute_batch("DROP TRIGGER stopped_INSERT; DROP TRIGGER stopped_UPDATE;").unwrap();
        // What somebody could still write of a table left so.
        db.execute(
            "UPDATE records SET data = json_set(data, '$.on', json('true')) WHERE collection = 'reminders' \
             AND json_extract(data, '$.find') = 'watcher'",
            [],
        )
        .unwrap();
    }
    rig.start().await;
    assert!(!rig.node().app.settings.rules(&app).await.unwrap().on());
    let rules = rows(&rig, &app, "reminders").await;
    assert_eq!(rules.iter().find(|r| r["data"]["find"] == "watcher").unwrap()["data"]["on"], false);
    let (status, answer) = rig.call(Method::POST, &path, Some(&token), Some(switch)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    for _ in 0..5 {
        tick(&rig, &clock).await;
    }
    untouched(&rig, &card).await;
    assert_eq!(told(&rig).await.len(), 1);
}

/// A factory that ran version 1, which had no switch and asked agents from its first start.
#[cfg(unix)]
#[tokio::test]
async fn a_factory_that_ran_version_1_has_the_watcher_off_and_its_owner_is_told_once_how_to_turn_it_on() {
    let (mut rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    unguarded(&rig, &app).await;
    rig.stop().await;
    let before = "behaviour = replace(behaviour, '@4', '@1'), source = replace(source, '@4', '@1')";
    assert_eq!(crate::upgraded::left_as(&rig, "keep-moving", before), 1);
    rig.start().await;
    for _ in 0..5 {
        tick(&rig, &clock).await;
    }
    untouched(&rig, &card).await;
    rig.restart().await;
    tick(&rig, &clock).await;
    let said = told(&rig).await;
    let how = format!("{} record add {app} reminders title=Watcher find=watcher on=true", brand::CLI);
    assert!(matches!(said.as_slice(), [one] if one.contains("is off") && one.contains(&how)), "{said:?}");
    // And that is how it is turned on: the card, owed for over an hour, is asked about.
    let mark = rig.mark();
    enable(&rig, &app).await;
    tick(&rig, &clock).await;
    rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "stalled").await;
}

#[tokio::test]
async fn a_new_factory_is_told_nothing_of_a_watcher_it_never_had() {
    let (rig, clock, _) = factory().await;
    tick(&rig, &clock).await;
    assert!(told(&rig).await.is_empty());
}

#[tokio::test]
async fn an_agent_is_asked_only_where_whoever_wrote_the_rule_opens_all_it_opens() {
    let (rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    // Grace holds every right there is, and opens the application project alone. Nobody is left opening less than an
    // agent of theirs, so this one is kept to the shop first.
    rig.send("/api/agents/stalled/narrow", json!({})).await;
    let grace = crate::kept::person(&rig, "Grace").await;
    let id = grace.actor.strip_prefix("user:").unwrap();
    for scope in kernel::principal::watcher_scopes() {
        rig.node().app.studio.identity.give(id, &scope, &kernel::Principal::system()).await.unwrap();
    }
    let put = async |path: String, body: Value| {
        let (status, answer) = rig.call(Method::PUT, &path, Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    };
    put(format!("/api/projects/{app}/members/{}", grace.actor), json!({})).await;
    let members = rig.read("/api/members").await;
    for (workspace, of) in members["workspaces"].as_object().unwrap() {
        if of.get(&grace.actor).is_some() {
            put(format!("/api/workspaces/{workspace}/members/{}", grace.actor), json!({"reach":"named"}))
                .await;
        }
    }
    enable(&rig, &app).await;
    let rule = doing_rule(&rig, &app).await;
    let hers = json!({"fields":{"minutes":1,"work":"do as Grace says"}});
    let (status, answer) = rig.call(Method::PATCH, &rule, Some(&grace.token), Some(hers)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    for _ in 0..3 {
        tick(&rig, &clock).await;
    }
    untouched(&rig, &card).await;
    // It does not wait in silence: whoever made the shop is told, once, and not of whom.
    let said = crate::tells::lines(&rig, &rig.token, "reminder").await;
    let expected = format!("{card} waits for an agent that the watcher may not ask.");
    assert_eq!(said, [(expected, 1)]);
    let log = rows(&rig, &app, "stalls").await;
    assert!(matches!(log.as_slice(), [one] if one["data"]["action"] == "told" && one["data"]["agent"] == ""));
    // The same words, once somebody who opens the shop stands for them.
    let mark = rig.mark();
    patch(&rig, &rule, json!({"fields":{"minutes":1}})).await;
    tick(&rig, &clock).await;
    rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "stalled").await;
    assert!(fleets::given(&rig, "stalled").await.last().unwrap().contains("do as Grace says"));
}

/// What the factory itself writes on the card, as its stages do.
async fn written(rig: &Rig, card: &str, cells: Value) {
    let changes = studio::board::Changes::of(cells.as_object().unwrap().clone());
    let board = &rig.node().app.studio.board;
    board.update(card, changes, &kernel::Principal::system()).await.unwrap();
}

/// A round that has `stalled` asked, and the turn it is given waited out: only once that is over is it asked again.
async fn asked(rig: &Rig, clock: &ManualClock) {
    let mark = rig.mark();
    tick(rig, clock).await;
    rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "stalled").await;
}

/// A card a fleet's worker took and handed back for a person, come to rest.
async fn handed_back(rig: &Rig) -> String {
    fleets::shop(rig, json!({"reviewers":0})).await;
    let card = fleets::detailed(rig, "A shelf").await;
    let (mark, id) = (rig.mark(), card.clone());
    lanes::move_card(rig, &card, "ready", None).await;
    rig.event("card.left", move |e| e.seq > mark && e.data["card"] == id.as_str()).await;
    lanes::at_rest(rig, mark).await;
    let path = rig.read(&format!("/api/board/items/{card}/path")).await;
    assert_eq!(path["waits"], json!({"for":"person","to":"move","left":true}));
    card
}

const BLOCKED: [&str; 5] = ["swallow", "say", "The frame is done.", "say", "DECISION: blocked"];

#[tokio::test]
async fn a_card_its_worker_handed_back_for_a_person_is_left_alone_for_hours() {
    let (rig, clock, app) = factory_whose_worker(&BLOCKED).await;
    enable(&rig, &app).await;
    let card = handed_back(&rig).await;
    clock.advance(Duration::from_secs(1));
    for _ in 0..16 {
        tick(&rig, &clock).await;
    }
    let log = rows(&rig, &app, "stalls").await;
    assert!(log.is_empty(), "{log:?}");
    let item = fleets::card(&rig, &card).await;
    assert_eq!((&item["status"], &item["assignee"]), (&json!("doing"), &json!("agent:shop-worker-1")));
    assert_eq!(fleets::given(&rig, "shop-worker-1").await.len(), 1, "the turn it handed the card back in");
}

#[tokio::test]
async fn a_card_sent_on_is_its_agents_again_and_asked_about_an_hour_after() {
    let (rig, clock, app) = factory_whose_worker(&BLOCKED).await;
    enable(&rig, &app).await;
    let card = handed_back(&rig).await;
    clock.advance(Duration::from_secs(1));
    for _ in 0..5 {
        tick(&rig, &clock).await;
    }
    // What a person's word leaves on the card, with nothing begun of it: just what the watcher is there for.
    written(&rig, &card, json!({"again":["answer","Go on."]})).await;
    for _ in 0..4 {
        tick(&rig, &clock).await;
    }
    assert!(rows(&rig, &app, "stalls").await.is_empty(), "its hour is not up");
    assert_eq!(fleets::given(&rig, "shop-worker-1").await.len(), 1);
    let mark = rig.mark();
    tick(&rig, &clock).await;
    rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "shop-worker-1").await;
    let log = rows(&rig, &app, "stalls").await;
    assert!(
        matches!(log.as_slice(), [one] if one["data"]["action"] == "asked" && one["data"]["place"] == card)
    );
}

#[tokio::test]
async fn a_card_that_stalls_twice_is_put_back_once_and_the_second_time_its_owner_is_told() {
    let (rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    patch(&rig, &doing_rule(&rig, &app).await, json!({"fields":{"minutes":1}})).await;
    enable(&rig, &app).await;
    let actions = async |action: &str| {
        let log = rows(&rig, &app, "stalls").await;
        log.iter().filter(|row| row["data"]["action"] == action).count()
    };
    for stalls in 1..=2 {
        for _ in 0..2 {
            asked(&rig, &clock).await;
            // What the factory keeps on the card for itself is no sign that its agent acted.
            written(&rig, &card, json!({"plan":format!("Looked at {stalls}.")})).await;
        }
        assert_eq!(actions("asked").await, 2 * stalls);
        let round = tick(&rig, &clock).await;
        assert_eq!((actions("returned").await, actions("told").await), (1, stalls - 1), "{round}");
        if stalls == 1 {
            assert_eq!(fleets::card(&rig, &card).await["status"], "ready");
            // Taken up again as a fleet does it, by no person: a visit of its own.
            written(&rig, &card, json!({"assignee":"agent:stalled"})).await;
            let board = &rig.node().app.studio.board;
            board.move_to(&card, "doing", None, &kernel::Principal::system()).await.unwrap();
        }
    }
    let item = fleets::card(&rig, &card).await;
    assert_eq!((&item["status"], &item["assignee"]), (&json!("doing"), &json!("agent:stalled")));
    let said = crate::tells::lines(&rig, &rig.token, "reminder").await;
    assert!(
        matches!(said.as_slice(), [(one, 1)] if one.contains(&card) && one.contains("put back to Ready before"))
    );
    // Moved by a person since, it may be put back again.
    lanes::move_card(&rig, &card, "ready", None).await;
    lanes::move_card(&rig, &card, "doing", None).await;
    for _ in 0..2 {
        asked(&rig, &clock).await;
    }
    tick(&rig, &clock).await;
    assert_eq!((actions("returned").await, actions("told").await), (2, 1));
}

/// A round that is about to put a card back stands still between what it read and what it does, while the card is
/// `handed` back for a person, or is not: how the return ended.
async fn returned_after_a_pause(handed: bool) -> (Value, Value) {
    let (mut rig, clock, app) = factory().await;
    fleets::shop(&rig, json!({"reviewers":0})).await;
    let agent = json!({"name":"stalled","adapter":"writer","project":"shop","template":"helper"});
    rig.send("/api/agents", agent).await;
    let card = fleets::detailed(&rig, "A shelf").await;
    patch(&rig, &format!("/api/board/items/{card}"), json!({"assignee":"agent:stalled"})).await;
    let (mark, id) = (rig.mark(), card.clone());
    lanes::move_card(&rig, &card, "doing", None).await;
    rig.event("board.item.updated", move |e| {
        let changed =
            e.data["changed"].as_array().is_some_and(|changed| changed.iter().any(|one| one == "taken"));
        e.seq > mark && e.data["id"] == id.as_str() && changed
    })
    .await;
    let rule = json!({"fields":{"minutes":0,"asks":0}});
    patch(&rig, &doing_rule(&rig, &app).await, rule).await;
    enable(&rig, &app).await;
    let source = r#"
var meta={name:"std/keep-moving",version:"paused",ends:["on"],
  does:["activity.read","board.return"],holds:["board:read"]};
function next(v) {
  var ended={}, steps=[{key:"begin",do:"wait",with:{"for":"1m"}}];
  (v.done||[]).forEach(function(d){ if (d.status!=="in hand") ended[d.key]=d; });
  if (!ended.begin) return {do:steps};
  steps.push({key:"read",do:"activity.read",with:{}});
  if (!ended.read) return {do:steps};
  steps.push({key:"pause",do:"wait",with:{"for":"1m"}});
  if (!ended.pause) return {do:steps};
  var card=ended.read.output.cards.filter(function(c){return c.status==="doing";})[0];
  steps.push({key:"act-0",do:"board.return",must:false,with:{agent:"stalled",id:card.id,moves:card.moves}});
  return ended["act-0"] ? {end:"on"} : {do:steps};
}"#;
    rig.send("/api/blueprints", json!({"source":source})).await;
    let mark = rig.mark();
    rig.restart().await;
    let waits = async |step: &'static str| {
        rig.event("step.waiting", move |e| e.seq > mark && e.source.step.as_deref() == Some(step)).await;
    };
    waits("begin").await;
    // The fleet's from here, and only now: one it finds so as it starts is taken up again.
    written(&rig, &card, json!({"taken":"ready"})).await;
    clock.advance(Duration::from_secs(60));
    waits("pause").await;
    if handed {
        written(&rig, &card, json!({"again":["left","The frame is done."]})).await;
    }
    clock.advance(Duration::from_secs(60));
    let ended = rig
        .event("run.finished", move |e| e.seq > mark && e.data["blueprint"] == "std/keep-moving@paused")
        .await;
    let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_ref().unwrap())).await;
    let act = run["steps"].as_array().unwrap().iter().find(|step| step["step"] == "act-0").cloned();
    (act.unwrap_or_else(|| panic!("nothing was put back: {run}")), fleets::card(&rig, &card).await)
}

#[tokio::test]
async fn a_card_handed_back_as_a_round_is_about_to_put_it_back_stays_where_it_is() {
    let (act, card) = returned_after_a_pause(true).await;
    assert!(act["error"].as_str().is_some_and(|why| why.contains("come to wait for somebody else")), "{act}");
    assert_eq!((&card["status"], &card["assignee"]), (&json!("doing"), &json!("agent:stalled")));
    // The same round puts back a card that was not.
    let (act, _) = returned_after_a_pause(false).await;
    assert_eq!(act["output"]["status"], "ready", "{act}");
}

#[tokio::test]
async fn nothing_of_a_projects_rules_or_team_reaches_the_watcher_but_the_word_a_card_waits_for() {
    let (rig, clock, app) = factory().await;
    enable(&rig, &app).await;
    fleets::shop(&rig, json!({"reviewers":0})).await;
    let team = json!({"title":"nightowls","role":"nightowl","count":0,"adapter":"writer"});
    fleets::add_row(&rig, "agents", team).await;
    let rule = json!({"title":"Carpentry","column":"draft","does":"work","role":"nightowl","pass":"ready"});
    fleets::add_row(&rig, "stages", rule).await;
    let press = json!({"title":"Varnished","column":"ready","holds":true});
    fleets::add_row(&rig, "actions", press).await;
    let agent = json!({"name":"stalled","adapter":"writer","project":"shop","template":"helper"});
    rig.send("/api/agents", agent).await;
    // One card its column holds until that is pressed, and one that is owed and so asked about.
    let held = fleets::detailed(&rig, "A shelf").await;
    lanes::move_card(&rig, &held, "ready", None).await;
    let owed = fleets::detailed(&rig, "A door").await;
    patch(&rig, &format!("/api/board/items/{owed}"), json!({"assignee":"agent:stalled"})).await;
    lanes::move_card(&rig, &owed, "doing", None).await;
    patch(&rig, &doing_rule(&rig, &app).await, json!({"fields":{"minutes":0}})).await;
    let before = rig.mark();
    asked(&rig, &clock).await;
    let round = tick(&rig, &clock).await;
    let read = round["steps"].as_array().unwrap().iter().find(|step| step["step"] == "read").unwrap();
    let cards = read["output"]["cards"].as_array().unwrap();
    let waits = |id: &str| cards.iter().find(|card| card["id"] == id).unwrap()["waits"].clone();
    assert_eq!((waits(&held), waits(&owed)), (json!("press"), Value::Null));
    let all = rig.read("/api/processes?limit=0").await;
    let watcher =
        all["instances"].as_array().unwrap().iter().find(|one| one["key"] == "keep-moving").unwrap();
    let kept = rig.read(&format!("/api/processes/{}", watcher["id"].as_str().unwrap())).await;
    // Of what the round's run, its steps and its agent's turn said, everything after the rows were written.
    let query = journal::EventQuery {
        after: before,
        topics: "run.*,step.*,agent.turn.queued,inbox.*,record.created".into(),
        limit: 10_000,
        ..Default::default()
    };
    let mine = |event: &&kernel::Event| event.source.instance.as_deref() == watcher["id"].as_str();
    let events: Vec<String> =
        rig.said(query).await.iter().filter(mine).map(|event| event.data.to_string()).collect();
    let prompts = fleets::given(&rig, "stalled").await;
    assert!(!prompts.is_empty() && !events.is_empty());
    for (what, handed) in [
        ("its round", round.to_string()),
        ("what it keeps", kept.to_string()),
        ("the prompts", prompts.join("\n")),
        ("what was said", events.join("\n")),
    ] {
        for name in ["carpentry", "nightowl", "varnished"] {
            assert!(!handed.to_lowercase().contains(name), "{what} says `{name}`: {handed}");
        }
    }
}

#[tokio::test]
async fn a_limit_for_a_day_on_the_switch_leaves_the_rest_for_the_next() {
    let (rig, clock, app) = factory().await;
    unattended(&rig).await;
    patch(&rig, &doing_rule(&rig, &app).await, json!({"fields":{"minutes":1}})).await;
    let switch = json!({"fields":{"title":"Watcher","find":"watcher","on":true,"asks":1}});
    rig.send(&format!("/api/collections/{app}/reminders/records"), switch).await;
    let mark = rig.mark();
    tick(&rig, &clock).await;
    rig.event("agent.turn.finished", move |e| e.seq > mark && e.data["slot"] == "stalled").await;
    for _ in 0..2 {
        tick(&rig, &clock).await;
    }
    assert_eq!(rows(&rig, &app, "stalls").await.len(), 1);
    assert!(matches!(told(&rig).await.as_slice(), [one] if one.contains("1 is its limit for a day")));
    // The next day it asks the second time, which the first day had no room for.
    let mark = rig.mark();
    clock.advance(Duration::from_secs(24 * 60 * 60));
    finished(&rig, mark).await;
    assert_eq!(rows(&rig, &app, "stalls").await.len(), 2);
}

#[tokio::test]
async fn a_table_somebody_made_and_called_reminders_does_not_keep_the_daemon_from_starting() {
    let (mut rig, _, app) = factory().await;
    rig.stop().await;
    let changed: usize = databases(&rig, &app)
        .iter()
        .map(|db| db.execute("UPDATE collections SET owner = NULL WHERE name = 'reminders'", []).unwrap())
        .sum();
    assert_eq!(changed, 1);
    rig.start().await;
    assert_eq!(rows(&rig, &app, "reminders").await.len(), 4);
}

#[tokio::test]
async fn an_unguarded_opt_in_is_not_carried_over_by_an_upgrade() {
    let (mut rig, clock, app) = factory().await;
    let card = unattended(&rig).await;
    unguarded(&rig, &app).await;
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
