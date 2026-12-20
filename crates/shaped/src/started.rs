//! The start screen as a part: `start/screen.toml` of the application
//! project, what a window of the client shows where no tab is open (as an
//! editor's empty window does), made the factory's own as a dashboard is
//! made one's own in an editor's settings. It ships (`start.toml` beside
//! this), is written into the application project as every part is, is
//! carried across an upgrade by the three-way merge, and is what every
//! window shows from the moment it is saved (`part.start`).
//!
//! What it says is a header and sections, each a kind the client draws:
//! buttons that run the client's commands by their ids, what was lately
//! opened, what was pinned, and the Setup Guide. Which commands there are is
//! the client's: a button naming one it has not is drawn saying so. A file
//! that cannot be read is passed over for the screen as it ships, and what
//! is handed the client says why, a sentence; the person who was given the
//! parts is told once too (`followed`).

use serde_json::{Map, Value, json};
use toml::Value as Toml;

use crate::Shaped;

/// Where the start screen is in the application project.
pub const SCREEN: &str = "start/screen.toml";
/// The folder it is in.
pub const FOLDER: &str = "start";

/// The start screen as it ships.
pub const SHIPPED: &str = include_str!("start.toml");

/// The kinds of section a start screen has.
pub const KINDS: [&str; 4] = ["buttons", "recent", "pinned", "setup"];

/// How many sections a screen may have, and buttons a section.
const MOST_SECTIONS: usize = 16;
const MOST_BUTTONS: usize = 24;
/// How many lines a list may ask for.
const MOST_LISTED: i64 = 20;
/// How many it shows where it says nothing.
const LISTED: i64 = 6;
/// The most times the Setup Guide may be asked to show itself once it is done.
const MOST_SHOWN: i64 = 1_000_000;

/// A start screen's file read: its header and its sections, as the client
/// is handed them; or why it cannot be read, a sentence.
pub fn read(text: &str) -> Result<Value, String> {
    let table: toml::Table =
        toml::from_str(text).map_err(|why| format!("it is not TOML: {}", one_line(&why.to_string())))?;
    if let Some(key) = table.keys().find(|key| !["header", "section"].contains(&key.as_str())) {
        return Err(format!(
            "`{key}` is nothing a start screen says: it says a `[header]` and its `[[section]]`s"
        ));
    }
    let header = match table.get("header") {
        None => json!({ "mark": true, "title": null, "words": null }),
        Some(Toml::Table(header)) => header_of(header)?,
        Some(_) => return Err("`header` is to be a table, written `[header]`".into()),
    };
    let sections = match table.get("section") {
        None => Vec::new(),
        Some(Toml::Array(all)) => {
            all.iter().enumerate().map(|(at, one)| section_of(at + 1, one)).collect::<Result<_, _>>()?
        }
        Some(_) => return Err("`section` is to be a list of tables, each written `[[section]]`".into()),
    };
    if sections.len() > MOST_SECTIONS {
        return Err(format!(
            "it has {} sections: a start screen has {MOST_SECTIONS} at most",
            sections.len()
        ));
    }
    Ok(json!({ "header": header, "sections": sections }))
}

fn header_of(header: &toml::Table) -> Result<Value, String> {
    if let Some(key) = header.keys().find(|key| !["mark", "title", "words"].contains(&key.as_str())) {
        return Err(format!("the header says `{key}`: it says `mark`, `title` and `words`"));
    }
    let mark = match header.get("mark") {
        None => true,
        Some(Toml::Boolean(mark)) => *mark,
        Some(_) => return Err("the header's `mark` is to be true or false".into()),
    };
    Ok(json!({
        "mark": mark,
        "title": words(header, "title", "the header")?,
        "words": words(header, "words", "the header")?,
    }))
}

fn section_of(nth: usize, said: &Toml) -> Result<Value, String> {
    let Toml::Table(section) = said else {
        return Err(format!("section {nth} is to be a table, written `[[section]]`"));
    };
    let kind = match section.get("kind") {
        Some(Toml::String(kind)) if KINDS.contains(&kind.as_str()) => kind.as_str(),
        Some(Toml::String(kind)) => {
            return Err(format!("section {nth} is of the kind `{kind}`: a section is {}", kinds_said()));
        }
        Some(_) => return Err(format!("section {nth}'s `kind` is to be a word: {}", kinds_said())),
        None => return Err(format!("section {nth} says no `kind`: it is {}", kinds_said())),
    };
    let takes: &[&str] = match kind {
        "buttons" => &["kind", "title", "buttons"],
        "recent" | "pinned" => &["kind", "title", "count"],
        "setup" => &["kind", "title", "shows"],
        _ => &["kind", "title"],
    };
    if let Some(key) = section.keys().find(|key| !takes.contains(&key.as_str())) {
        return Err(format!(
            "section {nth} ({kind}) says `{key}`: it says {}",
            takes.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
        ));
    }
    let mut out = Map::new();
    out.insert("kind".into(), json!(kind));
    out.insert("title".into(), json!(words(section, "title", &format!("section {nth}"))?));
    match kind {
        "buttons" => {
            let buttons = match section.get("buttons") {
                Some(Toml::Array(all)) => all,
                Some(_) => {
                    return Err(format!(
                        "section {nth}'s `buttons` is to be a list: `[{{ command = \"tab.new\" }}]`"
                    ));
                }
                None => {
                    return Err(format!(
                        "section {nth} has no `buttons`: `buttons = [{{ command = \"tab.new\" }}]`"
                    ));
                }
            };
            if buttons.len() > MOST_BUTTONS {
                return Err(format!(
                    "section {nth} has {} buttons: a section has {MOST_BUTTONS} at most",
                    buttons.len()
                ));
            }
            let read: Vec<Value> = buttons
                .iter()
                .enumerate()
                .map(|(at, one)| button_of(nth, at + 1, one))
                .collect::<Result<_, _>>()?;
            out.insert("buttons".into(), Value::Array(read));
        }
        "recent" | "pinned" => {
            let count = match section.get("count") {
                None => LISTED,
                Some(Toml::Integer(count)) if (1..=MOST_LISTED).contains(count) => *count,
                Some(_) => {
                    return Err(format!(
                        "section {nth}'s `count` is to be a whole number from 1 to {MOST_LISTED}"
                    ));
                }
            };
            out.insert("count".into(), json!(count));
        }
        "setup" => {
            let shows = match section.get("shows") {
                None => None,
                Some(Toml::Integer(shows)) if (0..=MOST_SHOWN).contains(shows) => Some(*shows),
                Some(_) => {
                    return Err(format!(
                        "section {nth}'s `shows` is to be a whole number from 0 to {MOST_SHOWN}"
                    ));
                }
            };
            out.insert("shows".into(), json!(shows));
        }
        _ => {}
    }
    Ok(Value::Object(out))
}

