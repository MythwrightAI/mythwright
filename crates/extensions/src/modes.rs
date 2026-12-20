//! An agent program's own approval modes (card 918; the owner, 2026-12-04):
//! how much the program does without asking, which the program enforces and
//! not the factory, said in the program's own words and differing from one
//! program to another. A package says its program's modes under
//! `agent.modes`, each with a sentence of what it may do unasked (run for one
//! turn nobody can answer it, so whatever it would ask about is refused),
//! which of the factory's three words it stands for (`is`: the word a slot
//! keeps and a turn is started by, `read`, `edit` or `full`, so the flags a
//! package passes are said once), and which is its default. A package that
//! says none has the factory's three words as its modes, or those it lists
//! under `permissions`.

use serde::Serialize;
use serde_json::Value;

use crate::checked::Check;

/// One approval mode of a program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mode {
    /// What the program calls it (`acceptEdits`), or the factory's word where the package says none.
    pub name: String,
    /// Which of the factory's words it stands for: `read`, `edit` or `full`.
    pub is: String,
    /// What it may do unasked, in a sentence.
    pub says: String,
    /// Whether it is the one an agent on the program is given where nothing is said.
    pub default: bool,
}

/// What a package says under `agent.modes`: each mode, checked; nothing where it says none.
pub(crate) fn read(check: &mut Check, value: Option<&Value>) -> Option<Vec<Mode>> {
    let value = match value {
        None | Some(Value::Null) => return None,
        Some(value) => value,
    };
    let Some(list) = value.as_array() else {
        check.problem("agent.modes", "must be a list of modes, each with `name`, `is` and `says`");
        return None;
    };
    let words: Vec<&str> = crate::PERMISSIONS.iter().map(|(word, _)| *word).collect();
    let mut modes: Vec<Mode> = Vec::new();
    for (nth, one) in list.iter().enumerate() {
        let at = format!("agent.modes.{nth}");
        let Some(fields) = check.fields(&at, one, &["name", "is", "says", "default"]) else { continue };
        let name = check.text(&format!("{at}.name"), fields.get("name"), true);
        let is = check.text(&format!("{at}.is"), fields.get("is"), true);
        let says = check.text(&format!("{at}.says"), fields.get("says"), true);
        let default = match fields.get("default") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(flag)) => *flag,
            Some(_) => {
                check.problem(&format!("{at}.default"), "must be true or false");
                false
            }
        };
        if !is.is_empty() && !words.contains(&is.as_str()) {
            check
                .problem(&format!("{at}.is"), format!("says {is}, which is not one of {}", words.join(", ")));
        }
        if !name.is_empty()
            && (name.contains(char::is_whitespace) || modes.iter().any(|mode| mode.name == name))
        {
            check.problem(&format!("{at}.name"), "must be one word, and said of one mode only");
        }
        modes.push(Mode { name, is, says, default });
    }
    if modes.is_empty() {
        check.problem("agent.modes", "is empty: leave it out if the program has no modes of its own");
    }
    if modes.iter().filter(|mode| mode.default).count() > 1 {
        check.problem("agent.modes", "has more than one `default: true`: one mode is the default");
    }
    // Two modes for one of the factory's words would leave which flags a turn is started with to chance.
    for word in &words {
        if modes.iter().filter(|mode| mode.is == *word).count() > 1 {
            check.problem("agent.modes", format!("has more than one mode that `is: {word}`"));
        }
    }
    Some(modes)
}

/// The modes of a program its package says nothing of: the factory's words it can be held to, `edit` the default
/// where it is one of them.
pub fn plain(held: &[String]) -> Vec<Mode> {
    let usual =
        if held.iter().any(|word| word == "edit") { "edit" } else { held.first().map_or("", String::as_str) };
    crate::PERMISSIONS
        .iter()
        .filter(|(word, _)| held.iter().any(|one| one == word))
        .map(|(word, means)| Mode {
            name: word.to_string(),
            is: word.to_string(),
            says: means.to_string(),
            default: *word == usual,
        })
        .collect()
}

/// The factory's word `asked` stands for among `modes`: a mode by its name (any case), or one of the factory's own
/// words a mode stands for, which stay accepted for every program so that no row written before breaks.
pub fn word_of(modes: &[Mode], asked: &str) -> Option<String> {
    let asked = asked.trim();
    modes
        .iter()
        .find(|mode| mode.name.eq_ignore_ascii_case(asked))
        .or_else(|| modes.iter().find(|mode| mode.is == asked))
        .map(|mode| mode.is.clone())
}

/// The sentence that refuses `asked` for a program called `title`, naming the modes it has.
pub fn unsupported(title: &str, modes: &[Mode], asked: &str) -> String {
    let named: Vec<String> = modes
        .iter()
        .map(|mode| {
            if mode.name == mode.is {
                format!("`{}`", mode.name)
            } else {
                format!("`{}` ({})", mode.name, mode.is)
            }
        })
        .collect();
    format!("`{asked}` is not an approval mode of {title}: its modes are {}", named.join(", "))
}

pub fn refused(title: &str, modes: &[Mode], asked: &str) -> String {
    format!(
        "{}. Approval modes are the program's own, and differ from one program to another",
        unsupported(title, modes, asked)
    )
}

impl crate::Extension {
    /// The permission modes this package's program can be held to, as the factory's words.
    pub fn permissions(&self) -> Vec<String> {
        match (&self.modes, &self.permissions) {
            (Some(modes), _) => crate::PERMISSIONS
                .iter()
                .filter(|(word, _)| modes.iter().any(|mode| mode.is == *word))
                .map(|(word, _)| word.to_string())
                .collect(),
            (None, Some(held)) => held.clone(),
            (None, None) => crate::PERMISSIONS.iter().map(|(name, _)| name.to_string()).collect(),
        }
    }

    /// Its program's own approval modes: what its package says, or the factory's words it can be held to.
    pub fn modes(&self) -> Vec<crate::modes::Mode> {
        match &self.modes {
            Some(modes) => modes.clone(),
            None => crate::modes::plain(&self.permissions()),
        }
    }
}
