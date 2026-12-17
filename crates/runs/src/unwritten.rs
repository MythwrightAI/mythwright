//! What of a run the journal refuses to keep while it is asked again (`runner::refused`): said by the conductor that
//! runs it with the run, and kept in no row, since the journal is what refuses.

use serde::Serialize;

/// Something of a run that could not be written down yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unwritten {
    /// What, in words that follow "could not be written down": how it
    /// ended, what came of a step.
    pub what: String,
    /// Why the journal last refused it.
    pub why: String,
    /// When it was first refused.
    pub since: i64,
}
