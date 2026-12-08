//! A pipeline's rounds a window at a time, each with the rows it wrote (card 1099, `settings::fills::rounds`): what
//! its drawer's Runs draws as a table of what each round wrote.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::filled::{BUILDS, key, said, set, shop};

async fn rounds(rig: &crate::Rig, query: &str) -> Value {
    rig.read(&format!("/api/fills/shop/Builds/rounds{query}")).await
}

#[tokio::test]
async fn each_round_says_the_rows_it_wrote_with_their_values_who_said_it_and_what_a_change_was_before() {
    let rig = shop().await;
    let (status, made) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 201, "result": "passed" }))
        .await;
    said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 60, "result": "passed" }))
        .await;

    let read = rounds(&rig, "").await;
    assert_eq!((&read["fills"], &read["more"]), (&json!("builds"), &json!(false)), "{read}");
    let [changed, added] = read["rounds"].as_array().unwrap().as_slice() else {
        panic!("two rounds: {read}")
    };
    // The latest first: the build said again by its key changed its row, which is known by its values as they are now.
    let row = &changed["wrote"][0];
    assert_eq!(
        (&row["was"], &row["values"]["name"], &row["values"]["seconds"]),
        (&json!("changed"), &json!("cli"), &json!(60)),
        "{changed}"
    );
    assert_eq!(row["before"], json!({ "seconds": 201, "took": "3 min 21 s" }), "{changed}");
    assert_eq!(
        added["wrote"],
        json!([{ "id": added["wrote"][0]["id"], "was": "added", "values": { "name": "cli", "seconds": 201, "took": "3 min 21 s", "result": "passed" } }]),
        "{added}"
    );
    let from = &added["from"];
    assert_eq!(
        (&from["from"], &from["who"]),
        (&json!("build.sh"), &json!("Ada (with the key builder)")),
        "{from}"
    );
    assert_eq!((&added["added"], &added["unkept"]), (&json!(1), &json!(false)), "{added}");
}

#[tokio::test]
async fn rounds_are_read_a_window_at_a_time_each_going_on_from_the_round_the_last_ended_at() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    for name in ["a", "b", "c"] {
        said(&rig, &token, "build.ran", "build.sh", json!({ "name": name, "secs": 1, "result": "passed" }))
            .await;
    }
    let names = |read: &Value| -> Vec<Value> {
        read["rounds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["wrote"][0]["values"]["name"].clone())
            .collect()
    };
    let first = rounds(&rig, "?limit=2").await;
    assert_eq!((names(&first), &first["more"]), (vec![json!("c"), json!("b")], &json!(true)), "{first}");
    let last = first["rounds"][1]["run"].as_str().unwrap();
    let next = rounds(&rig, &format!("?limit=2&after={last}")).await;
    assert_eq!((names(&next), &next["more"]), (vec![json!("a")], &json!(false)), "{next}");
}
