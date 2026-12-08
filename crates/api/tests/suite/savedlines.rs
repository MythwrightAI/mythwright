//! A line of somebody's inbox saved to come back to (card 992), through
//! the daemon's routes: any line that is no message's is kept on their
//! Saved list as itself, with who told it and its words, beside the
//! messages they saved and by the same rules (`talk::savedlines`); a line
//! of something said is saved as its message.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, elevated, key, person, say, wants};

/// Tells `owner` a line from the factory's bot, as a blueprint's telling does: its id.
async fn told(rig: &Rig, owner: &str, kind: studio::inbox::Kind, place: &str, says: &str) -> String {
    let tell = studio::inbox::Tell {
        owner: owner.to_string(),
        kind,
        about: says.into(),
        place: place.into(),
        from: "bot:factory".into(),
        why: "told".into(),
        says: Some(says.to_string()),
        said_by: Some(format!("run_1/{says}")),
        parts: None,
        agent: None,
        noticed: None,
    };
    rig.node().app.studio.channels.inbox.tell(tell).await.unwrap().unwrap().id
}

async fn mark(rig: &Rig, token: &str, id: &str, saving: bool) -> (StatusCode, Value) {
    let how = if saving { Method::PUT } else { Method::DELETE };
    rig.call(how, &format!("/api/saved/{id}"), Some(token), None).await
}

