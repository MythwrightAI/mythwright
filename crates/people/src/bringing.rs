//! The invitations to register that wait and bring something beside an
//! account (card 1349): read by what reads what they bring, so that a
//! channel can list those that name it, and changed by it in one write.
//!
//! People know nothing of channels ([`crate::arriving`]): what an
//! invitation brings is words of whatever reads them, handed out as they
//! are kept. An invitation's code is a password, and is handed to nobody
//! here: each is known by an id made from it ([`id_of`]), which lets
//! nobody in. One that waits is one nobody has used and that has not run
//! out, read from the clock as it is asked, as everything of an invitation
//! is.

use journal::Writing;
use kernel::Result;
use rusqlite::params;

use crate::identity::{Identity, digest};
use crate::invited::INVITED_FOR;

/// An invitation to register that waits, and what it brings.
#[derive(Clone, Debug)]
pub struct Bringing {
    /// What it is known by: never its code ([`id_of`]).
    pub id: String,
    /// The email it is for, where it names one.
    pub email: Option<String>,
    pub made: i64,
    pub expires: i64,
    /// What it brings, as whatever reads it wrote it (`talk::invited::brings`).
    pub brings: String,
    /// Whether it gives anything else beside what it brings: a workspace, projects or groups.
    pub gives: bool,
}

/// What a change of an invitation's [`Bringing`] comes to, as what reads it decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rebrought {
    /// It brings this from now.
    Brings(String),
    /// It is withdrawn: it stops working from that write, as one that has run out.
    Withdrawn,
    /// It is as it was.
    Left,
}

/// What an invitation is known by where its code is not shown: a digest of
/// the code, which cannot be worked back to it.
pub fn id_of(code: &str) -> String {
    format!("rinv_{}", &digest(code)[..20])
}

const COLUMNS: &str = "code, email, created, COALESCE(expires, created + ?1), brings, \
                       grants IS NOT NULL OR groups IS NOT NULL";

fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Bringing> {
    Ok(Bringing {
        id: id_of(&row.get::<_, String>(0)?),
        email: row.get(1)?,
        made: row.get(2)?,
        expires: row.get(3)?,
        brings: row.get(4)?,
        gives: row.get(5)?,
    })
}

/// The invitations that wait and bring something, as the write or read under way has them, oldest first, each with
/// its code.
fn waiting(connection: &rusqlite::Connection, now: i64) -> rusqlite::Result<Vec<(String, Bringing)>> {
    let usual = INVITED_FOR.as_millis() as i64;
    let mut found = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM invites
         WHERE used_by IS NULL AND brings IS NOT NULL AND COALESCE(expires, created + ?1) > ?2
         ORDER BY created, code"
    ))?;
    found.query_map(params![usual, now], |row| Ok((row.get::<_, String>(0)?, read(row)?)))?.collect()
}

impl Identity {
    /// The invitations to register that wait and bring something, oldest first.
    pub async fn bringing(&self) -> Result<Vec<Bringing>> {
        let now = self.journal.now_ms();
        let found = self.journal.db().call(move |connection| waiting(connection, now)).await?;
        Ok(found.into_iter().map(|(_, bringing)| bringing).collect())
    }

    /// In one write: the invitation `id`, while it waits, changed as `change` decides from it, which says what is
    /// said of that in the same write. What it came to, with the invitation as it was; nothing where none waits.
    pub async fn rebring<F>(&self, id: &str, change: F) -> Result<Option<(Bringing, Rebrought)>>
    where
        F: FnOnce(&mut Writing<'_>, &Bringing) -> rusqlite::Result<Rebrought> + Send + 'static,
    {
        let (lookup, now) = (id.to_string(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let found = waiting(writing.transaction(), now)?.into_iter().find(|(_, one)| one.id == lookup);
            let Some((code, bringing)) = found else { return Ok(None) };
            let came = change(writing, &bringing)?;
            match &came {
                Rebrought::Brings(brings) => {
                    writing
                        .transaction()
                        .execute("UPDATE invites SET brings = ?2 WHERE code = ?1", params![code, brings])?;
                }
                Rebrought::Withdrawn => {
                    writing
                        .transaction()
                        .execute("UPDATE invites SET expires = ?2 WHERE code = ?1", params![code, now])?;
                }
                Rebrought::Left => {}
            }
            Ok(Some((bringing, came)))
        });
        Ok(wrote.await?.0)
    }
}
