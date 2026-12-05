//! A place taken out of the journal (card 947, J1): its mark, `taken`,
//! raised only by the three deletes to the highest event each takes out,
//! and looked at as a follower begins and after every page it reads back,
//! so that a follower whose place lost events is told `Behind::Taken`,
//! once for each taking, however many pages it reads under it.

use std::sync::Arc;
use std::time::Duration;

use journal::{Behind, Db, Follow, Journal};
use kernel::{Clock, ManualClock, Source};
use serde_json::json;

use crate::{journal, scratch};

/// What a follower is handed until it has nothing more: each event's number, or the cause it was told it is behind.
async fn drain(follow: &mut Follow, until: u64) -> Vec<Result<u64, Behind>> {
    let mut said = Vec::new();
    loop {
        let next = tokio::time::timeout(Duration::from_secs(5), follow.next_or_why()).await.unwrap().unwrap();
        let done = matches!(&next, Ok(event) if event.seq >= until);
        said.push(next.map(|event| event.seq));
        if done {
            return said;
        }
    }
}

fn told(said: &[Result<u64, Behind>]) -> usize {
    said.iter().filter(|one| **one == Err(Behind::Taken)).count()
}

/// So many events on `topic`, each with its own `n` as a text, and the number of the last.
async fn said(journal: &Journal, topic: &str, many: usize) -> u64 {
    let mut last = 0;
    for n in 0..many {
        last = journal.emit(topic, Source::default(), json!({ "n": n.to_string() })).await.unwrap().seq;
    }
    last
}

#[tokio::test]
async fn a_follower_at_a_place_that_was_pruned_is_told_it_was_taken_and_then_reads_what_is_kept() {
    let (journal, clock) = journal().await;
    said(&journal, "old", 10).await;
    clock.advance(Duration::from_secs(3600));
    let new = said(&journal, "new", 1).await;
    assert_eq!(journal.taken(), 0, "nothing taken yet");
    let mut quiet = journal.follow(0, "");
    assert_eq!(
        quiet.next_or_why().await.unwrap().map(|event| event.seq),
        Ok(1),
        "nothing taken: nothing told"
    );
    journal.prune_events(journal.now_ms() - 60_000, 1).await.unwrap();
    assert_eq!(journal.taken(), 10);
    let mut follow = journal.follow(2, "");
    assert_eq!(drain(&mut follow, new).await, [Err(Behind::Taken), Ok(new)]);
    // One whose place is at or above what was taken is told nothing.
    let mut after = journal.follow(10, "");
    assert_eq!(drain(&mut after, new).await, [Ok(new)]);
}

#[tokio::test]
async fn the_mark_is_the_highest_event_a_prune_takes_and_a_place_in_a_range_pruned_above_a_kept_event_is_told()
 {
    let (journal, clock) = journal().await;
    said(&journal, "old", 1200).await;
    // Ten of them, early on, were said while the clock was a year ahead, and stay.
    let ahead = journal.now_ms() + 365 * 24 * 3600 * 1000;
    journal
        .db()
        .call(move |connection| {
            connection.execute("UPDATE events SET ts = ?1 WHERE seq BETWEEN 21 AND 30", [ahead])
        })
        .await
        .unwrap();
    clock.advance(Duration::from_secs(3600));
    let new = said(&journal, "new", 1).await;
    assert_eq!(journal.prune_events(journal.now_ms() - 60_000, 1).await.unwrap(), 1190);
    assert_eq!(journal.taken(), 1200, "the highest event taken, not the last place looked at");
    // At 25, between the kept ten: what was after them, to 1200, went.
    let mut follow = journal.follow(25, "");
    let said = drain(&mut follow, new).await;
    assert_eq!(said, [Err(Behind::Taken), Ok(26), Ok(27), Ok(28), Ok(29), Ok(30), Ok(new)]);
}

#[tokio::test]
async fn a_follower_past_a_hole_that_was_forgotten_or_let_go_of_is_told_it_was_taken() {
    let (journal, clock) = journal().await;
    let first = said(&journal, "kept", 1).await;
    let gone = journal.emit("said.in", Source::default(), json!({ "channel": "away" })).await.unwrap().seq;
    let after = said(&journal, "kept", 1).await;
    assert_eq!(journal.forget_events("said.in", "channel", "away").await.unwrap(), 1);
    assert_eq!(journal.taken(), gone);
    let mut follow = journal.follow(first, "");
    assert_eq!(drain(&mut follow, after).await, [Err(Behind::Taken), Ok(after)]);

    // And past what letting go took from the middle.
    let step = said(&journal, "step.started", 3).await;
    clock.advance(Duration::from_secs(2 * 24 * 3600));
    let newest = said(&journal, "kept", 1).await;
    let before = journal.now_ms() - 24 * 3600 * 1000;
    assert_eq!(journal.let_go_of(&["step.started"], before, None, &[]).await.unwrap(), 3);
    assert_eq!(journal.taken(), step);
    let mut follow = journal.follow(after, "");
    assert_eq!(drain(&mut follow, newest).await, [Err(Behind::Taken), Ok(newest)]);
}

