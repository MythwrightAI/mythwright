//! The earlier text of a long field, a press away from the line of history
//! that says it changed (`GET /api/records/{id}/earlier/{seq}`,
//! `studio::earlier`): kept in the write of the change, and named by the
//! line, whose number it is kept under. A card's body changed twice says,
//! at each line, what it said before and after; a short field the line
//! says from and to itself is kept too and is not named apart. A record of
//! another table the same. Read by whoever may read the record, and by
//! nobody else.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const NOTES: &str = "blueprint: notes
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields:
        title: { type: text, required: true }
        words: { type: text }
      history:
        record.updated: \"{actor} changed its {changed}\"
";

const FIRST: &str = "Bake the bread.\nUse the rye flour from the top shelf, and leave it to rise overnight.";
const SECOND: &str = "Bake the bread.\nUse the spelt flour, and leave it to rise for two hours in the warm.";
const THIRD: &str = "Bake two loaves.\nUse the spelt flour.";

/// The lines of `record`'s history that are changes, once there are `count`.
async fn changes(rig: &Rig, record: &str, count: usize) -> Vec<Value> {
    let mut written = rig.follow("collection.history");
    crate::soon("the changes in the record's history", async {
        loop {
            let kept = rig.read(&format!("/api/records/{record}/history")).await;
            let lines: Vec<Value> = kept["history"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|line| line["data"]["changed"].is_array())
                .cloned()
                .collect();
            if lines.len() >= count {
                return lines;
            }
            written.next().await.unwrap();
        }
    })
    .await
}

/// What each field said before and after the change at `line`.
async fn earlier(rig: &Rig, record: &str, line: &Value) -> Vec<(String, String, String)> {
    let seq = line["seq"].as_u64().unwrap();
    let read = rig.read(&format!("/api/records/{record}/earlier/{seq}")).await;
    read["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let text = |key: &str| one[key].as_str().unwrap().to_string();
            (text("field"), text("was"), text("now"))
        })
        .collect()
}

#[tokio::test]
async fn a_long_fields_earlier_text_is_kept_with_its_change_and_read_from_the_line_that_says_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Bread", "body": FIRST })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let change = |fields: Value| {
        let (rig, card) = (&rig, card.clone());
        async move {
            let (status, said) = rig
                .call(Method::PATCH, &format!("/api/board/items/{card}"), Some(&rig.token), Some(fields))
                .await;
            assert!(status.is_success(), "{said}");
        }
    };
    change(json!({ "body": SECOND })).await;
    change(json!({ "body": THIRD, "title": "Loaves" })).await;
    let lines = changes(&rig, &card, 2).await;
    // The line says the body only changed, and names its earlier text; the title it says from and to.
    assert_eq!(lines[0]["data"]["earlier"], json!(["body"]), "{:#}", lines[0]);
    assert!(lines[0]["said"].as_str().unwrap().contains("changed its body"), "{:#}", lines[0]);
    let mut kept: Vec<&str> =
        lines[1]["data"]["earlier"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    kept.sort_unstable();
    assert_eq!(kept, ["body", "title"], "{:#}", lines[1]);
    assert_eq!(lines[1]["data"]["was"]["title"], "Bread", "{:#}", lines[1]);
    // At each line, what it said before, and after: what the next change kept, or what it says now.
    assert_eq!(earlier(&rig, &card, &lines[0]).await, [("body".into(), FIRST.into(), SECOND.into())]);
    assert_eq!(
        earlier(&rig, &card, &lines[1]).await,
        [("body".into(), SECOND.into(), THIRD.into()), ("title".into(), "Bread".into(), "Loaves".into())]
    );

    // A record of another table, its own long field.
    let made = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let note = rig
        .send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Oven", "words": FIRST } }))
        .await;
    let note = note["id"].as_str().unwrap().to_string();
    let (status, said) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{note}"),
            Some(&rig.token),
            Some(json!({ "fields": { "words": THIRD } })),
        )
        .await;
    assert!(status.is_success(), "{said}");
    let line = changes(&rig, &note, 1).await.remove(0);
    assert_eq!(earlier(&rig, &note, &line).await, [("words".into(), FIRST.into(), THIRD.into())]);

    // Nothing at a line that kept nothing; refused to whoever may not read the record.
    let made = rig.read(&format!("/api/records/{card}/history")).await["history"][0]["seq"].as_u64().unwrap();
    assert_eq!(rig.read(&format!("/api/records/{card}/earlier/{made}")).await["fields"], json!([]));
    let less = crate::held::key(&rig, &["projects:read"]).await;
    let seq = lines[0]["seq"].as_u64().unwrap();
    let (status, refused) =
        rig.call(Method::GET, &format!("/api/records/{card}/earlier/{seq}"), Some(&less), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
