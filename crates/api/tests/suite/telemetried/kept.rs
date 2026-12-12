//! A project's Telemetry switch and how long its rows are kept (card 951 O4, `docs/design/otel.md` §6): on, the three
//! pipelines set and the key answered once; off, paused and the key withdrawn; only a person who holds what the key
//! holds presses it. Each project's night sends the rows of its tables not written for their contract's `[keep]` days
//! to the Trash, a window at a time, each window one entry kept for the contract's `trash_days`; a row written again,
//! and a row a person mended by hand, stay; a table people write by hand is passed over and said.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::{round_after, sent, spans};
use crate::Rig;
use crate::kept::key;

const DAY: Duration = Duration::from_secs(86_400);
const HOUR: Duration = Duration::from_secs(3_600);

/// Switches shop's telemetry on or off as `token`.
async fn switched(rig: &Rig, token: &str, on: bool) -> (StatusCode, Value) {
    rig.call(Method::PUT, "/api/projects/shop/telemetry", Some(token), Some(json!({ "on": on }))).await
}

/// Shop's telemetry switched on by its owner, and the key it answered once.
pub(super) async fn on(rig: &Rig) -> String {
    let (status, said) = switched(rig, &rig.token, true).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["token"].as_str().unwrap_or_else(|| panic!("no key answered: {said}")).to_string()
}

/// Shop's spans as rows, each its record's id and its data.
async fn kept(rig: &Rig) -> Vec<(String, Value)> {
    let read = rig.read("/api/collections/shop/spans/records").await;
    let rows = read["records"].as_array().cloned().unwrap_or_default();
    rows.into_iter().map(|row| (row["id"].as_str().unwrap().to_string(), row["data"].clone())).collect()
}

/// Sends `all` spans in one request and waits for every round it began.
async fn rounds(rig: &Rig, token: &str, all: &[(u8, &str)], events: usize) {
    let mark = rig.mark();
    assert_eq!(sent(rig, token, "traces", &spans(all)).await, StatusCode::OK);
    let mut seen = mark;
    for _ in 0..events {
        let run = round_after(rig, seen).await;
        assert_eq!(run["status"], "ok", "{run}");
        let ended =
            rig.event("run.finished", |event| event.source.run.as_deref() == run["id"].as_str()).await;
        seen = ended.seq;
    }
}

#[tokio::test]
async fn the_switch_sets_the_three_pipelines_and_answers_its_key_once_and_off_pauses_them_and_withdraws_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let token = on(&rig).await;
    let said = rig.read("/api/projects/shop/telemetry").await;
    assert_eq!(said["on"], true, "{said}");
    assert!(said.get("token").is_none(), "the key is never read again: {said}");
    assert_eq!((said["key"]["name"].as_str(), said["key"]["out"].as_bool()), (Some("otel-shop"), Some(true)));
    rounds(&rig, &token, &[(1, "GET /items")], 1).await;
    assert_eq!(kept(&rig).await.len(), 1, "the key says the project's spans");
    // Pressed again: one is out, and no other is made.
    let (status, again) = switched(&rig, &rig.token, true).await;
    assert_eq!((status, again.get("token")), (StatusCode::OK, None), "{again}");
    let (status, off) = switched(&rig, &rig.token, false).await;
    assert_eq!(status, StatusCode::OK, "{off}");
    assert_eq!((off["on"].as_bool(), off["key"]["out"].as_bool()), (Some(false), Some(false)), "{off}");
    assert!(
        off["tables"].as_array().unwrap().iter().all(|table| table["set"] == true && table["on"] == false)
    );
    assert_eq!(sent(&rig, &token, "traces", &spans(&[(2, "GET /items")])).await, StatusCode::UNAUTHORIZED);
    assert_eq!(kept(&rig).await.len(), 1, "its rows are kept");
    // On again, a new key.
    let second = on(&rig).await;
    assert_ne!(second, token);
}

