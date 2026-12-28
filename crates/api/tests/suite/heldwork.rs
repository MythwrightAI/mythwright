//! One project's work stopped and started again by a press (decision 0048), with a fleet at work: asked first what to
//! do with what is at work; terminated, its agent's turn is ended where it is and begun again once, as it is started;
//! stopped safely, the turn finishes and nothing after it begins; a command of a blueprint of its own runs again from its
//! start; its board goes on meanwhile, and what is moved there begins nothing; what a person asks an agent themself is
//! answered; a key that may do this and nothing else does it, and is said; and a daemon stopped meanwhile keeps it so.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, change, given, shop};
use crate::kept::{key, person};
use crate::lanes::{git, move_card, moved};
use crate::restarted::{in_hand, rig};

async fn press(rig: &Rig, token: &str, mut body: Value) -> (StatusCode, Value) {
    body["project"] = json!("shop");
    rig.call(Method::POST, "/api/work", Some(token), Some(body)).await
}

async fn stands(rig: &Rig) -> Value {
    rig.read("/api/work?project=shop").await["stopped"].clone()
}

/// How many turns of `slot` there are with `status`.
async fn turns(rig: &Rig, slot: &str, status: &str) -> usize {
    let all = rig.node().app.agents.turns(slot, 100).await.unwrap();
    all.iter().filter(|turn| turn.status == status).count()
}

#[tokio::test]
async fn a_projects_work_stopped_with_a_card_in_hand_is_kept_and_taken_up_once_as_it_is_started() {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (mut rig, mut held) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    // Even a turn whose program outlives the daemon is ended, and one that was to be left after a restart is begun
    // again: it is no restart.
    change(&rig, "agents", "worker", json!({ "outlives": "on" })).await;
    change(&rig, "stages", "work", json!({ "after_restart": "leave" })).await;
    let (id, asked) = in_hand(&rig, &mut held).await;

    // Asked first, with what is at work; nothing is stopped meanwhile.
    let (status, asked_first) = press(&rig, &rig.token, json!({ "to": "stopped", "wait": true })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{asked_first}");
    assert!(asked_first.to_string().contains("shop-worker-1 is working on"), "{asked_first}");
    assert!(stands(&rig).await.is_null());
    let body = json!({ "to": "stopped", "how": "terminate", "wait": true });
    let (status, now) = press(&rig, &rig.token, body).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    assert_eq!(
        (&now["stopped"]["stands"], &now["stopped"]["by_name"]),
        (&json!("held"), &json!("Ada")),
        "{now}"
    );
    assert!(now.get("said").is_none(), "std/pause did it: {now}");
    let ended = rig.event("project.held", |event| event.data["project"] == "shop").await;
    let path = rig.read(&format!("/api/board/items/{id}/path")).await;
    assert_eq!(path["now"]["holder"]["actor"], "agent:shop-worker-1");
    assert!(ended.data["ended"].to_string().contains("shop-worker-1's turn"), "{}", ended.data);
    assert_eq!(
        (turns(&rig, "shop-worker-1", "running").await, turns(&rig, "shop-worker-1", "queued").await),
        (0, 1)
    );

    // Its board goes on: another card is added and made ready, and nobody is given it. And the daemon is started again.
    let other = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &other, "ready", None).await;
    rig.restart().await;
    assert_eq!(stands(&rig).await["stands"], "held", "it is held still");
    assert_eq!(rig.read(&format!("/api/records/{other}")).await["data"]["status"], "ready");
    let listed = rig.read("/api/projects").await;
    let listed =
        listed["projects"].as_array().unwrap().iter().find(|one| one["id"] == "shop").unwrap().clone();
    assert_eq!(listed["stopped"]["by_name"], "Ada", "said with the project: {listed}");
    assert_eq!(held.asked("work"), 1, "nothing was begun");
    // Somebody who applies something for it is told why not.
    let apply =
        json!({ "blueprint": "std/run", "project": "shop", "params": { "project": "shop", "item": id } });
    let (status, refused) = rig.post("/api/apply", apply).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused.to_string().contains("project start shop"), "{refused}");

    let (status, now) = press(&rig, &rig.token, json!({ "to": "on" })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");
    held.until_asked("work", 2).await;
    held.work();
    moved(&rig, &id, "review", asked).await;
    moved(&rig, &other, "review", asked).await;
    assert!(git(&dir, &["log", "--format=%s", "-1", &format!("lane/{id}")]).starts_with(&format!("{id}: ")));
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 2, "a turn a card, each once");
    assert_eq!(held.asked("work"), 3, "the one that was ended was begun once more");
    assert!(stands(&rig).await.is_null());
}

