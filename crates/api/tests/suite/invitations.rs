//! Somebody added or invited to a channel, told in their inbox (card 278,
//! `talk::invited`, `channelled/src/invitations.rs`): added straight away
//! as every channel does unless it says otherwise, or, where it asks
//! first, invited, joining only on accepting; who may say how a channel's
//! invitations go, read an invitation, accept, decline and withdraw one;
//! one that runs out; an agent brought in whatever the channel says; and a
//! person invited to register from a channel, added or asked as they
//! register.

use std::time::Duration;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, key, person};

/// The words the daemon refused with.
fn why(answer: &Value) -> &str {
    answer["error"]["message"].as_str().unwrap_or_default()
}

async fn add(rig: &Rig, token: &str, channel: &str, actor: &str) -> (StatusCode, Value) {
    let path = format!("/api/channels/{channel}/members");
    rig.call(Method::POST, &path, Some(token), Some(json!({ "actor": actor }))).await
}

async fn asks_first(rig: &Rig, token: &str, channel: &str, asks: bool) -> (StatusCode, Value) {
    let path = format!("/api/channels/{channel}");
    rig.call(Method::PATCH, &path, Some(token), Some(json!({ "asks_first": asks }))).await
}

async fn decide(rig: &Rig, token: &str, invitation: &str, doing: &str) -> (StatusCode, Value) {
    let path = format!("/api/invitations/{invitation}/{doing}");
    rig.call(Method::POST, &path, Some(token), Some(json!({}))).await
}

/// The lines of `token`'s inbox of kind `invited`.
async fn invited_lines(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, box_) = rig.call(Method::GET, "/api/inbox", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{box_}");
    box_["lines"].as_array().unwrap().iter().filter(|line| line["kind"] == "invited").cloned().collect()
}

/// Whether `actor` is in `channel`, as the owner reads it.
async fn is_in(rig: &Rig, channel: &str, actor: &str) -> bool {
    let read = rig.read(&format!("/api/channels/{channel}")).await;
    read["members"].as_array().unwrap().iter().any(|one| one["actor"] == actor)
}

