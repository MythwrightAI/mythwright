//! What a program is shown of the folders of a project that worktrees are made
//! in: that of its cards and that of what is built. Whoever works in the project
//! may change all around them, so each is shown by its own name, from the project
//! down.

use std::path::{Path, PathBuf};

use kernel::whole;

use super::seen::Seen;
use super::{BUILDS, LANES, Only, Unheld, builds_of, in_the_way, is_apart, is_file, is_folder, lanes_of};
use crate::Shown;

/// Has the folders in `project` that worktrees are made in be there, where a wall
/// can hold them and what says which repository the project is; what is in the
/// way, where one is a link.
fn holds(project: &Path) -> Result<(), Unheld> {
    let found = match Seen::at(&project.join(".git")) {
        is @ Seen::Link => Err(in_the_way(".git", is, "folder")),
        _ => lanes_of(project).and_then(|_| builds_of(project)),
    };
    found.map(drop).map_err(|why| Unheld { only: Only::Project, why })
}

/// Shows `project`, a repository, to an agent's program that works in all of
/// it and may change it: but for the folders cards are worked in, the first
/// of them too, which may be made as it works, and those that what is built
/// is checked out in. Where they cannot be held the project is only read,
/// nothing behind a link is looked at, and it says why.
pub fn show_whole(shown: &mut Shown, project: &Path) -> Option<Unheld> {
    match holds(project) {
        Ok(()) => {
            shown.change(project);
            [LANES, BUILDS].iter().for_each(|name| shown.read_within(project, Path::new(name)));
            None
        }
        Err(unheld) => {
            shown.read(project);
            Some(unheld)
        }
    }
}

/// Shows the folders of `project` that worktrees are made in to a program
/// that only reads them, or to one of a project with no repository: each
/// that is a folder of the project's own, and nothing of where a link leads.
pub fn show_apart(shown: &mut Shown, project: &Path) {
    let folders = [LANES, BUILDS].into_iter().filter(|name| is_folder(&project.join(name)));
    folders.for_each(|name| shown.read_within(project, Path::new(name)));
}

/// Why `folder`, which a program was given to work in, is only read by it:
/// it is behind a link in the place of a folder of `project` that worktrees
/// are made in.
pub fn behind_a_link(project: &Path, folder: &Path) -> Option<Unheld> {
    [LANES, BUILDS].into_iter().find_map(|name| {
        let why = is_apart(project, name).err()?;
        let led = whole::whole(&project.join(name)).ok()?;
        whole::within(folder, &led).then_some(Unheld { only: Only::Place, why })
    })
}

/// Shows the lanes of `project`, a repository, and the checkouts of what is
/// built to a command, which may change all around them. The one it works in is
/// its to change, but for the file that says where its repository is, and it
/// reads the others: so what is laid does not grow with how many there are, and
/// none of them can be in its way as it is made or taken away.
pub(crate) fn show_worktrees(shown: &mut Shown, project: &Path) -> Result<(), Unheld> {
    holds(project)?;
    [LANES, BUILDS].iter().for_each(|all| show_its_own(shown, project, all));
    Ok(())
}

/// The worktree in the folder `all` that the program works in, or in a folder of.
pub(super) fn worktree_in(shown: &Shown, all: &Path) -> Option<PathBuf> {
    let all = is_folder(all).then(|| whole::whole(all).ok())??;
    shown.work().ancestors().find(|dir| dir.parent() == Some(&*all)).map(Path::to_path_buf)
}

/// Shows the folder `all` of `project` to be read, and the worktree in it that
/// the program works in given back on top of that, but for the file that says
/// where its repository is. One with no such file yet is being made: the file,
/// once there, would be the program's to change. So would one that is a link.
fn show_its_own(shown: &mut Shown, project: &Path, all: &str) {
    shown.read_within(project, Path::new(all));
    let own = worktree_in(shown, &project.join(all));
    let Some(own) = own.and_then(|own| Some(Path::new(all).join(own.file_name()?))) else { return };
    let worktree = project.join(&own);
    if is_folder(&worktree) && is_file(&worktree.join(".git")) {
        shown.change_within(project, &own);
        shown.read_within(project, &own.join(".git"));
    }
}
