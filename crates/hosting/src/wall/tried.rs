//! Whether a wall can be held on this device, found out by holding one.
//!
//! It is the very shape that is used that is tried: opened and handed on by this
//! program ([`super::opens`]), and three holders one inside another
//! ([`super::apart`]). It goes by trying and by no version: a system may have
//! mended an older holder. And it shows what of the system a real wall shows,
//! never the whole device, where one odd mount that no wall would show could
//! make every wall here look impossible.
//!
//! Where that does not work, less is tried, only to say what is missing. A wall
//! is never made of less.

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

use super::{Shown, Walls, opens};

/// What the holder says it is, where it is asked.
fn version(holder: &Path) -> String {
    let said = started(&[holder.into(), "--version".into()], None);
    said.ok().filter(|said| !said.is_empty()).unwrap_or_else(|| "of a version it does not say".into())
}

/// Starts `words` and waits for it: what it printed, or why it did not do.
fn started(words: &[OsString], reads: Option<&Path>) -> Result<String, String> {
    let input = match reads.map(std::fs::File::open) {
        Some(Ok(file)) => Stdio::from(file),
        _ => Stdio::null(),
    };
    let ran = Command::new(&words[0]).args(&words[1..]).stdin(input).stderr(Stdio::piped()).output();
    let ran = ran.map_err(|err| format!("it could not be started: {err}"))?;
    if ran.status.success() {
        return Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    let why = said.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("it gave no reason");
    Err(super::apart::plain(why).into_owned())
}

/// Does nothing, behind what `words` hold.
fn nothing_behind(mut words: Vec<OsString>) -> Vec<OsString> {
    words.extend(["/bin/sh", "-c", ":"].map(OsString::from));
    words
}

/// Whether `holder` holds a wall here, and in a sentence why not.
pub(super) fn holds(holder: &Path) -> Result<(), String> {
    if !holder.is_file() && !cfg!(target_os = "linux") {
        return Err(format!(
            "a wall is held by bubblewrap's `bwrap`, which only Linux has; there is none at {}",
            holder.display()
        ));
    }
    if !holder.is_file() {
        return Err(format!(
            "the program that holds one, bubblewrap's `bwrap`, is not at {}; it is a package of the system's, usually called `bubblewrap`",
            holder.display()
        ));
    }
    // Something that is handed held open: this program, which every wall shows.
    let mut shown = Shown::starting_in(Path::new("/"));
    if let Some(own) = crate::proc::program() {
        shown.read(own);
    }
    let one = Walls::Held(holder.to_path_buf()).planned(&shown)?;
    let three = opens::words(one.clone(), Vec::new())?;
    let Err(why_three) = started(&nothing_behind(three), None) else { return Ok(()) };

    let at = holder.display();
    if let Err(why) = started(&nothing_behind(one.clone()), None) {
        return Err(format!(
            "`{at}` is here and the system would not let it ({why}). Some systems have to be told to let a program make a namespace of its own; then start the factory again: `{} help wall`",
            brand::CLI
        ));
    }
    // The same, with one thing handed to it: what it reads, which is all that
    // can be handed with nobody else started meanwhile having it too.
    let mut handed = one;
    let ends = handed.len() - 1;
    handed.splice(ends..ends, ["--ro-bind-fd", "0", "/handed"].map(OsString::from));
    if started(&nothing_behind(handed), Some(holder)).is_err() {
        return Err(format!(
            "the program that holds one, `{at}`, is too old: it says it is {}, and cannot be handed what it is to show (`--bind-fd`). Bubblewrap is the system's: update it there, by its package `bubblewrap`, and start the factory again. `{} help wall` says more",
            version(holder),
            brand::CLI
        ));
    }
    Err(format!(
        "this system lets `{at}` hold one wall and no wall within a wall ({why_three}), and a program here is held by three, one inside another, so that none at work beside it can reach the person's files as it starts. The system has to be told to let a program make a namespace within its own; then start the factory again: `{} help wall`",
        brand::CLI
    ))
}
