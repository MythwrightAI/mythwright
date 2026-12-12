//! A pipeline's contract says how its table is first looked at (`[[views]]`), a view laid out as a chart among them
//! (card 1097: the rest rates a train measured, gathered by train, and over time a line for each thing measured). Its
//! views come with the table its pipeline makes, and set again over a table its pipeline keeps from before, they
//! take the place of those it declared then; a view somebody saved stays.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::outside::{key, told};
use crate::rig::Rig;

/// A contract of rest rates as the resting-rate check's figures are said, with `views` after its fields.
fn rates(name: &str, topic: &str, views: &str) -> String {
    let fields = [("title", "text"), ("train", "text"), ("date", "date"), ("ms_a_minute", "number")]
        .iter()
        .map(|(field, kind)| format!("[[fields]]\nfrom = \"{field}\"\nto = \"{field}\"\nkind = \"{kind}\"\n"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "name = \"{name}\"\nfills = \"{name}\"\n\n[source]\nkind = \"event\"\ntopic = \"{topic}\"\n\n[sync]\nwhen = \"each\"\n\n{fields}\n[[fields]]\nfrom = \"what\"\nto = \"what\"\nkind = \"choice\"\nof = [\"daemon\", \"page\"]\n{views}"
    )
}

const VIEWS: &str = r#"
[[views]]
name = "By train"
sort = "date"
down = true
group = "train"

[[views]]
name = "Over time"
layout = "chart"
chart = { kind = "lines", x = "date", y = ["ms_a_minute"], colour = "what" }
"#;

async fn set(rig: &Rig, contract: &str) -> (StatusCode, Value) {
    rig.call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract }))).await
}

/// The views of the shop's table `name`, each as the API hands it.
async fn views(rig: &Rig, name: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/shop/{name}/views")).await;
    read["views"].as_array().cloned().unwrap_or_default()
}

fn names(views: &[Value]) -> Vec<&str> {
    views.iter().map(|view| view["name"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn a_contracts_views_come_with_its_table_and_set_again_take_the_place_of_those_it_declared_before() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let token = key(&rig, &["emit:rest.measured", "emit:rest.again"]).await;

    // Made by its pipeline, the table is shown as its contract says: gathered by train, the newest first, and a chart.
    let (status, made) = set(&rig, &rates("rest-again", "rest.again", VIEWS)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let figure = json!({ "title": "t1: the daemon", "train": "t1", "date": "2026-12-07", "what": "daemon", "ms_a_minute": 120 });
    told(&rig, &token, "rest.again", figure.clone(), 1).await;
    let shown = views(&rig, "rest-again").await;
    assert_eq!(names(&shown), ["By train", "Over time"], "{shown:?}");
    assert_eq!((&shown[0]["kind"], &shown[0]["group"]), (&json!("table"), &json!("train")));
    assert_eq!(shown[0]["sorts"], json!([{ "field": "date", "down": true }]));
    assert_eq!(shown[1]["kind"], "chart");
    assert_eq!(
        shown[1]["chart"],
        json!({ "kind": "lines", "x": "date", "y": ["ms_a_minute"], "colour": "what" })
    );

    // A table made before its contract said views has the one every table has, and a view somebody saved.
    let (status, set_first) = set(&rig, &rates("rest-rates", "rest.measured", "")).await;
    assert_eq!(status, StatusCode::OK, "{set_first}");
    told(&rig, &token, "rest.measured", figure, 1).await;
    assert_eq!(names(&views(&rig, "rest-rates").await), ["all"]);
    let mine = json!({ "name": "Mine", "kind": "table", "group": "what" });
    rig.send("/api/collections/shop/rest-rates/views", mine).await;

    // Set again with views, they take the place of the one declared before; the one saved stays after them.
    let (status, set_now) = set(&rig, &rates("rest-rates", "rest.measured", VIEWS)).await;
    assert_eq!(status, StatusCode::OK, "{set_now}");
    assert!(
        set_now["said"]
            .to_string()
            .contains("`rest-rates` is shown as its contract says: `By train`, `Over time`."),
        "{set_now}"
    );
    let shown = views(&rig, "rest-rates").await;
    assert_eq!(names(&shown), ["By train", "Over time", "Mine"], "{shown:?}");
    assert_eq!(shown[1]["chart"]["colour"], "what");
    assert_eq!(shown[2]["group"], "what");

    // Set the same again, nothing is changed and nothing said of it.
    let (_, same) = set(&rig, &rates("rest-rates", "rest.measured", VIEWS)).await;
    assert!(!same["said"].to_string().contains("is shown as"), "{same}");

    // A chart that cannot be drawn from what the contract's fields are is refused as it is set, and nothing changes.
    let odd = VIEWS.replace("colour = \"what\"", "colour = \"ms_a_minute\"");
    let (status, refused) = set(&rig, &rates("rest-rates", "rest.measured", &odd)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused.to_string().contains("colours its points by `ms_a_minute`, which is no column"),
        "{refused}"
    );
    assert_eq!(names(&views(&rig, "rest-rates").await), ["By train", "Over time", "Mine"]);
}
