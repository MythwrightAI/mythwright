//! A message marked to come back to (card 707), through the daemon's
//! routes: saved by a person for themselves (`talk::saved`, `/api/saved`),
//! listed to them alone and only where they may read it now; and pinned
//! for everybody in its channel by a manager of it (`talk::pins`, kind
//! `message`), listed to everybody there with what it says, refused to a
//! member, and to anybody of a message said elsewhere.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, elevated, key, person, say};

async fn saved(rig: &Rig, token: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, "/api/saved", Some(token), None).await
}

/// Each line of `token`'s Saved as `<message id> <channel> <words>`, the latest saved first.
async fn lines(rig: &Rig, token: &str) -> Vec<String> {
    let (status, listed) = saved(rig, token).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let all = listed["saved"].as_array().unwrap_or_else(|| panic!("a list: {listed}"));
    let ids: Vec<&str> = listed["ids"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let said: Vec<&str> = all.iter().map(|one| one["message"]["id"].as_str().unwrap()).collect();
    assert_eq!(ids, said, "every id is of a line listed: {listed}");
    all.iter()
        .map(|one| {
            let channel = one["channel_title"].as_str().or(one["channel_name"].as_str()).unwrap();
            format!(
                "{} {channel} {}",
                one["message"]["id"].as_str().unwrap(),
                one["message"]["body"].as_str().unwrap()
            )
        })
        .collect()
}

async fn mark(rig: &Rig, token: &str, message: &str, saving: bool) -> (StatusCode, Value) {
    let how = if saving { Method::PUT } else { Method::DELETE };
    rig.call(how, &format!("/api/saved/{message}"), Some(token), None).await
}

#[tokio::test]
async fn a_person_saves_a_message_to_a_list_of_their_own_that_nobody_else_reads_or_hears_of() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    let first = say(&rig, &mira.token, "orchard", json!({ "body": "the quinces are in" })).await;
    let second = say(&rig, &nell.token, "orchard", json!({ "body": "and the medlars" })).await;
    let under =
        say(&rig, &nell.token, "orchard", json!({ "body": "a word under it", "thread": first })).await;

    // Mira saves two, one said in a thread: said to her alone, with nothing of what it says.
    let mut hers = Told::of(&rig, &mira.token).await;
    let mut theirs = Told::of(&rig, &nell.token).await;
    let before = rig.mark();
    let (status, done) = mark(&rig, &mira.token, &first, true).await;
    assert_eq!(
        (status, &done["saved"], &done["changed"]),
        (StatusCode::OK, &json!(true), &json!(true)),
        "{done}"
    );
    let told = rig.event("inbox.saved", move |event| event.seq > before).await;
    assert_eq!(
        (told.data["owner"].as_str(), told.data["message"].as_str(), told.data["saved"].as_bool()),
        (Some(mira.actor.as_str()), Some(first.as_str()), Some(true))
    );
    assert!(!told.data.to_string().contains("quinces"), "what it says is not said: {}", told.data);
    hers.until("inbox.saved").await;
    assert_eq!(mark(&rig, &mira.token, &under, true).await.0, StatusCode::OK);
    // Saved again, nothing changes and nothing is said.
    let again = rig.mark();
    assert_eq!(mark(&rig, &mira.token, &first, true).await.1["changed"], false);
    let more = journal::EventQuery { after: again, topics: "inbox.saved".into(), ..Default::default() };
    assert!(rig.said(more).await.is_empty(), "nothing was said of saving it again");

    // Listed to her, the latest saved first, each where it was said and as it reads.
    assert_eq!(
        lines(&rig, &mira.token).await,
        [format!("{under} orchard a word under it"), format!("{first} orchard the quinces are in")]
    );
    let (_, listed) = saved(&rig, &mira.token).await;
    assert_eq!(
        listed["saved"][0]["message"]["thread"],
        json!(first),
        "the one under a message says its thread"
    );
    // Nell saved nothing, and was told nothing of Mira's.
    assert!(lines(&rig, &nell.token).await.is_empty());
    say(&rig, &nell.token, "orchard", json!({ "body": "the end of it" })).await;
    theirs.until("the end of it").await;
    assert!(!theirs.heard.contains("inbox.saved"), "Nell hears nothing of what Mira saved");

    // A window at a time.
    assert_eq!(mark(&rig, &mira.token, &second, true).await.0, StatusCode::OK);
    let (_, window) = rig.call(Method::GET, "/api/saved?limit=1", Some(&mira.token), None).await;
    assert_eq!((window["saved"].as_array().unwrap().len(), &window["more"]), (1, &json!(true)), "{window}");
    assert_eq!(window["ids"].as_array().unwrap().len(), 3, "every id, whatever the window: {window}");
    let path = format!("/api/saved?limit=5&before={second}");
    let (_, rest) = rig.call(Method::GET, &path, Some(&mira.token), None).await;
    assert_eq!(rest["saved"].as_array().unwrap().len(), 2, "{rest}");
    assert_eq!(rest["more"], false);

    // Unsaved, it is off her list, and said; one not saved is no change.
    let (status, done) = mark(&rig, &mira.token, &under, false).await;
    assert_eq!((status, &done["changed"]), (StatusCode::OK, &json!(true)), "{done}");
    assert_eq!(mark(&rig, &mira.token, &under, false).await.1["changed"], false);
    assert_eq!(lines(&rig, &mira.token).await.len(), 2);

    // What is no message is refused; a key that was given no inbox neither lists nor saves.
    assert_eq!(mark(&rig, &mira.token, "msg_nonesuch", true).await.0, StatusCode::NOT_FOUND);
    let reads = key(&rig, &mira.token, &["channels:read"]).await;
    assert_eq!(saved(&rig, &reads).await.0, StatusCode::FORBIDDEN);
    assert_eq!(mark(&rig, &reads, &second, true).await.0, StatusCode::FORBIDDEN);
    // One that was given it reads hers, as its maker's.
    let boxed = key(&rig, &mira.token, &["channels:read", "inbox"]).await;
    assert_eq!(lines(&rig, &boxed).await.len(), 2);
}