#[tokio::test]
async fn only_a_person_who_holds_what_the_key_holds_switches_telemetry() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    // An agent makes no key.
    let asked = json!({ "name": "helper", "project": "shop", "scopes": ["blueprints", "records", "emit"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let invitation = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(invitation)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let (status, said) = switched(&rig, joined["token"].as_str().unwrap(), true).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.to_string().contains("only a signed-in person can make a key"), "{said}");
    // A key holds no more than whoever makes it: one that says the spans alone makes none that says all three.
    let scopes = ["blueprints:run", "records:write", "projects:read", "emit:otel.spans.shop"];
    let keyed = key(&rig, &rig.token, &scopes).await;
    let (status, said) = switched(&rig, &keyed, true).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.to_string().contains("emit:otel.metrics.shop"), "{said}");
    let said = rig.read("/api/projects/shop/telemetry").await;
    assert!(
        said["tables"].as_array().unwrap().iter().all(|table| table["set"] == false),
        "nothing set: {said}"
    );
}

/// A factory of its own on a clock the test moves, from the start of 2026, with its owner signed in.
pub(super) async fn clocked(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, move |config, _| config.clock = Some(Arc::new(moved))).await).await;
    (rig, clock)
}

/// What shop's next night came to, once its run ended: its outputs.
pub(super) async fn night(rig: &Rig, clock: &ManualClock, by: Duration) -> Value {
    let id = crate::runskept::keeper(rig, "shop").await["id"].as_str().unwrap().to_string();
    let mark = rig.mark();
    clock.advance(by);
    let ended = rig
        .event("run.finished", |event| {
            event.seq > mark && event.source.instance.as_deref() == Some(id.as_str())
        })
        .await;
    let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
    assert_eq!(run["status"], "ok", "{run}");
    run["outputs"].clone()
}

