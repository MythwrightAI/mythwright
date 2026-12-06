//! How often a form may be sent (card 926, F4): counted, and kept, in the write of the row a send adds, so two sends
//! at once are never both let past a limit of one; past it, 429 with the limit's sentence and when the next is
//! taken, said only to somebody the form lets in.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::forms::{let_in, missed, rows, salaries_form, send, shop, talk};
use crate::kept::person;

const DAY: Duration = Duration::from_secs(24 * 3600);

async fn clocked(name: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(name, |config, _| config.clock = Some(Arc::new(moved))).await;
    (Rig::owned(rig).await, clock)
}

/// Says the form `Talk` of `leads` may be sent `count` times over `per`, by each person or by everybody together.
async fn limit(rig: &Rig, count: u32, per: &str, each: bool) {
    let form = json!({
        "title": "Talk to us",
        "questions": [
            { "field": "name", "ask": "Your name", "required": true },
            { "field": "email", "ask": "Where we write back" },
            { "field": "budget" }
        ],
        "thanks": "Thank you.",
        "limit": { "count": count, "per": per, "each": each },
    });
    let body = json!({ "name": "Talk", "kind": "form", "form": form });
    let (status, said) =
        rig.call(Method::POST, "/api/collections/shop/leads/views", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// That a send was refused for its limit, with `words` in its sentence: what it said.
fn limited((status, said): (StatusCode, Value), words: &str) -> Value {
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{said}");
    assert_eq!(said["error"]["kind"], "limited", "{said}");
    assert!(said["error"]["message"].as_str().unwrap().contains(words), "{said}");
    said
}

#[tokio::test]
async fn three_sends_a_day_each_are_taken_the_fourth_is_refused_with_when_and_taken_once_the_day_has_gone_by()
{
    let (rig, clock) = clocked("api-formlimit-day").await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let (theo, mira) = (person(&rig, "Theo").await, person(&rig, "Mira").await);
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    limit(&rig, 3, "day", true).await;
    let mut first = None;
    for left in [2, 1, 0] {
        let (status, sent) = send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await;
        assert_eq!((status, &sent["left"]), (StatusCode::OK, &json!(left)), "{sent}");
        first.get_or_insert(sent["at"].as_i64().unwrap());
        clock.advance(Duration::from_secs(60));
    }
    let said = limited(send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await, "3 a day");
    // When the next is taken is a moment, a day after the first of the three: the reader's time says it.
    assert_eq!(said["error"]["next_at"].as_i64(), Some(first.unwrap() + DAY.as_millis() as i64), "{said}");
    assert_eq!(rows(&rig, "leads").await.len(), 3, "nothing written by the fourth");
    // Each person's: another's are their own.
    let (status, sent) = send(&rig, &mira.token, "leads", &id, json!({ "name": "Bo" })).await;
    assert_eq!((status, &sent["left"]), (StatusCode::OK, &json!(2)), "{sent}");
    // A day after the first, one more is taken.
    clock.advance(DAY);
    let (status, sent) = send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
}

#[tokio::test]
async fn a_limit_of_the_whole_form_counts_everybody_and_tells_nobody_how_many_others_sent() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let (theo, mira) = (person(&rig, "Theo").await, person(&rig, "Mira").await);
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    limit(&rig, 2, "ever", false).await;
    for who in [&theo, &mira] {
        let (status, sent) = send(&rig, &who.token, "leads", &id, json!({ "name": "Ada" })).await;
        assert_eq!(status, StatusCode::OK, "{sent}");
        assert!(sent.get("left").is_none(), "nothing of how many others sent: {sent}");
    }
    let said =
        limited(send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await, "takes no more");
    assert_eq!(said["error"]["next_at"], Value::Null, "{said}");
    // Whoever may change the table is held to it through the form too; they add a row without it.
    limited(send(&rig, &rig.token, "leads", &id, json!({ "name": "Owner" })).await, "takes no more");
    rig.send("/api/collections/shop/leads/records", json!({ "fields": { "name": "Owner" } })).await;
    assert_eq!(rows(&rig, "leads").await.len(), 3);
}

#[tokio::test]
async fn two_sends_at_once_past_a_limit_of_one_add_one_row() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    limit(&rig, 1, "ever", true).await;
    let both = futures_util::future::join_all(
        (0..6).map(|nth| send(&rig, &theo.token, "leads", &id, json!({ "name": format!("Ada {nth}") }))),
    )
    .await;
    let taken = both.iter().filter(|(status, _)| *status == StatusCode::OK).count();
    let refused = both.iter().filter(|(status, _)| *status == StatusCode::TOO_MANY_REQUESTS).count();
    assert_eq!((taken, refused), (1, 5), "{both:?}");
    assert_eq!(rows(&rig, "leads").await.len(), 1);
}

