//! Every part this program runs that a factory may hold as a file of its
//! application project, each by where it is in that project's folder, and
//! what it says as the program ships it.
//!
//! - `blueprints/std/<name>.js`: a blueprint that ships as JavaScript, its
//!   text with its `version` line taken out, so that a changed one loads
//!   as the factory's own (whose version is the hash of its text) and is
//!   never refused for saying a version that ships.
//! - `prompts/<name>.md`: the words an agent is asked in
//!   (`std/prompts/<name>.md` as a behaviour names them).
//! - `packages/<folder>/extension.yaml`: the manifest of a package that
//!   came with this installation.
//! - `themes/<id>.json`: a theme of the client's that ships.
//! - `settings/std/<name>.toml`: what a behaviour that ships in Rust is
//!   applied with where nothing else is said, a line a setting.
//! - `start/screen.toml`: what a window of the client shows where no tab
//!   is open ([`crate::started`]).
//! - `start/booting.txt`: what the loading screen says while the client
//!   starts, a line at a time ([`crate::booted`]).
//! - `agents/<name>.toml`: an agent template, where a new agent starts
//!   ([`crate::templates`]).
//! - `insights/<table>.toml`: the contract of a ready-made insight's
//!   pipeline, which a project switches on ([`crate::insights`]).
//! - `telemetry/<table>.toml`: the contract of a pipeline that keeps a
//!   project's telemetry as rows ([`crate::telemetry`]), a part of the
//!   same kind as an insight's.

use std::path::Path;

use behaviour::Behaviours;
use serde_json::{Map, Value, json};

/// The folder of the application project's blueprints.
pub const BLUEPRINTS: &str = "blueprints";
/// Its words.
pub const PROMPTS: &str = "prompts";
/// Its packages' manifests.
pub const PACKAGES: &str = "packages";
/// Its themes.
pub const THEMES: &str = "themes";
/// What the behaviours that ship in Rust are applied with.
pub const SETTINGS: &str = "settings";

/// The words a behaviour names, as the program has them, begin so.
const WORDS: &str = "std/prompts/";

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Blueprint,
    Prompt,
    Package,
    Theme,
    Setting,
    Start,
    Tools,
    Template,
    Insight,
}

impl Kind {
    /// The word for it, as the routes and the client say it.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Blueprint => "blueprint",
            Kind::Prompt => "prompt",
            Kind::Package => "package",
            Kind::Theme => "theme",
            Kind::Setting => "setting",
            Kind::Start => "start",
            Kind::Tools => "tools",
            Kind::Template => "template",
            Kind::Insight => "insight",
        }
    }
}

/// A part as it ships.
#[derive(Clone, Debug)]
pub struct Part {
    pub path: String,
    pub kind: Kind,
    pub text: String,
}

/// What kind of part is at `path` of the application project, where it is
/// one: by its folder and how its file is written.
pub fn kind_of(path: &str) -> Option<Kind> {
    let (top, rest) = path.split_once('/')?;
    if rest.is_empty() || !projects::own::is_safe_name(path) {
        return None;
    }
    match top {
        BLUEPRINTS if rest.ends_with(".js") => Some(Kind::Blueprint),
        PROMPTS if rest.ends_with(".md") => Some(Kind::Prompt),
        PACKAGES if rest.ends_with("/extension.yaml") && rest.matches('/').count() == 1 => {
            Some(Kind::Package)
        }
        THEMES if rest.ends_with(".json") && !rest.contains('/') => Some(Kind::Theme),
        SETTINGS if rest.ends_with(".toml") => Some(Kind::Setting),
        crate::started::FOLDER if path == crate::started::SCREEN || path == crate::booted::LINES => {
            Some(Kind::Start)
        }
        crate::tooled::FOLDER if path == crate::tooled::TABS => Some(Kind::Tools),
        crate::templates::FOLDER if crate::templates::name_of(path).is_some() => Some(Kind::Template),
        crate::insights::FOLDER if crate::insights::is_insight(path) => Some(Kind::Insight),
        crate::telemetry::FOLDER if crate::telemetry::is_telemetry(path) => Some(Kind::Insight),
        _ => None,
    }
}

