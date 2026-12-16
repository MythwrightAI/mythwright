//! A signed delivery that was taken is known again for as long as its signature is good (card 1555): after the daemon
//! is started again, gone as the event was written, its caller described again or however many came after it; and is
//! let go of once it is not. How a delivery is checked is `outside.rs`'s.

use std::sync::Arc;
use std::time::Duration;

use hmac::{Hmac, KeyInit, Mac};
use kernel::{Clock, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use sha2::Sha256;

use crate::Rig;

const SIGNING: &str = "s3cr3t-with-a-time";
const BODY: &[u8] = br#"{"order":"o-40"}"#;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Seconds since 1970, as a service says when it signed.
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

/// The header a service signs `body` with at `at`: `t=<at>,v1=<hmac of "<at>.<body>">`.
fn signed(body: &[u8], at: u64, secret: &str) -> String {
    let mut signing = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    signing.update(&[at.to_string().as_bytes(), b".", body].concat());
    format!("t={at},v1={}", hex(&signing.finalize().into_bytes()))
}

/// The same of `BODY`.
fn header(at: u64, secret: &str) -> String {
    signed(BODY, at, secret)
}

/// A call with `BODY` as a service makes it: no key, no session.
async fn called(rig: &Rig, path: &str, signed: &str) -> (StatusCode, Value) {
    sent(rig, path, signed, BODY).await
}

async fn sent(rig: &Rig, path: &str, signed: &str, body: &[u8]) -> (StatusCode, Value) {
    let request = crate::client().post(format!("{}{path}", rig.url)).body(body.to_vec());
    let response = request.header("Pay-Signature", signed).send().await.unwrap();
    let status = response.status();
    let text = response.text().await.unwrap();
    (status, serde_json::from_str(&text).unwrap_or(Value::String(text)))
}

fn described(topic: &str, within: Option<&str>) -> Value {
    let mut said = json!({
        "topic": topic, "secret": "pay-signing", "header": "Pay-Signature",
        "prefix": "v1=", "time_prefix": "t=", "signed": "{time}.{body}",
    });
    if let Some(within) = within {
        said["within"] = json!(within);
    }
    said
}

async fn caller(rig: &Rig, name: &str, described: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("/api/callers/{name}"), Some(&rig.token), Some(described)).await
}

async fn secret(rig: &Rig, name: &str, value: &str) {
    let said = Some(json!({ "value": value }));
    let (status, set) = rig.call(Method::PUT, &format!("/api/secrets/{name}"), Some(&rig.token), said).await;
    assert_eq!(status, StatusCode::OK, "{set}");
}

