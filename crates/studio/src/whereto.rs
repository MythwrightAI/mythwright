//! Where a channel, a page or a project is to be made or moved, asked of whoever asks (cards 1847 and 1854; decision
//! 0012, D1 and D8): one question for every door that names the place in its body. A route that names a project in its
//! path is held to who opens it before its handler (`api::doors`); one that names where a thing goes in its body asks
//! here, before it makes or moves anything and before any answer that could tell a place that is there from one that is
//! not.

use kernel::{Error, ErrorKind, Principal, Result};

use crate::{Belongs, Studio};

/// What is to be made or moved there: it is refused in words of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    Channel,
    Page,
    Project,
}

/// Where `goes` is to be made or moved, asked as `who`: the id of the project or the workspace that is said, or of the
/// usual workspace where neither is, and none only while the factory has no workspace.
///
/// A project `who` does not open, and a workspace they are not shown, are answered as one nobody has, in the words it
/// was asked by: never by the id a workspace has beside its name, nor by the id a project has now where this is one it
/// had. A workspace they are shown only because they open a project of it is refused plainly: they know it is there,
/// and what is its own is its members'.
pub async fn opened(
    studio: &Studio,
    goes: Goes,
    belongs: Belongs<'_>,
    who: &Principal,
) -> Result<Option<String>> {
    match belongs {
        Belongs::Nothing => {
            let usual = studio.workspaces.usual().await?;
            unsaid(goes, usual.as_deref().map_or(Belongs::Nothing, Belongs::Workspace), who)?;
            Ok(usual)
        }
        Belongs::Project(project) if !who.opens(project) => {
            Err(Error::not_found(format!("there is no project `{project}`")))
        }
        Belongs::Project(project) => Ok(Some(studio.projects.get(project).await?.id)),
        Belongs::Workspace(workspace) => match studio.workspaces.asked(workspace, who).await {
            Ok(shown) if who.opens.workspace_opened(&shown.id) => Ok(Some(shown.id)),
            Ok(_) => Err(only_shown(goes, workspace)),
            Err(refused) if refused.kind == ErrorKind::NotFound => {
                Err(Error::not_found(format!("there is no workspace `{workspace}`")))
            }
            Err(refused) => Err(refused),
        },
    }
}

/// Asks the same of where `goes` goes when nobody says: `place` is the usual workspace for one being made, and what a
/// conversation belongs to for one being opened as a channel. Whoever does not open it is told to say a place, and not
/// which this one is: they did not name it, and may not know it is there.
pub fn unsaid(goes: Goes, place: Belongs<'_>, who: &Principal) -> Result<()> {
    let open = match place {
        Belongs::Nothing => true,
        Belongs::Project(project) => who.opens(project),
        Belongs::Workspace(workspace) => who.opens.workspace_opened(workspace),
    };
    if open {
        return Ok(());
    }
    let what = match goes {
        Goes::Channel => "channel",
        Goes::Page => "page",
        Goes::Project => {
            return Err(Error::denied(
                "with no `workspace` said, this project would go to one you do not open: say a `workspace` that you do",
            ));
        }
    };
    Err(Error::denied(format!(
        "with no `project` and no `workspace` said, this {what} would go to a place you do not open: say a `project` \
         or a `workspace` that you do"
    )))
}

/// How a workspace somebody is only shown is refused, by the word they said it by.
fn only_shown(goes: Goes, workspace: &str) -> Error {
    let own = match goes {
        Goes::Channel => "channels",
        Goes::Page => "pages",
        Goes::Project => {
            return Error::denied(format!(
                "you open a project of the workspace `{workspace}` and not the workspace itself, where its people make \
                 projects: say a `workspace` you are one of the people of, or ask one of its people to let you in"
            ));
        }
    };
    Error::denied(format!(
        "you open a project of the workspace `{workspace}` and not the workspace itself, whose own {own} are for its \
         people: say a `project` of it, or ask one of its people to let you in"
    ))
}