/// A kept channel Mira makes, with Ola in it: its id.
async fn kept(rig: &Rig, mira: &Person, ola: &Person) -> String {
    let asked = json!({ "name": "Quince", "kept": true, "members": [ola.actor] });
    let (status, made) = rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    made["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_person_added_to_a_channel_that_adds_straight_away_is_in_it_and_told_in_their_inbox() {
    let rig = Rig::new().await;
    let nell = person(&rig, "Nell").await;
    rig.send("/api/channels", json!({ "name": "orchard" })).await;
    let mark = rig.mark();
    let (status, added) = add(&rig, &rig.token, "orchard", &nell.actor).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    assert!(added.get("asks_first").is_none() && added.get("invitation").is_none(), "{added}");
    assert!(is_in(&rig, "orchard", &nell.actor).await);
    // In the box, a line that says so and opens the channel, told in the write that brought them in.
    let lines = invited_lines(&rig, &nell.token).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!((&lines[0]["why"], &lines[0]["place"]), (&json!("added"), &added["id"]), "{lines:?}");
    assert!(lines[0]["says"].as_str().unwrap().ends_with("added you to #orchard"), "{lines:?}");
    let joined =
        rig.event("channel.joined", |event| event.seq > mark && event.data["member"] == nell.actor).await;
    let told = rig.event("inbox.told", |event| event.seq > mark && event.data["kind"] == "invited").await;
    assert_eq!(rig.number(told.seq), rig.number(joined.seq) + 1, "one write says both, one after the other");
    // Nothing waits as an invitation.
    let waiting = rig.read("/api/channels/orchard/invitations").await;
    assert_eq!(waiting, json!({ "asks_first": false, "invitations": [], "registering": [] }));
}

#[tokio::test]
async fn a_channel_that_asks_first_keeps_an_invitation_and_its_invitee_joins_only_on_accepting_it() {
    let rig = Rig::new().await;
    let (mira, nell, ola) =
        (person(&rig, "Mira").await, person(&rig, "Nell").await, person(&rig, "Ola").await);
    let id = kept(&rig, &mira, &ola).await;
    let mark = rig.mark();
    let (status, now) = asks_first(&rig, &mira.token, &id, true).await;
    assert_eq!((status, &now["asks_first"]), (StatusCode::OK, &json!(true)), "{now}");
    let said = rig.event("channel.invitations", |event| event.seq > mark).await;
    assert_eq!((&said.data["asks_first"], &said.data["by"]), (&json!(true), &json!(mira.actor)));

    // Added, Nell is invited and not in it: nothing of the channel is hers but the invitation.
    let (status, answered) = add(&rig, &mira.token, &id, &nell.actor).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    let invitation = answered["invitation"].clone();
    let invitation_id = invitation["id"].as_str().unwrap().to_string();
    assert_eq!(
        (&invitation["status"], &invitation["invitee"], &invitation["by"], &invitation["channel_name"]),
        (&json!("waiting"), &json!(nell.actor), &json!(mira.actor), &json!("Quince")),
        "{invitation}"
    );
    assert!(!is_in(&rig, &id, &nell.actor).await);
    let (status, _) = rig.call(Method::GET, &format!("/api/channels/{id}"), Some(&nell.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let invited = rig.event("channel.invited", |event| event.seq > mark).await;
    assert_eq!(invited.data["invitation"], json!(invitation_id));
    // Added again while it waits, she is answered the same invitation.
    let (_, again) = add(&rig, &mira.token, &id, &nell.actor).await;
    assert_eq!(again["invitation"]["id"], json!(invitation_id));
    // Ola reads it among the channel's waiting ones; Nell reads her own, from the line of her box that asks.
    let (_, waiting) =
        rig.call(Method::GET, &format!("/api/channels/{id}/invitations"), Some(&ola.token), None).await;
    assert_eq!(waiting["invitations"].as_array().unwrap().len(), 1, "{waiting}");
    let lines = invited_lines(&rig, &nell.token).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!((&lines[0]["why"], &lines[0]["about"]), (&json!("invited"), &json!(invitation_id)));
    assert!(lines[0]["read"].is_null());
    let (status, read) =
        rig.call(Method::GET, &format!("/api/invitations/{invitation_id}"), Some(&nell.token), None).await;
    assert_eq!((status, &read["status"]), (StatusCode::OK, &json!("waiting")), "{read}");

    // Ola accepts nobody's invitation but her own.
    let (status, refused) = decide(&rig, &ola.token, &invitation_id, "accept").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(!is_in(&rig, &id, &nell.actor).await);

    // Nell accepts: she is in it from that write, her line read, and it is decided once.
    let before = rig.mark();
    let (status, accepted) = decide(&rig, &nell.token, &invitation_id, "accept").await;
    assert_eq!(status, StatusCode::OK, "{accepted}");
    assert_eq!(accepted["invitation"]["status"], json!("accepted"));
    assert_eq!(accepted["channel"]["id"], json!(id), "she reads it now: {accepted}");
    assert!(is_in(&rig, &id, &nell.actor).await);
    let came = rig.event("channel.invitation", |event| event.seq > before).await;
    assert_eq!((&came.data["status"], &came.data["invitee"]), (&json!("accepted"), &json!(nell.actor)));
    rig.event("channel.joined", |event| event.seq > before && event.data["member"] == nell.actor).await;
    assert!(!invited_lines(&rig, &nell.token).await[0]["read"].is_null());
    let (status, again) = decide(&rig, &nell.token, &invitation_id, "accept").await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
    assert!(why(&again).contains("it was accepted, and is decided once"), "{again}");
    let waiting = rig.read(&format!("/api/channels/{id}/invitations")).await;
    assert_eq!(waiting["invitations"], json!([]));
}

#[tokio::test]
async fn how_a_channels_invitations_go_is_said_by_its_managers_and_by_nobody_else() {
    let rig = Rig::new().await;
    let (mira, ola) = (person(&rig, "Mira").await, person(&rig, "Ola").await);
    let id = kept(&rig, &mira, &ola).await;
    let mark = rig.mark();
    // Ola is in it and manages nothing.
    let (status, refused) = asks_first(&rig, &ola.token, &id, true).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(why(&refused).starts_with("Ola is not one of its managers"), "{refused}");
    // A key of Mira's that may not write in channels is refused too.
    let reads = key(&rig, &mira.token, &["channels:read"]).await;
    let (status, refused) = asks_first(&rig, &reads, &id, true).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // Neither is anything but a yes or a no.
    let path = format!("/api/channels/{id}");
    let said = Some(json!({ "asks_first": "yes" }));
    let (status, refused) = rig.call(Method::PATCH, &path, Some(&mira.token), said).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // Nothing changed, nothing said.
    assert!(rig.read(&path).await.get("asks_first").is_none());
    let (status, _) = asks_first(&rig, &mira.token, &id, false).await;
    assert_eq!(status, StatusCode::OK, "saying what it says already changes nothing");
    let (status, _) = asks_first(&rig, &mira.token, &id, true).await;
    assert_eq!(status, StatusCode::OK);
    let said = rig.event("channel.invitations", |event| event.seq > mark).await;
    assert_eq!(
        (&said.data["asks_first"], &said.data["by"]),
        (&json!(true), &json!(mira.actor)),
        "the first said"
    );
}

#[tokio::test]
async fn an_invitation_is_declined_by_its_invitee_withdrawn_by_its_maker_or_a_manager_and_kept_from_anybody_else()
 {
    let rig = Rig::new().await;
    let (mira, nell, ola, pia) = (
        person(&rig, "Mira").await,
        person(&rig, "Nell").await,
        person(&rig, "Ola").await,
        person(&rig, "Pia").await,
    );
    let id = kept(&rig, &mira, &ola).await;
    asks_first(&rig, &mira.token, &id, true).await;
    let (_, answered) = add(&rig, &ola.token, &id, &nell.actor).await;
    let first = answered["invitation"]["id"].as_str().unwrap().to_string();
    // Pia is neither in the channel nor invited: it is not there for her.
    let (status, _) =
        rig.call(Method::GET, &format!("/api/invitations/{first}"), Some(&pia.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = decide(&rig, &pia.token, &first, "decline").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Nell declines it: she is not in the channel, and it is decided.
    let (status, declined) = decide(&rig, &nell.token, &first, "decline").await;
    assert_eq!(
        (status, &declined["invitation"]["status"]),
        (StatusCode::OK, &json!("declined")),
        "{declined}"
    );
    assert!(!is_in(&rig, &id, &nell.actor).await);
    let (status, _) = decide(&rig, &nell.token, &first, "accept").await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Invited again, it is another invitation; Ola made it and withdraws it; Mira manages and withdraws hers.
    let (_, answered) = add(&rig, &ola.token, &id, &nell.actor).await;
    let second = answered["invitation"]["id"].as_str().unwrap().to_string();
    assert_ne!(first, second);
    let (_, answered) = add(&rig, &mira.token, &id, &pia.actor).await;
    let third = answered["invitation"]["id"].as_str().unwrap().to_string();
    let withdraw = |token: String, invitation: String| {
        let rig = &rig;
        async move {
            rig.call(Method::DELETE, &format!("/api/invitations/{invitation}"), Some(&token), None).await
        }
    };
    // Ola neither made Pia's nor manages the channel.
    let (status, refused) = withdraw(ola.token.clone(), third.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // The invitee does not withdraw what is hers to decline.
    let (status, _) = withdraw(nell.token.clone(), second.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, gone) = withdraw(ola.token.clone(), second.clone()).await;
    assert_eq!((status, &gone["invitation"]["status"]), (StatusCode::OK, &json!("withdrawn")), "{gone}");
    let (status, gone) = withdraw(mira.token.clone(), third.clone()).await;
    assert_eq!((status, &gone["invitation"]["status"]), (StatusCode::OK, &json!("withdrawn")), "{gone}");
    // Withdrawn, it is accepted by nobody, and its line waits on nothing.
    let (status, refused) = decide(&rig, &nell.token, &second, "accept").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(invited_lines(&rig, &nell.token).await.iter().all(|line| !line["read"].is_null()));
    assert!(!is_in(&rig, &id, &nell.actor).await && !is_in(&rig, &id, &pia.actor).await);
}

#[tokio::test]
async fn an_invitation_runs_out_a_week_after_it_was_made() {
    let clock = kernel::ManualClock::new();
    let theirs = clock.clone();
    let rig = Rig::with("api-invitations", move |config, _| {
        config.clock = Some(std::sync::Arc::new(theirs));
    });
    let rig = Rig::owned(rig.await).await;
    let nell = person(&rig, "Nell").await;
    rig.send("/api/channels", json!({ "name": "orchard" })).await;
    asks_first(&rig, &rig.token, "orchard", true).await;
    let (_, answered) = add(&rig, &rig.token, "orchard", &nell.actor).await;
    let invitation = answered["invitation"]["id"].as_str().unwrap().to_string();
    clock.advance(Duration::from_secs(7 * 24 * 3600));
    let (status, read) =
        rig.call(Method::GET, &format!("/api/invitations/{invitation}"), Some(&nell.token), None).await;
    assert_eq!((status, &read["status"]), (StatusCode::OK, &json!("expired")), "{read}");
    let (status, refused) = decide(&rig, &nell.token, &invitation, "accept").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(why(&refused).contains("it ran out a week after it was made"), "{refused}");
    assert!(!is_in(&rig, "orchard", &nell.actor).await);
    assert_eq!(rig.read("/api/channels/orchard/invitations").await["invitations"], json!([]));
    // Invited again, there is a new one to accept.
    let (_, answered) = add(&rig, &rig.token, "orchard", &nell.actor).await;
    let again = answered["invitation"]["id"].as_str().unwrap().to_string();
    assert_ne!(again, invitation);
    let (status, _) = decide(&rig, &nell.token, &again, "accept").await;
    assert_eq!(status, StatusCode::OK);
    assert!(is_in(&rig, "orchard", &nell.actor).await);
}

#[tokio::test]
async fn an_agent_added_to_a_channel_that_asks_first_is_brought_in_straight_away() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "orchard" })).await;
    asks_first(&rig, &rig.token, "orchard", true).await;
    let none = json!({ "activates": ["none"] });
    rig.send("/api/agents", json!({ "name": "helper", "params": none })).await;
    let (status, added) = add(&rig, &rig.token, "orchard", "agent:helper").await;
    assert_eq!(status, StatusCode::OK, "{added}");
    assert!(added.get("invitation").is_none(), "{added}");
    assert!(is_in(&rig, "orchard", "agent:helper").await);
}

#[tokio::test]
async fn a_person_invited_to_register_from_a_channel_is_added_or_asked_as_it_says_once_they_register() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "orchard" })).await;
    let kept = rig.send("/api/channels", json!({ "name": "Quince", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    asks_first(&rig, &rig.token, &kept, true).await;
    // Somebody may name only a channel they may write in: one kept from them is not there.
    let mira = person(&rig, "Mira").await;
    let admin = key(&rig, &rig.token, &["admin", "channels:read"]).await;
    let asked = json!({ "channels": ["orchard"] });
    let (status, refused) = rig.call(Method::POST, "/api/invites", Some(&admin), Some(asked)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a key that may not write in channels names none: {refused}");
    let asked = json!({ "channels": [kept] });
    let (status, _) = rig.call(Method::POST, "/api/invites", Some(&mira.token), Some(asked)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "Mira may not invite anybody, and does not see the channel");

    let asked = json!({ "email": "nell@example.com", "channels": ["orchard", kept] });
    let made = rig.send("/api/invites", asked).await;
    assert_eq!(made["channels"], json!(["#orchard", "`Quince`"]), "{made}");
    let body = json!({
        "email": "nell@example.com", "name": "Nell", "password": "correct horse", "invite": made["code"],
    });
    let (status, signed) = rig.call(Method::POST, "/api/auth/register", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{signed}");
    let (token, actor) = (
        signed["token"].as_str().unwrap().to_string(),
        format!("user:{}", signed["account"]["id"].as_str().unwrap()),
    );
    // In the open channel straight away; asked to join the kept one, and in it once she accepts.
    assert!(is_in(&rig, "orchard", &actor).await);
    assert!(!is_in(&rig, &kept, &actor).await);
    let lines = invited_lines(&rig, &token).await;
    let whys: Vec<&str> = lines.iter().map(|line| line["why"].as_str().unwrap()).collect();
    assert_eq!(whys.len(), 2, "{lines:?}");
    assert!(whys.contains(&"added") && whys.contains(&"invited"), "{lines:?}");
    let asking = lines.iter().find(|line| line["why"] == "invited").unwrap();
    let invitation = asking["about"].as_str().unwrap();
    let (status, accepted) = decide(&rig, &token, invitation, "accept").await;
    assert_eq!(status, StatusCode::OK, "{accepted}");
    assert!(is_in(&rig, &kept, &actor).await);
    let (status, _) = rig.call(Method::GET, &format!("/api/channels/{kept}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "she reads it from then");
}

#[tokio::test]
async fn whoever_adds_somebody_to_a_channel_of_a_place_they_do_not_open_is_told_so_and_they_once_they_open_it()
 {
    let rig = Rig::new().await;
    let grace = crate::following::grace(&rig).await;
    for (name, of) in [("b-talk", json!({ "project": "b" })), ("lab-talk", json!({ "workspace": "lab" }))] {
        let mut made = json!({ "name": name });
        made.as_object_mut().unwrap().extend(of.as_object().unwrap().clone());
        rig.send("/api/channels", made).await;
        // Added straight away.
        let (status, added) = add(&rig, &rig.token, name, &grace.actor).await;
        assert_eq!(status, StatusCode::OK, "{added}");
        let told = added["unopened"].as_str().unwrap_or_else(|| panic!("{name}: {added}"));
        assert!(told.starts_with(&format!("Grace cannot open #{name} yet")), "{told}");
        assert!(is_in(&rig, name, &grace.actor).await);
        // Asked first, in one beside it.
        let asking = format!("{name}-asks");
        let mut made = json!({ "name": asking });
        made.as_object_mut().unwrap().extend(of.as_object().unwrap().clone());
        rig.send("/api/channels", made).await;
        asks_first(&rig, &rig.token, &asking, true).await;
        let (_, asked) = add(&rig, &rig.token, &asking, &grace.actor).await;
        assert!(asked["unopened"].is_string() && asked["invitation"]["id"].is_string(), "{asked}");
        assert_eq!(invited_lines(&rig, &grace.token).await, Vec::<Value>::new(), "{name}");
        let invitation = asked["invitation"]["id"].as_str().unwrap();
        for doing in ["accept", "decline"] {
            let (status, answer) = decide(&rig, &grace.token, invitation, doing).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
            assert_eq!(why(&answer), format!("there is no invitation `{invitation}`"));
        }
        // Let in, both are there, and the one that asks is hers to accept.
        let (path, body) = match name {
            "b-talk" => (format!("/api/projects/b/members/{}", grace.actor), None),
            _ => (format!("/api/workspaces/lab/members/{}", grace.actor), Some(json!({}))),
        };
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let whys: Vec<Value> =
            invited_lines(&rig, &grace.token).await.iter().map(|line| line["why"].clone()).collect();
        assert_eq!(whys, ["invited", "added"], "{name}");
        let (status, accepted) = decide(&rig, &grace.token, invitation, "accept").await;
        assert_eq!(status, StatusCode::OK, "{accepted}");
        let (status, _) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK);
    }
    // Of a place she opens, one kept to its members too, nothing is said beside it, and she is told.
    for kept in [false, true] {
        let made = json!({ "name": format!("a-talk-{kept}"), "project": "a", "kept": kept });
        let made = rig.send("/api/channels", made).await;
        let (_, added) = add(&rig, &rig.token, made["id"].as_str().unwrap(), &grace.actor).await;
        assert!(added.get("unopened").is_none(), "{added}");
    }
    assert_eq!(invited_lines(&rig, &grace.token).await.len(), 2);
}