/// `rig` with the secret `pay-signing` and a caller `payments` that says `shop.paid`.
async fn with_payments(rig: Rig) -> Rig {
    secret(&rig, "pay-signing", SIGNING).await;
    let (status, made) = caller(&rig, "payments", described("shop.paid", None)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    rig
}

async fn rig() -> Rig {
    with_payments(Rig::new().await).await
}

/// The same on a clock the test moves.
async fn clocked(name: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(name, move |config, _| config.clock = Some(Arc::new(moved))).await;
    (with_payments(Rig::owned(rig).await).await, clock)
}

fn seconds(clock: &ManualClock) -> u64 {
    (clock.now_ms() / 1000) as u64
}

/// How many deliveries the factory's journals remember.
async fn remembered(rig: &Rig) -> i64 {
    let mut all = 0;
    for db in rig.node().app.journal.dbs() {
        all += db
            .call(|db| db.query_row("SELECT count(*) FROM taken_once", [], |row| row.get::<_, i64>(0)))
            .await
            .unwrap();
    }
    all
}

/// A first delivery, taken: its event's number, which is a number, and `topic` said once since `before`.
async fn taken(rig: &Rig, topic: &str, signed: &str, said_before: usize) -> u64 {
    let (status, first) = called(rig, "/in/payments", signed).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert!(first["again"].is_null(), "a first delivery is no second one: {first}");
    let seq = first["seq"]
        .as_u64()
        .unwrap_or_else(|| panic!("a delivery taken is answered its event's number: {first}"));
    assert_eq!(rig.count_of(topic).await, said_before + 1, "the delivery was said once");
    seq
}

/// Holds that `signed`, sent again, is answered as the delivery already taken as `seq`, and said no second time.
async fn known_again(rig: &Rig, topic: &str, signed: &str, seq: u64, said: usize, when: &str) {
    let (status, after) = called(rig, "/in/payments", signed).await;
    assert_eq!(
        rig.count_of(topic).await,
        said,
        "{when}, the same signed delivery was said a second time: {after}"
    );
    assert_eq!(status, StatusCode::OK, "{when}, it is answered as it was, not refused: {after}");
    assert_eq!((&after["again"], after["seq"].as_u64()), (&json!(true), Some(seq)), "{when}: {after}");
}

/// Deliver, stop, start, deliver the same; one event, and `again: true`.
#[tokio::test]
async fn a_signed_delivery_taken_before_the_daemon_was_started_again_is_known_again_after_it() {
    let mut rig = rig().await;
    let signed = header(now(), SIGNING);
    let seq = taken(&rig, "shop.paid", &signed, 0).await;
    known_again(&rig, "shop.paid", &signed, seq, 1, "at once").await;
    rig.restart().await;
    known_again(&rig, "shop.paid", &signed, seq, 1, "after a restart").await;
}

/// The same with the daemon gone in the moment the delivery's event is written, so that nothing written after it and
/// nothing a stop would put away is there: what was taken is in the write that says the event, or it is not kept.
#[tokio::test]
async fn a_signed_delivery_is_known_again_where_the_daemon_went_as_its_event_was_written() {
    let mut rig = rig().await;
    let signed = header(now(), SIGNING);
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "shop.paid");
    // Its own event is the place, so the call is raced against the shut: what answers it may never come.
    let place = "as the delivery's event is written";
    tokio::select! {
        _ = called(&rig, "/in/payments", &signed) => rig.shut(place).await,
        () = rig.shut(place) => {}
    }
    rig.stop().await;
    rig.start().await;
    let kept = journal::EventQuery { topics: "shop.paid".into(), ..Default::default() };
    let said = rig.node().app.journal.read(kept).await.unwrap().remove(0);
    assert_eq!(rig.count_of("shop.paid").await, 1, "the event written as the daemon went is kept");
    known_again(&rig, "shop.paid", &signed, said.seq, 1, "after the daemon went as its event was written")
        .await;
}

/// The commit that says a delivery's event refused once, the journal open after (as `refused.rs` of the runner's
/// suite refuses one): the delivery is answered as not taken, neither its event nor any memory of it is
/// there, and the same delivery sent again is taken as a first one, said once, and known from then on. What was
/// taken and its event are there together or not at all.
#[tokio::test]
async fn a_delivery_whose_commit_was_refused_is_not_remembered_and_is_taken_whole_when_sent_again() {
    let rig = rig().await;
    let refused = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = refused.clone();
    rig.node()
        .app
        .journal
        .db()
        .call_apart(move |db| {
            db.execute_batch(
                "CREATE TEMP TABLE marker(n INTEGER);
                 CREATE TEMP TRIGGER paid AFTER INSERT ON events WHEN NEW.topic = 'shop.paid'
                   BEGIN INSERT INTO marker VALUES (1); END;",
            )?;
            let pending = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let marked = pending.clone();
            db.update_hook(Some(move |_, _: &str, table: &str, _| {
                if table == "marker" {
                    marked.store(true, std::sync::atomic::Ordering::SeqCst);
                }
            }))?;
            // The first commit that says `shop.paid` is refused; every one after is kept.
            db.commit_hook(Some(move || {
                let paid = pending.swap(false, std::sync::atomic::Ordering::SeqCst);
                paid && counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
            }))
        })
        .await
        .unwrap();
    let signed = header(now(), SIGNING);
    let (status, lost) = called(&rig, "/in/payments", &signed).await;
    assert_eq!(refused.load(std::sync::atomic::Ordering::SeqCst), 1, "the commit that says it was refused");
    assert!(!status.is_success(), "a delivery that was not kept is not answered as taken: {lost}");
    assert_eq!(rig.count_of("shop.paid").await, 0, "nothing of it was said");
    // Sent again, as a service that was not answered well sends again: a first delivery, whole.
    let seq = taken(&rig, "shop.paid", &signed, 0).await;
    known_again(&rig, "shop.paid", &signed, seq, 1, "after it was taken at the second sending").await;
}

