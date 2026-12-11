//! Settings list what is the current workspace's (card 1058, decision 0019): a route behind one of its lists takes
//! `?workspace=` and answers only that workspace's things, and what is of no project, the factory's, beside them; one
//! asked of a workspace whoever asks is not shown is answered as for one that is not there (decision 0012). Asked of
//! none, a route answers as it always did, for the command line and for whatever reads it whole.
//!
//! Here is what a credential is of: an agent's, its slot's project; a key's, the workspace it was made in, and one
//! from before that was kept, the project its scopes say events of (`emit:build.ran.shop`); a device's, the factory.

use std::collections::HashMap;

use kernel::{Principal, Result};
use serde::Deserialize;
use studio::{Credential, CredentialKind, Workspace};

use crate::state::App;

/// What a list of Settings is asked of.
#[derive(Deserialize, Default)]
pub struct Spaced {
    pub workspace: Option<String>,
}

/// The workspace a list is asked of, as `who` is shown it: none where none is said.
pub async fn asked(app: &App, who: &Principal, spaced: &Spaced) -> Result<Option<Workspace>> {
    match spaced.workspace.as_deref().filter(|said| !said.is_empty()) {
        Some(said) => Ok(Some(app.studio.workspaces.asked(said, who).await?)),
        None => Ok(None),
    }
}

/// Where a credential is listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    Workspace(String),
    Project(String),
    Factory,
}

/// The project the events a key may say name: the first word of an `emit:` scope's topic that is a project's id.
pub fn project_said(scopes: &[String], projects: &[String]) -> Option<String> {
    scopes.iter().filter_map(|scope| scope.strip_prefix("emit:")).find_map(|topic| {
        topic.split('.').rev().find(|word| projects.iter().any(|project| project == word)).map(str::to_string)
    })
}

/// What `credential` is of, its slots' projects by name and the projects there are given.
pub fn of(credential: &Credential, slots: &HashMap<String, Option<String>>, projects: &[String]) -> Of {
    match credential.kind {
        CredentialKind::Agent => match slots.get(&credential.subject).cloned().flatten() {
            Some(project) => Of::Project(project),
            None => Of::Factory,
        },
        CredentialKind::Key => match (&credential.workspace, project_said(&credential.scopes, projects)) {
            (Some(workspace), _) => Of::Workspace(workspace.clone()),
            (None, Some(project)) => Of::Project(project),
            (None, None) => Of::Factory,
        },
        CredentialKind::Device => Of::Factory,
    }
}

/// Whether what is `of` this is listed in `space`, and whether as the factory's.
pub fn listed(of: &Of, space: &Workspace) -> Option<bool> {
    match of {
        Of::Workspace(workspace) => (workspace == &space.id).then_some(false),
        Of::Project(project) => space.holds(Some(project)).then_some(false),
        Of::Factory => Some(true),
    }
}
