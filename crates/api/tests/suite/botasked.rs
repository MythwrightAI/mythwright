//! A change an agent asked for, approved or declined by saying so to the
//! conductor in a channel (`approve <ask>`, `decline <ask> [--why WORDS]`):
//! decided as whoever says it, by the same route `mw approve` asks, so a
//! key that holds less is refused by what it lacks and nothing is made;
//! answered with what was given and to whom; and words near the command
//! answered with the command, and nothing done.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{rig as fleet_rig, row, shop};
use crate::held::key;

/// The credential an agent's program reads each time it asks the factory anything.
fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

/// The worker asks for the reviewer's `field` to be `value`: the ask's id.
async fn asked_for(rig: &Rig, field: &str, value: &str) -> (String, String) {
    let worker = token_of(rig, "shop-worker-1");
    let reviewer = row(rig, "agents", "reviewer").await;
    let body = json!({ "record": reviewer, "set": { field: value }, "why": "it runs the build" });
    let (status, came) = rig.call(Method::POST, "/api/asked", Some(&worker), Some(body)).await;
    assert_eq!((status, &came["came"]), (StatusCode::OK, &json!("asked")), "{came}");
    (came["ask"]["ask"].as_str().unwrap().to_string(), reviewer)
}

/// Says `words` in the shop's channel with `token`: what the conductor answered to it.
async fn said(rig: &Rig, token: &str, words: &str) -> String {
    let body = Some(json!({ "body": words }));
    let (status, message) = rig.call(Method::POST, "/api/channels/shop/messages", Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{message}");
    let id = message["id"].as_str().unwrap().to_string();
    let answer = rig
        .event("channel.message", move |event| {
            event.data["reply_to"] == id.as_str() && event.data["author"] == "conductor:shop"
        })
        .await;
    answer.data["body"].as_str().unwrap().to_string()
}

async fn status_of(rig: &Rig, ask: &str) -> Value {
    rig.read(&format!("/api/asked/{ask}")).await["status"].clone()
}

#[tokio::test]
async fn a_change_asked_for_is_approved_in_a_channel_as_whoever_says_so_and_the_answer_says_what_was_given_to_whom()
 {
    let (rig, _at) = fleet_rig().await;
    shop(&rig, json!({})).await;
    let (ask, reviewer) = asked_for(&rig, "web", "on").await;

    // The owner's own words, which are the command and more: named, and nothing done.
    let near = said(&rig, &rig.token, &format!("@conductor approve {ask} gives it the web")).await;
    assert!(near.contains(&format!("Did you mean `approve {ask}`?")), "{near}");
    assert!(!near.contains("I take these"), "only the command it would take is named: {near}");
    assert_eq!(status_of(&rig, &ask).await, "waiting");

    // A key that may speak and read, and does not hold what the change takes, is refused by it.
    let narrow = key(&rig, &["channels", "records", "agents"]).await;
    let refused = said(&rig, &narrow, &format!("@conductor approve {ask}")).await;
    assert!(refused.starts_with("That was refused: ") && refused.contains("`shell`"), "{refused}");
    assert_eq!(status_of(&rig, &ask).await, "waiting");
    assert_eq!(rig.read(&format!("/api/records/{reviewer}")).await["data"]["web"], Value::Null);

    // The owner, who could make it, approves it: made as the agent, credited to the owner.
    let before = rig.mark();
    let approved = said(&rig, &rig.token, &format!("@conductor approve {ask}")).await;
    assert!(approved.starts_with(&format!("`{ask}` is approved by you")), "{approved}");
    assert!(
        approved.contains(&format!("shop-worker-1 is given `web` to `on` on `{reviewer}` (agents)")),
        "{approved}"
    );
    assert_eq!(status_of(&rig, &ask).await, "approved");
    assert_eq!(rig.read(&format!("/api/records/{reviewer}")).await["data"]["web"], json!("on"));
    let updated =
        rig.event("record.updated", |event| event.seq > before && event.data["asked"] == json!(ask)).await;
    assert_eq!(updated.source.actor.as_deref(), Some("agent:shop-worker-1"));
    assert!(updated.data["approved_by"].as_str().unwrap().starts_with("user:"), "{}", updated.data);
    // Said again, it is as it was decided, and nothing more is made.
    let again = said(&rig, &rig.token, &format!("@conductor decline {ask}")).await;
    assert!(again.starts_with(&format!("`{ask}` is approved by you")), "{again}");
}

#[tokio::test]
async fn a_change_declined_in_a_channel_makes_nothing_and_says_why_and_one_typed_nearly_is_named() {
    let (rig, _at) = fleet_rig().await;
    shop(&rig, json!({})).await;
    let (ask, reviewer) = asked_for(&rig, "wall", "off").await;
    let near = said(&rig, &rig.token, &format!("@conductor Decline {ask}")).await;
    assert!(near.contains(&format!("did you mean `decline {ask}`?")), "{near}");
    assert_eq!(status_of(&rig, &ask).await, "waiting");
    let declined = said(&rig, &rig.token, &format!("@conductor decline {ask} --why not this week")).await;
    assert!(declined.starts_with(&format!("`{ask}` is declined by you")), "{declined}");
    assert!(declined.contains("shop-worker-1 is not given `wall` to `off`"), "{declined}");
    assert!(declined.ends_with("They are told why: not this week"), "{declined}");
    let shown = rig.read(&format!("/api/asked/{ask}")).await;
    assert_eq!((&shown["status"], &shown["decided"]["why"]), (&json!("declined"), &json!("not this week")));
    assert_eq!(rig.read(&format!("/api/records/{reviewer}")).await["data"]["wall"], Value::Null);
}

/// A table of the shop's whose `door` takes elevated access, with one row: its id.
async fn doors(rig: &Rig) -> String {
    let source = "blueprint: doors
steps:
  table:
    do: collection.ensure
    with:
      project: shop
      name: doors
      fields:
        title: { type: text }
        door: { type: text, takes: elevated:grant }
";
    let applied = rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let added =
        rig.send("/api/collections/shop/doors/records", json!({ "fields": { "title": "Back" } })).await;
    added["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_change_that_takes_elevated_access_is_approved_in_a_channel_only_once_whoever_says_so_has_confirmed_it_is_them()
 {
    let (rig, _at) = fleet_rig().await;
    shop(&rig, json!({})).await;
    let record = doors(&rig).await;
    let worker = token_of(&rig, "shop-worker-1");
    let body = json!({ "record": record, "set": { "door": "open" }, "why": "a delivery" });
    let (status, came) = rig.call(Method::POST, "/api/asked", Some(&worker), Some(body)).await;
    assert_eq!((status, &came["came"]), (StatusCode::OK, &json!("asked")), "{came}");
    let ask = came["ask"]["ask"].as_str().unwrap().to_string();

    // Said from a session at rest, it asks to be confirmed, as anywhere, and nothing is made.
    let asked = said(&rig, &rig.token, &format!("@conductor approve {ask}")).await;
    assert!(
        asked.contains("takes elevated access (`elevated:grant`)") && asked.contains("Confirm it's you"),
        "{asked}"
    );
    assert_eq!(status_of(&rig, &ask).await, "waiting");

    // Said once confirmed, it is approved.
    let proof = rig.elevation_proof().await;
    let words = json!({ "body": format!("@conductor approve {ask}") });
    let (status, message) = rig
        .sent_with(Method::POST, "/api/channels/shop/messages", Some(&rig.token), Some(words), Some(proof))
        .await;
    assert_eq!(status, StatusCode::OK, "{message}");
    let id = message["id"].as_str().unwrap().to_string();
    let answer = rig
        .event("channel.message", move |event| {
            event.data["reply_to"] == id.as_str() && event.data["author"] == "conductor:shop"
        })
        .await;
    let approved = answer.data["body"].as_str().unwrap();
    assert!(
        approved.contains(&format!("shop-worker-1 is given `door` to `open` on `{record}` (doors)")),
        "{approved}"
    );
    assert_eq!(rig.read(&format!("/api/records/{record}")).await["data"]["door"], json!("open"));
}
