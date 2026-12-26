//! An agent template as its file says it (card 870): where a new agent
//! starts, a list of its settings a person reads and edits whole, held as
//! `agents/<name>.toml` of the application project like any other part.
//!
//! What a template may say is each setting of `std/agent` a template can
//! fairly give many agents (`role`, `rank`, `told`, `permission`, `holds`,
//! `git`, `steps`, `on_stop`, `order` and `works`), and six of its own
//! (`title`, `says`, `project`, `offered`, `first`, and `groups`: the
//! groups its agents are put in, by name, in place of scopes or beside
//! them, each asked of whoever adds one as putting it in that group is). It is written by one
//! hand and applied by another, so it is held, as it is read, to what a
//! file heard saved is held to: never what lets a program past its wall,
//! at a secret or beyond the factory (those are the door's, said there by
//! whoever adds the agent), and `holds` never past what a file heard saved
//! is applied with (`settings::allowed`), nor anything held only while
//! elevated. Everything else is refused by name. Who may use one that was
//! written some other way than through its own routes is the keeper's
//! (`crate::templated`).

use agents::SlotSpec;
use kernel::Fields;
use serde::Serialize;
use serde_json::{Value, json};

/// The folder of the application project the templates are in.
pub const FOLDER: &str = "agents";

/// What a template says of its own, and of `std/agent`, in that order.
const OWN: &[&str] = &["title", "says", "project", "offered", "first", "works", "groups"];
const SETTINGS: &[&str] =
    &["role", "rank", "model", "told", "permission", "holds", "git", "steps", "on_stop", "order"];
/// What the door asks each time, since a template is used for many agents.
const DOOR: &[&str] = &["name", "adapter", "channel", "joins", "reports", "environment"];
/// What lets a program past its wall, at a secret or beyond the factory.
const DEVICE: &[&str] = &["wall", "reads", "changes", "outlives", "web", "commands", "secrets", "signins"];

/// Where a template's agents work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// The door asks which project, beginning on the one in view.
    Ask,
    /// No project: the factory's.
    None,
}

/// A template, read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Template {
    pub name: String,
    pub title: String,
    pub says: String,
    pub project: Place,
    /// Offered at the doors; `false` hides one that ships without changing it.
    pub offered: bool,
    /// The one the client's dialog begins on.
    pub first: bool,
    /// Where an agent of no project made from it works, `asked` or `own`
    /// (`agents::placed`); left out, where a new one of no project works.
    pub works: Option<String>,
    pub role: Option<String>,
    pub rank: Option<i64>,
    pub told: Option<String>,
    pub permission: Option<String>,
    pub model: Option<String>,
    /// What its agents hold; nothing, where it names nothing.
    pub holds: Vec<String>,
    /// The groups its agents are put in, by name (card 1065).
    pub groups: Vec<String>,
    pub git: Option<String>,
    pub steps: Option<String>,
    pub on_stop: Option<String>,
    pub order: Option<String>,
}

/// The path of the template `name` in the application project.
pub fn path_of(name: &str) -> String {
    format!("{FOLDER}/{name}.toml")
}

/// The template a path of the application project is, by its name.
pub fn name_of(path: &str) -> Option<&str> {
    path.strip_prefix(FOLDER)?.strip_prefix('/')?.strip_suffix(".toml").filter(|name| is_name(name))
}

/// Whether `name` may be a template's: a word of small letters, digits and `-`.
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 60
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
}

/// Whether a template may give an agent `scope`: one the factory knows,
/// that a file heard saved may be applied with, and not held only while
/// elevated.
pub fn may_give(scope: &str) -> Result<(), String> {
    if !kernel::principal::named(scope) {
        return Err(format!("`{scope}` is no scope this factory knows (`{} help scopes`)", brand::CLI));
    }
    if kernel::principal::refuse_kept(&[scope.to_string()], "an agent").is_err() {
        return Err(format!("`{scope}` is held only by a person, for a few minutes, and never by an agent"));
    }
    if !kernel::principal::covers(&settings::allowed(), scope) {
        return Err(format!(
            "`{scope}` is never given by a file somebody may write without being asked who they are: it is \
             given at the door, by whoever adds the agent (`{} agent add --scope`)",
            brand::CLI
        ));
    }
    Ok(())
}

