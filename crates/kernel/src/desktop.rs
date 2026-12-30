//! What `desktop` (the command) opens, as plain values: which window
//! program, told what, and how a folder is put on a person's `PATH` on
//! Windows (`install`).
//!
//! On Windows the window may open onto a factory in WSL or onto one on
//! Windows, and somebody who keeps theirs in WSL wants `desktop` alone to
//! open onto that one. So where nothing says which, the window is told
//! WSL's where WSL is there and no factory has been set up on Windows; said
//! outright, either way is taken as said. Elsewhere the window is told what
//! it was given and decides the rest as it always does.

use std::path::{Path, PathBuf};

/// What `desktop` was given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The daemon's address (`--url`).
    pub url: Option<String>,
    /// A sign-in link `open --link` printed (`--link`).
    pub link: Option<String>,
    /// Onto the factory in WSL, said outright (`--wsl`).
    pub wsl: bool,
    /// Onto a factory on this machine, said outright (`--here`).
    pub here: bool,
    /// The system's own title bar (`--system-frame`).
    pub system_frame: bool,
    /// Start no daemon (`--no-start`).
    pub no_start: bool,
}

/// What the machine it runs on is like, as far as the choice goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// It is Windows.
    pub windows: bool,
    /// `wsl.exe` was found.
    pub wsl: bool,
    /// A factory's data folder is there on this machine: one has been set up here.
    pub data: bool,
    /// The environment names a daemon's address, which the window reads itself.
    pub env_url: bool,
}

/// What the window opens onto, for the one line that says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Onto {
    /// The factory in WSL.
    Wsl,
    /// The daemon a sign-in link is of.
    Link,
    /// A daemon at an address said, or, with none, where the window looks itself.
    Address(Option<String>),
}

/// The window's arguments, and what it opens onto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    pub args: Vec<String>,
    pub onto: Onto,
}

/// Why nothing is opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// `--here` and `--wsl` together.
    HereAndWsl,
    /// `--link` beside `--url`, `--wsl` or `--here`: a link says its daemon itself.
    LinkAndMore,
    /// WSL asked for on Windows, where `wsl.exe` is not found.
    NoWsl,
}

/// What the window is told, given what was asked and what is there.
pub fn opening(asked: &Asked, seen: &Seen) -> Result<Opening, Refused> {
    if asked.here && asked.wsl {
        return Err(Refused::HereAndWsl);
    }
    if asked.link.is_some() && (asked.url.is_some() || asked.wsl || asked.here) {
        return Err(Refused::LinkAndMore);
    }
    if seen.windows && asked.wsl && !seen.wsl {
        return Err(Refused::NoWsl);
    }
    let unsaid = !asked.here && asked.url.is_none() && asked.link.is_none() && !seen.env_url;
    let wsl = asked.wsl || (seen.windows && seen.wsl && !seen.data && unsaid);
    let mut args = Vec::new();
    if let Some(url) = &asked.url {
        args.extend(["--url".to_string(), url.clone()]);
    }
    if let Some(link) = &asked.link {
        args.extend(["--link".to_string(), link.clone()]);
    }
    if wsl {
        args.push("--wsl".to_string());
    }
    if asked.system_frame {
        args.push("--system-frame".to_string());
    }
    if asked.no_start {
        args.push("--no-start".to_string());
    }
    let onto = match (&asked.link, wsl) {
        (Some(_), _) => Onto::Link,
        (None, true) => Onto::Wsl,
        (None, false) => Onto::Address(asked.url.clone()),
    };
    Ok(Opening { args, onto })
}

/// The window's program: the first of `names` (each with `suffix`, `.exe`
/// on Windows) that `is_file` finds in the first of `places` that has one.
/// The places are where the running command is, then the installed copy;
/// the names are the window's in a package and in a copy `cargo xtask
/// install` made.
pub fn window_program(
    places: &[PathBuf],
    names: &[&str],
    suffix: &str,
    is_file: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    places
        .iter()
        .flat_map(|place| names.iter().map(move |name| place.join(format!("{name}{suffix}"))))
        .find(|path| is_file(path))
}

/// What an install on Windows says last: that `bin`, the folder of the
/// command `cli`, is on the user's `Path`, put there now (`added`) or before,
/// and what to run next. That is the window only where the copy that was
/// installed holds its program (`window`), and the factory itself otherwise.
pub fn on_path_said(bin: &str, added: bool, cli: &str, window: bool) -> String {
    let next = if window {
        format!("`{cli} desktop` opens the window")
    } else {
        format!("`{cli} up` starts the factory")
    };
    if added {
        format!("  {bin} is added to your Path. A PowerShell opened from now on finds `{cli}`: {next}.")
    } else {
        format!("  {bin} is on your Path already: {next}.")
    }
}

/// A folder as a `PATH` on Windows compares it: in any case, with no quotes
/// around it and no `\` or `/` after it.
fn plain(folder: &str) -> String {
    folder.trim().trim_matches('"').trim_end_matches(['\\', '/']).to_lowercase()
}

/// `path` (a `PATH` as Windows keeps it, `;` between folders) with `folder`
/// added at its end, or `None` where it holds that folder already.
pub fn with_folder(path: &str, folder: &str) -> Option<String> {
    let wanted = plain(folder);
    if path.split(';').any(|there| plain(there) == wanted) {
        return None;
    }
    let kept = path.trim_end_matches(';');
    Some(if kept.trim().is_empty() { folder.to_string() } else { format!("{kept};{folder}") })
}

/// What `reg query <key> /v <name>` printed of the value `name`: its kind
/// (`REG_EXPAND_SZ`, `REG_SZ`) and its text, which may be empty.
pub fn registry_value<'a>(said: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    said.lines().find_map(|line| {
        let line = line.trim_start().trim_end_matches('\r');
        let (named, rest) = line.split_once(char::is_whitespace)?;
        if !named.eq_ignore_ascii_case(name) {
            return None;
        }
        let rest = rest.trim_start();
        let (kind, value) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        kind.starts_with("REG_").then(|| (kind, value.trim_start()))
    })
}
