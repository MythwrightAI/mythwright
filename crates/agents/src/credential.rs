//! An agent's credential: what it acts on the factory with, as itself.
//!
//! It is this factory's, made for the slot and holding what the slot
//! holds, and is kept in a file of the slot's own folder which only
//! whoever runs the daemon can read. Its program is pointed at the file
//! and reads it each time it asks the factory anything, so a credential
//! that is replaced is the one it asks with from then on.

use std::path::PathBuf;

use hosting::opened::Folder;
use kernel::Result;
use studio::CredentialKind;

use crate::{Agents, Slot};

/// What the file is called in the slot's own folder.
const TOKEN: &str = "token";

/// The most that is read of it: a credential is a line.
const LONGEST: usize = 4096;

impl Agents {
    /// Makes sure the slot has a credential that works: the one in its
    /// file if that is still good, and a new one if not. Asked when a slot
    /// is set up and again each time it is about to work, because a slot
    /// can be here without one: a factory started from a copy of another
    /// has that factory's agents and none of its credentials.
    pub(crate) async fn credential(&self, slot: &Slot) -> Result<()> {
        if self.credential_is_current(slot).await {
            return Ok(());
        }
        let issued = self
            .inner
            .studio
            .identity
            .issue(CredentialKind::Agent, &slot.name, &slot.name, Some(slot.scopes.clone()))
            .await?;
        self.write_token(&slot.name, &issued)
    }

    /// Whether the token in the slot's file is still accepted and still
    /// grants exactly what the slot is meant to have.
    async fn credential_is_current(&self, slot: &Slot) -> bool {
        // Read by no link: the folder is the agent's to change where it works in no project.
        let folder = Folder::at(&self.inner.config.home.join(&slot.name));
        let kept = folder.and_then(|folder| folder.read(TOKEN.as_ref(), LONGEST)).ok().flatten();
        let Some(token) = kept.and_then(|kept| String::from_utf8(kept).ok()) else { return false };
        match self.inner.studio.identity.authenticate(token.trim()).await {
            Ok(principal) => principal.actor() == slot.principal().actor() && principal.scopes == slot.scopes,
            Err(_) => false,
        }
    }

    pub(crate) fn token_path(&self, slot: &str) -> PathBuf {
        self.inner.config.home.join(slot).join(TOKEN)
    }

    /// Where a project's measuring key is kept for its agents (`measure`, card 950): beside their own folders, in
    /// one no slot can be called (a slot's name has no dot).
    pub fn measure_key_path(&self, project: &str) -> PathBuf {
        measure_key_in(&self.inner.config.home, project)
    }

    /// Keeps a project's measuring key for its agents, private as it is made, or takes it away (`None`).
    pub fn keep_measure_key(&self, project: &str, key: Option<&str>) -> Result<()> {
        let path = self.measure_key_path(project);
        match key {
            Some(key) => {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                private_token(&path, key)?;
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
        Ok(())
    }

    /// The slot's credential, in a file only whoever runs the daemon can
    /// read from the moment it is there: written first and closed off
    /// afterwards, it was anybody's on the machine in between. The folder it
    /// is in is the slot's own, where its agent works when it has no project,
    /// and is left as it is: a link in the file's place is what is written
    /// over, and never what it leads to.
    fn write_token(&self, slot: &str, token: &str) -> Result<()> {
        let folder = self.inner.config.home.join(slot);
        std::fs::create_dir_all(&folder)?;
        Folder::at(&folder)?.write(TOKEN.as_ref(), token.as_bytes(), true)?;
        Ok(())
    }
}

/// Writes a project's measuring key to a file that is private as it is made,
/// in a folder no agent may change.
fn private_token(path: &std::path::Path, token: &str) -> std::io::Result<()> {
    use std::io::Write;
    let _ = std::fs::remove_file(path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(token.as_bytes())
}

/// Where a project's measuring key is kept under the folder of the agents' own (`slots` of the data folder): what
/// `measure` reads on the factory's own machine, as its agents are handed it.
pub fn measure_key_in(home: &std::path::Path, project: &str) -> PathBuf {
    home.join(".measure").join(format!("{project}.key"))
}
