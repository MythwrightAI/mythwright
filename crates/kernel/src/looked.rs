//! Which commit somebody looked at when they decided about a piece of
//! work, and whether its branch is still there. Functions of plain values:
//! the commit is read of a request here ([`named`]), the branch's tip is
//! read by whoever asks git, and whoever writes the decision holds the two
//! together ([`Looked::holds`]).
//!
//! A commit is said whole. A short id may be two commits' tomorrow, and
//! what is merged by a decision is that one commit and nothing after it.

use serde_json::Value;

use crate::{Error, Result};

/// What a request, an event and an action call the commit that was looked at.
pub const SEEN: &str = "seen";

/// The commit somebody looked at, and where the branch is as they decide.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    /// The whole id of the commit they looked at.
    pub seen: String,
    /// The whole id of the branch's tip now; empty where it has no branch.
    pub now: String,
}

/// Whether `id` is a commit's whole id: forty hexadecimal digits, or sixty-four.
pub fn is_whole(id: &str) -> bool {
    matches!(id.len(), 40 | 64) && id.chars().all(|c| c.is_ascii_hexdigit())
}

/// The commit a request says was looked at, where it says one: nothing said is nothing named.
pub fn named(said: Option<&Value>) -> Result<Option<String>> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(id)) if is_whole(id.trim()) => Ok(Some(id.trim().to_ascii_lowercase())),
        Some(other) => {
            let said = other.as_str().map_or_else(|| other.to_string(), str::to_string);
            Err(Error::invalid(format!(
                "`{SEEN}` is the commit that was looked at, by its whole id, as `worked.head` of the card's diff \
                 says it: `{said}` is not one. Leave it out to decide without naming a commit"
            )))
        }
    }
}

/// A commit's id as it is said to somebody: its first ten digits.
pub fn short(id: &str) -> &str {
    id.get(..10).unwrap_or(id)
}

impl Looked {
    /// Whether the branch is still at the commit that was looked at.
    pub fn stands(&self) -> bool {
        self.seen == self.now
    }

    /// Why nothing is decided about `card`, where its branch is elsewhere.
    pub fn refused(&self, card: &str) -> String {
        let seen = short(&self.seen);
        match self.now.as_str() {
            "" => format!(
                "`{card}` was looked at as of {seen}, and it has no branch now: nothing was decided. Look at it \
                 again, and decide about what is there"
            ),
            now => format!(
                "`{card}` was looked at as of {seen}, and its branch is at {} now: nothing was decided. Look at \
                 it again, and decide about what is there",
                short(now)
            ),
        }
    }

    /// Refused as a conflict where the branch is elsewhere.
    pub fn holds(&self, card: &str) -> Result<()> {
        if self.stands() { Ok(()) } else { Err(Error::conflict(self.refused(card))) }
    }
}
