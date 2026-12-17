//! What a handler that goes by the clock does when nothing new may be
//! begun (`Engine::hold_new_work`, as the daemon drains to stop), and at
//! the start after: a time of day that came is fired then, once, and a
//! poll asks nothing while held.
//!
//! The handlers of `test/timed-by` are armed at midnight; its `at:` is
//! 00:02 UTC and its `poll:` every minute. The clock is moved two minutes
//! and the conductor stopped there, once the handler has come to what it
//! does with the time: kept as fired, or held.

use std::time::Duration;

use serde_json::{Value, json};

use crate::Rig;

/// Whether `handler` said it was held before it would `waits`.
async fn held(rig: &Rig, handler: &str, waits: &str) -> bool {
    let said = rig.events("handler.held").await;
    said.iter().any(|event| event.data["handler"] == handler && event.data["waits"] == waits)
}

/// The rig with `test/timed-by` applied and its handlers armed; the key of
/// its time of day, and when that is next due.
async fn armed() -> (Rig, String, Value) {
    let rig = Rig::on_a_file().await;
    let since = rig.clock.sleep_count();
    let applied = rig.apply("behaviour:test/timed-by@1", json!({})).await;
    let key = format!("{}/struck", applied.instance);
    rig.soon("at, every and poll armed", rig.clock.sleeps_started(since + 3)).await;
    let kept = rig.journal.kv_get(runs::beside::AT, &key).await.unwrap().unwrap();
    let due = json!(kept["last"].as_i64().unwrap() + 120_000);
    (rig, key, due)
}

async fn fired_as_kept(rig: &Rig, key: &str) -> Value {
    rig.journal.kv_get(runs::beside::AT, key).await.unwrap().unwrap()["last"].clone()
}

/// Stops the conductor where it stands and starts another on what it left,
/// once that one has armed its handlers again.
async fn started_again(rig: &mut Rig) {
    let since = rig.clock.sleep_count();
    rig.stopped_there().await;
    rig.soon("the handlers armed again after the start", rig.clock.sleeps_started(since + 3)).await;
}

#[tokio::test]
async fn a_time_of_day_fired_before_a_stop_is_not_fired_again_at_the_start_after() {
    let (mut rig, key, due) = armed().await;
    rig.clock.advance(Duration::from_secs(120));
    rig.soon("the time of day fired and kept as fired", async {
        while rig.shared.count("struck") < 1 || fired_as_kept(&rig, &key).await != due {
            tokio::task::yield_now().await;
        }
    })
    .await;
    started_again(&mut rig).await;
    assert_eq!(rig.shared.count("struck"), 1, "{:?}", rig.shared.calls());
}

#[tokio::test]
async fn a_time_of_day_that_comes_while_new_work_is_held_is_fired_once_at_the_next_start() {
    let (mut rig, key, due) = armed().await;
    rig.engine.hold_new_work();
    rig.clock.advance(Duration::from_secs(120));
    // Come to the time: kept as fired before its run is begun, as a
    // program before this did, or held with nothing kept.
    rig.soon("the time of day come to while held", async {
        while fired_as_kept(&rig, &key).await != due && !held(&rig, "struck", "run").await {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(rig.shared.count("struck"), 0, "nothing is begun while held: {:?}", rig.shared.calls());
    started_again(&mut rig).await;
    rig.soon("the time that came while held fired at the start", async {
        while rig.shared.count("struck") < 1 {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(fired_as_kept(&rig, &key).await, due);
    assert_eq!(rig.shared.count("struck"), 1, "{:?}", rig.shared.calls());
}

#[tokio::test]
async fn a_poll_asks_nothing_while_new_work_is_held() {
    let (rig, _, _) = armed().await;
    let asked = || rig.shared.calls().iter().filter(|call| *call == ":test.echo").count();
    let before = asked();
    rig.engine.hold_new_work();
    rig.clock.advance(Duration::from_secs(120));
    rig.soon("the poll's time come to while held", async {
        while asked() == before && !held(&rig, "moved", "poll").await {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(asked(), before, "its source is asked nothing while held: {:?}", rig.shared.calls());
}