#[tokio::test]
async fn a_saved_message_its_owner_can_no_longer_read_is_hidden_from_their_list_and_back_when_they_can() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let (status, made) = rig
        .call(
            Method::POST,
            "/api/channels",
            Some(&mira.token),
            Some(json!({ "name": "Pay review", "kept": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap().to_string();
    let add = json!({ "actor": nell.actor });
    let (status, added) = rig
        .call(Method::POST, &format!("/api/channels/{id}/members"), Some(&mira.token), Some(add.clone()))
        .await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let said = say(&rig, &mira.token, &id, json!({ "body": "the greengage figures" })).await;
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    let open = say(&rig, &nell.token, "orchard", json!({ "body": "an open word" })).await;
    assert_eq!(mark(&rig, &nell.token, &said, true).await.0, StatusCode::OK);
    assert_eq!(mark(&rig, &nell.token, &open, true).await.0, StatusCode::OK);
    assert_eq!(lines(&rig, &nell.token).await.len(), 2);
    assert_eq!(lines(&rig, &nell.token).await[1], format!("{said} Pay review the greengage figures"));

    // Nell leaves the kept channel: what she saved there is not listed, counted or said to be there.
    let (status, left) = rig
        .call(Method::POST, &format!("/api/channels/{id}/leave"), Some(&nell.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{left}");
    let (_, listed) = saved(&rig, &nell.token).await;
    assert_eq!(lines(&rig, &nell.token).await, [format!("{open} orchard an open word")]);
    for word in ["greengage", "Pay review", said.as_str(), id.as_str()] {
        assert!(!listed.to_string().contains(word), "`{word}` is not said to her: {listed}");
    }
    // Nor saved again, nor told that it is there; she may still take it off.
    assert_eq!(mark(&rig, &nell.token, &said, true).await.0, StatusCode::NOT_FOUND);

    // Brought back in, it is listed again, as it was.
    rig.call(Method::POST, &format!("/api/channels/{id}/members"), Some(&mira.token), Some(add)).await;
    assert_eq!(lines(&rig, &nell.token).await.len(), 2);

    // The channel taken away into the Trash takes what was saved there, and gives it back with it.
    // (The factory's owner is in none of it, and takes it away elevated.)
    elevated(&rig).await;
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/channels/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(lines(&rig, &nell.token).await.len(), 1);
    let trash = gone["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {gone}"));
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(lines(&rig, &nell.token).await.len(), 2, "given back with its channel");
}

async fn pin(rig: &Rig, token: &str, channel: &str, message: &str) -> (StatusCode, Value) {
    let tab = json!({ "tab": { "kind": "message", "id": message } });
    rig.call(Method::POST, &format!("/api/channels/{channel}/pins"), Some(token), Some(tab)).await
}

/// Each message the channel pins as `<words> by <who pinned it>`, in the order they were pinned.
async fn pinned(rig: &Rig, token: &str, channel: &str) -> Vec<String> {
    let (status, listed) =
        rig.call(Method::GET, &format!("/api/channels/{channel}/pins"), Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let all = listed["pins"].as_array().unwrap();
    all.iter()
        .filter(|one| one["tab"]["kind"] == "message")
        .map(|one| {
            format!("{} by {}", one["message"]["body"].as_str().unwrap(), one["by_name"].as_str().unwrap())
        })
        .collect()
}

#[tokio::test]
async fn a_channels_managers_pin_a_message_for_everybody_in_it_and_a_member_cannot() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "barn" }))).await;
    let first = say(&rig, &nell.token, "orchard", json!({ "body": "the harvest is on the 4th" })).await;
    let under = say(&rig, &nell.token, "orchard", json!({ "body": "bring baskets", "thread": first })).await;
    let elsewhere = say(&rig, &mira.token, "barn", json!({ "body": "the barn word" })).await;

    // Nell is in it and manages nothing: she pins nothing, and nothing is said.
    let before = rig.mark();
    let (status, refused) = pin(&rig, &nell.token, "orchard", &first).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let said = journal::EventQuery { after: before, topics: "channel.pins".into(), ..Default::default() };
    assert!(rig.said(said.clone()).await.is_empty());
    // Mira manages it: a message said elsewhere, or none, is no message of it to pin.
    assert_eq!(pin(&rig, &mira.token, "orchard", &elsewhere).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(pin(&rig, &mira.token, "orchard", "msg_nonesuch").await.0, StatusCode::NOT_FOUND);
    assert!(rig.said(said).await.is_empty(), "nothing refused was said");

    // She pins one, and one said in its thread: said with the message's id, and listed for everybody with its words.
    let before = rig.mark();
    let (status, now) = pin(&rig, &mira.token, "orchard", &first).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let told = rig.event("channel.pins", move |event| event.seq > before).await;
    assert_eq!(
        (told.data["did"].as_str(), told.data["message"].as_str()),
        (Some("pinned"), Some(first.as_str()))
    );
    assert_eq!(pin(&rig, &mira.token, "orchard", &under).await.0, StatusCode::OK);
    assert_eq!(
        pin(&rig, &mira.token, "orchard", &first).await.0,
        StatusCode::OK,
        "pinned again, it is there once"
    );
    let both = ["the harvest is on the 4th by Mira", "bring baskets by Mira"];
    assert_eq!(pinned(&rig, &nell.token, "orchard").await, both);
    assert_eq!(pinned(&rig, &mira.token, "orchard").await, both);
    // A key of Nell's that reads channels reads them too.
    let reads = key(&rig, &nell.token, &["channels:read"]).await;
    assert_eq!(pinned(&rig, &reads, "orchard").await, both);
    // And a message is pinned for everybody or not at all: nobody keeps one as a tab of their own.
    let own = json!({ "tabs": [{ "channel": "orchard", "tab": { "kind": "message", "id": first } }] });
    let (status, refused) = rig.call(Method::PUT, "/api/arranged", Some(&nell.token), Some(own)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    // Nell unpins nothing; Mira does, and it is said.
    let key_of = |id: &str| format!("/api/channels/orchard/pins?key=message%3A{id}");
    assert_eq!(
        rig.call(Method::DELETE, &key_of(&first), Some(&nell.token), None).await.0,
        StatusCode::FORBIDDEN
    );
    let before = rig.mark();
    let (status, now) = rig.call(Method::DELETE, &key_of(&first), Some(&mira.token), None).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let told = rig.event("channel.pins", move |event| event.seq > before).await;
    assert_eq!(
        (told.data["did"].as_str(), told.data["message"].as_str()),
        (Some("unpinned"), Some(first.as_str()))
    );
    assert_eq!(pinned(&rig, &nell.token, "orchard").await, ["bring baskets by Mira"]);
}
