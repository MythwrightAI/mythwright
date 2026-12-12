//! What follows an invitation to a channel (card 1349, `talk::invited`,
//! `talk::registering`): whoever made one told in their inbox where it was
//! declined, or withdrawn by somebody else; an invitation that stands once
//! its maker has left the channel, its managers' to withdraw; and the
//! invitations to register that name a channel, listed among its waiting
//! ones and taken from it by Remove.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, person};

async fn add(rig: &Rig, token: &str, channel: &str, actor: &str) -> Value {
    let path = format!("/api/channels/{channel}/members");
    let (status, added) = rig.call(Method::POST, &path, Some(token), Some(json!({ "actor": actor }))).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added
}

/// A kept channel Mira makes, with Ola in it, that asks first: its id.
async fn asking(rig: &Rig, mira: &Person, ola: &Person) -> String {
    let asked = json!({ "name": "Quince", "kept": true, "members": [ola.actor] });
    let (status, made) = rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap().to_string();
    let path = format!("/api/channels/{id}");
    let (status, _) =
        rig.call(Method::PATCH, &path, Some(&mira.token), Some(json!({ "asks_first": true }))).await;
    assert_eq!(status, StatusCode::OK);
    id
}

/// The lines of `token`'s inbox of kind `invited` told for `why`.
async fn lines(rig: &Rig, token: &str, why: &str) -> Vec<Value> {
    let (status, box_) = rig.call(Method::GET, "/api/inbox", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{box_}");
    let all = box_["lines"].as_array().unwrap().iter();
    all.filter(|line| line["kind"] == "invited" && line["why"] == why).cloned().collect()
}

async fn unread(rig: &Rig, token: &str) -> u64 {
    let (_, counted) = rig.call(Method::GET, "/api/inbox", Some(token), None).await;
    counted["unread"].as_u64().unwrap_or_else(|| panic!("{counted}"))
}

#[tokio::test]
async fn whoever_made_an_invitation_is_told_when_it_is_declined_or_withdrawn_by_somebody_else() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell, ola, pia) = (
        person(&rig, "Mira").await,
        person(&rig, "Nell").await,
        person(&rig, "Ola").await,
        person(&rig, "Pia").await,
    );
    let id = asking(&rig, &mira, &ola).await;
    let first =
        add(&rig, &ola.token, &id, &nell.actor).await["invitation"]["id"].as_str().unwrap().to_string();
    let before = unread(&rig, &ola.token).await;

    // Nell declines: Ola, who made it, has a line that says so, about it, opening the channel, from Nell.
    let path = format!("/api/invitations/{first}/decline");
    let (status, _) = rig.call(Method::POST, &path, Some(&nell.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    let told = lines(&rig, &ola.token, "declined").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(
        (&told[0]["about"], &told[0]["place"], &told[0]["from"]),
        (&json!(first), &json!(id), &json!(nell.actor)),
        "{told:?}"
    );
    assert_eq!(told[0]["says"], json!("Nell declined your invitation to `Quince`"));
    assert!(told[0]["read"].is_null());
    assert_eq!(unread(&rig, &ola.token).await, before + 1, "it waits unread, as any line told does");
    // Told to her alone: nothing is said in the channel, nor told to Mira, who manages it.
    let said = rig.read(&format!("/api/channels/{id}/messages")).await;
    assert!(said["messages"].as_array().is_none_or(|all| all.is_empty()), "{said}");
    assert!(lines(&rig, &mira.token, "declined").await.is_empty());
    // She reads the invitation the line is about, as somebody who reads the channel.
    let (status, read) =
        rig.call(Method::GET, &format!("/api/invitations/{first}"), Some(&ola.token), None).await;
    assert_eq!((status, &read["status"]), (StatusCode::OK, &json!("declined")), "{read}");

    // Withdrawn by Mira, who manages the channel, Ola is told; withdrawn by its maker, nobody is.
    let second =
        add(&rig, &ola.token, &id, &pia.actor).await["invitation"]["id"].as_str().unwrap().to_string();
    let third =
        add(&rig, &mira.token, &id, &nell.actor).await["invitation"]["id"].as_str().unwrap().to_string();
    let gone = rig.call(Method::DELETE, &format!("/api/invitations/{second}"), Some(&mira.token), None).await;
    assert_eq!(gone.0, StatusCode::OK, "{}", gone.1);
    let gone = rig.call(Method::DELETE, &format!("/api/invitations/{third}"), Some(&mira.token), None).await;
    assert_eq!(gone.0, StatusCode::OK, "{}", gone.1);
    let told = lines(&rig, &ola.token, "withdrawn").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["about"], json!(second));
    assert_eq!(told[0]["says"], json!("Mira withdrew your invitation of Pia to `Quince`"));
    assert!(lines(&rig, &mira.token, "withdrawn").await.is_empty(), "nobody is told of what they did");
}

