//! What an agent that may commit in a card's worktree is shown to change of the
//! repository: new objects, the worktree's own part, and the folder of the
//! branch the card is worked on, with that of what the branch was at.
//!
//! **Which branch that is comes from the factory** and not from the worktree.
//! The part's `HEAD` says a branch too, and is the agent's to write: a turn could
//! have it name the project's own branch, or a way out of the repository, and the
//! next would be shown that to change. So the name is the one written down for the
//! card in [`NAMES`], else the one a factory from before wrote in the settings,
//! else as always (`places::branched`, which writes and reads them the same way).
//! None of the three is any program's to change. It holds in the middle of a
//! rebase as well, when `HEAD` names no branch.
//!
//! **And each is shown by its own name, from the project down.** Whoever may
//! change what is around a link says where it leads. So where one is on the way,
//! a person's as well, since nothing tells the two apart, the repository is only
//! read, and it is said why.

use std::path::{Component, Path, PathBuf};

use kernel::whole;

use super::seen::{A_PATH, Seen, a_link_to, said_in};
use super::{BUILDS, LANES, NAMES, PARTS, SETTINGS, part_as_it_is};
use crate::Shown;

/// What the branch of a card is called before the card's own name, and the
/// section of the settings its name was once kept in (`places::BRANCHES`).
const BRANCHES: &str = "lane";

/// Shows `own`, the part of the worktree `lane`, and what else a commit there
/// writes, to be changed. The repository around it is only read. Where some of it
/// cannot be shown so, nothing is, and it is said why.
pub(super) fn show(shown: &mut Shown, project: &Path, lane: &Path, own: &Path) -> Result<(), String> {
    let git = Path::new(".git");
    let part = git.join(PARTS).join(own.file_name().unwrap_or_default());
    let mut written = vec![git.join("objects"), part.clone()];
    if let Some(branch) = branch_of(project, lane)? {
        // With those named beside it: a ref is written by a file beside it being given its name.
        let beside = Path::new("refs/heads").join(branch.parent().unwrap_or(Path::new("")));
        written.push(git.join(&beside));
        written.push(git.join("logs").join(beside));
    }
    by_no_link(project, &written)?;
    shown.read_within(project, git);
    written.iter().for_each(|within| shown.change_lane_git(project, within));
    part_as_it_is(shown, project, &part);
    Ok(())
}

/// Whether nothing on the way to any of `all`, each said from the top of
/// `project`, is a link; what is in the way, where one is.
pub(super) fn by_no_link(project: &Path, all: &[PathBuf]) -> Result<(), String> {
    let Some(link) = all.iter().find_map(|within| a_link_to(project, within)) else { return Ok(()) };
    let (wanted, or) = match link.ends_with("packed-refs") {
        true => ("file", ""),
        false => {
            ("folder", "; to have it on another disk, mount a folder of that disk there (`mount --bind`)")
        }
    };
    Err(format!(
        "`{}` is a link, and has to be a {wanted} of the repository's own: a program could have it lead anywhere, and \
         the next would be shown what is there. Put the {wanted} itself in its place{or}",
        link.display()
    ))
}

/// The branch that is worked on in `lane`, a worktree of `project`, below
/// `refs/heads`; none in a checkout of what is built, which is on none. Why it
/// is not known, or cannot be shown, otherwise.
fn branch_of(project: &Path, lane: &Path) -> Result<Option<PathBuf>, String> {
    let is_in = |all: &str| {
        let around = lane.parent().and_then(|around| whole::whole(around).ok());
        around
            .is_some_and(|around| whole::whole(project).is_ok_and(|top| whole::same(&around, &top.join(all))))
    };
    if is_in(BUILDS) {
        return Ok(None);
    }
    let item = lane.file_name().and_then(|name| name.to_str()).filter(|_| is_in(LANES));
    let Some(item) = item else {
        return Err(format!(
            "`{}` is a worktree that the factory did not make (its own are in `{LANES}`), so nothing says which branch \
             is to be committed on there. Have the work done in a card's worktree",
            lane.display()
        ));
    };
    let branch = match written_for(project, item) {
        Some(name) => name,
        None => in_settings(project, item)?.unwrap_or_else(|| format!("{BRANCHES}/{item}")),
    };
    let named = PathBuf::from(&branch);
    // It would else be a way to somewhere that is no branch.
    if !named.components().all(|part| matches!(part, Component::Normal(_))) {
        return Err(format!(
            "the branch of `{item}` is said to be called `{branch}`, which is no name of a branch. Say it anew: the file \
             `.git/{NAMES}/{item}` has it, or the repository's settings (`{BRANCHES}.{item}.branch`)"
        ));
    }
    Ok(Some(named))
}

/// The name written down for the branch of `item`, read by no link.
fn written_for(project: &Path, item: &str) -> Option<String> {
    let said = said_in(&project.join(".git").join(NAMES), item, A_PATH).ok()?.ok()?;
    Some(String::from_utf8_lossy(&said).trim().to_string()).filter(|name| !name.is_empty())
}

/// The name of it in the repository's settings, as git wrote it there; an error
/// where it is there in a way that takes git to read.
fn in_settings(project: &Path, item: &str) -> Result<Option<String>, String> {
    let settings = match said_in(&project.join(".git"), "config", SETTINGS) {
        Ok(Ok(said)) => said,
        Ok(Err(Seen::Nothing)) => return Ok(None),
        // Where they are a link, or cannot be read, who asks git is told what it says.
        Ok(Err(_)) | Err(_) => {
            return Err(
                "the repository's settings (`.git/config`) could not be read, and may say which branch is \
                        worked on here. Let whoever runs the factory read that file"
                    .into(),
            );
        }
    };
    let settings = String::from_utf8_lossy(&settings);
    let (mut its, mut name) = (false, None);
    let lower = |text: &str| text.to_ascii_lowercase();
    for line in settings.lines().map(str::trim) {
        if let Some(head) = line.strip_prefix('[') {
            let (section, rest) = head.split_once([' ', '\t']).unwrap_or((head, ""));
            let of_ours = section.eq_ignore_ascii_case(BRANCHES);
            its = of_ours && rest.trim_start() == format!("\"{item}\"]");
            // One written another way than git writes it: as `[lane.shop-1]`, or with more on its line.
            let odd =
                lower(section).starts_with(&format!("{BRANCHES}.")) || of_ours && !rest.ends_with("\"]");
            if odd && lower(line).contains(&lower(item)) {
                return Err(unread(item));
            }
        } else if its
            && let Some((key, said)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("branch")
        {
            name = Some(said.trim().to_string());
        }
    }
    match name {
        Some(name) if name.contains(['"', '\\', '#', ';']) => Err(unread(item)),
        name => Ok(name.filter(|name| !name.is_empty())),
    }
}

fn unread(item: &str) -> String {
    format!(
        "the repository's settings say what the branch of `{item}` is called (`{BRANCHES}.{item}.branch`) in a way that \
         is not read here. Write it plainly: `git config {BRANCHES}.{item}.branch <name>`"
    )
}
