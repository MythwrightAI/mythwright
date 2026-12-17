//! How long a write the journal refused is tried again ([`runs::again`]).

use runs::again::Patience::{self, Answer, Ending, Intent};

/// Every wait of `patience`, in milliseconds, up to `most` of them.
fn waits(patience: Patience, most: u32) -> Vec<u64> {
    (1..=most).map_while(|times| patience.wait(times)).map(|wait| wait.as_millis() as u64).collect()
}

#[test]
fn what_is_about_to_be_done_is_given_up_after_a_few_tries() {
    assert_eq!(waits(Intent, 100), [50, 250, 1_000, 2_000]);
}

#[test]
fn what_was_done_is_tried_for_ten_minutes() {
    let waited = waits(Answer, 100);
    assert_eq!(waited[..8], [50, 250, 1_000, 2_000, 5_000, 15_000, 30_000, 60_000]);
    assert_eq!(waited.iter().sum::<u64>() / 60_000, 9);
}

#[test]
fn that_something_ended_is_tried_for_as_long_as_there_is_a_journal() {
    assert_eq!(waits(Ending, 10_000).len(), 10_000);
    assert_eq!(Ending.wait(u32::MAX).map(|wait| wait.as_secs()), Some(60));
}
