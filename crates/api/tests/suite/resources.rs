//! What an address names, resolved for whoever asks (`GET /api/resources/{*address}`, the crate `resources`, card 865):
//! each type to the page that opens it, a record by its table whatever its id holds, and what is kept from somebody
//! answered in the words of nothing there.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A library and a person's days, kept to `private:journal`; a plain table, and a gallery of mockups.
const TABLES: &str = r#"
blueprint: resourced
permissions: [projects, records]
steps:
  docs:
    do: collection.ensure
    with: { name: docs, store: documents, at: docs, fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } } }
  days:
    do: collection.ensure
    with: { name: days, store: documents, at: notes/days, reads: private:journal, fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } } }
  notes:
    do: collection.ensure
    with: { name: notes, fields: { title: { type: text, required: true } } }
  shots:
    do: collection.ensure
    with: { name: shots, store: mockups, at: shots, fields: { title: { type: text, required: true }, path: { type: text } } }
"#;

/// What the route answers `token` for `address`.
async fn resolved(rig: &Rig, token: &str, address: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, &format!("/api/resources/{address}"), Some(token), None).await
}

async fn written(rig: &Rig, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// The project `shop` with its tables, a document in each library, a note and a mockup.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    written(rig, "docs/guides/install.md", "# Installing it\n\nFirst the till.\n").await;
    written(rig, "notes/days/2026-11-14.md", "# Saturday\n\nThe marmalade is under the stairs.\n").await;
    written(rig, "shots/pricing/index.html", "<p>Prices</p>").await;
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Call the kiln man" } }))
        .await;
}

