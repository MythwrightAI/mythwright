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
//!
//! **Another git may have taken it in before**: an agent's own, behind its
//! wall, where the filter could not do its work and nobody said that it has to.
//! And of a name that no setting has ([`Held::Unset`]) git makes no filter at
//! all, and stops for nothing. So a card's work is asked about once it is put
//! forward: which files were changed ([`CHANGED`]), which filter each names
//! ([`NAMES`]), and whether each comes out of it as the index has it, which
//! `places::filtered` asks.

use std::collections::BTreeMap;
use std::process::Command;

use super::word_on;

/// What git is asked for what the settings say of filters. Read by
/// [`Filters::read`].
pub const FILTERS: &[&str] = &["config", "-z", "--get-regexp", r"^filter\."];

/// What git is asked for the files that one commit has otherwise than another,
/// both put after it, or than what is put forward (`--cached` and the one).
/// Read by [`changed`].
pub const CHANGED: &[&str] = &["diff", "--raw", "-z", "--no-renames", "--no-abbrev"];

/// What git is asked for the filter `.gitattributes` names for each file it is
/// handed, each ended by a nul. Read by [`named`].
pub const NAMES: &[&str] = &["check-attr", "-z", "--stdin", "filter"];

/// The variable [`require`] says `true` in, for a filter whose name `-c` would
/// cut in two.
const REQUIRED: (&str, &str) = ("FACTORY_FILTER_REQUIRED", "true");

/// The same for [`switch_off`]: no command, and not required.
const OFF: (&str, &str) = ("FACTORY_FILTER_OFF", "");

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
    smudge: bool,
    /// Whether it is required, where they say.
    required: Option<bool>,
}

/// How a file is held to the filter it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// It has to come out of it as it is put forward.
    Asked,
    /// Not at all: the settings say that it may fail, or have nothing for the
    /// way in, by the word of whoever wrote them.
    Alone,
    /// The settings say nothing of that name, and git goes on as if there were none.
    Unset,
}

/// What the settings say of every filter, by name.
pub struct Filters<'a>(BTreeMap<&'a str, Filter>);

impl<'a> Filters<'a> {
    /// In what git answered [`FILTERS`] with: how it ended, what it answered
    /// and what it said beside that. Where that cannot be told, why nothing is
    /// to be taken in.
    pub fn read(code: Option<i32>, answered: &'a str, said: &str) -> Result<Filters<'a>, String> {
        let mut filters: BTreeMap<&str, Filter> = BTreeMap::new();
        match code {
            Some(0) => {}
            // It has none.
            Some(1) => return Ok(Filters(filters)),
            _ => {
                let why = said.lines().last().unwrap_or("it did not say why");
                return Err(format!("git could not say which filters its settings name: {why}"));
            }
        }
        for entry in answered.split('\0') {
            // A setting's name, a line's end and its value; one written with no value has the name alone.
            let (name, value) = match entry.split_once('\n') {
                Some((name, value)) => (name, Some(value)),
                None => (entry, None),
            };
            // A filter's own name keeps its capitals, and may have dots in it.
            let Some((filter, what)) = name.strip_prefix("filter.").and_then(|name| name.rsplit_once('.'))
            else {
                continue;
            };
            let has = value.is_some_and(|value| !value.is_empty());
            match what {
                "clean" => filters.entry(filter).or_default().clean = has,
                "process" => filters.entry(filter).or_default().process = has,
                "smudge" => filters.entry(filter).or_default().smudge = has,
                "required" => {
                    filters.entry(filter).or_default().required = Some(!value.is_some_and(is_false));
                }
                // Git reads nothing else of one.
                _ => {}
            }
        }
        Ok(Filters(filters))
    }

    /// Those git is to be told are required, by name. Each changes a file on
    /// its way in, and the settings say nothing of whether it has to. One that
    /// only changes it on its way out is left alone: git stops at every file of
    /// such a one that is required.
    pub fn to_require(&self) -> Result<Vec<String>, String> {
        let unsaid = self.0.iter().filter(|(_, is)| (is.clean || is.process) && is.required.is_none());
        unsaid.map(|(name, _)| sayable(name).map(str::to_string)).collect()
    }

    /// How a file that names the filter `name` is held to it.
    pub fn of(&self, name: &str) -> Held {
        match self.0.get(name) {
            None => Held::Unset,
            Some(Filter { required: Some(false), .. }) => Held::Alone,
            Some(is) if is.clean || is.process => Held::Asked,
            // With no command at all git stops there by itself, and so would whoever else was told.
            Some(Filter { required: Some(true), smudge: false, .. }) => Held::Asked,
            Some(_) => Held::Alone,
        }
    }
}

/// Whether git reads `value` as false.
fn is_false(value: &str) -> bool {
    ["", "false", "no", "off"].iter().any(|no| value.eq_ignore_ascii_case(no)) || value.parse() == Ok(0i64)
}

/// `name`, where git can be told something of the filter called so; told of it
/// by another name than it has, git would go on without it.
fn sayable(name: &str) -> Result<&str, String> {
    match name.contains(char::REPLACEMENT_CHARACTER) {
        true => Err(format!(
            "a filter in the git settings is called `{name}`, which is not all text (UTF-8): git cannot be told \
             to stop where it fails. Give it another name, there and in `.gitattributes`"
        )),
        false => Ok(name),
    }
}

/// [`Filters::to_require`] of what git answered [`FILTERS`] with, for whoever
/// asks nothing else of it.
pub fn to_require(code: Option<i32>, answered: &str, said: &str) -> Result<Vec<String>, String> {
    Filters::read(code, answered, said)?.to_require()
}

/// Says `value` for the setting `what` of `filter` to `git`, which is not yet
/// told what it is asked.
fn tell(git: &mut Command, filter: &str, what: &str, (variable, value): (&str, &str)) {
    if filter.contains('=') {
        // `-c` ends a setting's name at the first `=`, and this at the last. A git from before 2.31 does not know
        // it, and does nothing at all.
        git.arg(format!("--config-env=filter.{filter}.{what}={variable}"));
        git.env(variable, value);
    } else {
        git.arg("-c").arg(format!("filter.{filter}.{what}={value}"));
    }
}

/// Tells `git`, which is not yet told what it is asked, that each of `filters`
/// is required.
pub fn require(git: &mut Command, filters: &[String]) {
    for filter in filters {
        tell(git, filter, "required", REQUIRED);
    }
}

/// Tells `git`, which is not yet told what it is asked, to go on as if there
/// were none of `filters`: for what a file comes to without them.
pub fn switch_off(git: &mut Command, filters: &[String]) -> Result<(), String> {
    for filter in filters {
        for what in ["clean", "process", "required"] {
            tell(git, sayable(filter)?, what, OFF);
        }
    }
    Ok(())
}

/// A file as it is put forward, or as a commit has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Put {
    /// From the top of the worktree.
    pub file: String,
    /// What git has of it, by its id.
    pub id: String,
}

