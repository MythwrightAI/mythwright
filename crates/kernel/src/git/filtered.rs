//! A file that one of the person's filters was to change on its way into the
//! repository, and could not, is never taken in as it is.
//!
//! A filter is a command in the person's git settings (`filter.<name>.clean`,
//! or `.process`), and `.gitattributes` says for which files it is. One takes
//! secrets out, another puts what is large in a store. Where it fails, git by
//! itself takes the file in unchanged and ends well, unless the settings say
//! that the filter is `required`. So each git of the daemon's that takes files
//! in ([`takes_in`]) is told that every filter is, which the settings say
//! nothing of ([`to_require`], [`require`]). Where they say either, that holds.
//!
//! It is git that has to stop, and not whoever reads afterwards what it said:
//! by then the file is in the index as it is, and git, asked once more, takes
//! it for unchanged and asks no filter of it. Stopped so, git writes no index.

use std::collections::BTreeMap;
use std::process::Command;

use super::word_on;

/// What git is asked for what the settings say of filters. Read by
/// [`to_require`].
pub const FILTERS: &[&str] = &["config", "-z", "--get-regexp", r"^filter\."];

/// The variable [`require`] says `true` in, for a filter whose name `-c` would
/// cut in two.
const REQUIRED: (&str, &str) = ("FACTORY_FILTER_REQUIRED", "true");

/// Whether what is asked takes files of the worktree into the repository, and
/// so has the person's filters change them: something new that does is said
/// here. A commit does for the paths it names; any other keeps what was put
/// forward before.
pub fn takes_in(asked: &[&str]) -> bool {
    match word_on(asked) {
        ["add", ..] => true,
        ["update-index", said @ ..] => said.contains(&"--add"),
        ["commit", said @ ..] => said.contains(&"--"),
        _ => false,
    }
}

/// What the settings say of one filter: the last word on each counts, as it
/// does for git.
#[derive(Default)]
struct Filter {
    clean: bool,
    process: bool,
    /// Whether they say at all if it is required.
    said: bool,
}

/// The filters git is to be told are required, by name, in what it answered
/// [`FILTERS`] with: how it ended, what it answered and what it said beside
/// that. Each changes a file on its way in, and the settings say nothing of
/// whether it has to. One that only changes it on its way out is left alone:
/// git stops at every file of such a one that is required.
///
/// Where that cannot be told, why nothing is to be taken in.
pub fn to_require(code: Option<i32>, answered: &str, said: &str) -> Result<Vec<String>, String> {
    match code {
        Some(0) => {}
        // It has none.
        Some(1) => return Ok(Vec::new()),
        _ => {
            let why = said.lines().last().unwrap_or("it did not say why");
            return Err(format!("git could not say which filters its settings name: {why}"));
        }
    }
    let mut filters: BTreeMap<&str, Filter> = BTreeMap::new();
    for entry in answered.split('\0') {
        // A setting's name, a line's end and its value; one written with no value has the name alone.
        let (name, value) = entry.split_once('\n').unwrap_or((entry, ""));
        // A filter's own name keeps its capitals, and may have dots in it.
        let Some((filter, what)) = name.strip_prefix("filter.").and_then(|name| name.rsplit_once('.')) else {
            continue;
        };
        let filter = filters.entry(filter).or_default();
        match what {
            "clean" => filter.clean = !value.is_empty(),
            "process" => filter.process = !value.is_empty(),
            "required" => filter.said = true,
            _ => {}
        }
    }
    let unsaid = filters.into_iter().filter(|(_, is)| (is.clean || is.process) && !is.said);
    unsaid
        .map(|(name, _)| match name.contains(char::REPLACEMENT_CHARACTER) {
            // Told of it by another name than it has, git would go on without it.
            true => Err(format!(
                "a filter in the git settings is called `{name}`, which is not all text (UTF-8): git cannot be told \
                 to stop where it fails. Give it another name, there and in `.gitattributes`"
            )),
            false => Ok(name.to_string()),
        })
        .collect()
}

/// Tells `git`, which is not yet told what it is asked, that each of `filters`
/// is required.
pub fn require(git: &mut Command, filters: &[String]) {
    for filter in filters {
        if filter.contains('=') {
            // `-c` ends a setting's name at the first `=`, and this at the last. A git from before 2.31 does not know
            // it, and does nothing at all.
            git.arg(format!("--config-env=filter.{filter}.required={}", REQUIRED.0));
            git.env(REQUIRED.0, REQUIRED.1);
        } else {
            git.arg("-c").arg(format!("filter.{filter}.required={}", REQUIRED.1));
        }
    }
}

/// A file git took nothing in for, as a filter that is required did not change it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfiltered {
    /// The file, from the top of the worktree.
    pub file: String,
    pub filter: String,
}

/// That file, where it is why git stopped, in what it `said`.
pub fn unfiltered(said: &str) -> Option<Unfiltered> {
    said.lines().rev().find_map(|line| {
        let (before, rest) = line.rsplit_once(": clean filter '")?;
        // Whoever asked may have put all git said on one line.
        let (_, file) = before.split_once("fatal: ")?;
        let (filter, _) = rest.split_once("' failed")?;
        Some(Unfiltered { file: file.to_string(), filter: filter.to_string() })
    })
}

impl Unfiltered {
    /// What is said of it, for a person: that nothing was committed, and the
    /// two ways on. Which of them it is to be is theirs to say.
    pub fn says(&self) -> String {
        let Unfiltered { file, filter } = self;
        format!(
            "Nothing was committed: the filter `{filter}` was to change `{file}` first and could not, and such a file \
             is not committed as it is. There are two ways on. Mend the filter; or take it out of `.gitattributes`, \
             and the file is then committed as it is. The line that names the filter may also be in \
             `.git/info/attributes`, or in an attributes file of your own (`core.attributesFile`)"
        )
    }
}
