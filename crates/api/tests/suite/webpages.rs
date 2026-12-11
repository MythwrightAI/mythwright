//! A page's Web page switch (card 1221, P3): one flag of the page's own row, `page_web`, switched in its Design
//! panel's This page and its Details' Page group, by `mw page web` and by any door that writes a record. It is the
//! page's, for everyone who reads it, saved as it is switched (no Save for everyone); refused to whoever may not write
//! the page, and to anything but true or false.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept;

async fn set(rig: &Rig, token: &str, page: &str, fields: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("/api/records/{page}"), Some(token), Some(json!({ "fields": fields })))
        .await
}

/// What `token` reads of the page's switch: nothing where it says nothing.
async fn web(rig: &Rig, token: &str, page: &str) -> Value {
    let (status, read) = rig.call(Method::GET, &format!("/api/pages/{page}"), Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    read["page"]["data"]["page_web"].clone()
}

#[tokio::test]
async fn a_pages_web_switch_is_kept_with_it_and_read_by_everyone_who_reads_it_without_a_save() {
    let rig = Rig::new().await;
    // A second person comes by an invitation, which a premium factory gives.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = kept::person(&rig, "Grace").await;
    let body = "```section\nid: hero\n# Who we are\n```\n";
    let page = rig.send("/api/pages", json!({ "title": "Shop", "body": body })).await;
    let page = page["id"].as_str().unwrap().to_string();
    assert_eq!(
        web(&rig, &rig.token, &page).await,
        Value::Null,
        "a page is a plain document until it is switched"
    );
    assert_eq!(web(&rig, &grace.token, &page).await, Value::Null);

    let mark = rig.mark();
    let (status, said) = set(&rig, &rig.token, &page, json!({ "page_web": true })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Both readers read it at once, and the second hears it said, as her window follows what is said.
    assert_eq!(web(&rig, &rig.token, &page).await, json!(true));
    assert_eq!(web(&rig, &grace.token, &page).await, json!(true));
    let (status, heard) = rig
        .call(Method::GET, "/api/events/recent?topics=record.updated&limit=50", Some(&grace.token), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{heard}");
    let of_it = heard["events"].as_array().unwrap().iter().any(|event| event.to_string().contains(&page));
    assert!(of_it, "Grace hears the page changed: {heard}");
    assert!(rig.mark() > mark);

    // Switched off by her, as the page's own: the owner reads it off.
    let (status, said) = set(&rig, &grace.token, &page, json!({ "page_web": false })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(web(&rig, &rig.token, &page).await, json!(false));
    // The page's words are not changed by the switch.
    assert_eq!(rig.read(&format!("/api/pages/{page}")).await["page"]["data"]["body"], body);
}

#[tokio::test]
async fn a_pages_web_switch_is_refused_to_whoever_may_not_write_the_page_and_to_anything_but_on_or_off() {
    let rig = Rig::new().await;
    let page = rig.send("/api/pages", json!({ "title": "Shop", "body": "Words." })).await;
    let page = page["id"].as_str().unwrap().to_string();
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let reader = reader["token"].as_str().unwrap().to_string();
    let (status, said) = set(&rig, &reader, &page, json!({ "page_web": true })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert_eq!(web(&rig, &reader, &page).await, Value::Null, "what was refused changed nothing");

    let (status, said) = set(&rig, &rig.token, &page, json!({ "page_web": "on" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("is true or false (on or off)"), "{said}");
    assert_eq!(web(&rig, &rig.token, &page).await, Value::Null);
}
