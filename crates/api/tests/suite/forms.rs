//! Forms (card 926): a view of a table that others fill in, each send one
//! row as whoever sent it. F0: a table's views are changed one at a time,
//! each in the write that says it, since a view now holds who may send a
//! form.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A project `shop` with a table `leads` written by hand: a name it must have, an email and a budget asked of
/// whoever sends, and an `approved` flag and a `status` nobody outside is to set.
const LEADS: &str = r#"
blueprint: leads
permissions: [projects, records]
steps:
  leads:
    do: collection.ensure
    with:
      name: leads
      fields:
        name: { type: text, required: true }
        email: { type: text }
        budget: { type: number }
        approved: { type: flag }
        status: { type: choice, of: [new, called, won] }
"#;

pub(crate) async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let made = rig.send("/api/apply", json!({ "source": LEADS, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
}

/// The views of `leads` its owner sees, by name.
async fn view_names(rig: &Rig) -> Vec<String> {
    let listed = rig.read("/api/collections/shop/leads/views").await;
    let mut names: Vec<String> = listed["views"]
        .as_array()
        .unwrap()
        .iter()
        .map(|view| view["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn views_saved_at_once_are_each_kept_and_each_said() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let mark = rig.mark();
    let save = |name: &str| {
        let body = json!({ "name": name, "kind": "table" });
        rig.call(Method::POST, "/api/collections/shop/leads/views", Some(&rig.token), Some(body))
    };
    let names: Vec<String> = (1..=8).map(|nth| format!("Mine {nth}")).collect();
    let saved = futures_util::future::join_all(names.iter().map(|name| save(name))).await;
    for (status, said) in &saved {
        assert_eq!(*status, StatusCode::OK, "{said}");
    }
    let now = view_names(&rig).await;
    for name in &names {
        assert!(now.contains(name), "{name} kept, among {now:?}");
    }
    let query = journal::EventQuery {
        after: mark,
        topics: "collection.views".into(),
        limit: 100,
        ..Default::default()
    };
    let said: Vec<Value> = rig.said(query).await.iter().map(|event| event.data["view"].clone()).collect();
    for name in &names {
        assert!(said.contains(&json!(name)), "{name} said, among {said:?}");
    }
}
