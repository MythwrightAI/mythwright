//! A pipeline that fills a table, paused, keeps its place among the events (card 1637): turned on again, it writes
//! what was said while it was paused, in the order it was said and once each, and goes on from there. So across a
//! restart of the daemon while it is paused. One taken away is gone: set again, it fills what is said from then. A
//! round under way as it is paused ends first and is never cut short (the analysts' A4), however the daemon is
//! stopped meanwhile; its table may be removed once it is paused and nothing of it is at work, and it is turned on
//! again only once that table is given back or deleted for good, when it makes it again. Paused longer than the journal keeps what was said, it says its rows are possibly incomplete.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, key, said, set, shop};

/// Pauses the pipeline `Builds`, or turns it on: what it was answered.
async fn switched(rig: &Rig, on: bool) -> Value {
    let path = "/api/fills/shop/Builds/on";
    let (status, answer) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "on": on }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

/// Says `build.ran` with `data` and does not wait for any round of it.
async fn emitted(rig: &Rig, token: &str, data: Value) {
    let (status, answer) = rig.call(Method::POST, "/api/emit/build.ran", Some(token), Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// Waits for the round of the event said after `mark` whose `name` is `name` to end: rounds take events in the order
/// they were said, so those said before it have ended too.
pub(crate) async fn ended(rig: &Rig, mark: u64, name: &str) {
    let mut follow = rig.follow_after(mark, "run.finished");
    let waited = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let finished = follow.next().await.unwrap();
            if finished.data["flow"] != "on.heard" {
                continue;
            }
            let run =
                rig.read(&format!("/api/runs/{}", finished.source.run.as_deref().unwrap_or_default())).await;
            if run["event"]["data"]["name"] == name {
                return;
            }
        }
    })
    .await;
    if waited.is_err() {
        panic!("no round of `{name}` ended; lately:\n{}", rig.lately().await);
    }
}

/// The rows of `builds`, each its name and its seconds, in the order they were added.
async fn rows(rig: &Rig) -> Vec<(String, i64)> {
    let read = rig.read("/api/collections/shop/builds/records").await;
    let mut rows: Vec<(String, String, i64)> = read["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let id = row["id"].as_str().unwrap().to_string();
            let name = row["data"]["name"].as_str().unwrap_or_default().to_string();
            (id, name, row["data"]["seconds"].as_i64().unwrap_or(-1))
        })
        .collect();
    // Ids grow as rows are added (`shop-builds-1`, …).
    rows.sort_by_key(|(id, _, _)| id.rsplit('-').next().and_then(|n| n.parse::<u64>().ok()));
    rows.into_iter().map(|(_, name, secs)| (name, secs)).collect()
}

/// Each round of the pipeline's that ended since `mark` other than well: its status and the name its event said.
async fn not_ok_since(rig: &Rig, mark: u64) -> Vec<String> {
    let query = journal::EventQuery {
        after: mark,
        topics: "run.finished".into(),
        limit: 10_000,
        ..Default::default()
    };
    let mut named = Vec::new();
    for ended in rig.said(query).await {
        if ended.data["flow"] != "on.heard" || ended.data["status"] == "ok" {
            continue;
        }
        let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap_or_default())).await;
        named.push(format!("{} {}", ended.data["status"], run["event"]["data"]["name"]));
    }
    named
}

/// Each round of the pipeline's that has ended since `mark`, as the name of what its event said.
async fn rounds_since(rig: &Rig, mark: u64) -> Vec<String> {
    let query = journal::EventQuery {
        after: mark,
        topics: "run.finished".into(),
        limit: 10_000,
        ..Default::default()
    };
    let mut named = Vec::new();
    for ended in rig.said(query).await {
        if ended.data["flow"] != "on.heard" {
            continue;
        }
        let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap_or_default())).await;
        named.push(run["event"]["data"]["name"].as_str().unwrap_or_default().to_string());
    }
    named
}

