//! A blueprint's timed wait across the daemon being stopped and started
//! again (card 889): a reminder applied to wait an hour and then tell,
//! the daemon started again ten minutes in, told at once as it came back
//! and not an hour after it was applied. A wait taken up after a start is
//! waited for until the time it was due on the clock, and one whose time
//! came while the daemon was down ends as it is back, once; so is what a
//! blueprint that stands hears at a time of day.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use serde_json::json;

use crate::Rig;

const MINUTE: Duration = Duration::from_secs(60);

/// The reminder as it was written for the owner's factory, telling by an
/// event in place of the inbox: it waits, and tells once its wait is in
/// what it is shown. It reads a decision in its view as done whether it
/// has ended or is still in hand, as a person's own script may.
const REMINDER: &str = r#"
var meta = {
  name: "reminder",
  version: "1",
  description: "Tells something once, after the wait it is given.",
  takes: [
    { name: "after", kind: "text", sentence: "How long to wait before telling, as 3h15m." },
    { name: "says", kind: "text", sentence: "What it tells." },
  ],
  ends: ["told"],
};
function next(view) {
  var about = view.about || {};
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  if (!done.later) return { do: [{ key: "later", do: "wait", with: { for: about.after } }] };
  if (!done.tell) return { do: [{ key: "tell", do: "emit", with: { topic: "reminder.told", says: about.says } }] };
  return { end: "told" };
}
"#;

/// The same at a time of day: it stands, and tells each time the time
/// comes, as `std/pipeline-at` says a row is due.
const AT: &str = r#"
var meta = {
  name: "reminder-at",
  version: "1",
  description: "Tells something at a time of day.",
  takes: [
    { name: "at", kind: "text", sentence: "The time of day with its zone." },
    { name: "says", kind: "text", sentence: "What it tells." },
  ],
  hears: [{ name: "came", at: "${params.at}" }],
  ends: ["done"],
};
function next(view) {
  var about = view.about || {};
  if (!(view.heard || {}).topic) return { end: "done", said: {} };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") {
    return { do: [{ key: "tell", do: "emit", with: { topic: "reminder.told", says: about.says } }] };
  }
  return { end: "done", said: {} };
}
"#;

