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

/// The form `Talk` of `leads`, asking a name (needed), an email and a budget, saved and shared by the owner: its id.
pub(crate) async fn talk(rig: &Rig) -> String {
    let form = json!({
        "title": "Talk to us",
        "questions": [
            { "field": "name", "ask": "Your name", "required": true },
            { "field": "email", "ask": "Where we write back" },
            { "field": "budget" }
        ],
        "thanks": "Thank you."
    });
    let body = json!({ "name": "Talk", "kind": "form", "form": form });
    rig.send("/api/collections/shop/leads/views", body).await;
    let shared = rig.send("/api/collections/shop/leads/views/Talk/share", json!({})).await;
    let view =
        shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap().clone();
    view["form"]["id"].as_str().expect("an id once shared").to_string()
}

#[tokio::test]
async fn a_form_is_saved_as_a_view_given_an_id_as_it_is_shared_and_refused_in_its_sentence_where_it_cannot_be()
 {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    assert!(id.starts_with("form_"), "{id}");
    // Saved again with an id and senders of its own: neither is kept.
    let body = json!({ "name": "Talk", "kind": "form", "form": {
        "id": "form_mine", "senders": ["members"], "questions": [{ "field": "name", "required": true }]
    } });
    let saved = rig.send("/api/collections/shop/leads/views", body).await;
    let view = saved["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap().clone();
    assert_eq!((&view["form"]["id"], view["form"].get("senders")), (&json!(id), None), "{view}");
    // One that does not ask what the table needs is refused, naming it.
    let body = json!({ "name": "Short", "kind": "form", "form": { "questions": [{ "field": "email" }] } });
    let (status, said) =
        rig.call(Method::POST, "/api/collections/shop/leads/views", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("does not ask `name` as needed"), "{said}");
}
