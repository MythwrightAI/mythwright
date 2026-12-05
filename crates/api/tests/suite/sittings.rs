//! A topic's page saving itself as it is written (`PATCH /api/pages/{id}`):
//! what is saved again in one sitting is one revision, a new sitting or
//! ten minutes of quiet another, and a save by any other door its own; a
//! document changed elsewhere meanwhile is put together with what the page
//! saves, and where both changed the same lines both are kept, the page's
//! first, said as conflicts.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn id(page: &Value) -> String {
    page["id"].as_str().unwrap().to_string()
}

/// Saves `body` as the page does, from `base`, in `sitting`.
async fn saved(rig: &Rig, topic: &str, body: &str, base: &str, sitting: &str) -> Value {
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{topic}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": body }, "base": { "body": base }, "sitting": sitting })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

/// Each revision's number and what its body says.
async fn revisions(rig: &Rig, topic: &str) -> Vec<(i64, String)> {
    let read = rig.read(&format!("/api/pages/{topic}/revisions")).await;
    read["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["nth"].as_i64().unwrap(), one["body"].as_str().unwrap().to_string()))
        .collect()
}

#[tokio::test]
async fn what_is_saved_again_in_one_sitting_is_one_revision_and_a_new_sitting_or_another_door_another() {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Rolling back", "body": "Made." })).await);
    let revised = rig.count_of("topic.revised").await;

    saved(&rig, &page, "Made. Roll", "Made.", "s-one").await;
    saved(&rig, &page, "Made. Roll back", "Made. Roll", "s-one").await;
    let answer = saved(&rig, &page, "Made. Roll back by the tag.", "Made. Roll back", "s-one").await;
    assert_eq!(answer["page"]["data"]["body"], "Made. Roll back by the tag.");
    assert!(answer.get("conflicts").is_none(), "{answer}");
    assert_eq!(
        revisions(&rig, &page).await,
        [(1, "Made.".to_string()), (2, "Made. Roll back by the tag.".to_string())],
        "the topic as it was made stays as it was, and the sitting is one revision"
    );
    assert_eq!(rig.count_of("topic.revised").await, revised + 1, "a revision is said once, as it begins");

    // The page left and opened again is another sitting.
    saved(&rig, &page, "Made. Roll back by the tag. Then check.", "Made. Roll back by the tag.", "s-two")
        .await;
    assert_eq!(revisions(&rig, &page).await.len(), 3);
    // A change by any other door is a revision of its own, and the sitting after it another.
    let (status, changed) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "Rewritten whole." } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    saved(&rig, &page, "Rewritten whole. More.", "Rewritten whole.", "s-two").await;
    let all = revisions(&rig, &page).await;
    assert_eq!(all.len(), 5, "{all:?}");
    assert_eq!(all[4].1, "Rewritten whole. More.");
}

#[tokio::test]
async fn ten_minutes_of_quiet_ends_a_sitting() {
    let clock = ManualClock::new();
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    clock.advance(Duration::from_millis((wall - kernel::Clock::now_ms(&clock)).max(0) as u64));
    let ticking = clock.clone();
    let rig =
        Rig::owned(Rig::with("api-sittings", move |config, _| config.clock = Some(Arc::new(ticking))).await)
            .await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Quiet", "body": "a" })).await);
    saved(&rig, &page, "ab", "a", "s-one").await;
    clock.advance(Duration::from_secs(9 * 60));
    saved(&rig, &page, "abc", "ab", "s-one").await;
    assert_eq!(revisions(&rig, &page).await.len(), 2, "nine minutes after the last save is the same sitting");
    clock.advance(Duration::from_secs(10 * 60 + 1));
    saved(&rig, &page, "abcd", "abc", "s-one").await;
    assert_eq!(
        revisions(&rig, &page).await,
        [(1, "a".to_string()), (2, "abc".to_string()), (3, "abcd".to_string())],
        "more than ten minutes after it is a revision of its own"
    );
}

#[tokio::test]
async fn a_document_changed_elsewhere_meanwhile_is_put_together_and_where_both_changed_a_line_nothing_is_written_till_one_is_chosen()
 {
    let rig = Rig::new().await;
    let began = "One.\n\nTwo.\n\nThree.\n";
    let page = id(&rig.send("/api/pages", json!({ "title": "Together", "body": began })).await);
    // An agent's whole text, saved meanwhile.
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "One.\n\nTwo, said again.\n\nThree.\n" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // The page saves what it typed at the end, from what it began from.
    let answer = saved(&rig, &page, "One.\n\nTwo.\n\nThree.\n\nFour.\n", began, "s-page").await;
    assert_eq!(answer["page"]["data"]["body"], "One.\n\nTwo, said again.\n\nThree.\n\nFour.\n");
    assert!(answer.get("conflicts").is_none(), "{answer}");

    // Both change the same line: nothing is written, and each side of it is handed back to choose between.
    let now = "One.\n\nTwo, said again.\n\nThree.\n\nFour.\n";
    let theirs = "One.\n\nTwo, said again.\n\nThree, by the agent.\n\nFour.\n";
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": theirs } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let mine = "One.\n\nTwo, said again.\n\nThree, by the page.\n\nFour.\n";
    let answer = saved(&rig, &page, mine, now, "s-page").await;
    assert_eq!(answer["page"]["data"]["body"], theirs, "nothing written, both never kept: {answer}");
    assert_eq!(
        answer["conflicts"],
        json!({ "body": {
            "there": theirs,
            "places": [
                { "agreed": "One.\n\nTwo, said again.\n\n" },
                { "mine": "Three, by the page.\n", "was": "Three.\n", "theirs": "Three, by the agent.\n" },
                { "agreed": "\nFour.\n" },
            ],
        } }),
        "{answer}"
    );
    // What was chosen, saved from what is there now, is written as it is.
    let answer = saved(&rig, &page, mine, theirs, "s-page").await;
    assert!(answer.get("conflicts").is_none(), "{answer}");
    assert_eq!(answer["page"]["data"]["body"], mine);
}

#[tokio::test]
async fn two_saves_of_one_sitting_from_one_base_are_its_own_and_another_sittings_or_another_doors_change_is_still_chosen_between()
 {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Typed on", "body": "Line one." })).await);
    // The page typed on while its first save was on its way: the second is sent from the same base, the line changed again.
    saved(&rig, &page, "Line one, and", "Line one.", "s-one").await;
    let answer = saved(&rig, &page, "Line one, and more.", "Line one.", "s-one").await;
    assert!(
        answer.get("conflicts").is_none(),
        "what the sitting saved itself is no change made elsewhere: {answer}"
    );
    assert_eq!(answer["page"]["data"]["body"], "Line one, and more.");

    // Another sitting (another page, or the same person's other window) that changed the same line from that base is asked.
    let answer = saved(&rig, &page, "Line one, or less.", "Line one.", "s-two").await;
    assert_eq!(answer["page"]["data"]["body"], "Line one, and more.", "nothing written: {answer}");
    assert_eq!(answer["conflicts"]["body"]["there"], "Line one, and more.", "{answer}");
    // Which leaves the first sitting's text its own still.
    let answer = saved(&rig, &page, "Line one, and more still.", "Line one.", "s-one").await;
    assert!(answer.get("conflicts").is_none(), "{answer}");

    // A change by any other door (an agent's whole text) is somebody else's, though the sitting saved last.
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "Line one, by the agent." } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let answer =
        saved(&rig, &page, "Line one, and more still, and on.", "Line one, and more still.", "s-one").await;
    assert_eq!(answer["conflicts"]["body"]["there"], "Line one, by the agent.", "{answer}");
    // And a save put together with a change made elsewhere is merged with again, so that the change is not lost.
    let began = "One.\n\nTwo.\n";
    let other = id(&rig.send("/api/pages", json!({ "title": "Put together", "body": began })).await);
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{other}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "One, by the agent.\n\nTwo.\n" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let answer = saved(&rig, &other, "One.\n\nTwo, typed.\n", began, "s-one").await;
    assert_eq!(answer["page"]["data"]["body"], "One, by the agent.\n\nTwo, typed.\n");
    let answer = saved(&rig, &other, "One.\n\nTwo, typed on.\n", "One.\n\nTwo, typed.\n", "s-one").await;
    assert!(answer.get("conflicts").is_none(), "{answer}");
    assert_eq!(
        answer["page"]["data"]["body"], "One, by the agent.\n\nTwo, typed on.\n",
        "the agent's line kept"
    );
}

#[tokio::test]
async fn a_save_saying_a_sitting_or_a_base_it_cannot_is_refused_and_one_that_may_only_read_saves_nothing() {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Refused", "body": "a" })).await);
    for (body, says) in [
        (json!({ "fields": { "body": "b" }, "sitting": "not one!" }), "sitting"),
        (json!({ "fields": { "body": "b" }, "sitting": 3 }), "sitting"),
        (json!({ "fields": { "body": "b" }, "base": { "body": 3 } }), "base"),
        (json!({ "body": "b" }), "fields"),
    ] {
        let (status, answer) =
            rig.call(Method::PATCH, &format!("/api/pages/{page}"), Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
        assert!(answer.to_string().contains(says), "{answer}");
    }
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let reader = made["token"].as_str().unwrap();
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(reader),
            Some(json!({ "fields": { "body": "b" }, "sitting": "s-one" })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert_eq!(revisions(&rig, &page).await.len(), 1);
}
