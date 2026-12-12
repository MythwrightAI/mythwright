//! Invitations to register: how somebody other than the first person comes
//! to have an account here.
//!
//! One is a code, made by whoever manages the installation, for the email
//! it names where it names one. It works once, and for a while: when it
//! stops is read from the clock as it is used, so nothing looks for the
//! ones that have run out.

use kernel::{Error, Principal, Result};
use rusqlite::params;

use crate::identity::{Identity, normalise_email};

/// How long an invitation to register works unless whoever makes it says,
/// and the longest it may: somebody asked by letter takes days to answer,
/// and a code that works for ever is one that is found in a year.
pub const INVITED_FOR: std::time::Duration = std::time::Duration::from_secs(7 * 24 * 3600);
pub const INVITED_AT_MOST: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 3600);

impl Identity {
    /// Makes an invitation code for someone to register with. Working with
    /// other people is what the paid tiers are for.
    pub async fn invite(&self, by: &Principal, email: Option<&str>) -> Result<String> {
        Ok(self.invite_for(by, email, None).await?.0)
    }

    /// The same, working for `lasts` from now ([`INVITED_FOR`] unless
    /// said, [`INVITED_AT_MOST`] at the longest): the code, and when it
    /// stops working. Read from the clock when the code is used; nothing
    /// looks for the ones that have run out.
    pub async fn invite_for(
        &self,
        by: &Principal,
        email: Option<&str>,
        lasts: Option<std::time::Duration>,
    ) -> Result<(String, i64)> {
        self.invite_granting(by, email, lasts, None).await
    }

    /// The same, giving whoever it lets in `grant` (decision 0012, M6): that workspace, with its reach, and the
    /// projects it names. Asked of what is there by whoever offers it (`api`).
    pub async fn invite_granting(
        &self,
        by: &Principal,
        email: Option<&str>,
        lasts: Option<std::time::Duration>,
        grant: Option<crate::membered::Grant>,
    ) -> Result<(String, i64)> {
        self.invite_into(by, email, lasts, grant, &[]).await
    }

    /// The same, putting whoever it lets in in `groups` as they accept it (card 1065), each asked of `by` as putting
    /// somebody in it is ([`Identity::may_join_all`]), and kept as it holds now: one that holds more by then is not
    /// joined (`crate::joined::came_in`).
    pub async fn invite_into(
        &self,
        by: &Principal,
        email: Option<&str>,
        lasts: Option<std::time::Duration>,
        grant: Option<crate::membered::Grant>,
        groups: &[String],
    ) -> Result<(String, i64)> {
        self.invite_bringing(by, email, lasts, (grant, groups), None).await
    }

    /// The same, bringing whoever it lets in what `brings` says, kept as it is said for whatever reads it as their
    /// account is made (card 278, [`crate::arriving`]): the channels it names. Asked of what is there by whoever
    /// offers it (`api`).
    pub async fn invite_bringing(
        &self,
        by: &Principal,
        email: Option<&str>,
        lasts: Option<std::time::Duration>,
        (grant, groups): (Option<crate::membered::Grant>, &[String]),
        brings: Option<String>,
    ) -> Result<(String, i64)> {
        by.require("admin")?;
        let groups = self.may_invite_into(groups, by)?;
        if !self.tier().await?.allows_team() {
            return Err(Error::denied("inviting people needs the premium or enterprise tier"));
        }
        let lasts = lasts.unwrap_or(INVITED_FOR);
        if lasts.is_zero() || lasts > INVITED_AT_MOST {
            return Err(Error::invalid(
                "an invitation works for a week unless said, and for no more than thirty days: say how long as \
                 something like 2d or 12h",
            ));
        }
        let email = email.map(normalise_email).transpose()?;
        let code = format!("inv_{}", &kernel::id::secret()[..24]);
        let now = self.journal.now_ms();
        let expires = now + lasts.as_millis() as i64;
        let grants = grant.map(|grant| serde_json::to_string(&grant).unwrap_or_default());
        let groups = crate::joined::kept(&groups, by);
        let row = (code.clone(), email, by.id.clone(), now, grants);
        let arriving = self.arriving.get().cloned();
        // What it brings is said by what reads it, in the write that makes it (card 1349).
        let wrote = self.journal.write(move |writing| {
            writing.transaction().execute(
                "INSERT INTO invites (code, email, created_by, created, expires, grants, groups, brings) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![row.0, row.1, row.2, row.3, expires, row.4, groups, brings],
            )?;
            if let (Some(arriving), Some(brings)) = (arriving, &brings) {
                arriving.invited(writing, brings, &crate::bringing::id_of(&row.0))?;
            }
            Ok(())
        });
        wrote.await?;
        Ok((code, expires))
    }

    /// The invitation `code` used for `email`, in the write that makes their account (`Identity::register`), so that
    /// a registration that fails leaves it unused (decision 0012, M6): refused where it is not good for them.
    /// What it gives is handed back (`Some(None)` for one that says nothing); nothing where it is not good.
    pub(crate) fn use_invite(
        transaction: &rusqlite::Connection,
        code: &str,
        email: &str,
        now: i64,
    ) -> rusqlite::Result<Option<Option<crate::membered::Grant>>> {
        let usual = INVITED_FOR.as_millis() as i64;
        let used = transaction.execute(
            "UPDATE invites SET used_by = ?2
             WHERE code = ?1 AND used_by IS NULL AND (email IS NULL OR email = ?2)
               AND COALESCE(expires, created + ?4) > ?3",
            params![code, email, now, usual],
        )?;
        if used != 1 {
            return Ok(None);
        }
        let grants: Option<String> =
            transaction.query_row("SELECT grants FROM invites WHERE code = ?1", [code], |row| row.get(0))?;
        Ok(Some(grants.and_then(|grants| serde_json::from_str(&grants).ok())))
    }
}

/// What somebody whose invitation is not good for them is told.
pub(crate) fn not_good() -> Error {
    Error::denied(
        "that invitation is not valid for this email, has been used, or has stopped working: one is good \
         for a while and no longer. Ask whoever invited you for another",
    )
}
