//! What is started in place of a wall's holder: this program, which opens all
//! that the wall shows and becomes the first of the three holders
//! ([`super::apart`]).
//!
//! A holder that is told a path follows it once more, and by then it may lead
//! elsewhere. So it is handed what it is to show, held open. The daemon cannot
//! hand it that: whatever it lets one program have open, every other that it
//! starts in that moment has too. This program is started for one wall, with one
//! thread, and starts nothing. It opens each path by no link
//! ([`crate::opened::by_no_link`]), lets what it opened be handed on, and is the
//! holder from then on, by the same number and in the same group. Behind the
//! wall nothing of it is open: the holder closes what it has laid.
//!
//! The names of this start's private places are made here, right before that, so
//! that whoever asked for the start does not know them either.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The word this program is started with, after [`crate::wrapped::WRAPS`].
pub const FLAG: &str = "--wall";
/// Before each place that is laid as late as it can be.
const LAST: &str = "--last";

/// How this program's own words begin where a wall is not made.
pub const SAYS: &str = "wall: ";
/// What follows a place, begun with a backtick, that could not be opened: by it
/// the place is read back (`crate::written`).
pub(crate) const WAS_TO_SHOW: &str = "`, which it was to show, ";

/// Where a program is that answers [`FLAG`], for one that is not the factory's.
static INSTEAD: OnceLock<PathBuf> = OnceLock::new();

/// Says where a program is that is started in this one's place to open what a
/// wall shows. For a program that holds a factory inside it and cannot be started
/// again as this one (a test's): the same rule as for the wrapper
/// ([`crate::wrapped::own`]). Said once; unsaid there, no wall is held.
pub fn opened_by(program: &Path) {
    let _ = INSTEAD.set(program.to_path_buf());
}

/// The words that have a wall made of `plan`, which ends with the `--` that the
/// program and its arguments follow.
pub(super) fn words(plan: Vec<OsString>, last: Vec<PathBuf>) -> Result<Vec<OsString>, String> {
    let own = match INSTEAD.get() {
        Some(instead) => instead.as_path(),
        None => crate::wrapped::own()?,
    };
    let mut words: Vec<OsString> = vec![own.into(), crate::wrapped::WRAPS.into(), FLAG.into()];
    words.extend(last.into_iter().flat_map(|place| [LAST.into(), place.into()]));
    words.push("--".into());
    words.extend(plan);
    Ok(words)
}

/// Becomes the first holder of the wall that `words` say, the ones after
/// [`FLAG`]. It comes back only where that could not be: with the code to end
/// with, what is in the way having been said.
#[cfg(unix)]
pub(crate) fn becomes(words: &[OsString]) -> i32 {
    match first(words) {
        Ok(never) => match never {},
        Err(why) => {
            eprintln!("{SAYS}{why}");
            1
        }
    }
}

#[cfg(not(unix))]
pub(crate) fn becomes(_: &[OsString]) -> i32 {
    eprintln!("{SAYS}none is held on this system");
    1
}

#[cfg(unix)]
fn first(words: &[OsString]) -> Result<std::convert::Infallible, String> {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;

    use super::apart::{Handed, Plan};

    let (mut last, mut rest) = (Vec::new(), words);
    while let [word, place, after @ ..] = rest
        && word == LAST
    {
        last.push(PathBuf::from(place));
        rest = after;
    }
    let plan = match rest {
        [ends, plan @ ..] if ends == "--" => plan,
        _ => return Err("this is how this program makes a wall for itself, and no command to give it".into()),
    };
    // The first `--` of the plan is its end: a path is always written from the top.
    let ends = plan.iter().position(|word| word == "--").ok_or("the plan of the wall does not end")?;
    let (plan, program) = plan.split_at(ends + 1);
    let holder = plan[0].clone();
    let plan = Plan::read(plan)?;

    // What is covered is opened by nobody, and a link there would have something else be.
    for path in plan.covers() {
        match crate::opened::by_no_link(&path) {
            Err(err) if err.kind() == std::io::ErrorKind::Other => return Err(not_opened(&path, &err)),
            _ => {}
        }
    }
    let paths = plan.opens();
    room_for(paths.len());
    let mut opened = Vec::new();
    for path in paths {
        let one = crate::opened::by_no_link(path).map_err(|err| not_opened(path, &err))?;
        opened.push(one);
    }
    // From here on they are handed to what this process becomes, and there is
    // no other it could start.
    let mut handed = Vec::new();
    for (held, folder) in &opened {
        rustix::io::fcntl_setfd(held, rustix::io::FdFlags::empty())
            .map_err(|err| format!("what it shows could not be handed on: {err}"))?;
        handed.push(Handed { number: held.as_raw_fd().to_string(), folder: *folder });
    }
    let told = plan.threefold(&handed, &last, &mut kernel::id::secret);
    let err = std::process::Command::new(&told[0]).args(&told[1..]).args(program).exec();
    Err(format!("what holds it (`{}`) could not be started: {err}", holder.to_string_lossy()))
}

#[cfg(unix)]
fn not_opened(path: &Path, err: &std::io::Error) -> String {
    match err.kind() {
        std::io::ErrorKind::NotFound => format!("`{}{WAS_TO_SHOW}is not there", path.display()),
        _ => format!("`{}{WAS_TO_SHOW}could not be opened by its own name: {err}", path.display()),
    }
}

/// Lets this process have so many open at once, where it may not have as many
/// yet: a project with some hundred worktrees has several things shown of each.
/// What it becomes keeps that, so it is asked for only where it is needed.
#[cfg(unix)]
fn room_for(paths: usize) {
    use rustix::process::{Resource, getrlimit, setrlimit};
    /// What this process and a holder have open besides.
    const BESIDES: u64 = 64;
    let mut limit = getrlimit(Resource::Nofile);
    let wanted = paths as u64 + BESIDES;
    if limit.current.is_some_and(|now| now < wanted) {
        limit.current = Some(limit.maximum.map_or(wanted, |most| most.min(wanted)));
        let _ = setrlimit(Resource::Nofile, limit);
    }
}