#[tokio::test]
async fn a_pipeline_paused_and_turned_on_again_writes_what_was_said_meanwhile_in_order_once_each() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "before", "secs": 1 })).await;
    switched(&rig, false).await;
    // Said while it is paused: `cli` twice, which its key makes one row, the later said last.
    emitted(&rig, &token, json!({ "name": "cli", "secs": 10 })).await;
    emitted(&rig, &token, json!({ "name": "web", "secs": 20 })).await;
    emitted(&rig, &token, json!({ "name": "cli", "secs": 11 })).await;
    assert_eq!(rows(&rig).await, [("before".to_string(), 1)], "nothing is filled while it is paused");
    let mark = rig.mark();
    switched(&rig, true).await;
    // What is said once it is on is filled after what it missed, so its round ending is the last.
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    let filled = rows(&rig).await;
    let expected = [("before", 1), ("cli", 11), ("web", 20), ("after", 3)];
    assert_eq!(
        filled,
        expected.map(|(name, secs)| (name.to_string(), secs)),
        "rounds: {:?}",
        rounds_since(&rig, mark).await
    );
    assert_eq!(
        rounds_since(&rig, mark).await,
        ["cli", "web", "cli", "after"],
        "a round each, in the order said"
    );
}

#[tokio::test]
async fn a_pipeline_paused_across_a_restart_writes_what_was_said_meanwhile_once_it_is_on() {
    let mut rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    switched(&rig, false).await;
    emitted(&rig, &token, json!({ "name": "cli", "secs": 10 })).await;
    rig.restart().await;
    emitted(&rig, &token, json!({ "name": "web", "secs": 20 })).await;
    assert_eq!(rows(&rig).await, Vec::<(String, i64)>::new(), "nothing is filled while it is paused");
    rig.restart().await;
    let mark = rig.mark();
    let on = switched(&rig, true).await;
    assert!(on.get("incomplete").is_none(), "started again, nothing was taken out of the journal: {on}");
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    let expected = [("cli", 10), ("web", 20), ("after", 3)];
    assert_eq!(rows(&rig).await, expected.map(|(name, secs)| (name.to_string(), secs)));
    assert_eq!(rounds_since(&rig, mark).await, ["cli", "web", "after"]);
}

#[tokio::test]
async fn a_pipeline_taken_away_while_paused_and_set_again_fills_only_what_is_said_from_then() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    switched(&rig, false).await;
    emitted(&rig, &token, json!({ "name": "paused", "secs": 1 })).await;
    let (status, gone) = rig.call(Method::DELETE, "/api/fills/shop/Builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    emitted(&rig, &token, json!({ "name": "gone", "secs": 2 })).await;
    // Set again it is another pipeline, begun where it is set: what was said before is no part of it.
    set(&rig, BUILDS).await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "again", "secs": 3 })).await;
    assert_eq!(rows(&rig).await, [("again".to_string(), 3)]);
}