/// The same forgetting with no restart: the owner says the caller's description again, unchanged.
#[tokio::test]
async fn a_callers_description_said_again_as_it_is_does_not_forget_what_was_taken() {
    let rig = rig().await;
    let signed = header(now(), SIGNING);
    let seq = taken(&rig, "shop.paid", &signed, 0).await;
    let (status, set) = caller(&rig, "payments", described("shop.paid", None)).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    known_again(&rig, "shop.paid", &signed, seq, 1, "after its caller was said again unchanged").await;
}

/// The time what was taken is kept for, on a clock the test moves: until its signature stops being good, which is
/// `within` after the time it says it was signed at, and not `within` after it was taken. One stamped four minutes
/// ahead is still good eight minutes after it was taken, and is known again then, a restart between.
#[tokio::test]
async fn what_was_taken_is_kept_until_its_signature_stops_being_good_and_not_only_within_of_when_it_came() {
    let (mut rig, clock) = clocked("called-again-clock").await;
    let ahead = seconds(&clock) + 240;
    let signed = header(ahead, SIGNING);
    let seq = taken(&rig, "shop.paid", &signed, 0).await;
    rig.restart().await;
    clock.advance(Duration::from_secs(8 * 60));
    known_again(&rig, "shop.paid", &signed, seq, 1, "eight minutes on, a minute before it stops being good")
        .await;
    // Past its time it is refused as too old, whatever is kept of it: nothing kept is what holds it then.
    clock.advance(Duration::from_secs(2 * 60));
    let (status, late) = called(&rig, "/in/payments", &signed).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{late}");
    assert_eq!(rig.count_of("shop.paid").await, 1);
}

/// Past its moment it is let go of, as the next delivery is taken and by the round that tidies the journals each
/// hour, so nothing is kept for good.
#[tokio::test]
async fn what_was_taken_is_gone_once_its_signature_is_no_longer_good() {
    let (rig, clock) = clocked("called-again-gone").await;
    taken(&rig, "shop.paid", &header(seconds(&clock), SIGNING), 0).await;
    taken(&rig, "shop.paid", &header(seconds(&clock) + 240, SIGNING), 1).await;
    assert_eq!(remembered(&rig).await, 2);
    clock.advance(Duration::from_secs(6 * 60));
    taken(&rig, "shop.paid", &header(seconds(&clock), SIGNING), 2).await;
    assert_eq!(remembered(&rig).await, 2, "the first is past, and the second is not");
    // With no other delivery.
    let mut left = remembered(&rig).await;
    for _ in 0..1_000 {
        clock.advance(Duration::from_secs(60));
        tokio::task::yield_now().await;
        left = remembered(&rig).await;
        if left == 0 {
            break;
        }
    }
    assert_eq!(left, 0);
}

/// What is said of a project is kept in the project's journal, and what was taken with it there.
#[tokio::test]
async fn a_signed_delivery_about_a_project_is_known_again_after_the_daemon_was_started_again() {
    let mut rig = rig().await;
    let (status, made) = rig.post("/api/projects", json!({ "name": "shop" })).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let body = br#"{"order":"o-41","project":"shop"}"#;
    let signed = signed(body, now(), SIGNING);
    let (status, first) = sent(&rig, "/in/payments", &signed, body).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    rig.restart().await;
    let (status, after) = sent(&rig, "/in/payments", &signed, body).await;
    assert_eq!(
        (status, &after["again"], &after["seq"]),
        (StatusCode::OK, &json!(true), &first["seq"]),
        "{after}"
    );
    assert_eq!(rig.count_of("shop.paid").await, 1);
}

