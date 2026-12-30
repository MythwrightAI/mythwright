//! Why git was never asked, where what was to start it behind its wall ended
//! for want of that wall ([`never_asked`]).
//!
//! That the system holds such a wall was tried as the daemon started
//! ([`super::can`]). A disk mounted since can be one that no holder shows only
//! to read, and then every start is refused, however often it is asked again. A
//! program at work that changes something in the repository has a start refused
//! too, and there asking again is all it takes. So the trial is made once more,
//! which gives nothing of the repository to be changed:
//!
//! - **It holds.** It was the repository. Where a link is still in the place that
//!   was to be shown, whoever asked is told to see to that; and else to ask again.
//! - **It fails for a mount.** The system holds this wall no more: that is kept,
//!   as what a start finds out is, and git has the look alone from then on. The
//!   one that met it is not asked again by itself, so that somebody is told.
//! - **It fails for anything else.** Nothing is kept. As the daemon starts,
//!   nothing of it is at work behind a wall; now something may be, and could use
//!   up what the system allows, or move the folder a mount is in, just to have
//!   git go on with less to hold it. Git is not asked, then or later, until a
//!   trial holds or the factory is started again.

use std::path::{Path, PathBuf};
use std::process::Output;

use kernel::whole;

use super::{TRIED, tries};
use crate::Walls;
use crate::repository::common_of;
use crate::wall::apart::{PRIVATE, plain};
use crate::wall::opens::{SAYS, WAS_TO_SHOW};

/// How the words of what holds a wall begin.
const HOLDER_SAYS: &str = "bwrap: ";

/// Why git was never asked, where what was started behind a wall of `walls` for
/// `project` ended as `ran` for want of it: something it shows went, or another
/// was put in its place, or the system holds no such wall any more. What it ended
/// with is then no answer of git's.
///
/// It may start a wall to find out, and waits for that.
pub fn never_asked(walls: &Walls, project: &Path, ran: &Output) -> Option<String> {
    let said = String::from_utf8_lossy(&ran.stderr);
    let line = said.lines().map(str::trim).find(|line| !line.is_empty())?;
    if ran.status.code() != Some(1) || ![SAYS, HOLDER_SAYS].iter().any(|says| line.starts_with(says)) {
        return None;
    }
    Some(match again(walls, project) {
        Again::Holds => led(line).map_or_else(|| raced(&plain(line)), |link| by_a_link(project, &link)),
        Again::Lost(why) => lost(&why),
        Again::Unsure(why) => unsure(&why),
    })
}

/// What the trial comes to, made again.
enum Again {
    Holds,
    /// The system holds this wall no more, which is kept.
    Lost(String),
    /// It failed, for what may be the doing of a program at work.
    Unsure(String),
}

fn again(walls: &Walls, project: &Path) -> Again {
    let Walls::Held(holder) = walls else { return Again::Holds };
    let known = TRIED.lock().expect("walls lock").get(holder).cloned();
    // Another git met it before this one, and found out.
    if let Some(Err(why)) = known {
        return Again::Lost(why);
    }
    // Whoever asks meanwhile whether it is held is not kept waiting: two that meet
    // it at once each try, and come to the same.
    let Err(why) = tries(walls) else { return Again::Holds };
    if !by_the_system(&why, project) {
        return Again::Unsure(why);
    }
    let why = cannot(holder, &why);
    TRIED.lock().expect("walls lock").insert(holder.clone(), Err(why.clone()));
    Again::Lost(why)
}

/// That `holder` cannot hold this wall, for what it said (`why`).
pub(super) fn cannot(holder: &Path, why: &str) -> String {
    let mount = mount_in(why).map(|(at, _)| format!(" (what is mounted at `{}`)", at.display()));
    format!(
        "`{}` holds other walls here, and could not show the whole device only to read: {why}{}",
        holder.display(),
        mount.unwrap_or_default()
    )
}