/// What is in the Trash of shop's spans, the latest first.
async fn trashed(rig: &Rig) -> Vec<Value> {
    let listed = rig.read("/api/trash").await;
    let all = listed["trash"].as_array().cloned().unwrap_or_default();
    all.into_iter().filter(|entry| entry["table"] == "spans").collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn rows_not_written_for_their_days_go_to_the_trash_on_the_projects_night_a_window_at_a_time() {
    let (rig, clock) = clocked("api-telemetry-kept").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    crate::runskept::listening(&rig, &clock, "shop", "03:00 UTC").await;
    let token = on(&rig).await;
    // 1,200 spans in one request, a round for each event they are split into; then one of them, mended by hand.
    let names: Vec<String> = (0..1_200).map(|nth| format!("GET /items/{nth}")).collect();
    let body = many(&names);
    let mut seen = rig.mark();
    assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
    // As many events as 64 KiB each holds, a round each.
    while kept(&rig).await.len() < 1_200 {
        let round = round_after(&rig, seen).await;
        assert_eq!(round["status"], "ok", "{round}");
        seen =
            rig.event("run.finished", |event| event.source.run.as_deref() == round["id"].as_str()).await.seq;
    }
    let rows = kept(&rig).await;
    assert_eq!(rows.len(), 1_200);
    let mended = rows[0].0.clone();
    let (status, said) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{mended}?override=true"),
            Some(&rig.token),
            Some(json!({ "fields": { "name": "GET /items/0, looked at" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Said in its history as theirs, though the table keeps none of what its pipeline writes.
    let history = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let history = rig.read(&format!("/api/records/{mended}/history")).await;
            if history.to_string().contains("by hand") {
                return history;
            }
            rig.event("collection.history", |event| event.data["record"] == mended.as_str()).await;
        }
    });
    history.await.unwrap_or_else(|_| panic!("no line of the mend in {mended}'s history"));
    // The first night, three hours on: nothing is a week old.
    let first = night(&rig, &clock, 3 * HOUR).await;
    assert_eq!(first["rows"]["rows"], 0, "{first}");
    // One span written again, changed, on the first night is young again; one sent again the same changes nothing.
    let again = many(&["POST /items/5".to_string()]);
    let mark = rig.mark();
    assert_eq!(sent(&rig, &token, "traces", &again).await, StatusCode::OK);
    assert_eq!(round_after(&rig, mark).await["status"], "ok");
    // A week on, the night sends the rest, a window at a time.
    let week = night(&rig, &clock, 7 * DAY).await;
    let rows = &week["rows"];
    assert_eq!((rows["rows"].as_u64(), rows["windows"].as_u64()), (Some(1_198), Some(2)), "{week}");
    let left: Vec<String> = kept(&rig).await.into_iter().map(|(id, _)| id).collect();
    assert_eq!(left.len(), 2, "the one mended, and the one written again");
    assert!(left.contains(&mended), "a row mended by hand stays");
    let entries = trashed(&rig).await;
    assert_eq!(entries.len(), 2, "{entries:?}");
    let went: u64 = entries.iter().map(|entry| 1 + entry["with"].as_u64().unwrap_or(0)).sum();
    assert_eq!(went, 1_198);
    let called: Vec<&str> = entries.iter().filter_map(|entry| entry["called"].as_str()).collect();
    assert!(
        called.contains(&"1000 rows of Spans past their keep")
            && called.contains(&"198 rows of Spans past their keep"),
        "{called:?}"
    );
    for entry in &entries {
        let (at, goes) = (entry["at"].as_i64().unwrap(), entry["goes"].as_i64().unwrap());
        assert_eq!(goes - at, 86_400_000, "a day in the Trash, as the contract says: {entry}");
    }
    // Given back, a window is back whole, and goes again the next night.
    let smaller = entries.iter().min_by_key(|entry| entry["with"].as_u64()).unwrap();
    let back = rig.send(&format!("/api/trash/{}/restore", smaller["id"].as_str().unwrap()), json!({})).await;
    assert!(back.get("error").is_none(), "{back}");
    let size = 1 + smaller["with"].as_u64().unwrap() as usize;
    assert_eq!(kept(&rig).await.len(), 2 + size);
    // The next night they go again, and the one written again on the first night, a week old by then.
    let next = night(&rig, &clock, DAY).await;
    assert_eq!(next["rows"]["rows"].as_u64(), Some(size as u64 + 1), "{next}");
    assert_eq!(kept(&rig).await.into_iter().map(|(id, _)| id).collect::<Vec<_>>(), [mended]);
    // A day after it went in, the window not given back is gone for good with the Trash's emptying, which the
    // clock moved past it wakes.
    clock.advance(DAY);
    for entry in &entries {
        let id = entry["id"].as_str().unwrap().to_string();
        if id != smaller["id"].as_str().unwrap() {
            let went = rig.event("trash.gone", |event| event.data["id"] == id.as_str()).await;
            assert_eq!(went.data["why"], "days", "{:?}", went.data);
        }
    }
}

/// One request of a span for each of `names`, its ids made of where it is among them.
fn many(names: &[String]) -> Value {
    let all: Vec<Value> = names
        .iter()
        .map(|name| {
            let nth: usize = name.rsplit('/').next().and_then(|nth| nth.parse().ok()).unwrap_or(0);
            json!({
                "traceId": format!("{:032x}", nth + 1), "spanId": format!("{:016x}", nth + 1), "name": name, "kind": 2,
                "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000",
            })
        })
        .collect();
    let resource = json!({ "attributes": [{ "key": "service.name", "value": { "stringValue": "shop" } }] });
    json!({ "resourceSpans": [{ "resource": resource, "scopeSpans": [{ "scope": { "name": "web" }, "spans": all }] }] })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_table_people_write_by_hand_is_passed_over_and_said() {
    let (rig, clock) = clocked("api-telemetry-byhand").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    crate::runskept::listening(&rig, &clock, "shop", "03:00 UTC").await;
    // A table of the person's own first, made from the side panel, which a pipeline then fills.
    let params = json!({ "name": "notes", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-notes", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Quince" } })).await;
    let contract = "name = \"Notes\"\nfills = \"notes\"\n\n[source]\nkind = \"event\"\ntopic = \"note.said\"\n\n\
                    [keep]\ndays = 1\n\n[[fields]]\nfrom = \"title\"\nto = \"title\"\nkind = \"text\"\n";
    let (status, set) = rig
        .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let first = night(&rig, &clock, 3 * HOUR + 2 * DAY).await;
    let tables = first["rows"]["tables"].as_array().cloned().unwrap_or_default();
    let notes = tables.iter().find(|table| table["table"] == "notes").unwrap_or_else(|| panic!("{first}"));
    assert!(notes["passed"].as_str().is_some_and(|why| why.contains("by hand")), "{notes}");
    let read = rig.read("/api/collections/shop/notes/records").await;
    assert_eq!(read["records"].as_array().map(Vec::len), Some(1), "{read}");
}
