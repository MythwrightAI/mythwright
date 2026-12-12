//! A column that is a button (`typed::button`), through the daemon: added
//! with what a press does, by whoever may change the table's columns and
//! to a table its blueprint keeps too; changed and checked against the
//! columns there are; keeping no value; declared by a blueprint; and
//! pressed, where it does something, as whoever presses it, with what they
//! may do, the row's change saying which button made it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;

const FIELDS: &str = "/api/collections/shop/builds/fields";

/// Shop, with a table of builds that has a log and a state.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let params = json!({ "name": "builds", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-builds", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    for (label, kind) in [("Log", "text"), ("State", "text"), ("Seconds", "number")] {
        rig.send(FIELDS, json!({ "label": label, "kind": kind })).await;
    }
}

async fn build(rig: &Rig, title: &str) -> String {
    let fields = json!({ "title": title, "log": "/var/runs/1.log" });
    let added = rig.send("/api/collections/shop/builds/records", json!({ "fields": fields })).await;
    added["id"].as_str().unwrap_or_else(|| panic!("{added}")).to_string()
}

async fn field(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/collections?project=shop").await;
    let table =
        all["collections"].as_array().unwrap().iter().find(|one| one["name"] == "builds").cloned().unwrap();
    table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap_or(Value::Null)
}

async fn change(rig: &Rig, name: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("{FIELDS}/{name}"), Some(&rig.token), Some(body)).await
}

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