#[tokio::test]
async fn a_send_is_counted_though_its_row_is_taken_away_and_a_limit_said_later_counts_sends_made_before() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    // Sent twice with no limit: each send is kept all the same.
    for _ in 0..2 {
        let (status, sent) = send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await;
        assert_eq!(status, StatusCode::OK, "{sent}");
        assert!(sent.get("left").is_none(), "{sent}");
    }
    let read = rig.read("/api/collections/shop/leads/records").await;
    for row in read["records"].as_array().unwrap() {
        let path = format!("/api/records/{}", row["id"].as_str().unwrap());
        let (status, said) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    limit(&rig, 2, "week", true).await;
    limited(send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await, "2 a week");
}

#[tokio::test]
async fn the_limits_sentence_is_said_only_to_somebody_the_form_lets_in_whose_answers_were_taken() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = salaries_form(&rig).await;
    let (theo, mira) = (person(&rig, "Theo").await, person(&rig, "Mira").await);
    let_in(&rig, &rig.token, "salaries", &id, &[&theo.actor]).await;
    let form = json!({
        "questions": [{ "field": "name", "required": true }, { "field": "figure" }],
        "limit": { "count": 1, "per": "ever", "each": false },
    });
    rig.send("/api/collections/shop/salaries/views", json!({ "name": "Ask", "kind": "form", "form": form }))
        .await;
    let (status, _) = send(&rig, &theo.token, "salaries", &id, json!({ "name": "Ada" })).await;
    assert_eq!(status, StatusCode::OK);
    // Somebody it does not let in is told the one sentence of a miss, over the limit or not; answers it would refuse
    // are refused as such, before the limit is asked.
    missed(send(&rig, &mira.token, "salaries", &id, json!({ "name": "Bo" })).await);
    let (status, said) =
        send(&rig, &theo.token, "salaries", &id, json!({ "name": "Bo", "approved": true })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    limited(send(&rig, &theo.token, "salaries", &id, json!({ "name": "Bo" })).await, "takes no more");
}

#[tokio::test]
async fn several_sessions_of_one_person_count_as_one_person() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    limit(&rig, 1, "day", true).await;
    // Theo signed in again, as in another browser: another session, the same person.
    let body = json!({ "email": "theo@example.com", "password": "correct horse" });
    let (status, signed) = rig.call(Method::POST, "/api/auth/login", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{signed}");
    let other = signed["token"].as_str().unwrap().to_string();
    assert_ne!(other, theo.token);
    let (status, sent) = send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    limited(send(&rig, &other, "leads", &id, json!({ "name": "Ada" })).await, "1 a day");
}

#[tokio::test]
async fn a_send_says_the_moment_it_is_counted_at() {
    let (rig, clock) = clocked("api-formlimit-at").await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    limit(&rig, 1, "hour", true).await;
    let (_, sent) = send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada" })).await;
    let at = sent["at"].as_i64().unwrap();
    clock.advance(Duration::from_secs(600));
    let said = limited(send(&rig, &theo.token, "leads", &id, json!({ "name": "Bo" })).await, "1 an hour");
    // The next is taken an hour after the moment the first said it was sent.
    assert_eq!(said["error"]["next_at"].as_i64(), Some(at + 3_600_000), "{said}");
}
