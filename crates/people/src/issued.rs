//! Credentials issued: a key somebody makes for a script, an agent's, a
//! device's; withdrawn by their subject or one at a time, and listed.
//! Each holds no more than it was made with, and never what is held only
//! while elevated (`kernel::principal::refuse_kept`).

use kernel::principal::{AGENT_SCOPES, MEMBER_SCOPES};
use kernel::{Error, Result, Source};
use rusqlite::params;
use serde_json::json;

use crate::identity::{Credential, CredentialKind, Identity, digest, read_credential};

impl Identity {
    /// Issues a credential and returns its token, which is shown only now.
    /// Any earlier credential of the same kind for the same subject is
    /// revoked, so a slot or device only ever has one that works.
    pub async fn issue(
        &self,
        kind: CredentialKind,
        subject: &str,
        name: &str,
        scopes: Option<Vec<String>>,
    ) -> Result<String> {
        self.issue_with(kind, subject, name, scopes, None).await
    }

    /// The same, for a key made with the key `made_with`, or an agent let
    /// in by an invitation made with it, which withdraws it with itself
    /// (`crate::keys`).
    pub async fn issue_with(
        &self,
        kind: CredentialKind,
        subject: &str,
        name: &str,
        scopes: Option<Vec<String>>,
        made_with: Option<String>,
    ) -> Result<String> {
        self.issue_in(kind, subject, name, scopes, made_with, None).await
    }

    /// The same, kept as made in `workspace` where it is a key: what Settings lists it under (card 1058).
    pub async fn issue_in(
        &self,
        kind: CredentialKind,
        subject: &str,
        name: &str,
        scopes: Option<Vec<String>>,
        made_with: Option<String>,
        workspace: Option<String>,
    ) -> Result<String> {
        let scopes = scopes.unwrap_or_else(|| match kind {
            CredentialKind::Agent => AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect(),
            CredentialKind::Device => vec!["fleet".to_string()],
            CredentialKind::Key => MEMBER_SCOPES.iter().map(|scope| scope.to_string()).collect(),
        });
        // Nothing kept to act with later holds what is held only while
        // elevated (`kernel::principal::refuse_kept`).
        kernel::principal::refuse_kept(
            &scopes,
            match kind {
                CredentialKind::Agent => "an agent",
                CredentialKind::Device => "a device",
                CredentialKind::Key => "a key",
            },
        )?;
        if kind != CredentialKind::Key {
            self.revoke_subject(kind, subject).await?;
        }
        let token = format!("{}{}", kind.prefix(), kernel::id::secret());
        let row = (
            self.journal.new_id("cred"),
            digest(&token),
            kind.as_str(),
            subject.to_string(),
            name.to_string(),
            serde_json::to_string(&scopes).unwrap_or_default(),
            self.journal.now_ms(),
            made_with.filter(|_| kind != CredentialKind::Device),
            workspace.filter(|_| kind == CredentialKind::Key),
        );
        // A key is said when it is made, as it is when it is withdrawn:
        // what can act for somebody is not made quietly.
        let made = (kind == CredentialKind::Key).then(|| {
            let mut made = json!({ "key": row.0, "name": name, "account": subject, "scopes": scopes });
            if let Some(with) = &row.7 {
                made["with"] = json!(with);
            }
            made
        });
        let wrote = self.journal
            .db()
            .call(move |connection| {
                // Not with a key withdrawn meanwhile: what is made with one goes with it, and would be missed.
                connection.execute(
                    "INSERT INTO credentials (id, token, kind, subject, name, scopes, created, made_with, workspace) \
                     SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9 \
                     WHERE NOT EXISTS (SELECT 1 FROM credentials WHERE id = ?8 AND revoked IS NOT NULL)",
                    params![row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8],
                )
            })
            .await?;
        if wrote == 0 {
            return Err(Error::denied(
                "the key this was to be made with was withdrawn, and nothing is made with it",
            ));
        }
        if let Some(made) = made {
            let by = Source::actor(format!("user:{subject}"));
            let _ = self.journal.emit("identity.key.made", by, made).await;
        }
        Ok(token)
    }

    pub async fn revoke_subject(&self, kind: CredentialKind, subject: &str) -> Result<usize> {
        let (subject, now) = (subject.to_string(), self.journal.now_ms());
        let revoked = self
            .journal
            .db()
            .call(move |connection| {
                connection.execute(
                    "UPDATE credentials SET revoked = ?3 WHERE kind = ?1 AND subject = ?2 AND revoked IS NULL",
                    params![kind.as_str(), subject, now],
                )
            })
            .await?;
        if revoked > 0 {
            self.say_withdrawn();
        }
        Ok(revoked)
    }

    pub async fn revoke(&self, id: &str) -> Result<()> {
        let (id, now) = (id.to_string(), self.journal.now_ms());
        if self
            .journal
            .db()
            .call(move |c| {
                c.execute(
                    "UPDATE credentials SET revoked = ?2 WHERE id = ?1 AND revoked IS NULL",
                    params![id, now],
                )
            })
            .await?
            > 0
        {
            self.say_withdrawn();
        }
        Ok(())
    }

    /// Every credential, without its token.
    pub async fn credentials(&self) -> Result<Vec<Credential>> {
        self.journal
            .db()
            .call(|connection| {
                let mut statement = connection
                    .prepare("SELECT id, kind, subject, name, scopes, created, revoked, made_with, workspace FROM credentials ORDER BY created DESC")?;
                let rows = statement.query_map([], read_credential)?;
                rows.collect()
            })
            .await
    }
}