/// Somebody invited who does not manage the factory, and holds no `private:journal`: their session's token.
async fn member(rig: &Rig) -> String {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    grace["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn each_type_of_address_resolves_to_the_page_that_opens_it() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let page =
        rig.send("/api/pages", json!({ "title": "Palette", "body": "Blue.", "project": "shop" })).await;
    let page = page["id"].as_str().unwrap().to_string();
    let channel = rig.send("/api/channels", json!({ "name": "yard", "project": "shop" })).await;
    let channel = channel["id"].as_str().unwrap().to_string();
    rig.send("/api/agents", json!({ "name": "builder", "project": "shop" })).await;
    let agent = "builder".to_string();
    let instance =
        rig.read("/api/processes?project=shop").await["instances"][0]["id"].as_str().unwrap().to_string();
    let cases = [
        // A page by its title's words and its number, as the client's bar says it.
        (
            format!("page:{page}"),
            "page",
            Some("shop"),
            "Palette",
            format!("/page/palette-{}", page.trim_start_matches("@-topics-")),
        ),
        ("table:shop/notes".to_string(), "table", Some("shop"), "notes", "/shop/notes".to_string()),
        (
            "record:shop/notes/shop-notes-1".to_string(),
            "record",
            Some("shop"),
            "Call the kiln man",
            "/shop/notes#shop-notes-1".to_string(),
        ),
        (format!("channel:{channel}"), "channel", Some("shop"), "yard", format!("/channels/{channel}")),
        ("repository:shop".to_string(), "repository", Some("shop"), "Shop", "/shop/git".to_string()),
        ("library:shop/docs".to_string(), "library", Some("shop"), "docs", "/shop/docs".to_string()),
        (format!("agent:{agent}"), "agent", Some("shop"), agent.as_str(), "/agents".to_string()),
        ("project:shop".to_string(), "project", Some("shop"), "Shop", "/shop".to_string()),
    ];
    for (address, kind, group, name, open) in cases {
        let (status, answer) = resolved(&rig, &rig.token, &address).await;
        assert_eq!(status, StatusCode::OK, "{address}: {answer}");
        assert_eq!(
            answer,
            json!({ "type": kind, "address": address, "group": group, "name": name, "open": open }),
            "{address}"
        );
    }
    let (status, process) = resolved(&rig, &rig.token, &format!("process:{instance}")).await;
    assert_eq!(status, StatusCode::OK, "{process}");
    assert_eq!(
        (process["type"].as_str(), process["open"].as_str()),
        (Some("process"), Some(format!("/instance/{instance}").as_str())),
        "{process}"
    );
    assert_eq!(process["group"], "shop", "{process}");
}

#[tokio::test]
async fn a_record_of_a_documents_table_a_mockups_table_and_a_plain_table_each_resolves_by_its_table() {
    let rig = Rig::new().await;
    shop(&rig).await;
    for (address, name) in [
        // A document's id holds `:` where its path held `/`.
        ("record:shop/docs/shop-docs:guides:install", "Installing it"),
        ("record:shop/shots/shop-shots:pricing", "pricing"),
        ("record:shop/notes/shop-notes-1", "Call the kiln man"),
    ] {
        let (status, answer) = resolved(&rig, &rig.token, address).await;
        assert_eq!(status, StatusCode::OK, "{address}: {answer}");
        assert_eq!(
            (answer["type"].as_str(), answer["name"].as_str()),
            (Some("record"), Some(name)),
            "{address}: {answer}"
        );
    }
    // Of another table, or none of this one, it is nothing there.
    for address in [
        "record:shop/notes/shop-docs:guides:install",
        "record:shop/docs/shop-notes-1",
        "record:shop/notes/shop-notes-9",
    ] {
        let (status, answer) = resolved(&rig, &rig.token, address).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{address}: {answer}");
        assert_eq!(answer["error"]["message"], format!("there is nothing at `{address}`"), "{address}");
    }
}

#[tokio::test]
async fn an_id_that_two_projects_could_own_resolves_to_the_one_its_address_names() {
    // In one journal a record's id is the factory's, and the second record of an id is refused where it is made: no id
    // is two projects' there.
    if crate::one_journal() {
        return;
    }
    let rig = Rig::new().await;
    shop(&rig).await;
    // `shop-notes-1` is the first note of `shop`, and the first card of a project called `shop-notes`.
    rig.send("/api/projects", json!({ "name": "Shop Notes", "set_up": false })).await;
    rig.board("shop-notes").await;
    let card = rig.send("/api/board/shop-notes/items", json!({ "title": "Sweep the floor" })).await;
    assert_eq!(card["id"], "shop-notes-1", "{card}");
    let (_, note) = resolved(&rig, &rig.token, "record:shop/notes/shop-notes-1").await;
    let (_, swept) = resolved(&rig, &rig.token, "record:shop-notes/board/shop-notes-1").await;
    assert_eq!(
        (note["name"].as_str(), note["group"].as_str()),
        (Some("Call the kiln man"), Some("shop")),
        "{note}"
    );
    assert_eq!(
        (swept["name"].as_str(), swept["group"].as_str()),
        (Some("Sweep the floor"), Some("shop-notes")),
        "{swept}"
    );
}

#[tokio::test]
async fn what_is_kept_from_the_reader_is_answered_in_the_words_of_nothing_there() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let grace = member(&rig).await;
    let kept = rig.send("/api/channels", json!({ "name": "Pay review", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    let kept_from = [
        "record:shop/days/shop-days:2026-11-14".to_string(),
        "table:shop/days".to_string(),
        "library:shop/days".to_string(),
        format!("channel:{kept}"),
    ];
    for address in &kept_from {
        // The owner reads each; Grace is told there is nothing there, as of an address of nothing.
        let (status, answer) = resolved(&rig, &rig.token, address).await;
        assert_eq!(status, StatusCode::OK, "{address}: {answer}");
        let (status, refused) = resolved(&rig, &grace, address).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{address}: {refused}");
        assert_eq!(refused["error"]["message"], format!("there is nothing at `{address}`"), "{address}");
        assert!(!refused.to_string().contains("private:journal"), "{refused}");
    }
    let (status, nothing) = resolved(&rig, &grace, "table:shop/nothing").await;
    assert_eq!(
        (status, nothing["error"]["message"].as_str()),
        (StatusCode::NOT_FOUND, Some("there is nothing at `table:shop/nothing`"))
    );
}

#[tokio::test]
async fn a_key_without_the_types_scope_is_refused_alike_for_a_record_that_is_there_and_one_that_is_not() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let made = rig.send("/api/credentials", json!({ "name": "helper", "scopes": ["channels:read"] })).await;
    let key = made["token"].as_str().unwrap().to_string();
    let (there, refused) = resolved(&rig, &key, "record:shop/notes/shop-notes-1").await;
    let (absent, refused_too) = resolved(&rig, &key, "record:shop/notes/shop-notes-9").await;
    assert_eq!(there, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!((absent, refused_too), (there, refused), "refused the same whether it is there or not");
    // And an address that is none is said to be none, in a sentence; asking without signing in is refused as anywhere.
    let (status, none) = resolved(&rig, &rig.token, "shop-notes-1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{none}");
    assert!(none["error"]["message"].as_str().unwrap().starts_with("`shop-notes-1` is no address"), "{none}");
    let (status, _) = rig.call(Method::GET, "/api/resources/project:shop", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
