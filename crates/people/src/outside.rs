//! Somebody a service outside this installation vouches for.
//!
//! A hosted identity service is no part of this application, and nothing
//! here reaches one. Which issuers are believed is the factory's owner's to
//! say, by key, and a statement is checked against them before anything
//! here is asked ([`crate::issuers`]). This says what a statement from
//! outside comes to: who says it (the issuer), whom they say it of (their
//! subject), and what they say of them: an address, a name, a plan.
//!
//! The account is the issuer's subject's, and is found by those two and
//! by nothing else. The address a statement carries finds nobody: an
//! address is what the issuer says, and a service that named an address
//! the installation already knew, its owner's included, would have been
//! handed that account and have set its plan. So where the address is an
//! account's that is not already this issuer's subject, the sign-in is
//! refused. Joining the two would take that account's own say, and
//! nothing asks for it yet.

use journal::{Writing, optional};
use kernel::{Error, Result};
use rusqlite::params;

use crate::identity::{ACCOUNT, Account, Identity, SignedIn, Tier, normalise_email, read_account};

/// How an account says whose it is outside: the issuer and its subject,
/// written so that the two are told apart whatever either holds. Joined
/// by a mark, as they were, `a:b` of `c` and `a` of `b:c` were one, and
/// an issuer is as often an address, which has the mark in it.
fn theirs(issuer: &str, subject: &str) -> String {
    serde_json::json!([issuer, subject]).to_string()
}

impl Identity {
    /// Signs in the subject `issuer` vouches for, making their account
    /// here the first time, and gives that account the plan the
    /// statement carries.
    ///
    /// Refused where the address is one an account here has that is not
    /// this issuer's subject already: nobody is handed an account by its
    /// address. Two issuers that say the same subject are two accounts.
    pub async fn sign_in_external(
        &self,
        issuer: &str,
        subject: &str,
        email: &str,
        name: &str,
        tier: Tier,
    ) -> Result<SignedIn> {
        if issuer.trim().is_empty() || subject.trim().is_empty() {
            return Err(Error::invalid(
                "a sign-in from outside says who vouches and for whom, and one of the two is empty: \
                 nobody is signed in by it",
            ));
        }
        let email = normalise_email(email)?;
        let made = Account {
            id: self.journal.new_id("acct"),
            email,
            name: name.trim().to_string(),
            // Settled where the account is written, among the accounts
            // there are then.
            role: String::new(),
            tier,
            created: self.journal.now_ms(),
            given: Vec::new(),
        };
        let (said, membered) = ((issuer.to_string(), subject.to_string()), self.membered.clone());
        // One piece of work, so that whose the account is, is decided
        // and written among the accounts as they are at one moment, with
        // what a member made so opens (decision 0012, §4).
        let account = self
            .journal
            .write(move |writing| {
                Ok(theirs_or_made(writing, &membered, (&said.0, &said.1), made, Some(tier), false)?
                    .map(|(account, _)| account))
            })
            .await?
            .0?;
        self.start_session(account).await
    }
}

/// The account `issuer` says is its `subject`'s, found by those two alone,
/// or `made` for them where there is none, in the write `writing` is: and
/// whether it was made. A known account takes `tier` where one is said.
///
/// Refused, with nothing written, where `made`'s address is an account's
/// that is not this issuer's subject; and, where `team` is asked, where
/// making an account would bring a second person into a factory whose plan
/// is one person (`Tier::allows_team`), as inviting is.
pub(crate) fn theirs_or_made(
    writing: &mut Writing<'_>,
    membered: &crate::membered::Membered,
    (issuer, subject): (&str, &str),
    made: Account,
    tier: Option<Tier>,
    team: bool,
) -> rusqlite::Result<Result<(Account, bool)>> {
    let external = theirs(issuer, subject);
    let connection = writing.transaction();
    let known = optional(connection.query_row(
        &format!("SELECT {ACCOUNT} FROM accounts WHERE external = ?1"),
        [&external],
        read_account,
    ))?;
    if let Some(mut account) = known {
        if let Some(tier) = tier {
            connection
                .execute("UPDATE accounts SET tier = ?2 WHERE id = ?1", params![account.id, tier.as_str()])?;
            account.tier = tier;
        }
        return Ok(Ok((account, false)));
    }
    let taken: i64 =
        connection
            .query_row("SELECT count(*) FROM accounts WHERE email = ?1", [&made.email], |row| row.get(0))?;
    if taken > 0 {
        return Ok(Err(Error::conflict(format!(
            "an account here already has the address {}, and it is not the one `{issuer}` vouches for as \
             `{subject}`: nobody is signed in to an account by its address, and nothing of that account \
             was changed. Joining the two takes that account's own say, which nothing asks for \
             yet: sign in as that account the way it always has, or have `{issuer}` vouch for an \
             address no account here has",
            made.email
        ))));
    }
    let first: i64 = connection.query_row("SELECT count(*) FROM accounts", [], |row| row.get(0))?;
    if team && first > 0 {
        let plan: Option<String> = optional(connection.query_row(
            "SELECT tier FROM accounts WHERE role = 'owner' LIMIT 1",
            [],
            |row| row.get(0),
        ))?;
        if !plan.as_deref().and_then(Tier::parse).unwrap_or(Tier::Free).allows_team() {
            return Ok(Err(Error::denied(format!(
                "this factory's plan is one person, and `{issuer}` vouches for somebody who has no account here: \
                 an issuer brings people in as inviting does, which takes the premium or enterprise tier"
            ))));
        }
    }
    let role = if first == 0 { "owner" } else { "member" };
    connection.execute(
        "INSERT INTO accounts (id, email, name, role, tier, external, created) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![made.id, made.email, made.name, role, made.tier.as_str(), external, made.created],
    )?;
    match role {
        "owner" => membered.owner_made(writing, &made.id),
        _ => {
            let source = kernel::Source::actor(format!("user:{}", made.id));
            membered.made_account(writing, &format!("user:{}", made.id), None, &source)?;
        }
    }
    Ok(Ok((Account { role: role.to_string(), ..made }, true)))
}
