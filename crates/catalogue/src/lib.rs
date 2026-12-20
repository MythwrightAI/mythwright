//! The command line's commands, each defined once for every door that says it: how a form is written, the request
//! it makes of the daemon's routes from its words, how what comes back is read, and whether a channel may say it.
//!
//! `mw` sends a form's request through its client, and the factory's bot through the daemon's own routes, as whoever
//! said it (`talk::bidden`). Neither runs the other's code: what is shared is plain values and functions of them, so
//! a form cannot mean one thing in a terminal and another in a channel (card 1636, the analysts' answer in
//! #codebase-review). What is kept apart is what each door alone has: a terminal's sign-in, flags and printing, and
//! a channel's readers.
//!
//! A form is said only in a terminal until it is looked at and marked for a channel ([`Channel`]), which says the
//! most it may reach there, what it is held to there, and what it says back to every reader of the channel, its
//! refusals included. Nothing is marked by being added here, and nothing a form says of itself is taken from another
//! form or the command above it. Never marked, by rule: what reads standard input or a local file, a terminal, a
//! shell, `mw api`, a browser or the daemon's own machine, a secret taken in or printed, access given, what cannot
//! be put back, and what runs until stopped.

pub mod storage;
pub mod trash;

use serde_json::Value;

/// How a route is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// A request of one of the daemon's routes, as a form makes it from what was said: the same whichever door sends
/// it, but for what a channel holds it to.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub verb: Verb,
    /// The route's address, with what was said in it written by its bytes.
    pub path: String,
    pub body: Option<Value>,
}

impl Request {
    /// The request of the route at `path`, asked by `verb`. Every form makes its request by this, which is how the
    /// `headless` gate reads which routes the command line sends (`xtask::sent`, as `asking`).
    pub fn asking(verb: Verb, path: String, body: Option<Value>) -> Request {
        Request { verb, path, body }
    }
}

/// A request a route refused: how, by its status, in its own words, and why as a word of its own where the route
/// says one (`reason`), by which a channel is told in a sentence written for each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refused {
    pub status: u16,
    pub why: String,
    pub reason: Option<String>,
}

impl Refused {
    /// The refusal as one sentence, in the route's words where it gave any.
    pub fn said(&self) -> String {
        match self.why.is_empty() {
            true => format!("That was refused ({}).", self.status),
            false => format!("That was refused: {}.", self.why),
        }
    }
}

/// The words a form was said with, by the names its line writes them under (`<id>` is `id`).
pub trait Words {
    fn word(&self, name: &str) -> &str;
}

/// Where a form was said in a channel: the channel, its project where it is one's, and the workspace it was found
/// in, whose switches were read for it, where it was found.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    pub channel: &'a str,
    pub project: Option<&'a str>,
    pub workspace: Option<&'a str>,
}

/// A form looked at and marked as one a channel may say: what it may reach there at most, its request held to the
/// channel, and what it says back there for every reader of the channel, now and later.
#[derive(Debug)]
pub struct Channel {
    /// The most it may ask, whoever says it: what is asked is the least of this, what whoever said it holds, and
    /// the bot's ceiling where one is set.
    pub reaches: &'static [&'static str],
    /// Its request, made from the words said and held to where they were said; or why it is none there.
    pub request: fn(&dyn Words, &Place<'_>) -> Result<Request, String>,
    /// What is said in the channel of what the route answered.
    pub answered: fn(&dyn Words, &Value) -> String,
    /// What is said in the channel of a refusal.
    pub refused: fn(&dyn Words, &Refused) -> String,
}

/// One form of a command.
#[derive(Debug)]
pub struct Command {
    /// The words it is written with that are written as they are (`trash restore`): what names it in a setting.
    pub key: &'static str,
    /// How it is written, in the command line's help to the letter.
    pub written: &'static str,
    /// What it does, in a few words.
    pub does: &'static str,
    /// Where a channel may say it; nothing for the command line alone, which every form is until it is marked.
    pub channel: Option<Channel>,
}

/// Every form defined here.
pub const COMMANDS: &[&Command] = &[&trash::RESTORE, &storage::SHOWN, &storage::COUNT, &storage::COUNTING];

/// The form named `key`.
pub fn command(key: &str) -> Option<&'static Command> {
    COMMANDS.iter().copied().find(|form| form.key == key)
}

/// The forms a channel may say.
pub fn sayable() -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().copied().filter(|form| form.channel.is_some())
}

/// A word said in a channel that is to be part of an address: what an id is made of, and nothing an address would
/// read as more than a name.
pub fn plain<'a>(word: &'a str, what: &str) -> Result<&'a str, String> {
    let letter = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '_' | '.' | ':');
    if word.is_empty() || !word.chars().all(letter) || word.chars().all(|one| one == '.') {
        return Err(format!(
            "`{word}` is not {what}: one is letters, digits, `-`, `_`, `.` and `:`, with nothing else in it."
        ));
    }
    Ok(word)
}

/// Words made one part of an address: what is not a letter, a digit, `-`, `_`, `.` or `~` written by its bytes.
pub fn segment(words: &str) -> String {
    words
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}