/// The template `name` its file's `text` says, or why it will not do, a
/// sentence naming what is wrong.
pub fn read(name: &str, text: &str) -> Result<Template, String> {
    let table: toml::Table = toml::from_str(text).map_err(|why| {
        format!("it is not TOML: {}", why.to_string().split_whitespace().collect::<Vec<_>>().join(" "))
    })?;
    for key in table.keys() {
        let key = key.as_str();
        if OWN.contains(&key) || SETTINGS.contains(&key) {
            continue;
        }
        return Err(match key {
            _ if DOOR.contains(&key) => format!(
                "`{key}` is not said by a template: it is chosen at the door each time, since a template is used \
                 for many agents"
            ),
            _ if DEVICE.contains(&key) => format!(
                "`{key}` is not said by a template: what lets a program past its wall, at a secret or beyond the \
                 factory is said at the door, by whoever adds the agent"
            ),
            _ => {
                format!("`{key}` is no key of a template; it may say {}", [OWN, SETTINGS].concat().join(", "))
            }
        });
    }
    let text_of = |key: &str| -> Result<Option<String>, String> {
        match table.get(key) {
            None => Ok(None),
            Some(toml::Value::String(said)) => Ok(Some(said.clone())),
            Some(_) => Err(format!("`{key}` is written as text, in quotes")),
        }
    };
    let flag = |key: &str| -> Result<Option<bool>, String> {
        match table.get(key) {
            None => Ok(None),
            Some(toml::Value::Boolean(said)) => Ok(Some(*said)),
            Some(_) => Err(format!("`{key}` is `true` or `false`")),
        }
    };
    let word = |key: &str, words: &[&str]| -> Result<Option<String>, String> {
        match text_of(key)? {
            Some(said) if !words.contains(&said.as_str()) => {
                Err(format!("`{key}` is one of {}, not `{said}`", quoted(words)))
            }
            said => Ok(said),
        }
    };
    if text_of("model")?.is_some_and(|id| matches!(id.trim(), "" | "default")) {
        return Err("give a model id or omit model to use the named default".into());
    }
    let title = text_of("title")?.filter(|title| !title.trim().is_empty());
    let title = title.ok_or("it says no `title`, which is what it is offered as")?;
    if word("permission", &["read", "edit", "full"])?.as_deref() == Some("full") {
        return Err(
            "`permission = \"full\"` is not said by a template: an agent held to nothing is made so at \
                    the door, by whoever adds it and may run commands"
                .into(),
        );
    }
    let holds = match table.get("holds") {
        None => Vec::new(),
        Some(toml::Value::Array(items)) => {
            let mut holds = Vec::new();
            for item in items {
                let toml::Value::String(scope) = item else {
                    return Err("`holds` is a list of scopes, each in quotes".into());
                };
                may_give(scope)?;
                holds.push(scope.clone());
            }
            holds
        }
        Some(_) => return Err("`holds` is a list of scopes, each in quotes".into()),
    };
    let groups = match table.get("groups") {
        None => Vec::new(),
        Some(toml::Value::Array(items)) => {
            let mut groups: Vec<String> = Vec::new();
            for item in items {
                let toml::Value::String(group) = item else {
                    return Err("`groups` is a list of groups' names, each in quotes".into());
                };
                let group = group.trim();
                if group.is_empty() || group.chars().any(char::is_control) {
                    return Err("`groups` names each group by its name, in quotes, on one line".into());
                }
                if !groups.iter().any(|one| one == group) {
                    groups.push(group.to_string());
                }
            }
            groups
        }
        Some(_) => return Err("`groups` is a list of groups' names, each in quotes".into()),
    };
    let role = text_of("role")?.filter(|role| !role.is_empty());
    if let Some(role) = &role
        && !(role.len() <= 40
            && role.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
    {
        return Err(format!("`{role}` cannot be a role: a role is a word of small letters, digits and `-`"));
    }
    let rank = match table.get("rank") {
        None => None,
        Some(toml::Value::Integer(rank)) => Some(*rank),
        Some(_) => return Err("`rank` is a whole number".into()),
    };
    Ok(Template {
        name: name.to_string(),
        title,
        says: text_of("says")?.unwrap_or_default(),
        project: match word("project", &["ask", "none"])?.as_deref() {
            Some("none") => Place::None,
            _ => Place::Ask,
        },
        offered: flag("offered")?.unwrap_or(true),
        first: flag("first")?.unwrap_or(false),
        works: word("works", &["asked", "own"])?,
        role,
        rank,
        told: text_of("told")?,
        model: text_of("model")?,
        permission: word("permission", &["read", "edit"])?,
        holds,
        groups,
        git: word("git", &["off", "read", "commit", "write"])?,
        steps: word("steps", &["on", "off"])?,
        on_stop: word("on_stop", &["fail", "keep", "hand_on"])?,
        order: word("order", &["oldest", "people_first", "cards_first"])?,
    })
}

fn quoted(words: &[&str]) -> String {
    words.iter().map(|word| format!("`{word}`")).collect::<Vec<_>>().join(", ")
}

impl Template {
    /// What the door said of a new agent, `said`, with this template under
    /// it: each setting it says where the door said none, its project
    /// (none, for one of no project the door named none for), and what it
    /// holds, which it always says. And the params beside them: the
    /// template it was made from, for reading only.
    pub fn under(&self, said: agents::SlotSpec) -> (SlotSpec, Fields) {
        let on = |word: &Option<String>| word.as_deref().map(|word| word == "on");
        let spec = SlotSpec {
            project: said.project.or_else(|| (self.project == Place::None).then(String::new)),
            role: said.role.or_else(|| self.role.clone()),
            rank: said.rank.or(self.rank),
            instructions: said.instructions.or_else(|| self.told.clone()),
            model: said.model.or_else(|| self.model.clone()),
            permission_mode: said.permission_mode.or_else(|| self.permission.clone()),
            scopes: said.scopes.or_else(|| Some(self.holds.clone())),
            git: said.git.or_else(|| self.git.clone()),
            steps: said.steps.or(on(&self.steps)),
            on_stop: said.on_stop.or_else(|| self.on_stop.clone()),
            order: said.order.or_else(|| self.order.clone()),
            works: said.works.or_else(|| self.works.clone()),
            ..said
        };
        let mut more = Fields::new();
        more.insert("template".into(), json!(self.name));
        (spec, more)
    }

    /// What it gives an agent beyond holding nothing, a line each, as the
    /// command line prints it before it adds one.
    pub fn gives(&self) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(match self.project {
            Place::Ask => "works in the project you say".to_string(),
            Place::None if self.works.as_deref() == Some("own") => {
                "works in no project, in its own folder".into()
            }
            Place::None => "works in no project, where it is asked".to_string(),
        });
        match (self.holds.as_slice(), self.groups.is_empty()) {
            ([], true) => lines.push("holds nothing".into()),
            ([], false) => lines.push("holds nothing of its own".into()),
            (holds, _) => lines.push(format!("holds {}", holds.join(", "))),
        }
        if !self.groups.is_empty() {
            lines.push(format!("in the groups {}", self.groups.join(", ")));
        }
        for (what, said) in [
            ("role", &self.role),
            ("model", &self.model),
            ("permission", &self.permission),
            ("git", &self.git),
            ("steps", &self.steps),
            ("on stop", &self.on_stop),
            ("order", &self.order),
        ] {
            if let Some(said) = said {
                lines.push(format!("{what}: {said}"));
            }
        }
        if let Some(rank) = self.rank {
            lines.push(format!("rank: {rank}"));
        }
        if let Some(told) = self.told.as_deref().filter(|told| !told.is_empty()) {
            lines.push(format!("told: {told}"));
        }
        lines
    }

    /// The template as the routes hand it out.
    pub fn shown(&self) -> Value {
        let mut shown = json!(self);
        shown["gives"] = json!(self.gives());
        shown
    }
}

