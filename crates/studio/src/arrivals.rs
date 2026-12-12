//! What an invitation to register brings beside an account (card 278), read
//! by the channels for the accounts: the two know nothing of each other,
//! and meet here (`people::Arriving`, `talk::invited`), as they do where a
//! channel lists and removes the invitations to register that name it
//! (card 1349, `people::bringing`, `talk::registering`).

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

    fn invited(&self, writing: &mut journal::Writing<'_>, brings: &str, id: &str) -> rusqlite::Result<()> {
        self.0.invited_in(writing, brings, id)
    }
}

impl crate::Studio {
    /// The invitations to register that wait and name the channel `reader` is leave to read (card 1349), oldest
    /// first, each email shown to `by` only where they read people's emails.
    pub async fn registering(
        &self,
        reader: &talk::kept::Reader,
        channel: &str,
        by: &kernel::Principal,
    ) -> kernel::Result<Vec<talk::registering::Registering>> {
        let found = self.channels.get(reader, channel).await?;
        let shows = by.can("admin");
        Ok(self
            .identity
            .bringing()
            .await?
            .into_iter()
            .filter(|one| talk::registering::names(&one.brings, &found.id))
            .map(|one| {
                let kept = (one.id.as_str(), one.email.as_deref(), one.made, one.expires);
                talk::registering::listed(&found.id, kept, (&one.brings, one.gives), shows)
            })
            .collect())
    }

    /// `by` takes the channel `reader` is leave to read from the invitation to register `id` (card 1349): what it
    /// was, and whether that withdrew it whole. One that waits naming the channel no longer is not there.
    pub async fn unbring(
        &self,
        reader: &talk::kept::Reader,
        channel: &str,
        id: &str,
        by: &kernel::Principal,
    ) -> kernel::Result<(talk::registering::Registering, bool)> {
        let found = self.channels.get(reader, channel).await?;
        let missing =
            || kernel::Error::not_found(format!("no invitation to register `{id}` names this channel"));
        let one = self.registering(reader, &found.id, by).await?.into_iter().find(|one| one.id == id);
        let one = one.ok_or_else(missing)?;
        let waiting = self.identity.bringing().await?.into_iter().find(|bringing| bringing.id == id);
        let brings = waiting.ok_or_else(missing)?.brings;
        self.channels.may_unbring(&found, &brings, by).await?;
        let (row, by_now) = (found.clone(), by.clone());
        let came = self
            .identity
            .rebring(id, move |writing, bringing| {
                let what = (bringing.id.as_str(), bringing.brings.as_str(), bringing.gives);
                Ok(match talk::registering::unbring_in(writing, &row, what, &by_now)? {
                    talk::registering::Unbrought::Brings(brings) => people::Rebrought::Brings(brings),
                    talk::registering::Unbrought::Withdrawn => people::Rebrought::Withdrawn,
                    talk::registering::Unbrought::NotNamed => people::Rebrought::Left,
                })
            })
            .await?;
        match came {
            Some((_, people::Rebrought::Brings(_))) => Ok((one, false)),
            Some((_, people::Rebrought::Withdrawn)) => Ok((one, true)),
            _ => Err(missing()),
        }
    }
}
