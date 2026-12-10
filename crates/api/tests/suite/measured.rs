//! A card's measures, said as it is done (card 915): a turn on a card says
//! the card as it finishes, and a card that comes to its board's last column
//! says what it came to (`cards.measured`, `std/cards` over `board.measures`),
//! the figures `board cost` and `board times` give, for a pipeline to keep
//! as a row with no program of its own.

use serde_json::json;

use crate::fleets::{add, rig, shop};
use crate::lanes::{move_card, moved};

#[tokio::test]
async fn a_card_worked_to_done_says_what_it_came_to_as_board_cost_and_its_times_say_it() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    // Each turn on it says it was on this card.
    let card = id.clone();
    let turn = rig.event("agent.turn.finished", move |event| event.data["slot"] == "shop-worker-1").await;
    assert_eq!(turn.data["card"], json!(card), "{}", turn.data);
    moved(&rig, &id, "done", 0).await;
    let card = id.clone();
    let measured = rig.event("cards.measured", move |event| event.data["card"] == card.as_str()).await;
    let said = &measured.data;
    // As `board cost` lays it out.
    let cost = rig.read(&format!("/api/board/items/{id}/cost")).await;
    for (field, from) in
        [("cost_usd", "cost_usd"), ("turns", "turns"), ("work_ms", "took_ms"), ("sent", "sent")]
    {
        assert_eq!(said[field], cost["spent"][from], "{field}: {said} against {cost}");
    }
    // And as its times say them.
    let times = rig.read("/api/board/shop/times").await;
    let row =
        times["cards"].as_array().unwrap().iter().find(|one| one["card"] == id.as_str()).unwrap().clone();
    for field in ["rounds", "back", "verdicts", "added", "done"] {
        assert_eq!(said[field], row[field], "{field}: {said} against {row}");
    }
    for one in row["spent"].as_array().unwrap() {
        assert_eq!(said["columns"][one["column"].as_str().unwrap()], one["ms"], "{said} against {row}");
    }
    assert_eq!(said["whole_ms"], json!(row["done"].as_i64().unwrap() - row["added"].as_i64().unwrap()));
    assert_eq!(
        (said["project"].as_str(), said["column"].as_str(), said["rounds"].as_i64()),
        (Some("shop"), Some("done"), Some(1))
    );
    assert!(said["turns"].as_i64().unwrap() >= 2, "worked and reviewed: {said}");
}

#[tokio::test]
async fn a_card_sent_back_with_no_verdict_says_so_apart_from_one_sent_back_for_its_work() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let first = moved(&rig, &id, "review", 0).await;
    // Sent back by a person for the work, and once more for something else.
    move_card(&rig, &id, "doing", Some("The total is wrong.")).await;
    let second = moved(&rig, &id, "review", first).await;
    move_card(&rig, &id, "doing", Some("Not a verdict: the branch was behind.")).await;
    moved(&rig, &id, "review", second).await;
    move_card(&rig, &id, "done", None).await;
    let card = id.clone();
    let measured = rig.event("cards.measured", move |event| event.data["card"] == card.as_str()).await;
    assert_eq!(
        (&measured.data["back"], &measured.data["verdicts"]),
        (&json!(2), &json!(1)),
        "{}",
        measured.data
    );
}

#[tokio::test]
async fn the_insights_pipeline_keeps_a_cards_measures_as_a_row_with_no_program_of_its_own() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/insights");
    let contract = std::fs::read_to_string(folder.join("card-measures.toml")).unwrap();
    rig.call(
        reqwest::Method::PUT,
        "/api/fills/shop",
        Some(&rig.token),
        Some(json!({ "contract": contract })),
    )
    .await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let card = id.clone();
    let measured = rig.event("cards.measured", move |event| event.data["card"] == card.as_str()).await;
    let made = rig.event("record.created", |event| event.data["collection"] == "card-measures").await;
    let row = rig.read(&format!("/api/records/{}", made.data["id"].as_str().unwrap())).await;
    let kept = &row["data"];
    assert_eq!(
        (&kept["card"], &kept["title"], &kept["turns"], &kept["rounds"], &kept["sent_back"]),
        (
            &json!(id),
            &json!("Add a cart"),
            &measured.data["turns"],
            &measured.data["rounds"],
            &measured.data["back"]
        ),
        "{row}"
    );
}

/// What `cargo xtask crate-costs --emit` says of a crate (card 1283), kept as a row of `crate-costs` by the
/// example's contract: each figure in the kind its column is, a time in milliseconds kept in seconds, and a figure
/// that was not measured left empty.
#[tokio::test]
async fn the_crate_costs_pipeline_keeps_what_a_crate_costs_as_a_row_of_its_kinds() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/insights");
    let contract = std::fs::read_to_string(folder.join("crate-costs.toml")).unwrap();
    rig.call(
        reqwest::Method::PUT,
        "/api/fills/shop",
        Some(&rig.token),
        Some(json!({ "contract": contract })),
    )
    .await;
    let said = json!({
        "measure": "2026-12-10T19:42:47+00:00 runner", "title": "runner · 2026-12-10", "date": "2026-12-10",
        "at": "2026-12-10T19:42:47+00:00", "commit": "c280a4f5c", "ceiling": 25000, "crate": "runner",
        "src_lines": 20000, "test_lines": 9000, "files": 40, "largest_file": "src/lib.rs", "largest_lines": 990,
        "dependents": 31, "in_factory": "yes", "longest_path": "yes", "rebuild_top": 12, "jobs": "8", "cpus": 32,
        "quiet": "no", "clean_ms": 41500, "rebuild_ms": 12300, "load": 13.5, "levels_above": 15,
        "levels_below": 5
    });
    rig.send("/api/emit/crate.measured", said).await;
    let made = rig.event("record.created", |event| event.data["collection"] == "crate-costs").await;
    let row = rig.read(&format!("/api/records/{}", made.data["id"].as_str().unwrap())).await;
    let kept = &row["data"];
    assert_eq!(
        (&kept["crate"], &kept["src_lines"], &kept["ceiling"], &kept["rebuild_seconds"], &kept["quiet"]),
        (&json!("runner"), &json!(20000), &json!(25000), &json!(12.3), &json!("no")),
        "{row}"
    );
    assert_eq!((&kept["levels_above"], &kept["levels_below"]), (&json!(15), &json!(5)), "{row}");
    assert!(kept["peak_mb"].is_null(), "a figure not measured is left empty: {row}");
}