/// The mount that a holder said it could not show only to read, by its own name
/// on the device, and the system's words for why.
fn mount_in(why: &str) -> Option<(PathBuf, &str)> {
    let (said, system) = why.strip_prefix(HOLDER_SAYS)?.rsplit_once(": ")?;
    // `… remount "<at>": …` of one in what it lays, and `… remount readonly on <at>: …`.
    let (_, at) = said.split_once("remount ")?;
    let at = match at.split_once('"') {
        Some((_, quoted)) => quoted.rsplit_once('"')?.0,
        None => at.strip_prefix("readonly on ")?,
    };
    let at = [PRIVATE, "/newroot"].iter().find_map(|view| at.strip_prefix(view)).unwrap_or(at);
    at.starts_with('/').then(|| (at.into(), system))
}

/// What a system says of a mount that it, or whatever keeps that mount, will not
/// have changed. No other word is taken for that: what is not there, or is no
/// mount, may have been moved just then by a program that may change the folder
/// around it, and what is used up may have been by one too.
///
/// Nor is `Permission denied`: a program at work can close a folder of its own
/// around a mount (`chmod 000`). bubblewrap 0.11.1 made the wall all the same;
/// 0.12 and later were not tried. Where it is said, a commit that stops with a
/// reason is better than git without its wall.
const THE_SYSTEMS: [&str; 5] = [
    "Operation not permitted",
    "Transport endpoint is not connected",
    "Stale file handle",
    "Input/output error",
    "Host is down",
];

/// Whether the trial failed so for a mount, and for one that is not in `project`
/// or its repository, where a program at work may change what is around it.
fn by_the_system(why: &str, project: &Path) -> bool {
    let its = [whole::whole(project).ok(), common_of(project)];
    mount_in(why).is_some_and(|(at, system)| {
        THE_SYSTEMS.contains(&system) && !its.iter().flatten().any(|its| at.starts_with(its))
    })
}

/// The link that is still in the place which could not be opened to be shown, or
/// on the way to it. Such a place is planned with every link followed.
fn led(line: &str) -> Option<PathBuf> {
    let (place, _) = line.strip_prefix(SAYS)?.strip_prefix('`')?.split_once(WAS_TO_SHOW)?;
    let mut way: Vec<&Path> = Path::new(place).ancestors().collect();
    way.reverse();
    way.into_iter().find(|at| at.is_symlink()).map(Path::to_path_buf)
}

fn by_a_link(project: &Path, link: &Path) -> String {
    let wanted = match std::fs::metadata(link) {
        Ok(to) if to.is_dir() => "folder",
        Ok(_) => "file",
        Err(_) => "folder or file",
    };
    let inside = whole::whole(project).is_ok_and(|project| link.starts_with(project));
    // The repository's own folder, kept elsewhere.
    let or = if inside { "" } else { ", or have the `.git` file that names it name where it leads" };
    format!(
        "git was not asked, and nothing was changed: `{}` is a link, and has to be the {wanted} itself, since the wall \
         the daemon's git writes behind shows nothing by way of a link. Put the {wanted} itself in its place{or}",
        link.display()
    )
}

/// The wall was not made, and as far as can be told for what a program did.
pub(super) fn raced(why: &str) -> String {
    format!(
        "git was not asked, and nothing was changed: the wall it writes behind could not be made ({why}). As far as \
         can be told, another program at work was changing something in the repository just then: ask again once that \
         has ended"
    )
}

fn lost(why: &str) -> String {
    format!(
        "git was not asked, and nothing was changed: this system no longer holds the wall it writes behind ({why}). \
         Ask again, and git goes on with less to hold it: it has no wall then, and only looks for links in the \
         repository before it writes. To have the wall back, unmount what is in the way and start the factory again \
         (`{} help wall`)",
        brand::CLI
    )
}

fn unsure(why: &str) -> String {
    format!(
        "git was not asked, and nothing was changed: the wall it writes behind could not be made, and neither could one \
         that gives nothing of the repository to be changed ({why}). A program at work may have used up what the \
         system allows, or have moved what is mounted in a folder of its own: ask again once it has ended. Where that \
         does not help, start the factory again, which finds out anew whether such a wall is held here"
    )
}
