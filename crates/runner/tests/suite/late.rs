//! A question of whether a process hears something, held between its
//! look-up of what the applier opens and what is said for it.
//!
//! The order is forced, and nothing in the program is there for it: the
//! journal asks what answers who opens what, which the test says itself
//! ([`begun`]), and there the answer is taken and kept back until the test
//! lets it go. It waits on a thread of its own, so nothing else is held.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, mpsc};

use kernel::{Event, Opens, Source};
use serde_json::json;

use crate::Rig;
use crate::spared::begun;

/// Says that an answer was taken, and is waited for.
type Hold = (tokio::sync::oneshot::Sender<()>, mpsc::Receiver<()>);

thread_local! {
    /// What holds the first look-up made on this thread.
    static HELD: RefCell<Option<Hold>> = const { RefCell::new(None) };
}

/// Asked with the answer in hand: waits, where this look-up is one to be
/// held. A look-up after it on the same thread goes on.
pub(crate) fn held() {
    if let Some((taken, go)) = HELD.take() {
        taken.send(()).ok();
        // Let go of, or the test is over.
        go.recv().ok();
    }
}

/// A question that has looked up what the applier opens, and no more.
struct Late {
    go: mpsc::Sender<()>,
    asked: tokio::task::JoinHandle<bool>,
}

impl Late {
    async fn asks(rig: &Rig, id: &str, event: &Arc<Event>) -> Late {
        let (taken, reached) = tokio::sync::oneshot::channel();
        let (go, waits) = mpsc::channel();
        let (engine, id, event) = (rig.engine.clone(), id.to_string(), event.clone());
        let runtime = tokio::runtime::Handle::current();
        let asked = tokio::task::spawn_blocking(move || {
            HELD.set(Some((taken, waits)));
            runtime.block_on(engine.hears(&crate::user(), &id, &event))
        });
        rig.soon("the look-up to be held", reached).await.unwrap();
        Late { go, asked }
    }

    /// Lets it go, and gives whether the event is heard once that is said.
    async fn goes_on(self, rig: &Rig) -> bool {
        self.go.send(()).unwrap();
        rig.soon("the late question to be answered", self.asked).await.unwrap()
    }
}

/// Something said of the project `a`. No handler listens for it, so the
/// only ones to ask whether it is heard are the tests here.
async fn said(rig: &Rig) -> Arc<Event> {
    rig.journal
        .emit("memory.holding.said", Source::actor("user:ada"), json!({ "project": "a" }))
        .await
        .unwrap()
}

/// How often `id` was said to have gone quiet, with whatever was on its
/// way to be said by now written first.
async fn times(rig: &Rig, id: &str) -> usize {
    for _ in 0..5 {
        said(rig).await;
    }
    let quiet = rig.events("instance.unopened").await;
    quiet.iter().filter(|event| event.data["instance"] == id).count()
}

/// Asks whether `id` hears something of its project, which it does not,
/// and waits until that is said.
async fn goes_quiet(rig: &Rig, id: &str) {
    let event = said(rig).await;
    let mark = rig.mark();
    assert!(!rig.engine.hears(&crate::user(), id, &event).await);
    rig.event("instance.unopened", |event| event.seq > mark && event.data["instance"] == id).await;
}

/// One said to have gone quiet, then opened again and heard from, and a
/// question that looked before it was opened let go only after that.
async fn opened_before_the_late_word() -> (Rig, String, Arc<Mutex<Opens>>) {
    let (rig, id, current) = begun("test/holding").await;
    *current.lock().unwrap() = Opens::nothing();
    goes_quiet(&rig, &id).await;
    let event = said(&rig).await;
    let late = Late::asks(&rig, &id, &event).await;
    *current.lock().unwrap() = Opens::project("a");
    assert!(rig.engine.hears(&crate::user(), &id, &event).await);
    assert!(!late.goes_on(&rig).await, "said while its applier did not open the project");
    (rig, id, current)
}

#[tokio::test]
async fn a_question_that_looked_before_the_project_was_opened_again_says_nothing_of_the_time_that_is_over() {
    let (rig, id, _) = opened_before_the_late_word().await;
    assert_eq!(times(&rig, &id).await, 1, "once for the one time it was quiet");
}

/// A mark that the late question left would have the next time go unsaid.
#[tokio::test]
async fn a_process_closed_again_after_a_late_question_with_nothing_heard_between_says_so() {
    let (rig, id, current) = opened_before_the_late_word().await;
    // Whatever the late question had to say is written before the next.
    times(&rig, &id).await;
    *current.lock().unwrap() = Opens::nothing();
    goes_quiet(&rig, &id).await;
}

#[tokio::test]
async fn a_question_that_looked_before_the_project_was_closed_does_not_have_that_time_said_twice() {
    let (rig, id, current) = begun("test/holding").await;
    let event = said(&rig).await;
    let late = Late::asks(&rig, &id, &event).await;
    *current.lock().unwrap() = Opens::nothing();
    goes_quiet(&rig, &id).await;
    late.goes_on(&rig).await;
    assert!(!rig.engine.hears(&crate::user(), &id, &event).await);
    assert_eq!(times(&rig, &id).await, 1, "once for the one time it was quiet");
}
