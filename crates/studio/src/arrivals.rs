//! What an invitation to register brings beside an account (card 278), read
//! by the channels for the accounts: the two know nothing of each other,
//! and meet here (`people::Arriving`, `talk::invited`).

use people::Arriving;

/// The channels' side, reading what an invitation brings as its account is made: what holds the channels holds what
/// holds the accounts, so it is the part of them that does not (`talk::invited::Arrivals`).
pub(crate) struct Arrivals(pub(crate) talk::invited::Arrivals);

impl Arriving for Arrivals {
    fn turn(&self) -> std::sync::Arc<tokio::sync::Mutex<()>> {
        self.0.membership_turn()
    }

    fn arrive(
        &self,
        writing: &mut journal::Writing<'_>,
        brings: &str,
        member: &str,
        name: &str,
        now: i64,
    ) -> rusqlite::Result<Vec<String>> {
        self.0.arrive_in(writing, brings, member, name, now)
    }

    fn arrived(&self, member: &str, changed: &[String]) {
        self.0.arrived(member, changed);
    }
}