/// Made good for longer, a signature that had stopped being good is not good again: nothing remembers that it was taken.
#[tokio::test]
async fn a_delivery_too_old_before_its_caller_was_told_to_take_older_ones_stays_so() {
    let (rig, clock) = clocked("called-again-longer").await;
    let signed = header(seconds(&clock), SIGNING);
    taken(&rig, "shop.paid", &signed, 0).await;
    clock.advance(Duration::from_secs(10 * 60));
    taken(&rig, "shop.paid", &header(seconds(&clock), SIGNING), 1).await;
    let (status, set) = caller(&rig, "payments", described("shop.paid", Some("1h"))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let (status, refused) = called(&rig, "/in/payments", &signed).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{refused}");
    // One that was good then is, for as long as is said now.
    let later = header(seconds(&clock) - 60, SIGNING);
    clock.advance(Duration::from_secs(30 * 60));
    taken(&rig, "shop.paid", &later, 2).await;
}

#[tokio::test]
async fn a_signature_is_good_for_a_day_at_most() {
    let rig = rig().await;
    let (status, refused) = caller(&rig, "payments", described("shop.paid", Some("25h"))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let why = refused["error"]["message"].as_str().unwrap();
    assert!(why.contains("a day at most"), "{why}");
    let (status, made) = caller(&rig, "payments", described("shop.paid", Some("1d"))).await;
    assert_eq!(status, StatusCode::OK, "{made}");
}

/// A signature covers what was sent and not whom it was sent to, so two callers checked with one secret would take each
/// other's deliveries: the second is refused as it is described, whichever name the secret has.
#[tokio::test]
async fn a_caller_checked_with_the_secret_of_another_is_refused_and_told_which() {
    let rig = rig().await;
    secret(&rig, "the-same", SIGNING).await;
    secret(&rig, "its-own", "another s3cr3t").await;
    let with = |secret: &str| {
        let mut described = described("shop.refunded", None);
        described["secret"] = json!(secret);
        described
    };
    for shared in ["pay-signing", "the-same"] {
        let (status, refused) = caller(&rig, "refunds", with(shared)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{refused}");
        let why = refused["error"]["message"].as_str().unwrap();
        assert!(
            why.contains("caller `payments` is checked with the same secret") && !why.contains(SIGNING),
            "{why}"
        );
    }
    let (status, made) = caller(&rig, "refunds", with("its-own")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // Each takes what is signed for it, and not the other's.
    let signed = header(now(), SIGNING);
    taken(&rig, "shop.paid", &signed, 0).await;
    let (status, refused) = called(&rig, "/in/refunds", &signed).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{refused}");
    assert_eq!(rig.count_of("shop.refunded").await, 0);
}

/// However many were taken after it, one that is still good is known.
#[tokio::test]
async fn a_delivery_is_known_again_after_ten_thousand_others_were_taken() {
    let rig = rig().await;
    let signed = header(now(), SIGNING);
    let seq = taken(&rig, "shop.paid", &signed, 0).await;
    let others = "WITH RECURSIVE nth(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM nth WHERE n < 10001)
        INSERT INTO taken_once (of, what, until, seq)
        SELECT 'caller:payments', 'another-' || n, (SELECT max(until) FROM taken_once), n FROM nth";
    rig.node().app.journal.db().call(move |db| db.execute(others, [])).await.unwrap();
    taken(&rig, "shop.paid", &header(now() + 1, SIGNING), 1).await;
    known_again(&rig, "shop.paid", &signed, seq, 2, "after 10,000 others were taken").await;
}