#[tokio::test]
async fn what_a_person_asks_an_agent_themself_is_answered_while_the_work_is_stopped_and_what_work_asks_waits()
{
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let agent = json!({ "name": "scout", "adapter": "builtin", "project": "shop", "channel": "shop", "scopes": ["channels"] });
    rig.send("/api/agents", agent).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/scout/token")).unwrap();
    let (_, now) = press(&rig, &rig.token, json!({ "to": "stopped", "wait": true })).await;
    assert_eq!(now["stopped"]["stands"], "held", "nothing was at work, so nothing was asked: {now}");

    // Ada speaks to the worker in the channel: its turn is begun, and goes on though the work is stopped.
    let said =
        rig.send("/api/channels/shop/messages", json!({ "body": "@shop-worker-1 how is it going?" })).await;
    let message = said["id"].as_str().or(said["message"]["id"].as_str()).unwrap().to_string();
    let asked = message.clone();
    rig.event("agent.turn.started", move |event| event.data["reply_to"] == asked.as_str()).await;
    held.until_asked("work", 1).await;
    held.work();
    rig.event("agent.turn.finished", move |event| event.data["reply_to"] == message.as_str()).await;

    // The same words said by an agent are work, and wait.
    let mark = rig.mark();
    let body = json!({ "body": "@shop-worker-1 how is it going? This is urgent" });
    let (status, said) =
        rig.call(Method::POST, "/api/channels/shop/messages", Some(token.trim()), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    rig.event("agent.turn.queued", |event| event.seq > mark && event.data["slot"] == "shop-worker-1").await;
    assert_eq!(turns(&rig, "shop-worker-1", "queued").await, 1);
    let (_, now) = press(&rig, &rig.token, json!({ "to": "on" })).await;
    assert_eq!(now["started"], true, "{now}");
    rig.event("agent.turn.started", |event| event.seq > mark && event.data["slot"] == "shop-worker-1").await;
}

#[tokio::test]
async fn a_key_that_holds_this_alone_stops_and_starts_the_work_and_does_nothing_else_and_the_record_says_whose_it_is()
 {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, _held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let app = key(&rig, &rig.token, &["projects:stop", "projects:start"]).await;
    let (status, refused) = rig.call(Method::GET, "/api/projects", Some(&app), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // One that may stop it may not start it by that.
    let stops = key(&rig, &rig.token, &["projects:stop"]).await;
    let (status, now) = press(&rig, &stops, json!({ "to": "stopped", "for": "1h" })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let holding = rig.event("project.holding", |event| event.data["project"] == "shop").await;
    assert_eq!(holding.data["by_name"], "Ada", "the person who pressed: {}", holding.data);
    assert!(holding.data["through"] == "key" && holding.data["until"].is_i64(), "{}", holding.data);
    rig.event("project.held", |event| event.data["project"] == "shop").await;
    let (status, refused) = press(&rig, &stops, json!({ "to": "on" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, now) = press(&rig, &app, json!({ "to": "on" })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");

    // Somebody who does not hold it is refused, and one who does not open the project is not told of it.
    let nell = person(&rig, "Nell").await;
    let reads = key(&rig, &nell.token, &["projects:read"]).await;
    let (status, refused) = press(&rig, &reads, json!({ "to": "stopped" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(stands(&rig).await.is_null());
}

#[tokio::test]
async fn a_safe_stop_lets_the_agent_finish_its_turn_and_begins_nothing_after_it_until_the_work_is_started() {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (id, asked) = in_hand(&rig, &mut held).await;
    let standing = rig.read("/api/work?project=shop").await;
    assert_eq!(standing["state"], "on", "{standing}");
    assert!(standing["at_work"]["cut"].to_string().contains("shop-worker-1 is working on"), "{standing}");

    let (status, now) = press(&rig, &rig.token, json!({ "to": "stopped", "how": "safe" })).await;
    assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("stopping")), "{now}");
    // Another card made ready meanwhile is given to nobody.
    let other = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &other, "ready", None).await;
    // The agent finishes its turn, and then the work is stopped, nothing cut.
    held.work();
    let ended = rig.event("project.held", |event| event.data["project"] == "shop").await;
    assert_eq!(ended.data["ended"], json!([]), "{}", ended.data);
    assert_eq!(rig.read(&format!("/api/records/{other}")).await["data"]["status"], "ready");
    assert_eq!(held.asked("work"), 1, "nothing more was begun");

    let (status, now) = press(&rig, &rig.token, json!({ "to": "on" })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");
    moved(&rig, &id, "review", asked).await;
    held.until_asked("work", 2).await;
    held.work();
    moved(&rig, &other, "review", asked).await;
    assert_eq!(held.asked("work"), 2, "the finished turn was not begun again");
}

#[tokio::test]
async fn the_services_its_work_started_stop_with_it_and_start_again_as_it_goes_on_unless_its_blueprint_keeps_them()
 {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, _held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let hosts = "\
blueprint: hosts
permissions: [fleet]
steps:
  up: { do: service.start, with: { name: shop-web, cmd: IDLES, restart: never } }
"
    .replace("IDLES", &crate::standin::cmd(&["idle"]));
    let said = rig.send("/api/apply", json!({ "source": hosts, "project": "shop", "wait": true })).await;
    assert_eq!(said["finished"]["status"], "ok", "{said}");
    let hosting = rig.node().app.hosting.clone();
    let web = || hosting.services().into_iter().find(|one| one.name == "shop-web").unwrap();
    let pid = web().pid;

    let (status, now) =
        press(&rig, &rig.token, json!({ "to": "stopped", "how": "terminate", "wait": true })).await;
    assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("stopped")), "{now}");
    let held = rig.event("project.held", |event| event.data["project"] == "shop").await;
    assert!(held.data["ended"].to_string().contains("the service `shop-web`"), "{}", held.data);
    assert!(!web().status.is_up(), "it was stopped");

    let mark = rig.mark();
    let (status, now) = press(&rig, &rig.token, json!({ "to": "on" })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");
    rig.event("service.started", |event| event.seq > mark && event.data["service"] == "shop-web").await;
    assert!(web().status.is_up() && web().pid != pid, "started again as it was");

    // A blueprint that stops it keeping its services leaves them as they are.
    let pid = web().pid;
    let mark = rig.mark();
    let params = json!({ "project": "shop", "does": "stop", "services": "keep" });
    rig.send("/api/apply", json!({ "blueprint": "std/pause", "params": params })).await;
    rig.event("project.held", |event| event.seq > mark && event.data["project"] == "shop").await;
    assert!(web().status.is_up() && web().pid == pid, "it goes on");
}

#[tokio::test]
async fn every_project_is_stopped_and_started_by_one_press_and_asked_about_first_where_one_has_work_in_hand()
{
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    rig.send("/api/projects", json!({ "name": "Yard", "bare": true, "set_up": false })).await;
    let (id, asked) = in_hand(&rig, &mut held).await;
    let all = |body: Value| rig.call(Method::POST, "/api/work", Some(&rig.token), Some(body));

    let (status, asked_first) = all(json!({ "to": "stopped" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{asked_first}");
    assert!(asked_first.to_string().contains("Stopping `shop`"), "{asked_first}");
    let (status, now) = all(json!({ "to": "stopped", "how": "terminate", "wait": true })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let every = rig.read("/api/work").await;
    let states: Vec<(String, String)> = every["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["project"].as_str().unwrap().to_string(), one["state"].as_str().unwrap().to_string()))
        .collect();
    assert!(states.iter().all(|(_, state)| state == "stopped"), "{states:?}");
    assert!(states.iter().any(|(project, _)| project == "yard"), "{states:?}");

    let (status, now) = all(json!({ "to": "on" })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    held.until_asked("work", 2).await;
    held.work();
    moved(&rig, &id, "review", asked).await;
    let every = rig.read("/api/work").await;
    assert!(every["projects"].as_array().unwrap().iter().all(|one| one["state"] == "on"), "{every}");
}

/// The priority the program numbered `pid` runs at, as the system says.
fn nice_of(pid: u32) -> i64 {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let after = stat.rsplit_once(')').unwrap().1;
    after.split_whitespace().nth(16).unwrap().parse().unwrap()
}

#[tokio::test]
async fn work_turned_down_by_an_applications_key_runs_its_programs_low_holds_its_commands_and_is_back_on_in_time()
 {
    if crate::kept_ways::one_journal() || !cfg!(target_os = "linux") {
        return;
    }
    let (rig, _held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let hosts = "\
blueprint: hosts
permissions: [fleet]
steps:
  up: { do: service.start, with: { name: shop-web, cmd: IDLES, restart: never } }
"
    .replace("IDLES", &crate::standin::cmd(&["idle"]));
    rig.send("/api/apply", json!({ "source": hosts, "project": "shop", "wait": true })).await;
    let pid = rig.node().app.hosting.services().into_iter().find(|one| one.name == "shop-web").unwrap().pid;
    // As low as std/pause is told, which a factory may change; the suite may itself run low, and nothing is raised.
    let before = nice_of(pid);
    let params = json!({ "project": "shop", "does": "quiet", "nice": 19, "quiet_for": "1h" });
    // Waited for to its end, which is once each part was told.
    let said =
        rig.send("/api/apply", json!({ "blueprint": "std/pause", "params": params, "wait": true })).await;
    assert_eq!(said["finished"]["status"], "ok", "{said}");
    assert_eq!(nice_of(pid), 19, "what runs for it runs low, from {before}");

    // An application's key may turn it down, and no more.
    let app = key(&rig, &rig.token, &["projects:quiet"]).await;
    let (status, refused) = press(&rig, &app, json!({ "to": "stopped" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, now) = press(&rig, &app, json!({ "to": "quiet", "for": "1h" })).await;
    assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("quiet")), "{now}");
    assert_eq!(now["quiet"]["by_name"], "Ada", "the person whose key it is: {now}");

    // A command waits, and goes once it is back on.
    let builds = format!(
        "blueprint: builds\npermissions: [shell]\nsteps:\n  build: {{ do: shell, with: {{ cmd: {} }} }}\n",
        crate::standin::cmd(&["say", "built"])
    );
    let applied = rig.send("/api/apply", json!({ "source": builds, "project": "shop" })).await;
    let run = applied["run"].as_str().unwrap().to_string();
    let waits = rig.event("step.waiting", |event| event.data["quiet"] == true).await;
    assert!(waits.data["until"].is_i64(), "{}", waits.data);
    assert_eq!(rig.read(&format!("/api/runs/{run}")).await["status"], "running");
    let (status, now) = press(&rig, &app, json!({ "to": "on" })).await;
    assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("on")), "{now}");
    rig.event("run.finished", |event| event.source.run.as_deref() == Some(run.as_str())).await;

    // Asked for again for a moment, it is back on by itself after it.
    press(&rig, &app, json!({ "to": "quiet", "for": "1s" })).await;
    let over = rig.event("project.quiet_over", |event| event.data["pressed"] == false).await;
    assert_eq!(over.data["project"], "shop");
    assert_eq!(rig.read("/api/work?project=shop").await["state"], "on");
}

#[tokio::test]
async fn work_turned_down_begins_no_more_of_its_agents_turns_at_once_than_it_lets() {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    change(&rig, "agents", "worker", json!({ "count": 2 })).await;
    let params =
        json!({ "project": "shop", "does": "quiet", "quiet_for": "1h", "at_once": 1, "heavy": "go" });
    rig.send("/api/apply", json!({ "blueprint": "std/pause", "params": params })).await;
    rig.event("project.quiet", |event| event.data["project"] == "shop").await;

    let (first, second) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    move_card(&rig, &first, "ready", None).await;
    held.until_asked("work", 1).await;
    move_card(&rig, &second, "ready", None).await;
    rig.event("agent.turn.queued", |event| event.data["slot"] == "shop-worker-2").await;
    // The second worker's turn waits while the first is at work: one at a time.
    assert_eq!(held.asked("work"), 1, "one at a time");
    assert_eq!(turns(&rig, "shop-worker-2", "queued").await, 1);
    held.work();
    held.until_asked("work", 2).await;
    held.work();
    moved(&rig, &first, "review", 0).await;
    moved(&rig, &second, "review", 0).await;
}

async fn removed_card(stopped: bool, restart: bool) {
    if stopped && crate::kept_ways::one_journal() {
        return;
    }
    let (mut rig, mut held) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let (id, asked) = in_hand(&rig, &mut held).await;
    let lane = dir.join(".lanes").join(&id);
    std::fs::write(lane.join("draft"), "unfinished").unwrap();
    if stopped {
        let body = json!({ "to": "stopped", "how": "terminate", "wait": true });
        let (_, now) = press(&rig, &rig.token, body).await;
        assert_eq!(now["stopped"]["stands"], "held", "{now}");
    }
    let trash = if restart {
        // Stop between the board write and the door calling off the turn.
        let gone = rig.node().app.studio.board.remove(&id, &kernel::Principal::system()).await.unwrap();
        rig.restart().await;
        gone.trash.unwrap()
    } else {
        let (status, gone) =
            rig.call(Method::DELETE, &format!("/api/board/items/{id}"), Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{gone}");
        gone["trash"].as_str().unwrap().to_string()
    };
    if stopped {
        let (_, now) = press(&rig, &rig.token, json!({ "to": "on" })).await;
        assert_eq!(now["started"], true, "{now}");
    }
    let card = id.clone();
    rig.event("agent.turn.finished", move |event| {
        event.seq > asked && event.data["card"] == card && event.data["called_off"] == true
    })
    .await;
    let (status, restored) =
        rig.call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    let other = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &other, "ready", None).await;
    held.work();
    moved(&rig, &other, "review", asked).await;
    assert_eq!(held.asked("work"), 2);
    let starts = journal::EventQuery { topics: "agent.turn.started".into(), ..Default::default() };
    let thread = format!("lane:{id}");
    let events = rig.said(starts).await;
    assert_eq!(events.iter().filter(|event| event.data["thread"] == thread).count(), 1);
    assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"]["status"], "doing");
    assert_eq!(git(&lane, &["branch", "--show-current"]).trim(), format!("lane/{id}"));
    assert_eq!(std::fs::read_to_string(lane.join("draft")).unwrap(), "unfinished");
}

#[tokio::test]
async fn a_removed_card_ends_the_turn_and_keeps_its_branch() {
    removed_card(false, false).await;
}

#[tokio::test]
async fn a_removed_card_is_not_taken_up_on_start() {
    removed_card(true, false).await;
}

#[tokio::test]
async fn a_removed_card_is_not_taken_up_on_start_after_a_restart() {
    removed_card(true, true).await;
}

#[tokio::test]
async fn a_removed_card_in_hand_is_not_begun_again_as_the_daemon_starts() {
    let (mut rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (id, asked) = in_hand(&rig, &mut held).await;
    let kept = rig.kept_in("shop");
    rig.stop().await;

    // As in restarted.rs, leave the daemon a running turn whose card changed
    // before its stage could hear. No removal handler can win the race here.
    let db = journal::Db::open(&kept).unwrap();
    let card = id.clone();
    let rows = db
        .call(move |connection| connection.execute("DELETE FROM records WHERE id = ?1", [card]))
        .await
        .unwrap();
    assert_eq!(rows, 1);
    db.close();
    db.closed().await;
    rig.start().await;
    rig.event("agent.turn.finished", move |event| {
        event.seq > asked && event.data["card"] == id && event.data["called_off"] == true
    })
    .await;
    let starts =
        journal::EventQuery { topics: "agent.turn.started".into(), after: asked, ..Default::default() };
    assert!(rig.said(starts).await.iter().all(|event| event.data["slot"] != "shop-worker-1"));
    assert_eq!(held.asked("work"), 1);
}

async fn read_once_when_back_on(expected: &str) {
    if crate::kept_ways::one_journal() {
        return;
    }
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    if expected == "quiet" {
        let (status, now) = press(&rig, &rig.token, json!({ "to": "quiet", "for": "1h" })).await;
        assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("quiet")), "{now}");
    }
    let stop = json!({ "to": "stopped", "how": "terminate", "wait": true });
    let (status, now) = press(&rig, &rig.token, stop).await;
    assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("stopped")), "{now}");
    let (status, now) = press(&rig, &rig.token, json!({ "to": "on" })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");
    rig.event("project.back_on", |event| event.data["project"] == "shop").await;
    let work = rig.read("/api/work?project=shop").await;
    assert_eq!(work["state"], expected, "{work}");
}

#[tokio::test]
async fn work_is_on_when_back_on_is_heard() {
    read_once_when_back_on("on").await;
}

#[tokio::test]
async fn work_still_turned_down_is_quiet_when_back_on_is_heard() {
    read_once_when_back_on("quiet").await;
}

#[tokio::test]
async fn a_failed_start_tells_the_person_and_work_is_stopped_until_the_next_press() {
    if crate::kept_ways::one_journal() {
        return;
    }
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let stop = json!({ "to": "stopped", "how": "terminate", "wait": true });
    let start = json!({ "to": "on" });
    let work = "/api/work?project=shop";
    let (status, now) = press(&rig, &rig.token, stop.clone()).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    rig.event("project.held", |event| event.data["project"] == "shop").await;
    let held = rig.read(work).await;
    assert_eq!(held["state"], "stopped");

    let shop = rig.node().app.journal.of_project("shop").unwrap();
    shop.db().call(|db| db.execute_batch("CREATE TEMP TABLE instances (id TEXT)")).await.unwrap();
    let (status, answer) = press(&rig, &rig.token, start.clone()).await;
    assert!(status.is_server_error(), "{answer}");
    let failed = rig.event("project.start_failed", |event| event.data["project"] == "shop").await;
    assert_eq!(rig.read(work).await, held);
    let why = answer["error"]["message"].as_str().unwrap();
    assert!(why.contains("no such column") && why.contains("press Start again"), "{why}");
    assert_eq!(failed.data["error"], why);
    shop.db().call(|db| db.execute_batch("DROP TABLE temp.instances")).await.unwrap();

    let (status, now) = press(&rig, &rig.token, stop).await;
    assert_eq!((status, &now["state"]), (StatusCode::OK, &json!("stopped")), "{now}");
    let (status, now) = press(&rig, &rig.token, start).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");
    rig.event("project.back_on", |event| event.data["project"] == "shop").await;
    assert_eq!(rig.read(work).await["state"], "on");
}