/// A node on a clock the test moves, with both reminders loaded.
async fn factory(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(label, move |config, _| config.clock = Some(Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/blueprints", json!({ "source": REMINDER, "file": "reminder.js" })).await;
    rig.send("/api/blueprints", json!({ "source": AT, "file": "reminder-at.js" })).await;
    (rig, clock)
}

/// Applies the reminder to wait `after`, and answers its run once its wait
/// says it waits.
async fn reminded(rig: &Rig, after: &str) -> String {
    let params = json!({ "after": after, "says": "Look at the doc." });
    let went =
        rig.send("/api/apply", json!({ "blueprint": "reminder", "key": "later", "params": params })).await;
    rig.count("step.waiting", 1).await;
    went["run"].as_str().unwrap_or_else(|| panic!("{went}")).to_string()
}

/// When each telling was said, on the test's clock.
async fn told(rig: &Rig) -> Vec<i64> {
    let all = journal::EventQuery { topics: "reminder.told".into(), limit: 100, ..Default::default() };
    rig.said(all).await.iter().map(|event| event.ts).collect()
}

/// The run as it ended.
async fn over(rig: &Rig, run: &str) -> runner::RunInfo {
    let engine = rig.node().app.engine.clone();
    crate::soon("the reminder's run to end", engine.wait_run(run)).await.unwrap()
}

/// Stopped and started again, the run's wait is taken up: it says again
/// that it waits, unless its run ended as the daemon came back, which is
/// said as what it came to.
async fn taken_up(rig: &Rig, run: &str) {
    let engine = rig.node().app.engine.clone();
    let ended = tokio::select! {
        over = engine.wait_run(run) => Some(over),
        () = rig.count("step.waiting", 2) => None,
    };
    if let Some(over) = ended {
        let told = told(rig).await;
        panic!("the reminder's run ended as the daemon started again, told at {told:?}: {over:?}");
    }
}

#[tokio::test]
async fn a_wait_for_a_while_is_still_waited_for_after_the_daemon_starts_again() {
    let (mut rig, clock) = factory("api-waitedout-while").await;
    let began = kernel::Clock::now_ms(&clock);
    let run = reminded(&rig, "1h").await;

    clock.advance(MINUTE * 10);
    rig.restart().await;
    taken_up(&rig, &run).await;
    assert!(told(&rig).await.is_empty(), "nothing is told ten minutes into an hour");

    clock.advance(MINUTE * 49);
    assert!(told(&rig).await.is_empty(), "nor a minute before the hour");
    clock.advance(MINUTE);
    let ended = over(&rig, &run).await;
    assert_eq!(ended.status, runner::RunStatus::Ok, "{ended:?}");
    let hour = began + 60 * 60_000;
    assert_eq!(told(&rig).await, [hour], "told once, an hour after it was applied");
}

#[tokio::test]
async fn a_wait_whose_time_came_while_the_daemon_was_down_ends_as_it_is_back_once() {
    let (mut rig, clock) = factory("api-waitedout-passed").await;
    let run = reminded(&rig, "1h").await;

    rig.stop().await;
    clock.advance(MINUTE * 120);
    rig.start().await;
    let back = kernel::Clock::now_ms(&clock);
    let ended = over(&rig, &run).await;
    assert_eq!(ended.status, runner::RunStatus::Ok, "{ended:?}");
    assert_eq!(told(&rig).await, [back], "told once, as the daemon was back");
}

/// 2026-01-01T06:00Z, where the test's clock begins at midnight: 23:00
/// the evening before in Denver.
const ELEVEN_IN_DENVER: i64 = 1_767_225_600_000 + 6 * 60 * 60_000;

/// Applies the reminder at a time of day, which stands.
async fn at_eleven(rig: &Rig) {
    let params = json!({ "at": "23:00 America/Denver", "says": "Look at the doc." });
    rig.send(
        "/api/apply",
        json!({ "blueprint": "reminder-at", "key": "at-eleven", "params": params, "wait": true }),
    )
    .await;
}

/// Stopped and started again: once the started node has begun a sleep on
/// the clock, which its handler waiting for its next time does as it is
/// taken up. Counted from before the stop, since it may sleep before
/// anything here looks.
async fn restarted(rig: &mut Rig, clock: &ManualClock) {
    let before = clock.sleep_count();
    rig.restart().await;
    crate::soon("the factory to wait for its next time", clock.sleeps_started(before + 1)).await;
}

#[tokio::test]
async fn what_stands_to_tell_at_a_time_of_day_tells_then_and_not_as_the_daemon_starts_again() {
    let (mut rig, clock) = factory("api-waitedout-at").await;
    at_eleven(&rig).await;

    // 21:11 in Denver, as the owner's factory was installed again.
    clock.advance(MINUTE * (4 * 60 + 11));
    restarted(&mut rig, &clock).await;
    assert!(told(&rig).await.is_empty(), "nothing is told before eleven");

    clock.advance(MINUTE * 108);
    assert!(told(&rig).await.is_empty(), "nor a minute before it");
    clock.advance(MINUTE);
    rig.count("reminder.told", 1).await;
    assert_eq!(told(&rig).await, [ELEVEN_IN_DENVER], "told once, at eleven");
}

#[tokio::test]
async fn a_time_of_day_that_came_while_the_daemon_was_down_is_told_as_it_is_back_once() {
    let (mut rig, clock) = factory("api-waitedout-atpassed").await;
    at_eleven(&rig).await;

    rig.stop().await;
    clock.advance(MINUTE * 7 * 60);
    rig.start().await;
    let back = kernel::Clock::now_ms(&clock);
    rig.count("reminder.told", 1).await;
    assert_eq!(told(&rig).await, [back], "told once, as the daemon was back");
}
