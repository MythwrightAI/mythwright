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

/// Shows the lanes of `project`, a repository, to a command, which may change
/// all of the project: each that is there is its to change, but for the file
/// that says where its repository is. One made later is in the folder that is
/// only read, that file with it. The checkouts of what is built are shown the
/// same way; one that works in such a checkout is given that one and reads
/// the others, any of which may be made anew just as it starts.
pub(crate) fn show_worktrees(shown: &mut Shown, project: &Path) -> Result<(), Unheld> {
    holds(project)?;
    show_those_in(shown, project, LANES, |_| true);
    let own = build_in(shown, &project.join(BUILDS));
    let its = |build: &Path| own.as_deref().is_none_or(|own| whole::whole(build).is_ok_and(|at| at == own));
    show_those_in(shown, project, BUILDS, its);
    Ok(())
}

/// The checkout in `builds` that the program works in, or in a folder of.
pub(super) fn build_in(shown: &Shown, builds: &Path) -> Option<PathBuf> {
    let builds = is_folder(builds).then(|| whole::whole(builds).ok())??;
    shown.work().ancestors().find(|dir| dir.parent() == Some(&*builds)).map(Path::to_path_buf)
}

/// Shows the worktrees in the folder `all` of `project`, which is only read; each
/// that is there and is `its` is given back on top of it, but for the file that
/// says where its repository is. One with no such file yet is being made: the
/// file, once there, would be the program's to change. So would one that is a
/// link.
fn show_those_in(shown: &mut Shown, project: &Path, all: &str, its: impl Fn(&Path) -> bool) {
    shown.read_within(project, Path::new(all));
    for entry in std::fs::read_dir(project.join(all)).into_iter().flatten().flatten() {
        let (worktree, own) = (entry.path(), Path::new(all).join(entry.file_name()));
        if is_folder(&worktree) && is_file(&worktree.join(".git")) && its(&worktree) {
            shown.change_within(project, &own);
            shown.read_within(project, &own.join(".git"));
        }
    }
}
