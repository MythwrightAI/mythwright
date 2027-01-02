//! A studio that could not be opened: what it had begun by then is ended
//! with it, since nobody has a studio to halt.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use journal::{Db, Journal};
use kernel::ManualClock;
use studio::Studio;

#[tokio::test]
async fn a_studio_that_could_not_be_opened_leaves_nothing_that_keeps_its_histories() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    // The last thing a studio opens is refused: its table is there already, made by something else.
    journal
        .db()
        .call(|connection| connection.execute_batch("CREATE TABLE emoji (theirs TEXT)"))
        .await
        .unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("studio-unopened-{}", &kernel::id::secret()[..12]));
    let opened =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("attachments"));
    let refused = opened.await.err();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(refused.is_some_and(|why| why.message.contains("emoji")), "the emoji were to be refused");

    // What keeps the histories holds the journal it follows, for as long as it goes on.
    let held = journal.downgrade();
    drop(journal);
    let given_back = async {
        while !held.is_given_back() {
            tokio::task::yield_now().await;
        }
    };
    let ended = tokio::time::timeout(Duration::from_secs(30), given_back).await;
    assert!(ended.is_ok(), "something of a studio that was never opened still holds the journal");
}
