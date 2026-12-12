//! A table studied as flashcards (`std/spaced`): applied to a table a
//! person made and gave the columns of cards (a question, its answer, a
//! day it is due, an interval, an ease and a grade), a row graded is given
//! the day it is next due by SM-2, in the zone the blueprint was told, with
//! its interval and ease, and its grade cleared, in one write its history
//! says. A row with no day is due now and is not written. The ease never
//! goes under 1.3.

use std::sync::Arc;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A node whose clock stands at 2026-01-01 00:00 UTC, which is still the
/// last day of 2025 in New York, with a table of cards as a person makes
/// one: `std/table`, and then its columns.
async fn maths() -> Rig {
    let clock = ManualClock::new();
    let rig = Rig::with("api-spaced", move |config, _| config.clock = Some(Arc::new(clock))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Maths", "set_up": false })).await;
    let table = json!({ "name": "flashcards", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "maths", "key": "table-flashcards", "params": table, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    for (label, kind) in
        [("Answer", "text"), ("Page", "text"), ("Due", "date"), ("Interval", "number"), ("Ease", "number")]
    {
        rig.send("/api/collections/maths/flashcards/fields", json!({ "label": label, "kind": kind })).await;
    }
    let grade = json!({ "label": "Grade", "kind": "choice", "of": ["again", "hard", "good", "easy"] });
    rig.send("/api/collections/maths/flashcards/fields", grade).await;
    rig
}

/// `std/spaced` applied to the cards, its days counted in New York.
async fn scheduled(rig: &Rig) -> Value {
    let params = json!({ "project": "maths", "table": "flashcards", "zone": "America/New_York" });
    let asked = json!({ "blueprint": "std/spaced", "project": "maths", "key": "spaced-flashcards", "params": params, "wait": true });
    rig.send("/api/apply", asked).await
}

async fn card(rig: &Rig, question: &str, more: Value) -> String {
    let mut fields = json!({ "title": question, "answer": "A number", "page": "tests" });
    for (name, value) in more.as_object().into_iter().flatten() {
        fields[name] = value.clone();
    }
    let added = rig.send("/api/collections/maths/flashcards/records", json!({ "fields": fields })).await;
    added["id"].as_str().unwrap_or_else(|| panic!("{added}")).to_string()
}

/// Grades `id`, and waits for what the schedule made of it: its due day,
/// interval and ease, with its grade gone.
async fn graded(rig: &Rig, id: &str, grade: &str) -> (Value, Value, Value) {
    let mark = rig.mark();
    // Followed before: a run's end is passed on as it is said, and not always kept.
    let mut runs = rig.follow("run.finished");
    let change = json!({ "fields": { "grade": grade } });
    let (status, answer) =
        rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let written = rig
        .event("record.updated", |event| {
            event.seq > mark && event.data["id"] == id && !event.data["worded"].is_null()
        })
        .await;
    // The run that wrote it is over (what it wrote itself is not heard by it again).
    crate::soon("the runs after the card was written", async {
        loop {
            let event = runs.next().await.unwrap();
            let ours = event.data["blueprint"] == "std/spaced@1" && event.data["flow"] == "on.graded";
            if event.seq > written.seq && ours {
                return;
            }
        }
    })
    .await;
    let row = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(row["data"]["grade"], Value::Null, "{row}");
    (row["data"]["due"].clone(), whole(&row["data"]["interval"]), row["data"]["ease"].clone())
}

/// Waits for the end of the next run of what hears the cards that `runs` follows, of `flow`.
async fn over(runs: &mut crate::Followed, flow: &str) {
    crate::soon(flow, async {
        loop {
            let event = runs.next().await.unwrap();
            if event.data["blueprint"] == "std/spaced@1" && event.data["flow"] == flow {
                return;
            }
        }
    })
    .await;
}

/// A number that is whole, said as one: JavaScript hands `1` on as `1.0`.
fn whole(value: &Value) -> Value {
    match value.as_f64() {
        Some(number) if number.fract() == 0.0 => json!(number as i64),
        _ => value.clone(),
    }
}

/// What `record`'s history says, line by line, once it says `wanted`.
async fn said_once(rig: &Rig, record: &str, wanted: &str) -> Vec<String> {
    let mut written = rig.follow("collection.history");
    crate::soon("the card's history", async {
        loop {
            let kept = rig.read(&format!("/api/records/{record}/history")).await;
            let said: Vec<String> = kept["history"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|line| line["said"].as_str())
                .map(str::to_string)
                .collect();
            if said.iter().any(|line| line.contains(wanted)) {
                return said;
            }
            written.next().await.unwrap();
        }
    })
    .await
}

#[tokio::test]
async fn a_graded_card_is_given_its_next_day_by_sm2_in_its_zone_and_its_grade_cleared_in_one_line() {
    let rig = maths().await;
    let applied = scheduled(&rig).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // The table a person made keeps a history of its rows; nothing else of it changed.
    let tables = rig.read("/api/collections?project=maths").await;
    let table = tables["collections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "flashcards")
        .cloned()
        .unwrap();
    let fields: Vec<&str> =
        table["fields"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert_eq!(fields, ["title", "answer", "page", "due", "interval", "ease", "grade"], "{table}");

    // A new card has no day, which is due now: nothing is written of it.
    let mut runs = rig.follow("run.finished");
    let id = card(&rig, "What is a p-value?", json!({})).await;
    over(&mut runs, "on.added").await;
    let row = rig.read(&format!("/api/records/{id}")).await;
    assert!(["due", "interval", "ease", "grade"].iter().all(|name| row["data"][name].is_null()), "{row}");

    // Good, as a new card: tomorrow, counted from the day it is in New York, which is still 2025 there.
    let (due, interval, ease) = graded(&rig, &id, "good").await;
    assert_eq!((due, interval, ease), (json!("2026-01-01"), json!(1), json!(2.5)));
    let lines = said_once(&rig, &id, "studied: good, next in 1 day").await;
    // Who added it and who graded it, as a table made from the side panel keeps them, and then what the factory's
    // bot made of it, as one line.
    assert_eq!(lines[..2], ["Ada added it", "Ada changed its grade from nothing to good"], "{lines:?}");
    let studied: Vec<&String> = lines.iter().filter(|line| line.contains("studied")).collect();
    assert_eq!(studied.len(), 1, "{lines:?}");
    assert!(!studied[0].contains("changed"), "one line, saying nothing else of the write: {lines:?}");
    // Good after a day: three; easy after three: what good gives (8) and 1.3 times that.
    let (due, interval, _) = graded(&rig, &id, "good").await;
    assert_eq!((due, interval), (json!("2026-01-03"), json!(3)));
    let (due, interval, ease) = graded(&rig, &id, "easy").await;
    assert_eq!((due, interval, ease), (json!("2026-01-10"), json!(10), json!(2.65)));
    said_once(&rig, &id, "studied: easy, next in 10 days").await;
    // Hard: 1.2 times as long, and an ease a little less.
    let (_, interval, ease) = graded(&rig, &id, "hard").await;
    assert_eq!((interval, ease), (json!(12), json!(2.5)));

    // A word that is none of the four is left as it is.
    let (status, _) = rig
        .call(
            Method::PATCH,
            "/api/collections/maths/flashcards/fields/grade",
            Some(&rig.token),
            Some(json!({ "of": ["again", "hard", "good", "easy", "skip"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let mut runs = rig.follow("run.finished");
    let change = json!({ "fields": { "grade": "skip" } });
    rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(&rig.token), Some(change)).await;
    over(&mut runs, "on.graded").await;
    let row = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(
        (row["data"]["grade"].clone(), whole(&row["data"]["interval"])),
        (json!("skip"), json!(12)),
        "{row}"
    );
}

#[tokio::test]
async fn a_card_forgotten_again_and_again_never_has_an_ease_under_one_point_three() {
    let rig = maths().await;
    assert_eq!(scheduled(&rig).await["finished"]["status"], "ok");
    let id =
        card(&rig, "What does a warp hold?", json!({ "interval": 4, "ease": 1.35, "due": "2025-12-01" }))
            .await;
    let (due, interval, ease) = graded(&rig, &id, "again").await;
    assert_eq!((due, interval, ease), (json!("2026-01-01"), json!(1), json!(1.3)));
    let (_, interval, ease) = graded(&rig, &id, "again").await;
    assert_eq!((interval, ease), (json!(1), json!(1.3)));
    said_once(&rig, &id, "studied: again, next in 1 day").await;
}

#[tokio::test]
async fn studying_a_table_the_project_has_not_got_is_refused_saying_so() {
    let rig = maths().await;
    let params = json!({ "project": "maths", "table": "cards" });
    let asked = json!({ "blueprint": "std/spaced", "project": "maths", "params": params, "wait": true });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "failed", "{applied}");
    assert!(applied.to_string().contains("has no table called `cards`"), "{applied}");
}