fn button_of(section: usize, nth: usize, said: &Toml) -> Result<Value, String> {
    let at = format!("button {nth} of section {section}");
    let Toml::Table(button) = said else {
        return Err(format!("{at} is to be a table: `{{ command = \"tab.new\" }}`"));
    };
    if let Some(key) = button.keys().find(|key| !["command", "label"].contains(&key.as_str())) {
        return Err(format!("{at} says `{key}`: a button says `command` and `label`"));
    }
    let command = match button.get("command") {
        Some(Toml::String(command)) if is_command(command) => command.clone(),
        Some(Toml::String(command)) => {
            return Err(format!(
                "{at} names the command `{command}`: a command is named by its id, such as `tab.new`"
            ));
        }
        _ => return Err(format!("{at} names no `command`: a command by its id, such as `tab.new`")),
    };
    Ok(json!({ "command": command, "label": words(button, "label", &at)? }))
}

/// Whether `id` is written as a command's id is: small letters, figures,
/// dots, dashes and underscores, at most 64 of them.
fn is_command(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'))
}

/// A line of words said under `key`, where any is: nothing where it is blank.
fn words(table: &toml::Table, key: &str, of: &str) -> Result<Option<String>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(Toml::String(text)) if text.trim().is_empty() => Ok(None),
        Some(Toml::String(text)) if text.chars().count() <= 200 => Ok(Some(one_line(text))),
        Some(Toml::String(_)) => Err(format!("{of}'s `{key}` is longer than 200 letters")),
        Some(_) => Err(format!("{of}'s `{key}` is to be words in quotes")),
    }
}

fn kinds_said() -> String {
    let said: Vec<String> = KINDS.iter().map(|kind| format!("`{kind}`")).collect();
    format!("{} or {}", said[..said.len() - 1].join(", "), said[said.len() - 1])
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Shaped {
    /// The start screen as a window shows it: the application project's
    /// file where it is there and reads, else as it ships, with why where a
    /// file is there that is not shown; where it is, whether it is the
    /// factory's own; and a version, which changes as the file does.
    pub fn start_screen(&self) -> Value {
        let shipped = || read(SHIPPED).expect("the start screen that ships reads");
        let file = self.file(SCREEN);
        let (screen, standing, why) = match &file {
            None => (shipped(), "shipped", None),
            Some(text) if crate::merged::has_conflicts(text) => (
                shipped(),
                "refused",
                Some(format!(
                    "it still marks a place both it and the new version changed (`{}`), so it is shown as it ships \
                     until that is put right",
                    crate::merged::MINE
                )),
            ),
            Some(text) => match read(text) {
                Ok(screen) if text == SHIPPED => (screen, "shipped", None),
                Ok(screen) => (screen, "own", None),
                Err(why) => (
                    shipped(),
                    "refused",
                    Some(format!("{why}; it is shown as it ships until that is put right")),
                ),
            },
        };
        json!({
            "path": SCREEN,
            "project": self.application(),
            "standing": standing,
            "why": why,
            "version": version_of(file.as_deref()),
            "screen": screen,
        })
    }

    /// Says `part.start` where the screen's file is other than when it was
    /// last said: saved, made or taken away. Nothing is said in a factory
    /// that never had one.
    pub(crate) async fn restarted(&self) {
        // Kept as the file's hash, nothing where there is none: a factory with no file has nothing to say of it.
        let file = self.file(SCREEN);
        let kept = file.as_deref().map(|text| modules::hash(text.as_bytes()));
        if self.state().start == kept {
            return;
        }
        let version = version_of(file.as_deref());
        let shown = self.start_screen();
        let said = json!({
            "path": SCREEN,
            "project": shown["project"],
            "standing": shown["standing"],
            "why": shown["why"],
            "version": version,
        });
        let _ = self.keep(move |state| state.start = kept, Some(("part.start", said))).await;
    }
}

/// What a screen's file is known by: a hash of its text, or of what ships where there is none.
fn version_of(file: Option<&str>) -> String {
    match file {
        Some(text) => modules::hash(text.as_bytes()),
        None => format!("shipped-{}", modules::hash(SHIPPED.as_bytes())),
    }
}