async fn me(rig: &Rig) -> String {
    rig.read("/api/me").await["actor"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_button_is_added_with_what_a_press_does_and_keeps_no_value() {
    let rig = &Rig::new().await;
    shop(rig).await;
    let logs =
        json!({ "label": "Process logs", "kind": "button", "button": { "open": "file", "field": "Log" } });
    let added = rig.send(FIELDS, logs).await;
    assert_eq!(added["field"], "process_logs");
    rig.event("collection.fields", |event| {
        event.data["field"] == "process_logs" && event.data["did"] == "added"
    })
    .await;
    let button = field(rig, "process_logs").await;
    assert_eq!(button["kind"], "button");
    // The column is said by its name, and where nothing says where, it opens in the drawer.
    assert_eq!(button["button"], json!({ "open": "file", "field": "log", "in": "drawer" }));

    // It keeps nothing: a row that says something there is refused, one that says nothing is not.
    let fields = json!({ "title": "one", "process_logs": "x" });
    let (status, refused) =
        rig.post("/api/collections/shop/builds/records", json!({ "fields": fields })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("a button keeps no value"), "{refused}");
    build(rig, "two").await;

    // What it does is changed, and checked against the columns there are.
    let set = json!({ "button": { "label": "Done", "do": { "do": "set", "field": "state", "to": "done" } } });
    let (status, answer) = change(rig, "process_logs", set).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    rig.event("collection.fields", |event| {
        event.data["field"] == "process_logs" && event.data["did"] == "button"
    })
    .await;
    let now = field(rig, "process_logs").await["button"].clone();
    assert_eq!(now, json!({ "label": "Done", "do": { "do": "set", "field": "state", "to": "done" } }));
    let cases = [
        (json!({ "open": "file", "field": "seconds" }), "which is not words"),
        (json!({ "open": "record", "field": "gone" }), "names no such column"),
        (json!({ "open": "link", "link": "javascript:alert(1)" }), "begins `https://`"),
        (
            json!({ "open": "link", "link": "https://ci.example/{Title}", "in": "drawer" }),
            "only what is the factory's",
        ),
        (json!({ "open": "row", "in": "sideways" }), "none of: drawer, same, new"),
        (json!({ "open": "row", "do": { "do": "set", "field": "state", "to": 1 } }), "a press does one"),
        (json!({ "do": { "do": "set", "field": "gone", "to": 1 } }), "no column of the table"),
        (json!({ "do": { "do": "tell", "to": [], "says": "x" } }), "say whom to tell"),
        (json!({ "opens": "row" }), "which a button does not"),
    ];
    for (asked, words) in cases {
        let (status, refused) = change(rig, "process_logs", json!({ "button": asked })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{asked}: {refused}");
        assert!(said(&refused).contains(words), "{asked}: {refused}");
    }
    assert_eq!(field(rig, "process_logs").await["button"], now, "nothing refused was kept");
    // A web address opens in a new tab where nothing says where.
    let link = json!({ "button": { "open": "link", "link": "https://ci.example/runs/{Title}" } });
    assert_eq!(change(rig, "process_logs", link).await.0, StatusCode::OK);
    assert_eq!(field(rig, "process_logs").await["button"]["in"], "new");

    // Only a button says what a press does, and words are not made one by it.
    let (status, refused) = change(rig, "state", json!({ "button": { "open": "row" } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("only a button says what a press does"), "{refused}");
    let (status, refused) =
        rig.post(FIELDS, json!({ "label": "Odd", "kind": "text", "button": { "open": "row" } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    // A copy does what it is a copy of; one with nothing said opens its row in the drawer.
    let copy = rig.send(FIELDS, json!({ "like": "process_logs" })).await;
    let copied = field(rig, copy["field"].as_str().unwrap()).await;
    assert_eq!(copied["button"]["link"], "https://ci.example/runs/{Title}");
    rig.send(FIELDS, json!({ "label": "Open it", "kind": "button" })).await;
    assert_eq!(field(rig, "open_it").await["button"], json!({ "open": "row", "in": "drawer" }));

    // Words that a row says are not made a button: they would be lost.
    let (status, refused) = change(rig, "log", json!({ "kind": "button" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");

    // Whoever may not change the table's columns adds none.
    let narrow = key(rig, &["records"]).await;
    let asked = json!({ "label": "Mine", "kind": "button" });
    let (status, _) = rig.call(Method::POST, FIELDS, Some(&narrow), Some(asked)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = rig
        .call(Method::PATCH, &format!("{FIELDS}/open_it"), Some(&narrow), Some(json!({ "button": {} })))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // A table kept by what keeps it is given one too: it changes no row by being there.
    let kept = "/api/collections/shop/builds/by-hand";
    let (status, answer) =
        rig.call(Method::PUT, kept, Some(&rig.token), Some(json!({ "by_hand": false }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    rig.send(
        FIELDS,
        json!({ "label": "Logs", "kind": "button", "button": { "open": "file", "field": "log" } }),
    )
    .await;
    assert_eq!(field(rig, "logs").await["kind"], "button");
}

#[tokio::test]
async fn a_button_that_does_something_does_it_as_whoever_presses_it() {
    let rig = &Rig::new().await;
    shop(rig).await;
    let me = me(rig).await;
    let row = build(rig, "nightly").await;
    let set = json!({ "do": "set", "field": "state", "to": "seen" });
    rig.send(FIELDS, json!({ "label": "Seen", "kind": "button", "button": { "do": set } })).await;
    let tell = json!({ "do": "tell", "to": [me], "says": "{Title} wants a look" });
    rig.send(FIELDS, json!({ "label": "Ask me", "kind": "button", "button": { "do": tell } })).await;
    let say = json!({ "do": "say", "channel": "shop", "says": "{Title} is being looked at" });
    rig.send(FIELDS, json!({ "label": "Say", "kind": "button", "button": { "do": say } })).await;
    rig.send(
        FIELDS,
        json!({ "label": "Logs", "kind": "button", "button": { "open": "file", "field": "log" } }),
    )
    .await;

    // Set: the row changed as whoever pressed it, the change saying which button made it.
    let mark = rig.mark();
    let pressed = rig.send(&format!("/api/records/{row}/press/seen"), json!({})).await;
    assert_eq!(pressed["did"], json!({ "set": "state" }));
    let updated = rig.event("record.updated", |event| event.seq > mark && event.data["id"] == row).await;
    assert_eq!(updated.data["pressed"], "seen");
    assert_eq!(updated.source.actor.as_deref(), Some(me.as_str()));
    assert_eq!(rig.read(&format!("/api/records/{row}")).await["data"]["state"], "seen");
    // Pressed again it is no change, and nothing more is said.
    rig.send(&format!("/api/records/{row}/press/seen"), json!({})).await;

    // Tell: a line in the inbox, its words of the row; a press again is the same line, counted again.
    rig.send(&format!("/api/records/{row}/press/ask_me"), json!({})).await;
    rig.send(&format!("/api/records/{row}/press/ask_me"), json!({})).await;
    let inbox = rig.read("/api/inbox").await;
    let lines: Vec<&Value> = inbox["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| line["why"].as_str().unwrap_or_default().starts_with("button:"))
        .collect();
    assert_eq!(lines.len(), 1, "{inbox}");
    assert_eq!(
        (lines[0]["says"].as_str(), lines[0]["count"].as_u64()),
        (Some("nightly wants a look"), Some(2))
    );

    // Say: in the channel, as whoever pressed it and not the bot.
    rig.send(&format!("/api/records/{row}/press/say"), json!({})).await;
    let messages = rig.read("/api/channels/shop/messages").await;
    let one = messages["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["body"].as_str().unwrap_or_default().starts_with("nightly is being looked at"))
        .cloned()
        .unwrap_or_else(|| panic!("{messages}"));
    assert_eq!(one["author"], json!(me));

    // One that opens something is opened where it is pressed; nothing is done here.
    let (status, refused) = rig.post(&format!("/api/records/{row}/press/logs"), json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("opens something"), "{refused}");
    let (status, _) = rig.post(&format!("/api/records/{row}/press/state"), json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Whoever may only read the table presses nothing that writes it.
    let reader = key(rig, &["records:read"]).await;
    let path = format!("/api/records/{row}/press/seen");
    let (status, _) = rig.call(Method::POST, &path, Some(&reader), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_blueprint_declares_a_button_and_one_that_says_what_none_may_is_refused() {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let tables = "blueprint: runs
permissions: [projects, board]
steps:
  runs:
    do: collection.ensure
    with:
      name: runs
      fields:
        title: { type: text, required: true }
        log: { type: text, file: true }
        logs: { type: button, button: { label: Process logs, open: file, field: log } }
";
    let apply =
        |source: String| rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true }));
    let applied = apply(tables.to_string()).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let all = rig.read("/api/collections?project=shop").await;
    let runs =
        all["collections"].as_array().unwrap().iter().find(|one| one["name"] == "runs").cloned().unwrap();
    let logs = runs["fields"].as_array().unwrap().iter().find(|one| one["name"] == "logs").cloned().unwrap();
    assert_eq!(
        logs["button"],
        json!({ "label": "Process logs", "open": "file", "field": "log", "in": "drawer" })
    );

    let wrong = tables.replace("field: log }", "field: title, in: nowhere }");
    let applied = apply(wrong).await;
    assert_ne!(applied["finished"]["status"], "ok", "{applied}");
    assert!(applied.to_string().contains("none of: drawer, same, new"), "{applied}");
    let wrong = tables.replace("logs: { type: button, button:", "logs: { type: text, button:");
    let applied = apply(wrong).await;
    assert!(applied.to_string().contains("only a button says what a press does"), "{applied}");
}

#[tokio::test]
async fn a_column_holds_several_buttons_each_pressed_by_which_it_is_and_a_view_may_show_no_heading_over_them()
{
    let rig = &Rig::new().await;
    shop(rig).await;
    let row = build(rig, "nightly").await;
    let seen = json!({ "do": "set", "field": "state", "to": "seen" });
    let held = json!({ "do": "set", "field": "state", "to": "held" });
    let actions = json!([
        { "label": "Seen", "icon": "check", "shows": "icon", "do": seen },
        { "label": "Hold", "icon": "pause", "shows": "both", "do": held },
        { "label": "Logs", "open": "file", "field": "log" },
    ]);
    let added = rig.send(FIELDS, json!({ "label": "Actions", "kind": "button", "button": actions })).await;
    assert_eq!(added["field"], "actions", "{added}");
    let kept = field(rig, "actions").await;
    let words: Vec<&str> =
        kept["button"].as_array().unwrap().iter().map(|one| one["label"].as_str().unwrap()).collect();
    assert_eq!(words, ["Seen", "Hold", "Logs"], "{kept}");
    assert_eq!(
        (kept["button"][0]["icon"].as_str(), kept["button"][0]["shows"].as_str()),
        (Some("check"), Some("icon"))
    );

    // The column's own press is its first; each other is pressed by which it is, counted from 1.
    rig.send(&format!("/api/records/{row}/press/actions"), json!({})).await;
    assert_eq!(rig.read(&format!("/api/records/{row}")).await["data"]["state"], "seen");
    let mark = rig.mark();
    let pressed = rig.send(&format!("/api/records/{row}/press/actions/2"), json!({})).await;
    assert_eq!(pressed["did"], json!({ "set": "state" }));
    let updated = rig.event("record.updated", |event| event.seq > mark && event.data["id"] == row).await;
    assert_eq!(updated.data["pressed"], "actions");
    assert_eq!(rig.read(&format!("/api/records/{row}")).await["data"]["state"], "held");
    let (status, refused) = rig.post(&format!("/api/records/{row}/press/actions/3"), json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("opens something"), "{refused}");
    let (status, refused) = rig.post(&format!("/api/records/{row}/press/actions/4"), json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(said(&refused).contains("has 3 buttons, and no button 4"), "{refused}");

    // Changed to one, it is kept as one; several without words each are refused, and nothing changes.
    let (status, why) = change(
        rig,
        "actions",
        json!({ "button": [{ "label": "Seen" }, { "icon": "pause", "shows": "icon" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    assert!(said(&why).contains("its button 2 says no words"), "{why}");
    assert_eq!(field(rig, "actions").await["button"].as_array().map(Vec::len), Some(3));
    let (status, _) = change(rig, "actions", json!({ "button": [{ "label": "Seen", "do": seen }] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(field(rig, "actions").await["button"]["label"], "Seen");

    // A view stands the column with no heading, said only of a table, and the column taken away takes that with it.
    let view = json!({ "name": "Plain", "kind": "table", "unheaded": ["actions"] });
    let (status, saved) =
        rig.call(Method::POST, "/api/collections/shop/builds/views", Some(&rig.token), Some(view)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let all = rig.read("/api/collections?project=shop").await;
    let builds =
        all["collections"].as_array().unwrap().iter().find(|one| one["name"] == "builds").cloned().unwrap();
    let plain =
        builds["views"].as_array().unwrap().iter().find(|one| one["name"] == "Plain").cloned().unwrap();
    assert_eq!(plain["unheaded"], json!(["actions"]), "{plain}");
    let gallery = json!({ "name": "Tiles", "kind": "gallery", "unheaded": ["actions"] });
    let (status, why) =
        rig.call(Method::POST, "/api/collections/shop/builds/views", Some(&rig.token), Some(gallery)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    assert!(said(&why).contains("says `unheaded`, which is for a table"), "{why}");
}