/// Where the words a behaviour names `name` are, as a part.
pub fn of_words(name: &str) -> Option<String> {
    name.strip_prefix(WORDS).map(|rest| format!("{PROMPTS}/{rest}"))
}

/// The blueprint a part at `path` is, by the name it is found by.
pub fn blueprint_of(path: &str) -> Option<String> {
    path.strip_prefix(BLUEPRINTS)?.strip_prefix('/')?.strip_suffix(".js").map(str::to_string)
}

/// Where the settings of the behaviour `name` are, as a part.
pub fn of_setting(name: &str) -> String {
    format!("{SETTINGS}/{name}.toml")
}

/// The behaviour whose settings a part at `path` says.
pub fn setting_of(path: &str) -> Option<String> {
    path.strip_prefix(SETTINGS)?.strip_prefix('/')?.strip_suffix(".toml").map(str::to_string)
}

/// The package a part at `path` is the manifest of, by its folder.
pub fn package_of(path: &str) -> Option<&str> {
    path.strip_prefix(PACKAGES)?.strip_prefix('/')?.strip_suffix("/extension.yaml")
}

/// The theme a part at `path` is, by its id.
pub fn theme_of(path: &str) -> Option<&str> {
    path.strip_prefix(THEMES)?.strip_prefix('/')?.strip_suffix(".json")
}

/// A blueprint's text with its `version` line taken out: the first line of
/// its meta that says it (`  version: 8,`). The rest is as it ships.
pub fn unversioned(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut taken = false;
    for line in text.split_inclusive('\n') {
        if !taken && line.trim_start().starts_with("version:") && line.starts_with("  ") {
            taken = true;
            continue;
        }
        out.push_str(line);
    }
    out
}

/// Every part this program ships, in the order of their paths: the
/// packages those of `packages`, the folder of those that came with this
/// installation, where there is one.
pub fn shipped(packages: Option<&Path>) -> Vec<Part> {
    let mut all = Vec::new();
    for (name, text) in behaviours::SCRIPTS {
        all.push(Part {
            path: format!("{BLUEPRINTS}/{name}.js"),
            kind: Kind::Blueprint,
            text: unversioned(text),
        });
    }
    for (name, text) in behaviours::words::WORDS {
        if let Some(path) = of_words(name) {
            all.push(Part { path, kind: Kind::Prompt, text: text.to_string() });
        }
    }
    for (folder, text) in packages.map(packaged).unwrap_or_default() {
        all.push(Part { path: format!("{PACKAGES}/{folder}/extension.yaml"), kind: Kind::Package, text });
    }
    for theme in crate::themes::SHIPPED {
        all.push(Part { path: format!("{THEMES}/{}.json", theme.id), kind: Kind::Theme, text: theme.text() });
    }
    for (name, text) in settings() {
        all.push(Part { path: of_setting(&name), kind: Kind::Setting, text });
    }
    for (name, text) in behaviours::TEMPLATES {
        let path = crate::templates::path_of(name);
        all.push(Part { path, kind: Kind::Template, text: text.to_string() });
    }
    for (_, _, table, text) in crate::insights::SHIPPED {
        all.push(Part { path: crate::insights::path_of(table), kind: Kind::Insight, text: text.to_string() });
    }
    for (_, table, text) in crate::telemetry::TELEMETRY {
        all.push(Part {
            path: crate::telemetry::path_of(table),
            kind: Kind::Insight,
            text: text.to_string(),
        });
    }
    all.push(Part {
        path: crate::started::SCREEN.to_string(),
        kind: Kind::Start,
        text: crate::started::SHIPPED.to_string(),
    });
    all.push(Part {
        path: crate::tooled::TABS.to_string(),
        kind: Kind::Tools,
        text: crate::tooled::SHIPPED.to_string(),
    });
    all.push(Part {
        path: crate::booted::LINES.to_string(),
        kind: Kind::Start,
        text: kernel::booting::SHIPPED.to_string(),
    });
    all.sort_by(|a, b| a.path.cmp(&b.path));
    all
}

