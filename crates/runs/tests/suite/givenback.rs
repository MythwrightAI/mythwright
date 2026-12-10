//! A handler that hears two journals and gives back what it holds of one
//! to take what the other has (`Inboxes::elsewhere`, `put_back`): what it
//! gave back is not something new there. Taken for new, two events given
//! back by turns were taken by turns with no wait between, and held the one
//! thread of a runtime while those the handler waited for could not run on
//! it (card 1250).

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use journal::Journal;
use kernel::{ManualClock, Source};
use runs::delivery::{Deliveries, Inboxes, Wanted};
use runs::{Hands, Store};
use serde_json::json;

/// Begins what it is handed as a task, and keeps the runner's rows.
#[derive(Clone)]
struct Begins(Store);

impl Hands for Begins {
    fn spawn(&self, work: impl Future<Output = ()> + Send + 'static) {
        tokio::spawn(work);
    }

    fn store(&self) -> &Store {
        &self.0
    }
}

/// Whether `waits` is ready the first time it is asked, with nothing woken.
fn at_once(waits: impl Future<Output = ()>) -> bool {
    let waits = pin!(waits);
    waits.poll(&mut Context::from_waker(Waker::noop())) == Poll::Ready(())
}

#[tokio::test]
async fn what_a_handler_gave_back_of_one_journal_is_nothing_new_there_while_it_holds_another_journals_event()
{
    let factory = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    factory.keeps_projects_in_memory().await.unwrap();
    let shop = factory.own("shop").await.unwrap();
    // Where the suite is played with one journal (`journal::apart`), there is no other journal to give back for.
    if shop.db().is(factory.db()) {
        return;
    }
    let hands = Begins(Store::open(&factory).await.unwrap());
    let deliveries = Deliveries::default();
    let wanted = || Wanted {
        process: "in_1".into(),
        handler: "heard".into(),
        pattern: "thing.said".into(),
        address: Default::default(),
        after: 0,
        labels: Vec::new(),
    };
    let said = Source::actor("user:ada");
    let here = factory.emit("thing.said", said.clone(), json!({ "where": "factory" })).await.unwrap();
    let there = shop.emit("thing.said", said, json!({ "where": "shop" })).await.unwrap();
    let each = [&factory, &shop].map(|journal| deliveries.of(journal).listen(&hands, wanted()));
    let mut inbox = Inboxes::new(&factory, each.into());

    // Given the factory's, it gives it back for the shop's, which it then holds.
    let first = inbox.next().await.unwrap().unwrap();
    assert_eq!(first.seq, here.seq);
    inbox.put_back(first);
    let second = inbox.next().await.unwrap().unwrap();
    assert_eq!(second.seq, there.seq);
    assert_eq!(inbox.last().journal().name(), shop.name());

    // What it gave back of the factory's is waiting there, and is nothing new.
    let fronts: Vec<(String, u64)> =
        inbox.fronts().into_iter().map(|(journal, seq)| (journal.name().to_string(), seq)).collect();
    assert_eq!(fronts, [(factory.name().to_string(), here.seq)]);
    assert!(!at_once(inbox.elsewhere()), "what it gave back was taken for something new");
    // Nor is what is said after it there, which comes after it.
    factory.emit("thing.said", Source::actor("user:ada"), json!({ "where": "factory" })).await.unwrap();
    assert!(!at_once(inbox.elsewhere()), "what came after what it gave back was taken for something new");
    // A journal made is.
    factory.own("yard").await.unwrap();
    assert!(at_once(inbox.elsewhere()), "a journal made is something new");
}
