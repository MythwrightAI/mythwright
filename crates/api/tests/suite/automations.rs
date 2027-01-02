//! Automations of a table (`automations`, `std/automations`), through the
//! daemon: a row that comes to match told to somebody in their inbox once,
//! and once more for the next; a notice in the inbox, a channel and a field of the row;
//! nothing for a row that does not match, with no run begun for it; one
//! that may not do what it says refused as it is made, and held as it acts
//! where whoever made it may no longer; a limit in an hour; a chain of them
//! cut; one that sets a field never setting itself off; tried on a row with
//! nothing done; and a daemon stopped anywhere telling it once.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;

const BASE: &str = "/api/projects/shop/automations";

/// Shop, with a table of builds its rows of which a script writes.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    table(rig, "builds").await;
}

async fn table(rig: &Rig, name: &str) {
    let params = json!({ "name": name, "layout": "table" });
    let key = format!("table-{name}");
    let made =
        json!({ "blueprint": "std/table", "project": "shop", "key": key, "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    for (label, kind) in [("Seconds", "number"), ("State", "text")] {
        let path = format!("/api/collections/shop/{name}/fields");
        rig.send(&path, json!({ "label": label, "kind": kind })).await;
    }
}

/// A build added: its row's id.
async fn build(rig: &Rig, title: &str, seconds: i64) -> String {
    let fields = json!({ "title": title, "seconds": seconds });
    let added = rig.send("/api/collections/shop/builds/records", json!({ "fields": fields })).await;
    added["id"].as_str().unwrap_or_else(|| panic!("{added}")).to_string()
}

async fn change(rig: &Rig, id: &str, fields: Value) {
    let path = format!("/api/records/{id}");
    let (status, answer) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": fields }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

fn slow() -> Value {
    json!([{ "field": "seconds", "is": "gt", "value": 1200 }])
}

/// What is sent to make one: `then` when a build is slow.
fn slowly(then: Value) -> Value {
    json!({
        "title": "Slow builds", "table": "builds", "when": "matches",
        "if": slow().to_string(), "then": then.to_string(),
    })
}

async fn me(rig: &Rig) -> String {
    rig.read("/api/me").await["actor"].as_str().unwrap().to_string()
}

/// Waits for what the write of `record` sets off to be done: what came of it.
async fn acted(rig: &Rig, mark: u64, record: &str) -> String {
    let event =
        rig.event("automation.acted", |event| event.seq > mark && event.data["record"] == record).await;
    event.data["came"].as_str().unwrap().to_string()
}

/// The lines of the owner's inbox an automation told, the newest first.
async fn lines(rig: &Rig) -> Vec<Value> {
    let inbox = rig.read("/api/inbox").await;
    let lines = inbox["lines"].as_array().unwrap_or_else(|| panic!("{inbox}")).clone();
    lines.into_iter().filter(|line| line["why"].as_str().unwrap().starts_with("automation:")).collect()
}

async fn one(rig: &Rig) -> Value {
    rig.read(BASE).await["automations"][0].clone()
}

#[tokio::test]
async fn a_row_that_comes_to_match_is_told_once_and_one_that_does_not_begins_no_run() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let before = build(&rig, "before", 2000).await;
    let me = me(&rig).await;
    let then = json!([{ "do": "tell", "to": [me], "says": "{Title} took {Seconds} seconds" }]);
    let made = rig.send(BASE, slowly(then)).await;
    assert_eq!(made["id"], "shop-automations-1", "{made}");
    assert_eq!(one(&rig).await["wrong"], Value::Null, "{}", one(&rig).await);
    assert_eq!(rig.read(BASE).await["running"], true);

    // A row there before it was made is not acted on, nor one that does not match.
    change(&rig, &before, json!({ "seconds": 2100 })).await;
    build(&rig, "quick", 900).await;
    let runs = rig.count_of("run.started").await;
    for at in 0..20 {
        build(&rig, &format!("quick {at}"), 10).await;
    }
    assert_eq!(rig.count_of("run.started").await, runs, "a row that does not match begins nothing");
    assert_eq!(lines(&rig).await.len(), 0);

    let mark = rig.mark();
    let gate = build(&rig, "gate", 1265).await;
    assert_eq!(acted(&rig, mark, &gate).await, "");
    let told = lines(&rig).await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["says"], "gate took 1265 seconds");
    assert_eq!(told[0]["about"], gate);
    assert_eq!(told[0]["from"], "bot:conductor", "{told:?}");
    let last = &one(&rig).await["last"];
    assert_eq!(
        (last["record"].as_str(), last["title"].as_str(), last["came"].as_str()),
        (Some(gate.as_str()), Some("gate"), Some(""))
    );

    // Not again while it goes on matching, nor as it stops; again as it comes to match anew; and once for the next.
    change(&rig, &gate, json!({ "seconds": 1300 })).await;
    change(&rig, &gate, json!({ "seconds": 100 })).await;
    let mark = rig.mark();
    change(&rig, &gate, json!({ "seconds": 1400 })).await;
    assert_eq!(acted(&rig, mark, &gate).await, "");
    let told = lines(&rig).await;
    assert_eq!((told.len(), told[0]["count"].as_i64()), (1, Some(2)), "{told:?}");
    let mark = rig.mark();
    let next = build(&rig, "train", 1500).await;
    assert_eq!(acted(&rig, mark, &next).await, "");
    assert_eq!(lines(&rig).await.len(), 2);

    // What it did is kept where its table's line says.
    let kept = crate::apart::rows_are_kept_where_their_lines_say(&rig).await;
    let own = journal::apart() != Some(false);
    assert!(
        !own || kept
            .iter()
            .any(|(of, table, rows)| of == "shop" && *table == "automation_acts" && *rows == 3),
        "{kept:?}"
    );

    // Switched off, none.
    let (status, off) = rig
        .call(
            Method::PATCH,
            "/api/automations/shop-automations-1",
            Some(&rig.token),
            Some(json!({ "on": false })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{off}");
    let due = rig.count_of("automation.due").await;
    build(&rig, "off", 5000).await;
    assert_eq!(rig.count_of("automation.due").await, due);
    assert_eq!(rig.count_of("automation.acted").await, 3);
}

#[tokio::test]
async fn it_tells_a_notice_says_it_in_a_channel_and_sets_a_field_and_never_sets_itself_off() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let me = me(&rig).await;
    let then = json!([
        { "do": "ring", "to": [me], "says": "{Title} is slow" },
        { "do": "say", "channel": "shop", "says": "{Title} took {Seconds}" },
        { "do": "set", "field": "state", "to": "slow" },
    ]);
    let mut asked = slowly(then);
    asked["when"] = json!("changed");
    rig.send(BASE, asked).await;
    let mark = rig.mark();
    let gate = build(&rig, "gate", 1265).await;
    assert_eq!(acted(&rig, mark, &gate).await, "");
    let row = rig.read(&format!("/api/records/{gate}")).await;
    assert_eq!(row["data"]["state"], "slow");
    let history = rig.read(&format!("/api/records/{gate}/history")).await;
    assert!(!history.to_string().is_empty(), "{history}");
    // A notice in the inbox, which opens the row.
    let rung = lines(&rig).await;
    assert_eq!(rung.len(), 1, "{rung:?}");
    assert_eq!((&rung[0]["kind"], &rung[0]["says"]), (&json!("notice"), &json!("gate is slow")), "{rung:?}");
    // In the channel, as the factory's bot.
    let messages = rig.read("/api/channels/shop/messages").await;
    let messages = messages["messages"].as_array().unwrap_or_else(|| panic!("{messages}")).clone();
    let said = messages.iter().find(|one| one["body"].as_str().unwrap().starts_with("gate took 1265"));
    assert_eq!(said.unwrap_or_else(|| panic!("{messages:?}"))["author"], "conductor:shop");
    // Its own setting of the field was heard by nothing: it acted once.
    let settled = build(&rig, "quick", 1).await;
    assert!(!settled.is_empty());
    assert_eq!(rig.count_of("automation.due").await, 1);
}

#[tokio::test]
async fn one_that_sets_another_off_is_cut_at_the_end_of_the_chain_and_says_so() {
    let rig = Rig::new().await;
    shop(&rig).await;
    // Each sets the state to the next's word: the fourth would be the end of a chain of three.
    for at in 0..4 {
        let when = if at == 0 {
            json!([{ "field": "seconds", "is": "gt", "value": 1200 }])
        } else {
            json!([{ "field": "state", "is": "is", "value": format!("s{at}") }])
        };
        let then = json!([{ "do": "set", "field": "state", "to": format!("s{}", at + 1) }]);
        let mut asked = slowly(then);
        asked["if"] = json!(when.to_string());
        asked["title"] = json!(format!("link {at}"));
        rig.send(BASE, asked).await;
    }
    let gate = build(&rig, "gate", 1265).await;
    let held = rig.event("automation.held", |event| event.data["record"] == gate).await;
    assert_eq!(
        (held.data["why"].as_str(), held.data["automation"].as_str()),
        (Some("chain"), Some("shop-automations-4"))
    );
    assert_eq!(rig.read(&format!("/api/records/{gate}")).await["data"]["state"], "s3");
    let listed = rig.read(BASE).await;
    assert_eq!(listed["automations"][3]["held"]["came"], "chain", "{listed}");
}

#[tokio::test]
async fn past_its_limit_in_an_hour_it_does_nothing_and_says_how_often() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let mut asked = slowly(json!([{ "do": "tell", "to": [me(&rig).await], "says": "{Title}" }]));
    asked["limit"] = json!(2);
    rig.send(BASE, asked).await;
    for at in 0..5 {
        build(&rig, &format!("slow {at}"), 3000).await;
    }
    rig.count("automation.acted", 2).await;
    assert_eq!(rig.count_of("automation.due").await, 2);
    assert_eq!(rig.count_of("automation.held").await, 1, "said the first time in an hour");
    let held = &one(&rig).await["held"];
    assert_eq!((held["came"].as_str(), held["count"].as_i64()), (Some("limit"), Some(3)), "{held}");
    assert_eq!(lines(&rig).await.len(), 2);
}

