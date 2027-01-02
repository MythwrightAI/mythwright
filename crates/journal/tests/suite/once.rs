//! What is said once for something that may come again (`Journal::emit_once`)
//! is known again whichever journal kept it: whose it is may change between
//! its two sendings, and with that where it would be kept.

use std::sync::Arc;
use std::time::Duration;

use journal::{Journal, Once, Taken};
use kernel::{ManualClock, Source};
use serde_json::{Value, json};

/// Says `shop.paid` for the one delivery there is, carrying `data`.
async fn sent(factory: &Journal, data: &Value) -> Taken {
    let once = Once { of: "caller:pay".into(), what: "ab12".into(), until: factory.now_ms() + 60_000 };
    factory.emit_once("shop.paid", Source::actor("caller:pay"), data.clone(), once).await.unwrap()
}

#[tokio::test]
async fn what_was_taken_is_known_again_whichever_project_it_is_said_to_be_of_the_second_time() {
    let of = [json!({}), json!({ "project": "shop" }), json!({ "project": "yard" })];
    for first in &of {
        let clock = ManualClock::new();
        let factory = Journal::memory(Arc::new(clock.clone())).await.unwrap();
        factory.keeps_projects_in_memory().await.unwrap();
        for project in ["shop", "yard"] {
            factory.own(project).await.unwrap();
        }
        let taken = sent(&factory, first).await;
        assert!(!taken.again, "{first}");
        for then in &of {
            let again = sent(&factory, then).await;
            assert_eq!(again, Taken { seq: taken.seq, again: true }, "{first}, and then {then}");
        }
    }
}

#[tokio::test]
async fn what_was_taken_is_let_go_of_past_its_moment_as_the_next_is_taken() {
    let clock = ManualClock::new();
    let factory = Journal::memory(Arc::new(clock.clone())).await.unwrap();
    let first = sent(&factory, &json!({})).await;
    clock.advance(Duration::from_secs(61));
    let next = sent(&factory, &json!({})).await;
    assert!(!next.again && next.seq > first.seq, "{next:?}");
}
