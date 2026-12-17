//! How long a write the journal refused is tried again, and when.
//!
//! What the runner writes down is what a restart goes by, so a write that
//! was refused is never passed over: it is asked again, in the same words,
//! a little later each time. What is refused for a moment (the disk full,
//! the file busy) is kept a moment later. How long it is worth asking goes
//! by what rests on it ([`Patience`]).
//!
//! The second asking looks for nothing the first may have written. A
//! commit the database says it did not make is rolled back where it was
//! made (`journal::Db`), so nothing of it is there to be read, and whoever
//! writes next writes over what was left of it in the log.

use std::time::Duration;

/// Whether `refused` is a database saying that it has ended: what was
/// asked of it and not done when its thread went is refused in these
/// words (`journal::Db`), to whoever is still there to hear. It is the
/// daemon going, and no write is refused so that could be kept later.
pub fn gone(refused: &str) -> bool {
    refused.ends_with("the database thread has stopped")
}

/// What rests on a write, and so how long it is tried again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Patience {
    /// That something is about to be done. Nothing has been yet, so it is
    /// given up after a few tries, and is then not done.
    Intent,
    /// What was done, which is not to be done again and is nowhere else.
    /// Tried for ten minutes: a record refused for what is in it is
    /// refused for ever, and its run is not to stand still for that.
    Answer,
    /// That something ended. Tried for as long as there is a journal to
    /// ask: nobody else ends it, and it is read as going on until then.
    Ending,
}

/// How long after each refusal it is asked again, in milliseconds; after
/// the last, every [`THEN`].
const WAITS: [u64; 7] = [50, 250, 1_000, 2_000, 5_000, 15_000, 30_000];
const THEN: u64 = 60_000;

impl Patience {
    /// How many refusals are waited out.
    const fn most(self) -> u32 {
        match self {
            Patience::Intent => 4,
            // The seven above are 53 seconds, and nine minutes more.
            Patience::Answer => 16,
            Patience::Ending => u32::MAX,
        }
    }

    /// How long to wait before asking again, refused `times` times (from
    /// 1); nothing, where it is not to be asked again.
    pub fn wait(self, times: u32) -> Option<Duration> {
        let wait = WAITS.get(times.saturating_sub(1) as usize).copied().unwrap_or(THEN);
        (times <= self.most()).then(|| Duration::from_millis(wait))
    }
}
