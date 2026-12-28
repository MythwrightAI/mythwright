//! What placing and making do to who opens a project (decision 0012, `people::membered`): a project made is given
//! its maker and its workspace's default in the write that places it, a workspace made is given its members in the
//! write that makes it, and a project moved, or a workspace removed into another, says who gains and loses each
//! project, in the write that moves them. And what a workspace is to whoever asks for one ([`Workspaces::asked`],
//! [`seen`]), who may change it ([`Workspaces::asked_to_change`]), and what they are told of a name that is taken.

use journal::Writing;
use kernel::{Error, Principal, Result, Source};
use people::Membered;

use crate::{Workspace, Workspaces};

impl Workspaces {
    /// The workspace `said` names, by its id or by what it is called, as `by` is shown it ([`Workspaces::shown_to`]):
    /// the one finder for every door somebody asks for a workspace at. One they are not shown is refused as one that is
    /// not there (decision 0012, D8), in the word it was asked by: its id beside its name would say that it is.
    pub async fn asked(&self, said: &str, by: &Principal) -> Result<Workspace> {
        let found = self.get(said).await?;
        if seen(found.clone(), by).is_none() {
            return Err(Error::not_found(format!("there is no workspace `{said}`")));
        }
        self.shown_to(found, by).await
    }

    /// The workspace `said` names, as [`Workspaces::asked`] finds it, for somebody who is to change it itself: arrange
    /// its tree, call it something else, take it away. Those are its people's to do. Whoever is only shown it, because
    /// they open a project of it, is refused plainly: they know that it is there.
    pub async fn asked_to_change(&self, said: &str, by: &Principal) -> Result<Workspace> {
        let found = self.asked(said, by).await?;
        if !by.opens.workspace_opened(&found.id) {
            return Err(Error::denied(format!(
                "you open a project of the workspace `{said}` and not the workspace itself, which its people arrange, \
                 rename and remove: ask one of its people to let you in"
            )));
        }
        Ok(found)
    }

    /// What calling a workspace `name` is refused with, where the one whose id is `other` reads the same. Names are the
    /// whole factory's, so that one is taken has to be said; which has it, and what that one is called now, only to
    /// whoever is shown it.
    pub(crate) async fn taken(&self, name: &str, other: &str, by: &Principal) -> Error {
        match self.asked(other, by).await {
            Ok(other) => Error::conflict(format!(
                "there is already a workspace called `{}`, and two would read the same: call this one something \
                 other than `{name}`",
                other.name
            )),
            Err(_) => Error::conflict(format!("`{name}` is taken: call this one something else")),
        }
    }
}

/// [`crate::place_new`], with what a project made is given of who opens it: what `studio` hands its projects.
pub fn place_new_with(
    membered: Membered,
) -> impl Fn(&mut Writing<'_>, &str, Option<&str>, &Source) -> rusqlite::Result<()> + Send + Sync + 'static {
    move |writing, project, asked, by| {
        crate::place_new(writing, project, asked, by)?;
        let placed: Option<String> =
            journal::optional(
                writing.transaction().query_row(crate::OF_PROJECT, [project], |row| row.get(0)),
            )?;
        membered.made_project(writing, project, placed.as_deref(), by)
    }
}

/// [`crate::place_new`], for a project given back from the Trash: who is named on it, and whether it is open to its
/// workspace, are as they were as it was removed (card 1875). What `studio` hands its projects.
pub fn place_back_with(
    membered: Membered,
) -> impl Fn(&mut Writing<'_>, &str, Option<&str>, &Source) -> rusqlite::Result<()> + Send + Sync + 'static {
    move |writing, project, asked, by| {
        crate::place_new(writing, project, asked, by)?;
        let placed: Option<String> =
            journal::optional(
                writing.transaction().query_row(crate::OF_PROJECT, [project], |row| row.get(0)),
            )?;
        if let Some(placed) = placed {
            membered.placed(writing, project, &placed);
        }
        Ok(())
    }
}

/// [`crate::forget_project`], with the project in no workspace for who opens it: what `studio` hands its projects.
/// It answers the channels it made the workspace's own.
pub fn forget_with(
    membered: Membered,
) -> impl Fn(&mut Writing<'_>, &str, &Source) -> rusqlite::Result<Vec<String>> + Send + Sync + 'static {
    move |writing, project, by| {
        let moved = crate::forget_project(writing, project, by)?;
        membered.forgot(writing, project);
        Ok(moved)
    }
}

/// `workspace` as `by` may see it (decision 0012, D8): listed to its members and to whoever opens a project of it,
/// with only the projects they open, and its own channels only to its members. Nothing, to anybody else.
pub fn seen(mut workspace: Workspace, by: &Principal) -> Option<Workspace> {
    workspace.projects.retain(|project| by.opens(project));
    if by.opens.workspace_opened(&workspace.id) {
        return Some(workspace);
    }
    workspace.channels.clear();
    (!workspace.projects.is_empty()).then_some(workspace)
}
