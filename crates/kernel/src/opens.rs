//! Which projects, and which workspaces' own channels and pages, a principal opens (decision 0012).
//!
//! Beside what a principal may do (its scopes), what it may do it to: every project (`Every`, the owner by role and the
//! factory itself), or only those it was given (`Only`), worked out from who is a member of what wherever a principal
//! is (`people::membered`). Opening a project gives nothing to do in it; holding a scope gives nothing in a project not
//! opened.
//!
//! `Every` is never what a principal is made with by default: each place that makes one says which it is. It is read
//! only for a principal kept from before there was membership, which is never trusted for it: what a kept principal
//! opens is worked out again from the rows each time it is used.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// What a principal opens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Opens {
    /// Every project and workspace there is.
    Every,
    /// These projects, and these workspaces' own channels and pages.
    Only {
        #[serde(default)]
        projects: BTreeSet<String>,
        #[serde(default)]
        workspaces: BTreeSet<String>,
    },
}

impl Opens {
    /// Nothing at all: what holds nothing (an ask's asker, an applier whose row cannot be read).
    pub fn nothing() -> Opens {
        Opens::Only { projects: BTreeSet::new(), workspaces: BTreeSet::new() }
    }

    /// One project, and no workspace's own: a project's conductor.
    pub fn project(project: &str) -> Opens {
        Opens::Only { projects: BTreeSet::from([project.to_string()]), workspaces: BTreeSet::new() }
    }

    /// What a principal kept from before there was membership is read as, until it is worked out again.
    pub fn kept_from_before() -> Opens {
        Opens::Every
    }

    /// Whether it opens `project`. The factory's own place (`@`) is opened by everybody: what is there is held by its
    /// row's own place (a page's), or is the factory's.
    pub fn project_opened(&self, project: &str) -> bool {
        match self {
            Opens::Every => true,
            Opens::Only { projects, .. } => project == crate::place::FACTORY || projects.contains(project),
        }
    }

    /// Whether it opens `workspace`'s own channels and pages.
    pub fn workspace_opened(&self, workspace: &str) -> bool {
        match self {
            Opens::Every => true,
            Opens::Only { workspaces, .. } => workspaces.contains(workspace),
        }
    }

    /// Whether it opens what is at `place` (a page's, D5): a project's by the project, a workspace's own by the
    /// workspace; what says no place, only where it opens everything.
    pub fn place_opened(&self, place: Option<&crate::topics::Place>) -> bool {
        match place {
            Some(crate::topics::Place::Project(project)) => self.project_opened(project),
            Some(crate::topics::Place::Workspace(workspace)) => self.workspace_opened(workspace),
            None => self.every(),
        }
    }

    /// Whether it opens the row `data` of `table` at `project`: a page's by its place, an ask of an agent by its place and
    /// the agent's project, anything else by its project.
    pub fn row_opened(
        &self,
        project: &str,
        table: &str,
        data: &serde_json::Map<String, serde_json::Value>,
    ) -> bool {
        if project == crate::place::FACTORY && table == crate::topics::TOPICS {
            return self.place_opened(crate::topics::Place::of(data).as_ref());
        }
        // An ask of an agent: where it was asked, and the agent's own project (card 1245).
        if project == crate::place::FACTORY && table == crate::place::AGENT_REQUESTS {
            let agent =
                data.get(crate::place::AGENT_PROJECT).and_then(serde_json::Value::as_str).unwrap_or_default();
            return self.place_opened(crate::topics::Place::of(data).as_ref())
                && (agent.is_empty() || self.project_opened(agent));
        }
        self.project_opened(project)
    }

    /// Whether it opens all `other` opens: whoever asks an agent opens every project the agent does (decision 0012).
    pub fn covers(&self, other: &Opens) -> bool {
        match (self, other) {
            (Opens::Every, _) => true,
            (Opens::Only { .. }, Opens::Every) => false,
            (Opens::Only { projects, workspaces }, Opens::Only { projects: theirs, workspaces: their }) => {
                theirs.is_subset(projects) && their.is_subset(workspaces)
            }
        }
    }

    /// What `other` opens that this does not: its projects, for a refusal to name.
    pub fn beyond(&self, other: &Opens) -> Vec<String> {
        match (self, other) {
            (Opens::Every, _) => Vec::new(),
            (Opens::Only { .. }, Opens::Every) => vec!["every project".to_string()],
            (Opens::Only { projects, .. }, Opens::Only { projects: theirs, .. }) => {
                theirs.difference(projects).cloned().collect()
            }
        }
    }

    /// Whether it opens everything.
    pub fn every(&self) -> bool {
        matches!(self, Opens::Every)
    }

    /// What both open: what is opened by somebody acting on another's leave is no more than either opens.
    pub fn and(&self, other: &Opens) -> Opens {
        match (self, other) {
            (Opens::Every, other) | (other, Opens::Every) => other.clone(),
            (Opens::Only { projects, workspaces }, Opens::Only { projects: theirs, workspaces: their }) => {
                Opens::Only {
                    projects: projects.intersection(theirs).cloned().collect(),
                    workspaces: workspaces.intersection(their).cloned().collect(),
                }
            }
        }
    }
}
