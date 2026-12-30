//! What the program of an agent held to `read` or `edit` goes by, as its
//! package says it (`agent.held`).
//!
//! Such a program reads files as it starts that can name commands to run: the
//! settings of its home and of the project it works in. The agent writes in
//! both, so a package has its program started to read none of them. What is
//! then to reach it all the same is said here, and the factory hands it over:
//!
//! - **`guides`**: the files a project keeps for whoever works in it, which
//!   are told to the agent as text (`agents::guides`);
//! - **`settings`**: of the person's own settings, the keys that go along, one
//!   by one. What is not listed is not handed over, whatever it is
//!   ([`Settings::along`]).
//!
//! Nothing here reads a file: that is the agents' (`agents::goesby`).

use std::path::{Component, Path};

use serde_json::{Map, Value, json};

use crate::extension::Check;

/// What a package says under `agent.held`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// The files of a project that are told to the agent, each written from
    /// the folder it is looked for in.
    pub guides: Vec<String>,
    pub settings: Option<Settings>,
}

/// Which of the person's own settings go along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The file they are in, which is one of `agent.wall.reads`.
    pub from: String,
    pub keys: Vec<Key>,
}

/// One key that goes along: by its names, each in the one before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub at: Vec<String>,
    pub is: Is,
}

/// What a key holds, and so when it goes along. Whatever holds something else
/// is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// A text.
    Text,
    /// A text that nobody is to read: taken out of what the program says.
    Secret,
    /// A list of texts.
    Texts,
    /// The model it runs on: a text, where the agent's slot names none.
    Model,
    /// A command its program runs: only where the agent can put no other in
    /// its place (`agents::goesby`).
    Command,
}

const KINDS: &[(&str, Is)] = &[
    ("text", Is::Text),
    ("secret", Is::Secret),
    ("texts", Is::Texts),
    ("model", Is::Model),
    ("command", Is::Command),
];

/// What goes along of one person's settings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Along {
    /// The settings its program is handed.
    pub says: Map<String, Value>,
    /// Each secret among them, with the key it is under.
    pub secrets: Vec<(String, String)>,
    /// The command among them, with its key.
    pub command: Option<(String, String)>,
    /// The keys that were there and are not handed over, by name alone.
    pub left_out: Vec<String>,
}

impl Held {
    /// Reads `agent.held`, saying what is wrong with it.
    pub(crate) fn read(check: &mut Check, said: &Value, wall: &crate::walled::Needs) -> Option<Held> {
        let map = check.fields("agent.held", said, &["guides", "settings"])?;
        let at = "agent.held.guides";
        let mut guides = Vec::new();
        for item in check.list(at, map.get("guides")) {
            let down = |path: &Path| path.components().all(|part| matches!(part, Component::Normal(_)));
            match item.as_str().filter(|path| !path.is_empty() && down(Path::new(path))) {
                Some(path) => guides.push(path.to_string()),
                None => check.problem(
                    at,
                    format!(
                        "`{}` is not a file written from a folder of a project, such as `GUIDE.md`",
                        kernel::text::display(&item)
                    ),
                ),
            }
        }
        let settings = match map.get("settings") {
            None | Some(Value::Null) => None,
            Some(settings) => Settings::read(check, settings, wall),
        };
        Some(Held { guides, settings })
    }

    /// As it is listed for whoever looks at a package.
    pub(crate) fn reach(&self) -> Value {
        let settings = self.settings.as_ref().map(|settings| {
            let keys: Vec<String> = settings.keys.iter().map(Key::name).collect();
            json!({ "from": settings.from, "keys": keys })
        });
        json!({ "guides": self.guides, "settings": settings })
    }
}