#[tokio::test]
async fn one_that_may_not_do_what_it_says_is_refused_as_it_is_made() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let me = me(&rig).await;
    let tell = |says: &str| json!([{ "do": "tell", "to": [me], "says": says }]);
    let cases = [
        (tell("{Gone}"), "names no field of `builds`"),
        (json!([{ "do": "tell", "to": ["nobody-there"], "says": "x" }]), "names nobody to tell"),
        (json!([{ "do": "say", "channel": "nowhere", "says": "x" }]), "nowhere"),
        (json!([{ "do": "set", "field": "gone", "to": 1 }]), "no field called `gone`"),
        (json!([{ "do": "ask", "agent": "nobody", "says": "x" }]), "no agent called `nobody`"),
        (json!([]), "this does nothing"),
    ];
    for (then, words) in cases {
        let (status, refused) = rig.post(BASE, slowly(then.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{then}: {refused}");
        assert!(said(&refused).contains(words), "{then}: {refused}");
    }
    for (condition, words) in [
        (json!([{ "field": "seconds", "is": "gt" }]), "nothing to compare it with"),
        (json!([{ "field": "gone", "is": "filled" }]), "no field called `gone`"),
    ] {
        let mut asked = slowly(tell("x"));
        asked["if"] = json!(condition.to_string());
        let (status, refused) = rig.post(BASE, asked).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(said(&refused).contains(words), "{refused}");
    }
    // A table kept by what keeps it has nothing of it set.
    let path = "/api/collections/shop/builds/by-hand";
    let (status, answer) =
        rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "by_hand": false }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (_, refused) = rig.post(BASE, slowly(json!([{ "do": "set", "field": "state", "to": "x" }]))).await;
    assert!(said(&refused).contains("written by what keeps it"), "{refused}");
    // Nothing was made, and no table of them.
    assert_eq!(rig.read(BASE).await["automations"], json!([]));
    let (status, _) = rig.get("/api/collections/shop/automations/records").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A key that reads and may not write makes none; one that writes records and not inboxes tells nobody.
    let (status, _) = rig
        .call(Method::POST, BASE, Some(&key(&rig, &["records:read"]).await), Some(slowly(tell("x"))))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let narrow = key(&rig, &["records", "projects"]).await;
    let (status, refused) = rig.call(Method::POST, BASE, Some(&narrow), Some(slowly(tell("x")))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("inbox:write"), "{refused}");
}

