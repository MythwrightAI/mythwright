//! The commands an agent may run unasked under `edit` (card 483): a slot's
//! list of command prefixes (`npm test`, `cargo test`), each of which its
//! program is let run as written and with anything after it, and every other
//! command still asked about, and so refused, in a turn nobody can answer.
//!
//! The factory never runs these itself and never widens a mode for them: a
//! package maps the list to its program's own allowances (`turn.commands`),
//! and where its program has none for one turn, an agent on it is refused a
//! list rather than given more or less than it was told
//! ([`refused_by`]). Under `read` and `full` the list is kept and not used:
//! `read` changes nothing, and `full` asks about nothing.

use serde::Serialize;
use serde_json::Value;

use crate::checked::Check;

/// How many commands one agent may be let run unasked.
pub const MOST: usize = 30;
/// How long one may be, in characters.
pub const LONGEST: usize = 200;

/// What a command may be made of besides letters and digits: no character
/// that joins, redirects, quotes, expands or matches anything, so that a
/// prefix allowed can never be widened into another command by what follows
/// it in a rule.
const ALSO: &[char] = &[' ', '-', '_', '.', '/', '=', ':', '+', '@', '%'];

/// What a slot's list is to its program, as its package says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Held {
    /// Whether its package hands the list to its program: its `args` read
    /// `turn.commands`.
    pub held: bool,
    /// What the list comes to in its program, or why it cannot be held to
    /// one, in a sentence.
    pub says: String,
}

impl Held {
    /// What a program no package says anything of makes of a list: nothing.
    pub fn not(title: &str) -> Held {
        Held {
            held: false,
            says: format!(
                "{title} is handed no list of commands by the factory, so it cannot be held to one"
            ),
        }
    }
}

/// What a package says under `agent.commands` (a sentence), and whether its
/// `args` hand its program the list at all.
pub(crate) fn read(check: &mut Check, title: &str, agent: &serde_json::Map<String, Value>) -> Held {
    let says = check.text("agent.commands", agent.get("commands"), false);
    let held = agent.get("args").is_some_and(|args| args.to_string().contains("turn.commands"));
    let says = match (says.is_empty(), held) {
        (false, _) => says,
        (true, true) => format!(
            "{title} is let run each command named, as it is written and with anything after it, and asks about every \
             other"
        ),
        (true, false) => Held::not(title).says,
    };
    Held { held, says }
}

/// The commands said, each trimmed and with its words one space apart, the
/// empty and those said twice left out: or the sentence that refuses the
/// first that could be widened into more than it says.
pub fn checked(said: &[String]) -> Result<Vec<String>, String> {
    let mut kept: Vec<String> = Vec::new();
    for one in said {
        let words: Vec<&str> = one.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let command = words.join(" ");
        if let Some(bad) = command.chars().find(|c| !c.is_ascii_alphanumeric() && !ALSO.contains(c)) {
            return Err(format!(
                "`{command}` cannot be a command an agent may run unasked: it has `{bad}`, which could make it more than \
                 the command it names. A command is a program and its first words, of letters, digits, spaces and \
                 `-_./=:+@%`, with nothing that joins, redirects or expands commands (`;`, `&&`, `|`, `>`, `$(`, \
                 backticks, `*`): `npm test`, `cargo test`, `node --test`"
            ));
        }
        if command.starts_with('-') {
            return Err(format!(
                "`{command}` cannot be a command an agent may run unasked: a command begins with its program, not with \
                 `-`"
            ));
        }
        if command.chars().count() > LONGEST {
            return Err(format!(
                "a command an agent may run unasked is {LONGEST} characters at most; `{}…` is longer",
                command.chars().take(40).collect::<String>()
            ));
        }
        if !kept.contains(&command) {
            kept.push(command);
        }
    }
    if kept.len() > MOST {
        return Err(format!(
            "an agent may be let run {MOST} commands unasked at most; {} were said. Name fewer, or hold it to `full` \
             (which takes `shell`)",
            kept.len()
        ));
    }
    Ok(kept)
}

/// The sentence that refuses a list of commands for an agent whose program,
/// called `title`, cannot be held to one: nothing where it can, or where the
/// list is empty.
pub fn refused_by(title: &str, held: &Held, commands: &[String]) -> Option<String> {
    (!commands.is_empty() && !held.held).then(|| {
        format!(
            "{}: a list of commands it may run unasked would have no effect on its agents, and is not kept. Leave the \
             agent's commands empty on {title}, or run it on a program that can be held to them",
            held.says.trim_end_matches('.')
        )
    })
}

/// What a turn is handed of a slot's list: all of it under `edit`, and
/// nothing under any other mode, where it has no effect.
pub fn handed<'a>(permission: &str, commands: &'a [String]) -> &'a [String] {
    if permission == "edit" { commands } else { &[] }
}

impl crate::Extension {
    /// What its program makes of a slot's list of commands.
    pub fn commands(&self) -> Held {
        self.commands.clone().unwrap_or_else(|| Held::not(&self.title))
    }
}

/// A local launch through the CLI. Only measure has a child whose entire
/// argv the caller supplies. A grant for a prefix cannot authorize a
/// daemon, wrapper or other launcher with a second command language.
pub fn permits(held: bool, mode: &str, commands: &[String], measured: Option<&[String]>) -> bool {
    !held
        || mode == "full"
        || measured.is_some_and(|argv| {
            handed(mode, commands).iter().any(|prefix| {
                let mut actual = argv.iter();
                !prefix.is_empty()
                    && prefix.split(' ').all(|word| actual.next().is_some_and(|arg| arg == word))
            })
        })
}