#[tokio::test]
async fn a_field_may_record_who_said_the_event_as_the_daemon_recorded_it_whatever_the_event_carries() {
    let rig = shop().await;
    let said_by = "\n[[fields]]\nevent = \"actor\"\nto = \"said_by\"\nkind = \"text\"\n";
    let (status, made) = set(&rig, &format!("{BUILDS}{said_by}")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    // What it carries says another sayer, under every name a field could read: none of it is taken.
    let forged =
        json!({ "name": "cli", "secs": 1, "actor": "person:somebody", "said_by": "person:somebody" });
    let round = said(&rig, &token, "build.ran", "x", forged).await;
    let recorded = round["event"]["source"]["actor"].as_str().unwrap().to_string();
    assert!(!recorded.is_empty() && recorded != "person:somebody", "{round}");
    let read = rig.read("/api/collections/shop/builds/records").await;
    assert_eq!(read["records"][0]["data"]["said_by"], json!(recorded), "{read}");
    // Said by the owner in place of the key, the same row says so.
    let mark = rig.mark();
    let path = "/api/emit/build.ran?from=x";
    let (status, _) =
        rig.call(Method::POST, path, Some(&rig.token), Some(json!({ "name": "cli", "secs": 2 }))).await;
    assert_eq!(status, StatusCode::OK);
    let ended = rig.event("run.finished", |event| event.seq > mark && event.data["flow"] == "on.heard").await;
    let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
    let owner = run["event"]["source"]["actor"].as_str().unwrap().to_string();
    assert_ne!(owner, recorded, "{run}");
    let read = rig.read("/api/collections/shop/builds/records").await;
    assert_eq!(read["records"][0]["data"]["said_by"], json!(owner), "{read}");
    // Only what the daemon records may be read so, and only of a round of one event.
    let (status, refused) = set(&rig, &format!("{BUILDS}{}", said_by.replace("actor", "device"))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("none of what the daemon records of one: actor"), "{refused}");
    let both = said_by.replace("event = \"actor\"", "event = \"actor\"\nfrom = \"actor\"");
    let (status, refused) = set(&rig, &format!("{BUILDS}{both}")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("says `from` and `event`"), "{refused}");
}

#[tokio::test]
async fn a_pause_that_comes_as_events_are_being_taken_loses_none_of_them_and_takes_none_twice() {
    // The analysts' A4: forty said without waiting, paused at once, ten more, on.
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    let mark = rig.mark();
    for n in 0..40 {
        emitted(&rig, &token, json!({ "name": format!("q{n}"), "secs": n })).await;
    }
    switched(&rig, false).await;
    for n in 40..50 {
        emitted(&rig, &token, json!({ "name": format!("q{n}"), "secs": n })).await;
    }
    switched(&rig, true).await;
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    let mut want: Vec<String> = (0..50).map(|n| format!("q{n}")).collect();
    want.push("after".into());
    let names: Vec<String> = rows(&rig).await.into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, want, "a row each, in the order said");
    assert_eq!(rounds_since(&rig, mark).await, want, "a round each, in the order said");
    assert_eq!(not_ok_since(&rig, mark).await, Vec::<String>::new(), "no round cut short");
}

/// A shape blueprint of the project's own that holds a round whose event says `hold` until `shaping.go` is said.
const HOLDS: &str = r#"
var meta = {
  name: "holds",
  takes: [
    { name: "pipeline", kind: "text", sentence: "The pipeline." },
    { name: "data", kind: "table", sentence: "What came." },
  ],
  ends: ["shaped"],
};
function next(view) {
  var data = view.about.data || {};
  var go = (view.done || []).filter(function (one) { return one.key === "go"; })[0];
  if (data.hold && !(go && go.status === "ended")) {
    return { do: [{ key: "go", must: true, do: "wait", with: { event: "shaping.go" } }] };
  }
  return { end: "shaped", said: { data: data } };
}
"#;