/// A key of the owner's holding `scopes`: its token.
async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn one_whose_maker_may_no_longer_do_it_does_nothing_and_says_so() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let me = me(&rig).await;
    let made = rig.send("/api/credentials", json!({ "name": "maker", "scopes": ["records", "projects", "inbox", "agents", "channels", "blueprints"] })).await;
    let (token, id) = (made["token"].as_str().unwrap().to_string(), made["id"].as_str().unwrap().to_string());
    // The owner's first, so that what does them runs as the owner.
    rig.send(BASE, slowly(json!([{ "do": "tell", "to": [me], "says": "mine" }]))).await;
    let asked = slowly(json!([{ "do": "tell", "to": [me], "says": "the key's" }]));
    let (status, answer) = rig.call(Method::POST, BASE, Some(&token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (status, answer) =
        rig.call(Method::DELETE, &format!("/api/credentials/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let gate = build(&rig, "gate", 1265).await;
    rig.count("automation.acted", 2).await;
    let told = lines(&rig).await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["says"], "mine");
    let listed = rig.read(BASE).await;
    let theirs = &listed["automations"][1];
    assert!(theirs["wrong"].as_str().unwrap().contains("nobody here any more"), "{theirs}");
    assert!(theirs["last"]["came"].as_str().unwrap().contains("nobody here any more"), "{theirs}");
    assert_eq!(theirs["last"]["record"], gate);
    // Written by somebody who may, it acts as theirs.
    let then = json!([{ "do": "tell", "to": [me], "says": "taken over" }]).to_string();
    let path = format!("/api/automations/{}", theirs["id"].as_str().unwrap());
    let all = json!({ "then": then, "table": "builds", "when": "added", "if": "" });
    let (status, answer) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(all)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(rig.read(BASE).await["automations"][1]["wrong"], Value::Null);
}

#[tokio::test]
async fn tried_on_a_row_it_says_whether_it_matches_and_what_would_be_said_and_does_nothing() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let me = me(&rig).await;
    let asked = slowly(json!([{ "do": "tell", "to": [me], "says": "{Title} took {Seconds}" }]));
    let nothing = rig.send(&format!("{BASE}/try"), asked.clone()).await;
    assert_eq!((nothing["row"].clone(), nothing["matches"].clone()), (Value::Null, json!(false)));
    let gate = build(&rig, "gate", 1265).await;
    build(&rig, "quick", 60).await;
    let newest = rig.send(&format!("{BASE}/try"), asked.clone()).await;
    assert_eq!(
        (newest["row"]["title"].as_str(), newest["matches"].as_bool()),
        (Some("quick"), Some(false)),
        "{newest}"
    );
    let mut chosen = asked.clone();
    chosen["record"] = json!(gate);
    let chosen = rig.send(&format!("{BASE}/try"), chosen).await;
    assert_eq!(
        (chosen["matches"].as_bool(), chosen["says"][0]["says"].as_str()),
        (Some(true), Some("gate took 1265")),
        "{chosen}"
    );
    assert_eq!(chosen["rows"].as_array().unwrap().len(), 2);
    assert_eq!(lines(&rig).await.len(), 0);
    assert_eq!(rig.count_of("automation.due").await, 0);
}

#[tokio::test]
async fn one_made_of_a_table_is_read_by_whoever_reads_the_table_wherever_they_are_listed() {
    let rig = Rig::new().await;
    shop(&rig).await;
    table(&rig, "deploys").await;
    let me = me(&rig).await;
    rig.send(BASE, slowly(json!([{ "do": "tell", "to": [me], "says": "x" }]))).await;
    let mut other = slowly(json!([{ "do": "tell", "to": [me], "says": "y" }]));
    other["table"] = json!("deploys");
    rig.send(BASE, other).await;
    assert_eq!(rig.read(&format!("{BASE}?table=deploys")).await["automations"].as_array().unwrap().len(), 1);
    let everywhere = rig.read("/api/automations").await;
    assert_eq!(everywhere["automations"].as_array().unwrap().len(), 2, "{everywhere}");
    assert_eq!(everywhere["automations"][1]["project_called"], "Shop");
    // Whoever reads no records is shown none, and not how many.
    let blind = key(&rig, &["channels:read"]).await;
    let (status, _) = rig.call(Method::GET, "/api/automations", Some(&blind), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_daemon_stopped_as_it_is_due_tells_it_once() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    let me = me(&rig).await;
    let then = json!([
        { "do": "tell", "to": [me], "says": "{Title} took {Seconds}" },
        { "do": "say", "channel": "shop", "says": "{Title} was slow" },
    ]);
    rig.send(BASE, slowly(then)).await;
    for at in 1..=4 {
        let gate = build(&rig, &format!("gate {at}"), 1300 + at).await;
        // Stopped in the middle of what the write set off, wherever that has come to.
        rig.restart().await;
        rig.event("automation.acted", |event| event.data["record"] == gate).await;
    }
    let told = lines(&rig).await;
    assert_eq!(told.len(), 4, "{told:?}");
    assert!(told.iter().all(|line| line["count"] == 1), "{told:?}");
    let messages = rig.read("/api/channels/shop/messages").await;
    let slow = messages["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["body"].as_str().unwrap().contains("was slow"))
        .count();
    assert_eq!(slow, 4, "{messages}");
}

/// An automation of the board that says of a card sent back more than `most` times that it never was.
fn forgives(most: u64) -> Value {
    json!({
        "title": "Another go", "table": "board", "when": "matches",
        "if": json!([{ "field": "rounds", "is": "gt", "value": most }]).to_string(),
        "then": json!([{ "do": "set", "field": "rounds", "to": 0 }]).to_string(),
    })
}

/// Why an agent has no such automation.
const COUNTED: &str =
    "`rounds` of a card is how often it was sent back, which the board counts and an agent may not change";

/// A shop with a board, an agent of the name `lead`, whose key it is, and a person's automation that forgives: its id.
async fn forgiving() -> (Rig, String, String) {
    let rig = Rig::owned(Rig::with("api-automations-rounds", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let lead = crate::outsideworkers::joined(&rig, "lead").await;
    let made = rig.send(BASE, forgives(1)).await;
    let id = made["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string();
    (rig, lead, id)
}

#[tokio::test]
async fn an_agent_saves_no_automation_that_sets_how_often_a_card_was_sent_back_nor_changes_a_persons() {
    // Automations run there already, by a person's: nothing else is in an agent's way.
    let (rig, lead, id) = forgiving().await;
    let changes = format!("/api/automations/{id}");
    let made = rig.call(Method::POST, BASE, Some(&lead), Some(forgives(1))).await;
    let changed = rig.call(Method::PATCH, &changes, Some(&lead), Some(forgives(0))).await;
    for (status, refused) in [&made, &changed] {
        assert_eq!(*status, StatusCode::BAD_REQUEST, "{} and {}", made.1, changed.1);
        assert!(said(refused).contains(COUNTED), "{refused}");
    }
    assert_eq!(rig.read(BASE).await["automations"].as_array().unwrap().len(), 1);
    assert_eq!(one(&rig).await["wrong"], Value::Null, "a person's stays as it was");
}

#[tokio::test]
async fn an_automation_an_agent_wrote_any_of_sets_no_more_how_often_a_card_was_sent_back_and_a_persons_does()
{
    let (mut rig, _, id) = forgiving().await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Pack an order" })).await;
    let item = format!("/api/board/items/{}", card["id"].as_str().unwrap());
    let card = card["id"].as_str().unwrap().to_string();
    let says = async |rig: &Rig, rounds: u64| {
        let body = json!({ "rounds": rounds });
        let (status, answer) = rig.call(Method::PATCH, &item, Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    };
    let mark = rig.mark();
    says(&rig, 2).await;
    assert_eq!(acted(&rig, mark, &card).await, "", "a person's acts");
    assert_eq!(rig.read(&item).await["more"]["rounds"], 0);

    // One whose conditions alone an agent wrote, and one an agent saved, as either was kept before this was asked.
    let mut came = Vec::new();
    for writer in ["if_by", "then_by"] {
        let file = rig.kept_in("shop");
        rig.stop().await;
        {
            let db = rusqlite::Connection::open(&file).unwrap();
            let write = format!("UPDATE records SET data = json_set(data, '$.{writer}', ?2) WHERE id = ?1");
            assert_eq!(db.execute(&write, [id.as_str(), "agent:lead"]).unwrap(), 1);
        }
        rig.start().await;
        says(&rig, 1).await;
        let mark = rig.mark();
        says(&rig, 2).await;
        let why = acted(&rig, mark, &card).await;
        let rounds = rig.read(&item).await["more"]["rounds"].clone();
        let wrong = one(&rig).await["wrong"].as_str().is_some_and(|wrong| wrong.contains(COUNTED));
        came.push((writer, rounds, why.contains(COUNTED), wrong));
    }
    assert_eq!(came, [("if_by", json!(2), true, true), ("then_by", json!(2), true, true)]);
}

#[tokio::test]
async fn a_card_that_comes_to_a_column_is_told_and_given_a_label_and_moving_one_is_refused() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let me = me(&rig).await;
    let then = json!([
        { "do": "tell", "to": [me], "says": "{Title} waits for review" },
        { "do": "set", "field": "labels", "to": ["look"] },
    ]);
    let asked = json!({
        "title": "Review", "table": "board", "when": "matches",
        "if": json!([{ "field": "status", "is": "any", "value": ["review"] }]).to_string(), "then": then.to_string(),
    });
    rig.send(BASE, asked.clone()).await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Pack an order" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    crate::lanes::move_card(&rig, &card, "doing", None).await;
    let mark = rig.mark();
    crate::lanes::move_card(&rig, &card, "review", None).await;
    assert_eq!(acted(&rig, mark, &card).await, "");
    assert_eq!(lines(&rig).await[0]["says"], "Pack an order waits for review");
    assert_eq!(rig.read(&format!("/api/board/items/{card}")).await["labels"], json!(["look"]));
    // A card is moved by its column's rules, never by an automation.
    let mut moving = asked;
    moving["then"] = json!([{ "do": "set", "field": "status", "to": "done" }]).to_string().into();
    let (status, refused) = rig.post(BASE, moving).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("does not move one"), "{refused}");
}
