//! `form read|send|sent|senders` (cards 926 and 1028): a form, as the client reads, fills in and shares it.

use serde_json::{Value, json};

use crate::Rig;

const LEADS: &str = "blueprint: leads\nsteps:\n  leads:\n    do: collection.ensure\n    with:\n      name: leads\n      fields:\n        name: { type: text, required: true }\n        budget: { type: number }\n";

pub(super) async fn api(rig: &Rig, method: &str, path: &str, body: Value) -> Value {
    let text = body.to_string();
    let mut args = vec!["api", method, path, "--json"];
    if !body.is_null() {
        args.extend(["--body", text.as_str()]);
    }
    let said = rig.run(&args).await.ok();
    serde_json::from_str(&said).unwrap_or_else(|_| panic!("{said}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_form_is_read_sent_shared_and_what_was_sent_said_from_the_command_line() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("leads.bp");
    std::fs::write(&file, LEADS).unwrap();
    let made = rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    assert!(made.contains(" ok in "), "{made}");
    let form = json!({ "title": "Talk to us", "questions": [{ "field": "name", "required": true }, { "field": "budget" }] });
    api(
        &rig,
        "POST",
        "/api/collections/shop/leads/views",
        json!({ "name": "Talk", "kind": "form", "form": form }),
    )
    .await;
    let shared = api(&rig, "POST", "/api/collections/shop/leads/views/Talk/share", json!({})).await;
    let id = shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap()["form"]
        ["id"]
        .as_str()
        .unwrap()
        .to_string();

    let read = rig.run(&["form", "read", "shop", &id]).await.ok();
    assert!(read.contains("Talk to us (leads): asks name*, budget"), "{read}");
    let senders = rig.run(&["form", "senders", "shop", &id, "members"]).await.ok();
    assert!(senders.contains("who may send it: members"), "{senders}");
    let sent = rig.run(&["form", "send", "shop", &id, "name=Ada", "budget=1200"]).await.ok();
    assert!(sent.contains("Sent."), "{sent}");
    // What was sent is said back from what was told to the sender, newest first.
    let none = rig.run(&["form", "sent", "shop", &id, "--before", "1"]).await.ok();
    assert!(none.contains("You have sent nothing through it."), "{none}");
    let said = rig.run(&["form", "sent", "shop", &id]).await.ok();
    assert!(said.contains(" ago  ") && said.contains("budget=1200") && said.contains("name=Ada"), "{said}");
    let rows = api(&rig, "GET", "/api/collections/shop/leads/records", Value::Null).await;
    let row = &rows["records"][0]["data"];
    assert_eq!((&row["name"], &row["budget"]), (&json!("Ada"), &json!(1200)), "{rows}");
    // A form not there is the one sentence of a miss.
    let missed = rig.run(&["form", "read", "shop", "form_none"]).await;
    assert_ne!(missed.code, 0);
    assert!(missed.err.contains("not yours to send"), "{}", missed.err);
}