#[tokio::test]
async fn a_round_under_way_as_it_is_paused_ends_first_across_a_restart_and_its_table_goes_only_then_and_is_made_again()
 {
    let mut rig = shop().await;
    let loaded =
        rig.send("/api/blueprints", json!({ "source": HOLDS, "file": "holds.js", "project": "shop" })).await;
    assert!(loaded.get("error").is_none(), "{loaded}");
    let (status, made) = set(&rig, &format!("{BUILDS}\n[shape]\nblueprint = \"holds\"\n")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    let mark = rig.mark();
    emitted(&rig, &token, json!({ "name": "held", "secs": 1, "hold": true })).await;
    rig.event("step.started", |event| event.seq > mark && event.source.step.as_deref() == Some("go")).await;
    // Paused with that round under way: it is let finish, and nothing of it is cut short.
    switched(&rig, false).await;
    assert_eq!(rig.read("/api/fills/shop/Builds").await["at_rest"], false);
    emitted(&rig, &token, json!({ "name": "meanwhile", "secs": 2 })).await;
    let (status, refused) =
        rig.call(Method::DELETE, "/api/collections/shop/builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "its old writer is still at work: {refused}");
    // Stopped and started again with the round still under way, it takes it up and finishes it.
    rig.restart().await;
    let fill = fill_of(&rig).await;
    let went = rig.mark();
    let (status, _) = rig.call(Method::POST, "/api/emit/shaping.go", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    at_rest(&rig, went, &fill).await;
    assert_eq!(
        rows(&rig).await,
        [("held".to_string(), 1)],
        "the round under way finished, and no other began"
    );
    // Paused, and nothing of it at work: the table goes, into the Trash.
    let (status, gone) =
        rig.call(Method::DELETE, "/api/collections/shop/builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    // While it is there no other table may be called that: turned on, it would fail each round and lose its event.
    // So it stays paused, keeping its place, and says what to do.
    let path = "/api/fills/shop/Builds/on";
    let (status, refused) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "on": true }))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(said.contains("stays paused") && said.contains("trash restore"), "{said}");
    // Deleted for good, the table is made again by its next round, and filled from where it was paused.
    crate::kept::elevated(&rig).await;
    let trash = gone["trash"].as_str().expect("the Trash's entry");
    let (status, erased) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert!(status.is_success(), "{erased}");
    let on = switched(&rig, true).await;
    assert!(on.get("incomplete").is_none(), "nothing was taken out of the journal: {on}");
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    let cut = not_ok_since(&rig, mark).await;
    assert!(cut.is_empty(), "no round cut short or failed: {cut:?}\nlately:\n{}", rig.lately().await);
    let expected = [("meanwhile", 2), ("after", 3)];
    assert_eq!(
        rows(&rig).await,
        expected.map(|(name, secs)| (name.to_string(), secs)),
        "the table made again"
    );
    assert_eq!(rounds_since(&rig, mark).await, ["held", "meanwhile", "after"]);
    assert_eq!(not_ok_since(&rig, mark).await, Vec::<String>::new(), "no round cut short");
}

/// The update changes the settings before the fill's one handler reaches its pause.
pub(crate) async fn at_rest(rig: &Rig, mark: u64, fill: &str) {
    rig.event("handler.paused", |event| {
        event.seq > mark && event.source.instance.as_deref() == Some(fill) && event.data["handler"] == "heard"
    })
    .await;
    let shown = rig.read("/api/fills/shop/Builds").await;
    assert_eq!(shown["at_rest"], true, "{shown}");
}

/// The process that fills `Builds`.
pub(crate) async fn fill_of(rig: &Rig) -> String {
    let listed = rig.read("/api/fills?project=shop").await;
    listed["pipelines"][0]["instance"].as_str().expect("what fills it").to_string()
}

#[tokio::test]
async fn a_pipeline_paused_longer_than_the_journal_keeps_what_was_said_says_its_rows_are_possibly_incomplete()
{
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    switched(&rig, false).await;
    emitted(&rig, &token, json!({ "name": "lost", "secs": 1 })).await;
    // As the journal does with what is past its days: every event there was, taken out.
    for journal in rig.node().app.journal.every() {
        journal.prune_events(i64::MAX, 0).await.unwrap();
    }
    emitted(&rig, &token, json!({ "name": "kept", "secs": 2 })).await;
    let mark = rig.mark();
    let on = switched(&rig, true).await;
    let said = on["incomplete"].as_str().unwrap_or_else(|| panic!("{on}"));
    assert!(said.contains("possibly incomplete"), "{said}");
    assert!(!said.chars().any(|letter| letter.is_ascii_digit()), "never how many: {said}");
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    assert_eq!(rows(&rig).await, [("kept".to_string(), 2), ("after".to_string(), 3)]);
    let shown = rig.read("/api/fills/shop/Builds").await;
    assert!(
        shown["incomplete"]["said"].as_str().unwrap_or_default().contains("possibly incomplete"),
        "{shown}"
    );
    // Said with the switch, in its one write: the row's own `record.updated`, by who turned it on.
    assert_eq!(told(&rig).await, json!(said));
    let switch =
        rig.event("record.updated", |event| event.seq > mark && event.data["collection"] == "fills").await;
    assert_eq!(switch.data["incomplete"], json!(said), "{:?}", switch.data);
    assert!(
        switch.source.actor.as_deref().is_some_and(|actor| actor.starts_with("user:")),
        "{:?}",
        switch.source
    );
}

/// What the pipeline `Builds` was told as it was last turned on where its rows may be incomplete, as its page says
/// it: kept on its row in the write that turned it on.
async fn told(rig: &Rig) -> Value {
    rig.read("/api/fills/shop/Builds").await["incomplete"]["said"].clone()
}

#[tokio::test]
async fn a_pipeline_turned_on_is_said_incomplete_only_once_it_is_on_and_a_table_given_back_is_filled_from_its_place()
 {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "first", "secs": 1 })).await;
    let fill = fill_of(&rig).await;
    let pause = rig.mark();
    switched(&rig, false).await;
    emitted(&rig, &token, json!({ "name": "meanwhile", "secs": 2 })).await;
    at_rest(&rig, pause, &fill).await;
    let (status, gone) =
        rig.call(Method::DELETE, "/api/collections/shop/builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "paused and at rest, its table goes: {gone}");
    // Paused past what the journal keeps.
    for journal in rig.node().app.journal.every() {
        journal.prune_events(i64::MAX, 0).await.unwrap();
    }
    emitted(&rig, &token, json!({ "name": "kept", "secs": 3 })).await;
    // Refused, since its table is in the Trash: nothing is said of what it would have missed.
    let path = "/api/fills/shop/Builds/on";
    let (status, refused) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "on": true }))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(told(&rig).await, Value::Null, "a switch that failed says nothing");
    // Given back, the table is filled from where the pipeline was paused, and only now is it said.
    let trash = gone["trash"].as_str().expect("the Trash's entry");
    let (status, back) = rig
        .call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&rig.token), Some(json!({})))
        .await;
    assert!(status.is_success(), "{back}");
    // And so where it fails as its row is written: a key that may run blueprints and read rows, and write none.
    let made = rig
        .send("/api/credentials", json!({ "name": "switcher", "scopes": ["blueprints:run", "records:read"] }))
        .await;
    let switcher = made["token"].as_str().unwrap().to_string();
    let (status, refused) = rig.call(Method::PUT, path, Some(&switcher), Some(json!({ "on": true }))).await;
    assert!(status.is_client_error(), "{refused}");
    assert_eq!(told(&rig).await, Value::Null, "a switch whose write was refused says nothing");
    let mark = rig.mark();
    let on = switched(&rig, true).await;
    assert!(on["incomplete"].as_str().unwrap_or_default().contains("possibly incomplete"), "{on}");
    emitted(&rig, &token, json!({ "name": "after", "secs": 4 })).await;
    ended(&rig, mark, "after").await;
    let expected = [("first", 1), ("kept", 3), ("after", 4)];
    assert_eq!(
        rows(&rig).await,
        expected.map(|(name, secs)| (name.to_string(), secs)),
        "the table given back"
    );
    assert_eq!(told(&rig).await, on["incomplete"], "kept on its row with the switch");
    assert_eq!(not_ok_since(&rig, mark).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_pipeline_the_release_left_paused_with_nothing_filling_it_fills_from_when_it_is_on_and_says_so() {
    // As the release left a paused pipeline (`std/fills` 4): what filled it stopped, and no place kept. Then the
    // daemon started again, as an upgrade starts it.
    let mut rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    switched(&rig, false).await;
    let fill = fill_of(&rig).await;
    let (status, stopped) = rig
        .call(Method::POST, &format!("/api/processes/{fill}/stop"), Some(&rig.token), Some(json!({})))
        .await;
    assert!(status.is_success(), "{stopped}");
    rig.restart().await;
    emitted(&rig, &token, json!({ "name": "unkept", "secs": 1 })).await;
    let mark = rig.mark();
    let on = switched(&rig, true).await;
    let said = on["incomplete"].as_str().unwrap_or_else(|| panic!("{on}"));
    assert!(said.contains("paused by an earlier version") && said.contains("fills from now"), "{said}");
    emitted(&rig, &token, json!({ "name": "after", "secs": 2 })).await;
    ended(&rig, mark, "after").await;
    assert_eq!(rows(&rig).await, [("after".to_string(), 2)], "nothing kept its place: it fills from now");
    let shown = rig.read("/api/fills/shop/Builds").await;
    assert_eq!(shown["incomplete"]["said"], json!(said), "{shown}");
}

/// A blueprint of the project's own that writes `jobs` itself (`by_hand: false`), each job a run that takes its turn
/// by its row and waits for `job.go` before it writes; paused by its setting `paused`, and carried over as it is
/// applied again.
const KEYED: &str = r#"
var meta = {
  name: "keyed-writer",
  takes: [{ name: "paused", kind: "flag", default: false, sentence: "Whether it is paused." }],
  hears: [{ name: "job", on: "job.start", outside: true, turn: "${event.data.row}", paused: "params.paused" }],
  carried: true,
  does: ["collection.ensure", "record.add"],
  holds: ["records", "projects"],
  ends: ["done"],
};
function ended(view, key) {
  return (view.done || []).some(function (one) { return one.key === key && one.status === "ended"; });
}
function next(view) {
  if (!view.heard) {
    if (ended(view, "table")) return { end: "done" };
    var jobs = { name: "jobs", fields: { name: { type: "text" } }, by_hand: false };
    return { do: [{ key: "table", must: true, do: "collection.ensure", with: jobs }] };
  }
  if (!ended(view, "go")) return { do: [{ key: "go", must: true, do: "wait", with: { event: "job.go" } }] };
  if (!ended(view, "row")) {
    var row = { collection: "jobs", fields: { name: view.heard.data.row } };
    return { do: [{ key: "row", must: true, do: "record.add", with: row }] };
  }
  return { end: "done" };
}
"#;

#[tokio::test]
async fn a_job_that_takes_its_turn_by_a_key_holds_its_table_across_a_pause_and_a_restart_until_it_has_ended()
{
    let mut rig = shop().await;
    let loaded =
        rig.send("/api/blueprints", json!({ "source": KEYED, "file": "keyed.js", "project": "shop" })).await;
    assert!(loaded.get("error").is_none(), "{loaded}");
    let apply = |paused: bool| json!({ "blueprint": "keyed-writer", "project": "shop", "key": "writer", "params": { "paused": paused } });
    let (status, applied) = rig.post("/api/apply", apply(false)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let writer = applied["instance"].as_str().unwrap().to_string();
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(writer.as_str())).await;
    let mark = rig.mark();
    let (status, _) =
        rig.call(Method::POST, "/api/emit/job.start", Some(&rig.token), Some(json!({ "row": "a" }))).await;
    assert_eq!(status, StatusCode::OK);
    rig.event("step.started", |event| event.seq > mark && event.source.step.as_deref() == Some("go")).await;
    // Paused while that job is under way: its handler is at rest, and the job goes on beside it.
    let paused = rig.mark();
    let (status, applied) = rig.post("/api/apply", apply(true)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    rig.event("handler.paused", |event| {
        event.seq > paused
            && event.source.instance.as_deref() == Some(writer.as_str())
            && event.data["handler"] == "job"
    })
    .await;
    let remove = || rig.call(Method::DELETE, "/api/collections/shop/jobs", Some(&rig.token), None);
    let (status, refused) = remove().await;
    assert_eq!(status, StatusCode::CONFLICT, "a job of it is still at work: {refused}");
    rig.restart().await;
    let remove = || rig.call(Method::DELETE, "/api/collections/shop/jobs", Some(&rig.token), None);
    let (status, refused) = remove().await;
    assert_eq!(status, StatusCode::CONFLICT, "taken up after the restart, it is still at work: {refused}");
    // The job ends; then nothing of it is at work, and the table goes.
    let went = rig.mark();
    let (status, _) = rig.call(Method::POST, "/api/emit/job.go", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    rig.event("run.finished", |event| event.seq > went && event.data["flow"] == "on.job").await;
    let (status, gone) = remove().await;
    assert_eq!(status, StatusCode::OK, "{gone}");
}
