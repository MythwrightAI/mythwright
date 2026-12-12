//! The insights example's Merge-trains keeps when a train landed as a date with its time, so its table sorts by
//! when and not by the words (card 1093): "Nov 30 …" sorted after "Dec 7 …" while it was words. A table kept from
//! before keeps its words until they are said again as dates, and is made a date when they all are.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::outside::{insights, key, rows, told};
use crate::rig::Rig;

/// Sets a pipeline's contract in the shop: what it answered.
async fn set(rig: &Rig, contract: &str) -> Value {
    let (status, set) = rig
        .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    set
}

/// The kind the shop's Merge-trains keeps `field` as.
async fn kind_of(rig: &Rig, field: &str) -> Value {
    let listed = rig.read("/api/collections?project=shop").await;
    let table =
        listed["collections"].as_array().unwrap().iter().find(|one| one["name"] == "merge-trains").cloned();
    let fields = table.map(|table| table["fields"].clone()).unwrap_or_default();
    let found = fields.as_array().into_iter().flatten().find(|one| one["name"] == field).cloned();
    found.map(|one| one["kind"].clone()).unwrap_or_else(|| fields[field]["kind"].clone())
}

/// The trains of the shop, newest landed first, as the table's window sorts them: each its release.
async fn newest_first(rig: &Rig) -> Vec<Value> {
    let read = rig.read("/api/collections/shop/merge-trains/rows?sort=-landed").await;
    let rows = read["rows"].as_array().or_else(|| read["records"].as_array()).cloned().unwrap_or_default();
    rows.iter().map(|row| row["data"]["release"].clone()).collect()
}

fn example(file: &str) -> String {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/insights");
    std::fs::read_to_string(folder.join(file)).unwrap()
}

#[tokio::test]
async fn a_train_lands_as_a_date_with_its_time_and_its_table_sorts_by_when_and_not_by_the_words() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    rig.board("shop").await;
    insights(&rig, "shop").await;
    let token = key(&rig, &["emit:train.landed"]).await;
    for (release, landed) in [
        ("aaaaaaa1", "2026-11-30T23:10:00+01:00"),
        ("bbbbbbb2", "2026-12-07T18:17:00+01:00"),
        ("ccccccc3", "2026-12-07T09:05:00+01:00"),
    ] {
        told(&rig, &token, "train.landed", json!({ "release": release, "landed": landed, "commits": 2 }), 1)
            .await;
    }
    assert_eq!(kind_of(&rig, "landed").await, "date");
    assert_eq!(newest_first(&rig).await, [json!("bbbbbbb2"), json!("ccccccc3"), json!("aaaaaaa1")]);
    // Its title says when in words, as it was said there.
    let trains = rows(&rig, "merge-trains").await;
    let titled = trains.iter().find(|row| row["data"]["release"] == "bbbbbbb2").unwrap();
    assert_eq!(
        (&titled["data"]["title"], &titled["data"]["landed"]),
        (&json!("Train landed Dec 7, 6:17 PM"), &json!("2026-12-07T18:17:00+01:00"))
    );
    // A time that is not a date is no date: it is left out of the row, and the row is written.
    told(&rig, &token, "train.landed", json!({ "release": "ddddddd4", "landed": "Dec 8, 6:17 PM" }), 1).await;
    let trains = rows(&rig, "merge-trains").await;
    let worded = trains.iter().find(|row| row["data"]["release"] == "ddddddd4").unwrap();
    assert!(worded["data"].get("landed").is_none_or(Value::is_null), "{worded}");
}

#[tokio::test]
async fn a_table_kept_while_its_times_were_words_keeps_them_until_they_are_said_again_as_dates() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    rig.board("shop").await;
    let shaping = example("shaping.js");
    rig.send("/api/blueprints", json!({ "source": shaping, "file": "shaping.js" })).await;
    // The contract as it was: its times words.
    let now = example("merge-trains.toml");
    let before = now.replace("kind = \"date\"", "kind = \"text\"");
    set(&rig, &before).await;
    let token = key(&rig, &["emit:train.landed"]).await;
    let worded = json!({ "release": "aaaaaaa1", "landed": "Dec 1, 5:00 PM" });
    told(&rig, &token, "train.landed", worded, 1).await;
    assert_eq!(kind_of(&rig, "landed").await, "text");

    // Set as it is now, the column stays words while a row says words, and that is said; the row reads as it did.
    let set_now = set(&rig, &now).await;
    let said = set_now["said"].to_string();
    assert!(
        said.contains("`landed` of `merge-trains`: 1 record(s) hold words that are not a date"),
        "{set_now}"
    );
    assert_eq!(kind_of(&rig, "landed").await, "text");
    let trains = rows(&rig, "merge-trains").await;
    assert_eq!(trains[0]["data"]["landed"], "Dec 1, 5:00 PM", "{trains:?}");

    // Said again as a date, the train's row holds the date in its words; set again, the column is a date.
    let dated = json!({ "release": "aaaaaaa1", "landed": "2026-12-01T17:00:00+01:00" });
    told(&rig, &token, "train.landed", dated, 1).await;
    let set_again = set(&rig, &now).await;
    assert!(
        set_again["said"].to_string().contains("`landed` of `merge-trains`, once words, is now a date."),
        "{set_again}"
    );
    assert_eq!(kind_of(&rig, "landed").await, "date");
    let trains = rows(&rig, "merge-trains").await;
    assert_eq!(trains[0]["data"]["landed"], "2026-12-01T17:00:00+01:00", "{trains:?}");
}
