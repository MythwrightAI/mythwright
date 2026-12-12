//! What an invitation to register brings beside an account (card 278), read
//! by the channels for the accounts: the two know nothing of each other,
//! and meet here (`people::Arriving`, `talk::invited`).

use people::Arriving;
use talk::Channels;

/// The channels, reading what an invitation brings as its account is made.
pub(crate) struct Arrivals(pub(crate) Channels);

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