#[tokio::test]
async fn an_invitation_stands_once_its_maker_leaves_the_channel_and_is_withdrawn_by_its_managers_alone() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell, ola, pia) = (
        person(&rig, "Mira").await,
        person(&rig, "Nell").await,
        person(&rig, "Ola").await,
        person(&rig, "Pia").await,
    );
    let id = asking(&rig, &mira, &ola).await;
    let first =
        add(&rig, &ola.token, &id, &nell.actor).await["invitation"]["id"].as_str().unwrap().to_string();
    let second =
        add(&rig, &ola.token, &id, &pia.actor).await["invitation"]["id"].as_str().unwrap().to_string();
    let (status, _) =
        rig.call(Method::POST, &format!("/api/channels/{id}/leave"), Some(&ola.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);

    // Both still wait, and are listed with the channel.
    let waiting = rig.read(&format!("/api/channels/{id}/invitations")).await;
    assert_eq!(waiting["invitations"].as_array().unwrap().len(), 2, "{waiting}");
    // Ola, who no longer reads the channel, neither reads nor withdraws what she made: it is the channel's.
    let path = format!("/api/invitations/{first}");
    let (status, _) = rig.call(Method::GET, &path, Some(&ola.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = rig.call(Method::DELETE, &path, Some(&ola.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Nell accepts hers, and is in the channel.
    let (status, accepted) =
        rig.call(Method::POST, &format!("{path}/accept"), Some(&nell.token), Some(json!({}))).await;
    assert_eq!(
        (status, &accepted["invitation"]["status"]),
        (StatusCode::OK, &json!("accepted")),
        "{accepted}"
    );
    // Nell, in it now, manages nothing, and does not withdraw Pia's; Mira, who manages it, does.
    let pias = format!("/api/invitations/{second}");
    let (status, refused) = rig.call(Method::DELETE, &pias, Some(&nell.token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap().contains("by whoever manages `Quince`"),
        "{refused}"
    );
    let (status, gone) = rig.call(Method::DELETE, &pias, Some(&mira.token), None).await;
    assert_eq!((status, &gone["invitation"]["status"]), (StatusCode::OK, &json!("withdrawn")), "{gone}");
    // Ola is told, and the line is passed over while she does not read the channel; back once she is in it again.
    assert!(lines(&rig, &ola.token, "withdrawn").await.is_empty());
    add(&rig, &mira.token, &id, &ola.actor).await;
    let invitation = lines(&rig, &ola.token, "invited").await;
    let asked = invitation[0]["about"].as_str().unwrap();
    let path = format!("/api/invitations/{asked}/accept");
    let (status, _) = rig.call(Method::POST, &path, Some(&ola.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    let told = lines(&rig, &ola.token, "withdrawn").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["about"], json!(second));
}

#[tokio::test]
async fn invitations_to_register_that_name_a_channel_wait_with_it_and_remove_takes_the_channel_from_them() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/channels", json!({ "name": "orchard" })).await;
    rig.send("/api/channels", json!({ "name": "attic" })).await;
    let ola = person(&rig, "Ola").await;
    add(&rig, &rig.token, "orchard", &ola.actor).await;
    let mark = rig.mark();
    let alone =
        rig.send("/api/invites", json!({ "email": "nell@example.com", "channels": ["orchard"] })).await;
    let both = rig.send("/api/invites", json!({ "channels": ["orchard", "attic"] })).await;
    rig.send("/api/invites", json!({ "email": "pia@example.com", "channels": ["attic"] })).await;
    rig.send("/api/invites", json!({ "email": "una@example.com" })).await;
    let made = rig.event("channel.registering", |event| event.seq > mark).await;
    assert_eq!(
        (&made.data["status"], &made.data["name"]),
        (&json!("made"), &json!("orchard")),
        "{:?}",
        made.data
    );
    let code = alone["code"].as_str().unwrap();
    assert!(!made.data.to_string().contains(code), "the code is said to nobody");

    // The owner, who reads people's emails, reads orchard's two; Ola reads them with no email.
    let theirs = rig.read("/api/channels/orchard/invitations").await;
    let listed = theirs["registering"].as_array().unwrap().clone();
    assert_eq!(listed.len(), 2, "{theirs}");
    assert!(!theirs.to_string().contains(code), "{theirs}");
    assert_eq!((&listed[0]["email"], &listed[0]["alone"]), (&json!("nell@example.com"), &json!(true)));
    assert_eq!((&listed[1]["for_email"], &listed[1]["alone"]), (&json!(false), &json!(false)), "{listed:?}");
    let (_, hers) = rig.call(Method::GET, "/api/channels/orchard/invitations", Some(&ola.token), None).await;
    let hers = hers["registering"].as_array().unwrap().clone();
    assert_eq!(hers.len(), 2);
    assert!(hers[0].get("email").is_none() && hers[0]["for_email"] == true, "{hers:?}");

    // Ola neither made one nor manages orchard: she removes neither.
    let (alone_id, both_id) = (listed[0]["id"].as_str().unwrap(), listed[1]["id"].as_str().unwrap());
    let path = |id: &str| format!("/api/channels/orchard/registering/{id}");
    let (status, _) = rig.call(Method::DELETE, &path(both_id), Some(&ola.token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Removed, the one naming attic too keeps attic, and still lets its holder register.
    let (status, gone) = rig.call(Method::DELETE, &path(both_id), Some(&rig.token), None).await;
    assert_eq!((status, &gone["withdrawn"]), (StatusCode::OK, &json!(false)), "{gone}");
    let taken = rig.event("channel.registering", |event| event.data["status"] == "taken").await;
    assert_eq!(taken.data["invitation"], json!(both_id));
    let attic = rig.read("/api/channels/attic/invitations").await["registering"].as_array().unwrap().len();
    assert_eq!(attic, 2, "attic's two wait still");
    let (status, _) = rig.call(Method::DELETE, &path(both_id), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "it names orchard no longer");
    let body = json!({ "email": "kit@example.com", "name": "Kit", "password": "correct horse", "invite": both["code"] });
    let (status, signed) = rig.call(Method::POST, "/api/auth/register", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{signed}");
    let kit = format!("user:{}", signed["account"]["id"].as_str().unwrap());
    let members = |channel: &'static str| {
        let rig = &rig;
        async move {
            let read = rig.read(&format!("/api/channels/{channel}")).await;
            read["members"].as_array().unwrap().iter().map(|one| one["actor"].clone()).collect::<Vec<_>>()
        }
    };
    assert!(members("attic").await.contains(&json!(kit)) && !members("orchard").await.contains(&json!(kit)));

    // The one that named orchard alone is withdrawn whole: nobody registers with it.
    let (status, gone) = rig.call(Method::DELETE, &path(alone_id), Some(&rig.token), None).await;
    assert_eq!((status, &gone["withdrawn"]), (StatusCode::OK, &json!(true)), "{gone}");
    assert_eq!(rig.read("/api/channels/orchard/invitations").await["registering"], json!([]));
    let body =
        json!({ "email": "nell@example.com", "name": "Nell", "password": "correct horse", "invite": code });
    let (status, refused) = rig.call(Method::POST, "/api/auth/register", None, Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
