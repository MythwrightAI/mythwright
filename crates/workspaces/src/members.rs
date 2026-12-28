//! What placing and making do to who opens a project (decision 0012, `people::membered`): a project made is given
//! its maker and its workspace's default in the write that places it, a workspace made is given its members in the
//! write that makes it, and a project moved, or a workspace removed into another, says who gains and loses each
//! project, in the write that moves them.

use journal::Writing;
use kernel::{Principal, Source};
use people::Membered;

use crate::Workspace;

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
