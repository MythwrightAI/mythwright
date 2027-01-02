//! A topic's page written by several at once (`/api/pages/{id}/live`): the
//! daemon the one authority over each document open, in memory alone. Steps
//! sent at the version the room has are taken and passed on; a page behind
//! is handed what it has not seen; a page at a version the room never made
//! (a daemon started again) is told to join afresh; a save at a version is
//! the room's text from there on, or the text it names as the room's there
//! where its own steps are still on their way; and who is here is said, and
//! gone.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn id(page: &Value) -> String {
    page["id"].as_str().unwrap().to_string()
}

async fn posted(rig: &Rig, path: &str, body: Value) -> Value {
    let (status, answer) = rig.call(Method::POST, path, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

fn step(text: &str, at: u64) -> Value {
    json!({ "stepType": "replace", "from": at, "to": at, "slice": { "content": [{ "type": "text", "text": text }] } })
}

#[tokio::test]
async fn steps_at_the_rooms_version_are_taken_and_passed_on_and_a_page_behind_is_handed_what_it_has_not_seen()
{
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Together", "body": "Begun." })).await);
    let live = format!("/api/pages/{page}/live");
    let joined = posted(&rig, &live, json!({ "client": "c-ada", "field": "body" })).await;
    assert_eq!(
        (joined["base"].as_str(), joined["based"].as_u64(), joined["version"].as_u64()),
        (Some("Begun."), Some(0), Some(0))
    );
    assert_eq!(joined["steps"], json!([]));
    let room = joined["room"].as_str().unwrap().to_string();

    let taken = posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 0, "steps": [step("a", 1), step("b", 2)] }),
    )
    .await;
    assert_eq!(taken, json!({ "taken": true, "version": 2 }));
    let said = rig.event("topic.live.steps", |event| event.data["record"] == json!(page)).await;
    assert_eq!(
        (said.data["from"].as_u64(), said.data["version"].as_u64(), said.data["client"].as_str()),
        (Some(0), Some(2), Some("c-ada"))
    );
    assert_eq!(said.data["steps"], json!([step("a", 1), step("b", 2)]), "the steps as the page wrote them");
    assert!(
        rig.order().said_passing().iter().any(|one| one.topic == "topic.live.steps"),
        "passed on, never kept"
    );

    // Another page, still at nought, is handed the two it has not seen, and sends again at two.
    let behind = posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-nell", "field": "body", "room": room, "version": 0, "steps": [step("c", 1)] }),
    )
    .await;
    assert_eq!((behind["taken"].as_bool(), behind["version"].as_u64()), (Some(false), Some(2)));
    assert_eq!(
        behind["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["client"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["c-ada", "c-ada"]
    );
    let again = posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-nell", "field": "body", "room": room, "version": 2, "steps": [step("c", 3)] }),
    )
    .await;
    assert_eq!(again, json!({ "taken": true, "version": 3 }));
    // A version the room never made is joined afresh.
    let unknown = posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-nell", "field": "body", "room": room, "version": 9, "steps": [step("d", 1)] }),
    )
    .await;
    assert_eq!(unknown, json!({ "taken": false, "rejoin": true }));
    // Joined late, a page has the text and every step since it.
    let late = posted(&rig, &live, json!({ "client": "c-grace", "field": "body" })).await;
    assert_eq!(
        (late["based"].as_u64(), late["version"].as_u64(), late["steps"].as_array().unwrap().len()),
        (Some(0), Some(3), 3)
    );
}

#[tokio::test]
async fn a_save_at_a_version_is_the_rooms_text_from_there_and_a_daemon_started_again_has_no_rooms() {
    let mut rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Saved together", "body": "One." })).await);
    let live = format!("/api/pages/{page}/live");
    let room = posted(&rig, &live, json!({ "client": "c-ada", "field": "body" })).await["room"]
        .as_str()
        .unwrap()
        .to_string();
    posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 0, "steps": [step("x", 1)] }),
    )
    .await;
    let (status, saved) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "xOne." }, "base": { "body": "One." }, "sitting": "s-1", "live": { "room": room, "version": 1 } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let joined = posted(&rig, &live, json!({ "client": "c-nell", "field": "body" })).await;
    assert_eq!(
        (joined["base"].as_str(), joined["based"].as_u64(), joined["version"].as_u64()),
        (Some("xOne."), Some(1), Some(1))
    );
    assert_eq!(joined["steps"], json!([]), "the steps the save took in are let go");

    rig.restart().await;
    let gone = posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 1, "steps": [step("y", 1)] }),
    )
    .await;
    assert_eq!(
        gone,
        json!({ "taken": false, "rejoin": true }),
        "started again, the daemon has no room: the page joins afresh"
    );
    let afresh = posted(&rig, &live, json!({ "client": "c-ada", "field": "body" })).await;
    assert_eq!(
        (afresh["base"].as_str(), afresh["version"].as_u64()),
        (Some("xOne."), Some(0)),
        "from what was saved"
    );
    assert_ne!(afresh["room"].as_str(), Some(room.as_str()), "a room of another name");
    // Steps sent to the room before it are to be sent afresh, though this one is at the version they say.
    let stale = posted(
        &rig,
        &format!("{live}/steps"),
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 0, "steps": [step("y", 1)] }),
    )
    .await;
    assert_eq!(stale, json!({ "taken": false, "rejoin": true }));
}