/// The part at `path` as this program ships it.
pub fn shipped_at(packages: Option<&Path>, path: &str) -> Option<Part> {
    match kind_of(path)? {
        Kind::Package => {
            let folder = package_of(path)?;
            let text = std::fs::read_to_string(packages?.join(folder).join("extension.yaml")).ok()?;
            Some(Part { path: path.to_string(), kind: Kind::Package, text })
        }
        _ => shipped(None).into_iter().find(|part| part.path == path),
    }
}

/// The manifest of each package of the folder, by its folder's name.
fn packaged(dir: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let folder = entry.file_name().to_string_lossy().into_owned();
        if folder.starts_with('.') || !projects::own::is_safe_name(&folder) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(entry.path().join("extension.yaml")) {
            found.push((folder, text));
        }
    }
    found.sort();
    found
}

/// Each behaviour that ships in Rust and takes settings, by its name, and
/// its settings as a part says them.
pub fn settings() -> Vec<(String, String)> {
    let shipped = behaviours::shipped();
    let mut names: Vec<String> = shipped.all().map(|one| one.meta().name.clone()).collect();
    names.sort();
    names.dedup();
    let mut found = Vec::new();
    for name in names {
        let Ok(latest) = shipped.find(&name, None) else { continue };
        let meta = latest.meta();
        // Standing in for a name from before, it is found under that name and is said under its own.
        if meta.name != name || meta.takes.is_empty() {
            continue;
        }
        found.push((name, settings_text(meta)));
    }
    found
}

/// What a behaviour's settings part says: a line for each setting that has
/// a value unless said, with what it is for above it, and one that must be
/// said, or is nothing unless said, as a remark.
pub fn settings_text(meta: &behaviour::Meta) -> String {
    let mut text = format!(
        "# {}: what it is applied with where whoever applies it says nothing else.\n\
         # A line changed here is what this factory applies it with from then on.\n",
        meta.name
    );
    if !meta.description.trim().is_empty() {
        text.push_str(&format!("#\n# {}\n", one_line(&meta.description)));
    }
    for setting in &meta.takes {
        text.push('\n');
        let about = one_line(&setting.sentence);
        if !about.is_empty() {
            text.push_str(&format!("# {about} ({})\n", setting.kind));
        } else {
            text.push_str(&format!("# ({})\n", setting.kind));
        }
        match setting.default.as_ref().filter(|value| !value.is_null()) {
            Some(value) => text.push_str(&format!("{} = {}\n", key(&setting.name), written(value))),
            None => text.push_str(&format!("# {} = (nothing unless said)\n", key(&setting.name))),
        }
    }
    text
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn key(name: &str) -> String {
    settings::file::key(name)
}

/// A value as a line of TOML says it: a list of several tables a line each.
fn written(value: &Value) -> String {
    match value {
        Value::Array(items) if items.len() > 1 && settings::file::written(value).len() > 80 => {
            let lines: Vec<String> =
                items.iter().map(|item| format!("  {},\n", settings::file::written(item))).collect();
            format!("[\n{}]", lines.concat())
        }
        _ => settings::file::written(value),
    }
}

/// What a settings part says, read: each setting it sets, by name, as
/// JSON; or why it cannot be read, a sentence.
pub fn read_settings(text: &str) -> Result<Map<String, Value>, String> {
    let table: toml::Table =
        toml::from_str(text).map_err(|why| format!("it is not TOML: {}", one_line(&why.to_string())))?;
    Ok(table.into_iter().map(|(name, value)| (name, json_of(value))).collect())
}

fn json_of(value: toml::Value) -> Value {
    match value {
        toml::Value::String(text) => Value::String(text),
        toml::Value::Integer(whole) => json!(whole),
        toml::Value::Float(float) => serde_json::Number::from_f64(float).map_or(Value::Null, Value::Number),
        toml::Value::Boolean(flag) => Value::Bool(flag),
        toml::Value::Datetime(when) => Value::String(when.to_string()),
        toml::Value::Array(items) => Value::Array(items.into_iter().map(json_of).collect()),
        toml::Value::Table(cells) => Value::Object(cells.into_iter().map(|(k, v)| (k, json_of(v))).collect()),
    }
}
