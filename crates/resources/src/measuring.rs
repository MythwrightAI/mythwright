//! A project's measuring key (card 950): a key that may say the project's own measure topics (`build.ran.<project>`,
//! `test.ran.<project>`, `deploy.ran.<project>`) and nothing else, made as whoever switches the project's insights on
//! (`crate::insights`). It is kept in the factory's data folder, where `measure` finds it on the factory's own machine
//! and whence the project's agents are handed it as a file (`agents::Agents::keep_measure_key`). With every insight of
//! the project off, it is withdrawn and its file taken away.

use kernel::{Error, Principal, PrincipalKind, Result};
use people::CredentialKind;
use shaped::insights::SHIPPED;

use crate::Handles;

/// What a project's measuring key is called, among its maker's keys.
pub fn key_name(project: &str) -> String {
    format!("measure-{project}")
}

/// The topics the measuring key of `project` may say: the project's own, of each kind.
pub fn topics(project: &str) -> Vec<String> {
    SHIPPED.iter().map(|(_, kind, _, _)| hosting::measured::topic(kind, project)).collect()
}

/// Refuses `by` the project's measuring key where they may not make it, before anything is made: only a person makes
/// a key, and a key holds no more than its maker. What it would hold, where they may.
pub(crate) fn may_make(project: &str, by: &Principal) -> Result<Vec<String>> {
    if by.kind != PrincipalKind::User {
        return Err(Error::denied(
            "a project's insights are switched on by a person: they make the project's measuring key, and only \
         a signed-in person can make a key",
        ));
    }
    let scopes: Vec<String> = topics(project).iter().map(|topic| format!("emit:{topic}")).collect();
    if let Some(beyond) = scopes.iter().find(|scope| !by.can(scope)) {
        return Err(Error::denied(format!(
            "the project's measuring key says its measurements (`{beyond}`), and a key holds no more than whoever \
         makes it: ask somebody who holds `emit` to switch its insights on"
        )));
    }
    Ok(scopes)
}

impl Handles {
    /// Makes the project's measuring key as `by` where none is kept, and keeps it where `measure` and the project's
    /// agents find it.
    pub(crate) async fn keep_key(&self, project: &str, by: &Principal) -> Result<()> {
        if self.agents.measure_key_path(project).is_file() {
            return Ok(());
        }
        let scopes = may_make(project, by)?;
        // One made before and no longer kept here is withdrawn, so that two are never out at once.
        self.drop_key(project, by).await?;
        let identity = &self.studio.identity;
        let token = identity
            .issue_with(CredentialKind::Key, &by.id, &key_name(project), Some(scopes), by.key.clone())
            .await?;
        self.agents.keep_measure_key(project, Some(&token))
    }

    /// Withdraws the project's measuring keys `by` may withdraw, and takes their files away.
    pub(crate) async fn drop_key(&self, project: &str, by: &Principal) -> Result<()> {
        let identity = &self.studio.identity;
        let name = key_name(project);
        for key in identity.credentials().await? {
            if key.kind == CredentialKind::Key && key.name == name && key.revoked.is_none() {
                identity.withdraw_key(&key.id, by, true).await?;
            }
        }
        self.agents.keep_measure_key(project, None)
    }
}