/// `token`'s Saved: each one as `line <id> <words>` or `message <id> <words>`, and every id said to be saved.
async fn listed(rig: &Rig, token: &str) -> (Vec<String>, Vec<String>) {
    let (status, listed) = rig.call(Method::GET, "/api/saved", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let all = listed["saved"].as_array().unwrap_or_else(|| panic!("a list: {listed}"));
    let shown = all
        .iter()
        .map(|one| match one["line"].is_object() {
            true => format!(
                "line {} {}",
                one["line"]["id"].as_str().unwrap(),
                one["line"]["says"].as_str().unwrap()
            ),
            false => format!(
                "message {} {}",
                one["message"]["id"].as_str().unwrap(),
                one["message"]["body"].as_str().unwrap()
            ),
        })
        .collect();
    let ids =
        listed["ids"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_string).collect();
    (shown, ids)
}

#[tokio::test]
async fn a_person_saves_a_told_line_which_stays_on_their_saved_list_once_put_away_and_nobody_else_hears_of_it()
 {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let nightly =
        told(&rig, &mira.actor, studio::inbox::Kind::Told, "run_1", "the nightly release is out").await;
    let mut theirs = Told::of(&rig, &nell.token).await;

    // Saved by its id: said to her alone, with the line's id and nothing it says.
    let before = rig.mark();
    let (status, done) = mark(&rig, &mira.token, &nightly, true).await;
    assert_eq!((status, &done["changed"]), (StatusCode::OK, &json!(true)), "{done}");
    let said = rig.event("inbox.saved", move |event| event.seq > before).await;
    assert_eq!(
        (said.data["owner"].as_str(), said.data["line"].as_str(), said.data["saved"].as_bool()),
        (Some(mira.actor.as_str()), Some(nightly.as_str()), Some(true))
    );
    assert!(said.data["message"].is_null(), "a line is no message: {}", said.data);
    assert!(!said.data.to_string().contains("nightly"), "what it says is not said: {}", said.data);
    // Saved again, nothing changes and nothing is said.
    let again = rig.mark();
    assert_eq!(mark(&rig, &mira.token, &nightly, true).await.1["changed"], false);
    let more = journal::EventQuery { after: again, topics: "inbox.saved".into(), ..Default::default() };
    assert!(rig.said(more).await.is_empty(), "nothing was said of saving it again");

    // Listed as itself, with who told it, beside a message she saved.
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    let message = say(&rig, &nell.token, "orchard", json!({ "body": "the quinces are in" })).await;
    assert_eq!(mark(&rig, &mira.token, &message, true).await.0, StatusCode::OK);
    let (mut shown, ids) = listed(&rig, &mira.token).await;
    shown.sort();
    assert_eq!(
        shown,
        [
            format!("line {nightly} the nightly release is out"),
            format!("message {message} the quinces are in")
        ]
    );
    assert!(ids.contains(&nightly) && ids.contains(&message), "{ids:?}");
    let (_, whole) = rig.call(Method::GET, "/api/saved", Some(&mira.token), None).await;
    let line = whole["saved"].as_array().unwrap().iter().find(|one| one["line"].is_object()).unwrap();
    assert_eq!(
        (line["line"]["from"].as_str(), line["line"]["kind"].as_str()),
        (Some("bot:factory"), Some("told"))
    );
    // Each says when it was saved, in milliseconds, a message as a line does.
    for one in whole["saved"].as_array().unwrap() {
        assert!(one["added"].as_i64().is_some_and(|added| added > 1_000_000_000_000), "a time: {one}");
    }

    // Put away from the inbox, it stays on Saved.
    let (status, away) = rig
        .call(Method::POST, &format!("/api/inbox/{nightly}/away"), Some(&mira.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{away}");
    assert!(listed(&rig, &mira.token).await.1.contains(&nightly), "still saved once put away");

    // A window at a time, by either kind's id.
    let (_, window) = rig.call(Method::GET, "/api/saved?limit=1", Some(&mira.token), None).await;
    assert_eq!((window["saved"].as_array().unwrap().len(), &window["more"]), (1, &json!(true)), "{window}");
    let first =
        window["saved"][0]["line"]["id"].as_str().or(window["saved"][0]["message"]["id"].as_str()).unwrap();
    let (_, rest) =
        rig.call(Method::GET, &format!("/api/saved?limit=5&before={first}"), Some(&mira.token), None).await;
    assert_eq!((rest["saved"].as_array().unwrap().len(), &rest["more"]), (1, &json!(false)), "{rest}");

    // Unsaved, it is off her list; one not saved is no change.
    let (status, done) = mark(&rig, &mira.token, &nightly, false).await;
    assert_eq!((status, &done["changed"]), (StatusCode::OK, &json!(true)), "{done}");
    assert_eq!(mark(&rig, &mira.token, &nightly, false).await.1["changed"], false);
    assert_eq!(listed(&rig, &mira.token).await.1, std::slice::from_ref(&message));

    // A key given no inbox neither saves nor lists; Nell heard none of it.
    let reads = key(&rig, &mira.token, &["channels:read"]).await;
    assert_eq!(mark(&rig, &reads, &nightly, true).await.0, StatusCode::FORBIDDEN);
    say(&rig, &nell.token, "orchard", json!({ "body": "the end of it" })).await;
    theirs.until("the end of it").await;
    assert!(!theirs.heard.contains("inbox.saved"), "Nell hears nothing of what Mira saved");
}

#[tokio::test]
async fn a_line_of_something_said_is_saved_as_its_message() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    let message = say(&rig, &nell.token, "orchard", json!({ "body": "@mira the medlars" })).await;
    // Somebody named is told so on their bell, whose lines are lines of the box as any other is.
    let (status, boxed) = rig.call(Method::GET, "/api/notices", Some(&mira.token), None).await;
    assert_eq!(status, StatusCode::OK, "{boxed}");
    let line = boxed["lines"].as_array().unwrap().iter().find(|one| one["about"] == json!(message));
    let line = line.unwrap_or_else(|| panic!("she is named: {boxed}"))["id"].as_str().unwrap().to_string();

    let before = rig.mark();
    assert_eq!(mark(&rig, &mira.token, &line, true).await.0, StatusCode::OK);
    let said = rig.event("inbox.saved", move |event| event.seq > before).await;
    assert_eq!(said.data["message"].as_str(), Some(message.as_str()), "{}", said.data);
    assert_eq!(
        listed(&rig, &mira.token).await,
        (vec![format!("message {message} @mira the medlars")], vec![message])
    );
    // And taken off by the line's id as well.
    assert_eq!(mark(&rig, &mira.token, &line, false).await.1["changed"], true);
    assert!(listed(&rig, &mira.token).await.0.is_empty());
}

#[tokio::test]
async fn a_person_cannot_save_or_list_a_line_of_another_or_take_theirs_off() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let hers = told(&rig, &mira.actor, studio::inbox::Kind::Told, "run_1", "the pay figures are ready").await;
    assert_eq!(mark(&rig, &mira.token, &hers, true).await.0, StatusCode::OK);

    // Nell's list is her own: Mira's line is in none of it, nor said to be there.
    let (status, theirs) = rig.call(Method::GET, "/api/saved", Some(&nell.token), None).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert!(!theirs.to_string().contains(&hers) && !theirs.to_string().contains("pay figures"), "{theirs}");
    // Saving it is refused as a line that is not there; taking it off changes nothing of Mira's.
    let (status, refused) = mark(&rig, &nell.token, &hers, true).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(!refused.to_string().contains("pay figures"), "{refused}");
    assert_eq!(mark(&rig, &nell.token, &hers, false).await.1["changed"], false);
    // Nor does the factory's owner read it, whatever they hold.
    let (_, owners) = rig.call(Method::GET, "/api/saved", Some(&rig.token), None).await;
    assert!(!owners.to_string().contains(&hers), "{owners}");
    assert_eq!(listed(&rig, &mira.token).await.1, [hers]);
}

#[tokio::test]
async fn a_saved_line_of_a_channel_its_owner_left_is_not_shown_and_comes_back_with_them_and_with_the_channel()
{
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
    rig.call(Method::POST, &format!("/api/channels/{id}/members"), Some(&mira.token), Some(add.clone()))
        .await;
    // A digest of the channel she follows (which she chose to be told of), and a line a blueprint told her that opens it.
    wants(&rig, &nell.token, &["following"]).await;
    let followed = told(
        &rig,
        &nell.actor,
        studio::inbox::Kind::Following,
        &format!("channel:{id}"),
        "three things were said in Pay review",
    )
    .await;
    let opens = told(&rig, &nell.actor, studio::inbox::Kind::Told, &id, "the review is booked").await;
    for line in [&followed, &opens] {
        assert_eq!(mark(&rig, &nell.token, line, true).await.0, StatusCode::OK);
    }
    assert_eq!(listed(&rig, &nell.token).await.1.len(), 2);

    // She leaves: the digest of what she no longer reads is not listed, counted or said to be there.
    let (status, left) = rig
        .call(Method::POST, &format!("/api/channels/{id}/leave"), Some(&nell.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{left}");
    let (_, now) = rig.call(Method::GET, "/api/saved", Some(&nell.token), None).await;
    assert!(!now.to_string().contains(&followed) && !now.to_string().contains("three things"), "{now}");
    assert_eq!(
        listed(&rig, &nell.token).await.1,
        std::slice::from_ref(&opens),
        "a told line's words are shown regardless"
    );
    // Nor saved again while she is out; she may still take it off.
    assert_eq!(mark(&rig, &nell.token, &followed, false).await.1["changed"], true);
    assert_eq!(mark(&rig, &nell.token, &followed, true).await.0, StatusCode::NOT_FOUND);

    // Brought back in, she saves it again; the channel taken into the Trash takes both, and gives them back.
    rig.call(Method::POST, &format!("/api/channels/{id}/members"), Some(&mira.token), Some(add)).await;
    assert_eq!(mark(&rig, &nell.token, &followed, true).await.0, StatusCode::OK);
    assert_eq!(listed(&rig, &nell.token).await.1.len(), 2);
    elevated(&rig).await;
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/channels/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert!(listed(&rig, &nell.token).await.1.is_empty(), "gone with the lines that open it");
    let trash = gone["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {gone}"));
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(listed(&rig, &nell.token).await.1.len(), 2, "given back with its channel");
}

/// Tells `owner` that shop-1 waits for review, as the telling `said_by` does, in a line that opens `place`: how
/// often its line has been told.
async fn told_by(rig: &Rig, owner: &str, place: &str, said_by: &str) -> u32 {
    let tell = studio::inbox::Tell {
        owner: owner.to_string(),
        kind: studio::inbox::Kind::Told,
        about: "shop-1".into(),
        place: place.into(),
        from: "bot:factory".into(),
        why: "review".into(),
        says: Some(format!("shop-1 waits for review ({said_by}).")),
        said_by: Some(said_by.to_string()),
        parts: None,
        agent: None,
        noticed: None,
    };
    rig.node().app.studio.channels.inbox.tell(tell).await.unwrap();
    let lines = rig.read("/api/inbox?all=true").await;
    let line = lines["lines"].as_array().unwrap().iter().find(|line| line["about"] == "shop-1");
    line.map_or(0, |line| line["count"].as_u64().unwrap() as u32)
}

/// The tellings kept as having raised a line before the one it names (`inbox_raised`), however many.
async fn raised(rig: &Rig) -> i64 {
    let read = rig.node().app.journal.db().call(|connection| {
        connection.query_row("SELECT count(*) FROM inbox_raised", [], |row| row.get::<_, i64>(0))
    });
    read.await.unwrap()
}

#[tokio::test]
async fn what_raised_a_line_goes_into_the_trash_with_its_channel_comes_back_with_it_and_goes_once_the_trash_is_emptied()
 {
    let rig = Rig::new().await;
    let (status, made) =
        rig.call(Method::POST, "/api/channels", Some(&rig.token), Some(json!({ "name": "shop" }))).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap().to_string();
    let owner = format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap());
    // Told by one step and raised by another, so the line names the second and keeps the first.
    assert_eq!(told_by(&rig, &owner, &id, "run_1 tell try 1").await, 1);
    assert_eq!(told_by(&rig, &owner, &id, "run_2 tell try 1").await, 2);
    assert_eq!(raised(&rig).await, 1);

    // The channel into the Trash takes its line, and what raised it, with it.
    elevated(&rig).await;
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/channels/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(raised(&rig).await, 0);
    let trash = gone["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {gone}")).to_string();
    // Given back, the first telling done again still tells nothing.
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(raised(&rig).await, 1);
    assert_eq!(told_by(&rig, &owner, &id, "run_1 tell try 1").await, 2);

    // Into the Trash again, and emptied: nothing of what raised it is left anywhere.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/channels/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let trash = gone["trash"].as_str().unwrap().to_string();
    let (status, emptied) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{emptied}");
    assert_eq!(raised(&rig).await, 0);
    assert!(!rig.read("/api/trash").await.to_string().contains(&trash), "the entry is gone");
}