#[tokio::test]
async fn a_follower_handed_one_page_of_a_backlog_is_told_of_a_taking_above_its_place_on_its_next_page() {
    let (journal, _) = journal().await;
    let last = said(&journal, "many", 1200).await;
    let mut follow = journal.follow(0, "");
    assert_eq!(follow.next_or_why().await.unwrap().map(|event| event.seq), Ok(1), "a page of 500 is read");
    // Taken above where it has read to, while it hands over the page it has.
    assert_eq!(journal.forget_events("many", "n", "799").await.unwrap(), 1);
    let said = drain(&mut follow, last).await;
    let at = said.iter().position(|one| *one == Err(Behind::Taken)).expect("told");
    assert_eq!(said[at - 1], Ok(500), "told before the page that reads past it: {:?}", &said[at - 2..at + 2]);
    assert_eq!(told(&said), 1);
    assert!(!said.contains(&Ok(800)), "the event forgotten is not handed over");
}

#[tokio::test]
async fn a_backlog_of_many_pages_under_one_taking_is_told_once() {
    let (journal, _) = journal().await;
    let last = said(&journal, "many", 1600).await;
    // Near the newest place, as a channel taken away takes what was said in it.
    assert_eq!(journal.forget_events("many", "n", "1598").await.unwrap(), 1);
    let mut follow = journal.follow(0, "");
    let said = drain(&mut follow, last).await;
    assert_eq!(said[0], Err(Behind::Taken), "told as it begins");
    assert_eq!(told(&said), 1, "and not again on each of its four pages");
}

#[tokio::test]
async fn a_taking_after_it_was_told_is_told_again_only_where_it_rises_above_what_was_told() {
    let (journal, _) = journal().await;
    let last = said(&journal, "many", 1200).await;
    assert_eq!(journal.forget_events("many", "n", "99").await.unwrap(), 1);
    let mut follow = journal.follow(0, "");
    assert_eq!(follow.next_or_why().await.unwrap().map(|event| event.seq), Err(Behind::Taken));
    assert_eq!(follow.next_or_why().await.unwrap().map(|event| event.seq), Ok(1));
    // At or below what it was told: whoever was told reads again past it anyway.
    assert_eq!(journal.forget_events("many", "n", "49").await.unwrap(), 1);
    // Above what it was told, and above where it has read to: told again.
    assert_eq!(journal.forget_events("many", "n", "1099").await.unwrap(), 1);
    let said = drain(&mut follow, last).await;
    assert_eq!(told(&said), 1, "{:?}", said.iter().filter(|one| one.is_err()).collect::<Vec<_>>());
}

#[tokio::test]
async fn a_taking_while_a_follower_reads_back_after_it_fell_behind_is_told_too() {
    let (journal, _) = journal().await;
    let mut follow = journal.follow(0, "");
    let first = said(&journal, "first", 1).await;
    assert_eq!(follow.next_or_why().await.unwrap().map(|event| event.seq), Ok(first));
    // More than the live buffer holds, while the follower is not reading.
    let last = said(&journal, "flood", 5000).await;
    let said = drain(&mut follow, last).await;
    assert!(said.contains(&Err(Behind::Lagged)), "it fell behind");
    assert_eq!(told(&said), 0, "and nothing was taken");

    let mut follow = journal.follow(last, "");
    let more = said_again(&journal, 5000).await;
    let next = follow.next_or_why().await.unwrap();
    assert_eq!(next, Err(Behind::Lagged));
    // Taken while it reads back from the log.
    assert_eq!(journal.forget_events("again", "n", "4000").await.unwrap(), 1);
    let said = drain(&mut follow, more).await;
    assert_eq!(told(&said), 1, "told while reading back");
}

async fn said_again(journal: &Journal, many: usize) -> u64 {
    said(journal, "again", many).await
}

#[tokio::test]
async fn a_journal_opened_again_tells_a_place_from_before_that_it_may_have_lost_events() {
    let dir = scratch("taken-reopen");
    let path = dir.join("journal.db");
    let clock: Arc<dyn Clock> = Arc::new(ManualClock::new());
    let before = {
        let journal = Journal::open(Db::open(&path).unwrap(), clock.clone(), "dev").await.unwrap();
        said(&journal, "a", 5).await
    };
    let journal = Journal::open(Db::open(&path).unwrap(), clock, "dev").await.unwrap();
    assert_eq!(journal.taken(), before);
    let next = journal.emit("b", Source::default(), json!({})).await.unwrap().seq;
    let mut from_before = journal.follow(2, "");
    assert_eq!(drain(&mut from_before, next).await, [Err(Behind::Taken), Ok(3), Ok(4), Ok(5), Ok(next)]);
    let mut from_the_last = journal.follow(before, "");
    assert_eq!(drain(&mut from_the_last, next).await, [Ok(next)]);
}
