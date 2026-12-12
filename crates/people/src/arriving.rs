//! What an invitation to register brings beside an account (card 278):
//! the channels it names, which whoever invited asked that the person be
//! added to, or asked to join, once they register.
//!
//! People know nothing of channels, which are kept further on. So an
//! invitation keeps what it brings as words of whatever reads them
//! (`invites.brings`), and whatever keeps channels installs what reads
//! them ([`Identity::arriving_with`]). It is asked in the write that makes
//! the account, so that a registration that fails brings nothing and one
//! that is made brings everything, whatever stops afterwards; and holding
//! the turn of whatever it changes from before that write until what it
//! remembers has followed it ([`Arriving::arrived`]).

use std::sync::Arc;

use journal::{Writing, optional};

use crate::identity::Identity;

/// What reads what an invitation brings, as the account it let in is made.
pub trait Arriving: Send + Sync {
    /// The turn taken before the write, and held until [`Arriving::arrived`] is told.
    fn turn(&self) -> Arc<tokio::sync::Mutex<()>>;
    /// In the write that makes `member`'s account (called `name`), what the
    /// invitation said it brings (`brings`): what it changed, for
    /// [`Arriving::arrived`].
    fn arrive(
        &self,
        writing: &mut Writing<'_>,
        brings: &str,
        member: &str,
        name: &str,
        now: i64,
    ) -> rusqlite::Result<Vec<String>>;
    /// After that write: what it changed, for what is remembered of it.
    fn arrived(&self, member: &str, changed: &[String]);
    /// In the write that makes an invitation that brings `brings`, known by
    /// `id` ([`crate::bringing::id_of`]): what is said of it (card 1349).
    fn invited(&self, writing: &mut Writing<'_>, brings: &str, id: &str) -> rusqlite::Result<()>;
}

/// The reading installed, where any is.
pub(crate) type Installed = Arc<std::sync::OnceLock<Arc<dyn Arriving>>>;

impl Identity {
    /// Installs what reads what an invitation brings. Set once; a second is not taken.
    pub fn arriving_with(&self, arriving: Arc<dyn Arriving>) {
        let _ = self.arriving.set(arriving);
    }

    /// What is installed, with its turn taken: nothing where nothing is.
    pub(crate) async fn arriving(&self) -> Option<(Arc<dyn Arriving>, tokio::sync::OwnedMutexGuard<()>)> {
        let arriving = self.arriving.get()?.clone();
        let turn = arriving.turn().lock_owned().await;
        Some((arriving, turn))
    }
}

/// In the write that makes `member`'s account with the invitation `code`:
/// what it brings, brought. Nothing where it brings nothing.
pub(crate) fn arrive(
    writing: &mut Writing<'_>,
    arriving: Option<&dyn Arriving>,
    code: &str,
    (member, name, now): (&str, &str, i64),
) -> rusqlite::Result<Vec<String>> {
    let Some(arriving) = arriving else { return Ok(Vec::new()) };
    let brings: Option<Option<String>> = optional(writing.transaction().query_row(
        "SELECT brings FROM invites WHERE code = ?1",
        [code],
        |row| row.get(0),
    ))?;
    match brings.flatten() {
        Some(brings) => arriving.arrive(writing, &brings, member, name, now),
        None => Ok(Vec::new()),
    }
}

/// After that write, what it brought remembered; nothing where nothing is installed.
pub(crate) fn arrived(
    arriving: Option<&(Arc<dyn Arriving>, tokio::sync::OwnedMutexGuard<()>)>,
    member: &str,
    brought: &[String],
) {
    if let Some((arriving, _)) = arriving {
        arriving.arrived(member, brought);
    }
}