impl Settings {
    fn read(check: &mut Check, said: &Value, wall: &crate::walled::Needs) -> Option<Settings> {
        let at = "agent.held.settings";
        let map = check.fields(at, said, &["from", "keys"])?;
        let from = check.text(&format!("{at}.from"), map.get("from"), true);
        if !from.is_empty() && !wall.reads.contains(&from) {
            check.problem(
                &format!("{at}.from"),
                format!(
                    "`{from}` is not one of `agent.wall.reads`: the person's settings are what is only read"
                ),
            );
        }
        let at = format!("{at}.keys");
        let mut keys: Vec<Key> = Vec::new();
        for (index, item) in check.list(&at, map.get("keys")).iter().enumerate() {
            let at = format!("{at}[{index}]");
            let Some(one) = check.fields(&at, item, &["key", "is"]) else { continue };
            let name = check.text(&format!("{at}.key"), one.get("key"), true);
            let kind = check.text(&format!("{at}.is"), one.get("is"), true);
            let parts: Vec<String> = name.split('.').map(str::to_string).collect();
            let Some((_, is)) = KINDS.iter().find(|(word, _)| *word == kind) else {
                let kinds: Vec<&str> = KINDS.iter().map(|(word, _)| *word).collect();
                check.problem(&format!("{at}.is"), format!("is one of: {}", kinds.join(", ")));
                continue;
            };
            // One within another would say of the same settings that they go along and that they do not.
            let clashes = |known: &Key| known.at.starts_with(&parts) || parts.starts_with(&known.at);
            if parts.iter().any(String::is_empty) || keys.iter().any(clashes) {
                check.problem(
                    &format!("{at}.key"),
                    format!("`{name}` is not one key of the settings by its names (`env.NAME`), said once"),
                );
                continue;
            }
            if *is == Is::Command && keys.iter().any(|known| known.is == Is::Command) {
                check.problem(&format!("{at}.is"), "is `command` a second time: one goes along at most");
                continue;
            }
            keys.push(Key { at: parts, is: *is });
        }
        if keys.is_empty() {
            check.problem(&at, "lists none: leave `settings` out where nothing goes along");
        }
        Some(Settings { from, keys })
    }

    /// What of `said`, the person's settings, goes along to the program of an
    /// agent whose slot names a model or does not.
    pub fn along(&self, said: &Map<String, Value>, names_a_model: bool) -> Along {
        let mut along = Along::default();
        for key in &self.keys {
            let Some(value) = found(said, &key.at) else { continue };
            let text = value.as_str().map(str::to_string);
            let goes = match (key.is, text) {
                (Is::Texts, _) => value.as_array().map(|all| {
                    let texts: Vec<Value> = all.iter().filter(|one| one.is_string()).cloned().collect();
                    if texts.len() < all.len() {
                        along.left_out.push(format!("{} (what is no text in it)", key.name()));
                    }
                    Value::Array(texts)
                }),
                (Is::Model, Some(_)) if names_a_model => None,
                (_, None) => None,
                (is, Some(text)) => {
                    match is {
                        Is::Secret => along.secrets.push((key.name(), text.clone())),
                        Is::Command => along.command = Some((key.name(), text.clone())),
                        _ => {}
                    }
                    Some(Value::String(text))
                }
            };
            if let Some(goes) = goes {
                put(&mut along.says, &key.at, goes);
            }
        }
        self.passed_over(said, &along.says, &mut Vec::new(), &mut along.left_out);
        along
    }

    /// Names in `left` each key of `said` that is not in `goes`: a map that
    /// some listed key is in is gone into, and anything else is one key.
    fn passed_over(
        &self,
        said: &Map<String, Value>,
        goes: &Map<String, Value>,
        at: &mut Vec<String>,
        left: &mut Vec<String>,
    ) {
        for (name, value) in said {
            at.push(name.clone());
            let within = self.keys.iter().any(|key| key.at.len() > at.len() && key.at.starts_with(at));
            match (value, goes.get(name)) {
                (Value::Object(value), goes) if within => {
                    let nothing = Map::new();
                    self.passed_over(value, goes.and_then(Value::as_object).unwrap_or(&nothing), at, left);
                }
                (_, None) => left.push(at.join(".")),
                (_, Some(_)) => {}
            }
            at.pop();
        }
    }
}

impl Key {
    /// As it is said: `env.NAME`.
    pub fn name(&self) -> String {
        self.at.join(".")
    }
}

fn found<'a>(said: &'a Map<String, Value>, at: &[String]) -> Option<&'a Value> {
    let (first, rest) = at.split_first()?;
    let value = said.get(first)?;
    if rest.is_empty() { Some(value) } else { found(value.as_object()?, rest) }
}

fn put(says: &mut Map<String, Value>, at: &[String], value: Value) {
    let Some((first, rest)) = at.split_first() else { return };
    if rest.is_empty() {
        says.insert(first.clone(), value);
        return;
    }
    let within = says.entry(first.clone()).or_insert_with(|| Value::Object(Map::new()));
    if let Some(within) = within.as_object_mut() {
        put(within, rest, value);
    }
}