/// The files in what git answered [`CHANGED`] with: ordinary ones alone, since
/// no filter is asked of a link or of a repository inside, and nothing is
/// there of one that was taken away.
pub fn changed(said: &str) -> Vec<Put> {
    let mut found = Vec::new();
    let mut fields = said.split('\0');
    while let (Some(how), Some(file)) = (fields.next(), fields.next()) {
        // `:<mode before> <mode now> <id before> <id now> <letter>`
        let mut how = how.split(' ').skip(1);
        let (Some(mode), Some(id)) = (how.next(), how.nth(1)) else { continue };
        if mode.starts_with("100") {
            found.push(Put { file: file.to_string(), id: id.to_string() });
        }
    }
    found
}

/// Each file with the filter it names, in what git answered [`NAMES`] with. One
/// that names none is left out, and so is one that says only that it has one.
pub fn named(said: &str) -> BTreeMap<String, String> {
    let fields: Vec<&str> = said.split('\0').collect();
    fields
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|[_, _, filter]| !["unspecified", "unset", "set"].contains(filter))
        .map(|[file, _, filter]| (file.to_string(), filter.to_string()))
        .collect()
}

/// A file that is not as the filter it names was to make it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfiltered {
    /// The file, from the top of the worktree.
    pub file: String,
    pub filter: String,
}

/// The file git took nothing in for, as a filter that is required did not
/// change it, where that is why it stopped, in what it `said`.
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
    /// What is said of it, for a person, where the filter failed: that nothing
    /// was committed, and the ways on.
    pub fn says(&self) -> String {
        let Unfiltered { file, filter } = self;
        format!(
            "Nothing was committed: the filter `{filter}` was to change `{file}` first and could not, and such a file \
             is not committed as it is. {}",
            self.ways("Mend the filter")
        )
    }

    /// The same where the settings have nothing of that name.
    pub fn says_unset(&self) -> String {
        let Unfiltered { file, filter } = self;
        format!(
            "`.gitattributes` says that the filter `{filter}` changes `{file}` first, and the git settings here have \
             no command for it: git by itself keeps such a file as it is, and it does not go on so. {}",
            self.ways("Set the filter up here")
        )
    }

    /// The same where the commit `commit` of the card's branch has the file as
    /// it is already, which no mending changes.
    pub fn says_committed(&self, commit: &str) -> String {
        let Unfiltered { file, filter } = self;
        format!(
            "The commit `{commit}` has `{file}` as it is, and the filter `{filter}` was to change it first. It is in \
             this branch's history so, and mending the filter does not take it out of there. The factory rewrites no \
             commit. Write that one again where the branch is worked: `git add --renormalize .`, and then `git \
             commit --amend` where it is the last one; or begin the branch anew"
        )
    }

    /// The three ways on, of which `first` is to have the filter do its work.
    /// Which of them it is to be is the person's to say.
    fn ways(&self, first: &str) -> String {
        let setting = format!("filter.{}.required", self.filter);
        let plain = |letter: char| letter.is_ascii_alphanumeric() || "._-=".contains(letter);
        let setting = match setting.chars().all(plain) {
            true => setting,
            false => format!("'{}'", setting.replace('\'', r"'\''")),
        };
        format!(
            "There are three ways on. {first}; or take it out of `.gitattributes`; or say that it may fail, with \
             `git config {setting} false`. After either of the last two the file is committed as it is. The line \
             that names the filter may also be in `.git/info/attributes`, or in an attributes file of your own \
             (`core.attributesFile`)"
        )
    }
}