/// A template's text made of what an agent's slot says as it stands
/// (Save as template…): what a template may say of it, and nothing of its
/// program, channel or name, nor what lets its program past its
/// wall. One of a project says `project = "ask"`.
pub fn of_slot(title: &str, slot: &agents::Slot) -> String {
    let mut lines: Vec<(&str, Value)> = vec![
        ("title", json!(title)),
        ("project", json!(if slot.project.is_some() { "ask" } else { "none" })),
    ];
    if !slot.role.is_empty() {
        lines.push(("role", json!(slot.role)));
    }
    if slot.rank != 0 {
        lines.push(("rank", json!(slot.rank)));
    }
    if let Some(id) = &slot.model {
        lines.push(("model", json!(id)));
    }
    lines.push(("holds", json!(slot.scopes)));
    if slot.permission_mode != "full" {
        lines.push(("permission", json!(slot.permission_mode)));
    }
    if !slot.instructions.is_empty() {
        lines.push(("told", json!(slot.instructions)));
    }
    for (key, said) in [("git", &slot.git), ("on_stop", &slot.on_stop), ("order", &slot.order)] {
        if !said.is_empty() {
            lines.push((key, json!(said)));
        }
    }
    if slot.steps {
        lines.push(("steps", json!("on")));
    }
    let lines: Vec<String> =
        lines.iter().map(|(key, value)| format!("{key} = {}\n", settings::file::written(value))).collect();
    format!(
        "# An agent template, saved from the agent `{}`: where a new agent starts.\n\n{}",
        slot.name,
        lines.concat()
    )
}