#[tokio::test]
async fn who_is_here_is_said_to_readers_and_gone_and_a_reader_sends_no_steps() {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Here", "body": "Hi." })).await);
    let live = format!("/api/pages/{page}/live");
    let here = posted(
        &rig,
        &format!("{live}/here"),
        json!({ "client": "c-ada", "field": "body", "anchor": 1, "head": 3, "version": 0 }),
    )
    .await;
    let now = &here["here"][0];
    assert_eq!(
        (now["client"].as_str(), now["field"].as_str(), now["head"].as_u64(), now["writes"].as_bool()),
        (Some("c-ada"), Some("body"), Some(3), Some(true))
    );
    let said = rig
        .event("topic.live.here", |event| {
            event.data["record"] == json!(page) && event.data["gone"] == json!(false)
        })
        .await;
    assert_eq!((said.data["anchor"].as_u64(), said.data["head"].as_u64()), (Some(1), Some(3)));
    assert!(
        rig.order().said_passing().iter().any(|one| one.topic == "topic.live.here"),
        "presence is passed on, never kept"
    );

    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let reader = made["token"].as_str().unwrap();
    let (status, answer) = rig
        .call(
            Method::POST,
            &format!("{live}/here"),
            Some(reader),
            Some(json!({ "client": "c-reader", "version": 0 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        answer["here"].as_array().unwrap().iter().find(|one| one["client"] == "c-reader").unwrap()["writes"],
        json!(false)
    );
    let (status, answer) = rig
        .call(
            Method::POST,
            &format!("{live}/steps"),
            Some(reader),
            Some(json!({ "client": "c-reader", "field": "body", "room": "r-1", "version": 0, "steps": [step("z", 1)] })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");

    let left = posted(&rig, &format!("{live}/here"), json!({ "client": "c-ada", "gone": true })).await;
    assert!(left["here"].as_array().unwrap().iter().all(|one| one["client"] != "c-ada"), "{left}");
    rig.event("topic.live.here", |event| {
        event.data["record"] == json!(page) && event.data["gone"] == json!(true)
    })
    .await;
    let refused =
        rig.call(Method::POST, &live, Some(&rig.token), Some(json!({ "client": "not one!" }))).await;
    assert_eq!(refused.0, StatusCode::BAD_REQUEST, "{}", refused.1);
}

#[tokio::test]
async fn a_page_behind_a_save_is_handed_what_it_has_not_seen_and_not_told_to_join_afresh() {
    // Card 1005: told to join afresh, a page put back the text the room was saved as over what it had typed.
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Behind", "body": "One." })).await);
    let live = format!("/api/pages/{page}/live");
    let room = posted(&rig, &live, json!({ "client": "c-ada", "field": "body" })).await["room"]
        .as_str()
        .unwrap()
        .to_string();
    let sent = |client: &str, version: u64, steps: Vec<Value>| json!({ "client": client, "field": "body", "room": room, "version": version, "steps": steps });
    posted(&rig, &format!("{live}/steps"), sent("c-ada", 0, vec![step("a", 1), step("b", 2)])).await;
    // Ada's page saves at two: the room's base from there.
    let (status, saved) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "abOne." }, "base": { "body": "One." }, "sitting": "s-1", "live": { "room": room, "version": 2 } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    // Nell's page, still at nought, sends what she typed: handed Ada's two, to send hers again after them.
    let behind = posted(&rig, &format!("{live}/steps"), sent("c-nell", 0, vec![step("n", 1)])).await;
    assert_eq!(
        (behind["taken"].as_bool(), behind["version"].as_u64(), behind.get("rejoin")),
        (Some(false), Some(2), None),
        "{behind}"
    );
    assert_eq!(behind["steps"].as_array().map(Vec::len), Some(2), "{behind}");
    let again = posted(&rig, &format!("{live}/steps"), sent("c-nell", 2, vec![step("n", 3)])).await;
    assert_eq!(again, json!({ "taken": true, "version": 3 }));
    // A page joining goes from what was saved, with only what came after it.
    let late = posted(&rig, &live, json!({ "client": "c-grace", "field": "body" })).await;
    assert_eq!(
        (late["base"].as_str(), late["based"].as_u64(), late["steps"].as_array().map(Vec::len)),
        (Some("abOne."), Some(2), Some(1))
    );
}

/// What a page that joins comes to: the room's text with the steps since done on it, each of this file's steps putting
/// its words in at its place (`step`: one past the place in the text, as a paragraph's first word is at one).
fn joined_text(joined: &Value) -> String {
    let mut text = joined["base"].as_str().unwrap().to_string();
    for one in joined["steps"].as_array().unwrap() {
        let at = usize::try_from(one["step"]["from"].as_u64().unwrap() - 1).unwrap();
        text.insert_str(at, one["step"]["slice"]["content"][0]["text"].as_str().unwrap());
    }
    text
}

#[tokio::test]
async fn a_save_with_its_own_steps_still_on_their_way_names_the_rooms_text_and_a_page_that_joins_does_them_once()
 {
    // Card 1063: a page that saves at once what it put in as steps of its own (a choice between two changes, a save the
    // room asked for) sends those steps and the save together. Its version is the one before them, its text holds them:
    // named as the room's text there, a page that joined did them again, and saved what came of it.
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Chosen", "body": "One." })).await);
    let live = format!("/api/pages/{page}/live");
    let room = posted(&rig, &live, json!({ "client": "c-ada", "field": "body" })).await["room"]
        .as_str()
        .unwrap()
        .to_string();
    let sent = |client: &str, version: u64, steps: Vec<Value>| json!({ "client": client, "field": "body", "room": room, "version": version, "steps": steps });
    // Ada's page sends what it put in at nought; the room takes it, and her page has not heard so yet.
    let taken = posted(&rig, &format!("{live}/steps"), sent("c-ada", 0, vec![step("x", 1)])).await;
    assert_eq!(taken, json!({ "taken": true, "version": 1 }));
    // Her save, sent beside the steps: at nought, of the text that holds them, naming the room's text there.
    let save = |live_said: Value| json!({ "fields": { "body": "xOne." }, "base": { "body": "One." }, "sitting": "s-1", "live": live_said });
    let (status, saved) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(save(json!({ "room": room, "version": 0, "text": "One." }))),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["page"]["data"]["body"], json!("xOne."), "what she saved is kept as she sent it");
    // Nell's page joins: from the room's text at nought, with Ada's step done on it once.
    let joined = posted(&rig, &live, json!({ "client": "c-nell", "field": "body" })).await;
    assert_eq!((joined["base"].as_str(), joined["based"].as_u64()), (Some("One."), Some(0)), "{joined}");
    assert_eq!(joined_text(&joined), "xOne.", "nothing done twice: {joined}");
    // Ada's page goes on: once her step is heard taken, her next save names the room's version, and is its text there.
    let (status, again) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(save(json!({ "room": room, "version": 1 }))),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    let late = posted(&rig, &live, json!({ "client": "c-grace", "field": "body" })).await;
    assert_eq!((late["base"].as_str(), late["based"].as_u64()), (Some("xOne."), Some(1)), "{late}");
    assert_eq!(joined_text(&late), "xOne.");
    // The room's text at a version is one document's: a save of two names none.
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(json!({
                "fields": { "body": "xOne.", "summary": "S." }, "base": { "body": "xOne." }, "sitting": "s-1",
                "live": { "room": room, "version": 1, "text": "xOne." },
            })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn a_save_that_says_the_document_its_text_is_hands_that_document_to_a_page_that_joins() {
    // Card 1209: three lists one after another are written as a text read back as one list. A page that joined from
    // the text held another document than the page that saved it, and every step after landed so many places off; a
    // save that says the document itself hands that to whoever joins, and a save of a text alone hands none.
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Lists", "body": "- a\n- b\n" })).await);
    let live = format!("/api/pages/{page}/live");
    let joined = posted(&rig, &live, json!({ "client": "c-ada", "field": "body" })).await;
    assert_eq!(
        joined["doc"],
        Value::Null,
        "a room made from the text saved has no document but what it reads as"
    );
    let room = joined["room"].as_str().unwrap().to_string();
    let sent =
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 0, "steps": [step("c", 1)] });
    assert_eq!(posted(&rig, &format!("{live}/steps"), sent).await, json!({ "taken": true, "version": 1 }));
    let two_lists = json!({ "type": "doc", "content": [
        { "type": "bullet_list", "content": [{ "type": "list_item", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "ca" }] }] }] },
        { "type": "bullet_list", "content": [{ "type": "list_item", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "b" }] }] }] },
    ] });
    let save = |live_said: Value| json!({ "fields": { "body": "- ca\n\n\n- b\n" }, "base": { "body": "- a\n- b\n" }, "sitting": "s-1", "live": live_said });
    let (status, saved) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(save(json!({ "room": room, "version": 1, "doc": two_lists }))),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let late = posted(&rig, &live, json!({ "client": "c-nell", "field": "body" })).await;
    assert_eq!((late["base"].as_str(), late["based"].as_u64()), (Some("- ca\n\n\n- b\n"), Some(1)), "{late}");
    assert_eq!(late["doc"], two_lists, "the document the text is, as the page that saved it said");
    // Saved next as a text that is read as itself: no document beside it.
    let sent =
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 1, "steps": [step("d", 2)] });
    assert_eq!(posted(&rig, &format!("{live}/steps"), sent).await, json!({ "taken": true, "version": 2 }));
    let (status, again) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(save(json!({ "room": room, "version": 2 }))),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    let later = posted(&rig, &live, json!({ "client": "c-grace", "field": "body" })).await;
    assert_eq!((later["based"].as_u64(), &later["doc"]), (Some(2), &Value::Null), "{later}");
    // A document said of a save of two documents, or one that is no document, is refused.
    for live_said in [json!({ "room": room, "version": 2, "doc": "- ca" })] {
        let (status, refused) = rig
            .call(Method::PATCH, &format!("/api/pages/{page}"), Some(&rig.token), Some(save(live_said)))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    }
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(json!({
                "fields": { "body": "x", "summary": "S." }, "base": { "body": "x" }, "sitting": "s-1",
                "live": { "room": room, "version": 2, "doc": two_lists },
            })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

/// A factory on a clock the test moves.
async fn clocked(name: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let on = clock.clone();
    let rig = Rig::with(name, move |config, _| config.clock = Some(Arc::new(on))).await;
    (Rig::owned(rig).await, clock)
}

/// Writes a page whole by another door than its room's, as `mw page write` does.
async fn written(rig: &Rig, page: &str, body: &str) {
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": body } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_page_rewritten_once_nobody_is_in_it_reads_as_it_was_rewritten_to_the_next_who_opens_it() {
    // Card 1687: a page left without saying so (its browser closed at once) was in its room for good, and the room
    // handed whoever opened it next the words it had been opened with.
    let (rig, clock) = clocked("rewritten").await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Left", "body": "Old." })).await);
    let live = format!("/api/pages/{page}/live");
    let joins = |client: &str| json!({ "client": client, "field": "body" });
    let room = posted(&rig, &live, joins("c-ada")).await["room"].clone();
    let here = json!({ "client": "c-ada", "field": "body", "anchor": 1, "head": 1, "version": 0 });
    posted(&rig, &format!("{live}/here"), here).await;
    // Nell came and went, saying so: Ada's page, not heard from, keeps no room by that.
    posted(&rig, &live, joins("c-nell")).await;
    posted(&rig, &format!("{live}/here"), json!({ "client": "c-nell", "version": 0 })).await;
    posted(&rig, &format!("{live}/here"), json!({ "client": "c-nell", "gone": true })).await;
    written(&rig, &page, "New.").await;
    clock.advance(Duration::from_millis(topics::live::GONE_AFTER_MS as u64 + 1));
    let next = posted(&rig, &live, joins("c-grace")).await;
    assert_eq!(
        (next["base"].as_str(), next["steps"].as_array().map(Vec::len)),
        (Some("New."), Some(0)),
        "{next}"
    );
    assert_ne!(next["room"], room, "a room of its own, which the one left has no part in");
    // Ada's page was open all along, and says so by what is typed in it: told to join afresh, where it saves first.
    let sent =
        json!({ "client": "c-ada", "field": "body", "room": room, "version": 0, "steps": [step("x", 1)] });
    assert_eq!(posted(&rig, &format!("{live}/steps"), sent).await, json!({ "taken": false, "rejoin": true }));
}

/// What `joining` comes to, the moment it waits for what somebody counted in the page would bring being over. The
/// clock is moved on whenever something begins to sleep, and not once: a timer of the factory's own may begin before
/// that wait does.
async fn waited_out<T>(clock: &ManualClock, joining: impl Future<Output = T>) -> T {
    let mut slept = clock.sleep_count();
    let moving = async {
        loop {
            clock.sleeps_started(slept + 1).await;
            slept = clock.sleep_count();
            clock.advance(Duration::from_millis(topics::live::BROUGHT_WITHIN_MS as u64 + 1));
        }
    };
    tokio::select! {
        joined = joining => joined,
        () = moving => unreachable!("the clock is moved on until the page is joined"),
    }
}

#[tokio::test]
async fn a_page_rewritten_while_somebody_is_counted_in_it_is_waited_for_a_moment_and_then_read_as_rewritten()
{
    let (rig, clock) = clocked("counted").await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Counted", "body": "Old." })).await);
    let live = format!("/api/pages/{page}/live");
    let joins = |client: &str| json!({ "client": client, "field": "body" });
    posted(&rig, &live, joins("c-ada")).await;
    posted(&rig, &format!("{live}/here"), json!({ "client": "c-ada", "field": "body", "version": 0 })).await;
    written(&rig, &page, "New.").await;
    // Ada's page is counted in it for a minute though it went: what it would bring is waited for, and nothing comes.
    let next = async {
        let joined = posted(&rig, &live, joins("c-grace")).await;
        assert_eq!(joined["base"], json!("New."), "{joined}");
    };
    waited_out(&clock, next).await;
}

#[tokio::test]
async fn what_somebody_still_in_a_page_brings_or_typed_is_handed_to_whoever_joins_after_it_was_rewritten() {
    let (rig, clock) = clocked("brought").await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Brought", "body": "Old." })).await);
    let live = format!("/api/pages/{page}/live");
    let joins = |client: &str| json!({ "client": client, "field": "body" });
    let room = posted(&rig, &live, joins("c-ada")).await["room"].clone();
    posted(&rig, &format!("{live}/here"), json!({ "client": "c-ada", "field": "body", "version": 0 })).await;
    let sent = |version: u64, steps: Vec<Value>| json!({ "client": "c-ada", "field": "body", "room": room, "version": version, "steps": steps });
    // Rewritten, and joined by Grace before Ada's page has put what was written into the room: she waits for it.
    written(&rig, &page, "Now Old.").await;
    let sleeps = clock.sleep_count();
    let next = async {
        let joined = posted(&rig, &live, joins("c-grace")).await;
        assert_eq!(joined["room"], room, "the room Ada's page is in: {joined}");
        assert_eq!(joined_text(&joined), "Now Old.", "{joined}");
    };
    let brings = async {
        clock.sleeps_started(sleeps + 1).await;
        let taken = posted(&rig, &format!("{live}/steps"), sent(0, vec![step("Now ", 1)])).await;
        assert_eq!(taken, json!({ "taken": true, "version": 1 }));
    };
    tokio::join!(next, brings);
    // Unsaved typing survives a second rewrite when Ada's page responds to it.
    posted(&rig, &format!("{live}/steps"), sent(1, vec![step("x", 1)])).await;
    written(&rig, &page, "Now Old. And more.").await;
    let taken = posted(&rig, &format!("{live}/steps"), sent(2, vec![step(" And more.", 10)])).await;
    let joined = posted(&rig, &live, joins("c-nell")).await;
    assert_eq!(taken["taken"], true);
    assert_eq!(joined["room"], room);
    assert_eq!(joined_text(&joined), "xNow Old. And more.");
}

#[tokio::test]
async fn reopening_before_presence_expires_ignores_steps_left_before_a_rewrite() {
    let (rig, clock) = clocked("abandoned").await;
    let page = id(&rig.send("/api/pages", json!({"title":"Left","body":"Old."})).await);
    let live = format!("/api/pages/{page}/live");
    let joins = |client: &str| json!({"client":client,"field":"body"});
    let room = posted(&rig, &live, joins("ada")).await["room"].clone();
    posted(&rig, &format!("{live}/here"), json!({"client":"ada","field":"body","version":0})).await;
    let sent = json!({"client":"ada","field":"body","room":room,"version":0,"steps":[step("x",1)]});
    assert_eq!(posted(&rig, &format!("{live}/steps"), sent).await["taken"], true);
    written(&rig, &page, "New.").await;
    let next = waited_out(&clock, posted(&rig, &live, joins("grace"))).await;
    assert_eq!(next["base"], "New.", "{next}");
    assert_eq!(next["steps"], json!([]));
    assert_ne!(next["room"], room);
}
