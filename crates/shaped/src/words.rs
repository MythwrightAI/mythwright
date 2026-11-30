//! Where the runner finds words (`conductor::words`): what the factory
//! made its own of the words that ship (the application project's
//! `prompts/`), then those that ship with the behaviours
//! (`behaviours::words`); those a behaviour the factory keeps was loaded
//! with (`modules::Kept::words`) or a package brought beside its behaviours
//! (`modules::Brought::words`, from its `behaviours/prompts/`); and a
//! project's own, files of the factory's place for it. What a manifest
//! from before said of `prompts` is passed over (`extensions::brought`).
//!
//! And what the factory applies a behaviour with unless told
//! (`conductor::words::Defaults`): what it made its own of the settings of
//! the behaviours that ship in Rust.

use behaviour::Behaviours;
use conductor::words::{Defaults, Words};
use serde_json::{Map, Value};

/// What the node hands the runner to find words with.
pub struct Found {
    pub projects: studio::Projects,
    pub kept: std::sync::Arc<modules::Kept>,
    pub brought: std::sync::Arc<modules::Brought>,
    /// Held weakly, since the runner that holds this is held by the keeper.
    pub shaped: crate::Reading,
}

impl Words for Found {
    fn shipped(&self, name: &str) -> Option<String> {
        let own = crate::catalog::of_words(name).and_then(|path| self.shaped.get()?.own(&path));
        own.or_else(|| behaviours::words::words(name).map(str::to_string))
    }

    fn beside(&self, named: &str, file: &str) -> Option<String> {
        let (name, version) = behaviour::split(named)?;
        match name.contains('/') {
            true => self.brought.words(name, version, file),
            false => self.kept.words(name, version, file),
        }
    }

    fn own(&self, project: &str, name: &str) -> Option<String> {
        if !projects::own::is_safe_name(name) {
            return None;
        }
        std::fs::read_to_string(self.projects.place_of(project).join(name)).ok()
    }
}

/// What the factory gives a behaviour unless told, as the runner asks it.
pub(crate) struct Defaulted(pub crate::Reading);

impl Defaults for Defaulted {
    fn of(&self, name: &str) -> Option<Map<String, Value>> {
        self.0.get()?.defaults(name)
    }
}

/// What a settings part of the behaviour `name` says, read and held to
/// what the behaviour takes: each setting it says, by name; or why it
/// cannot be, a sentence a setting.
pub fn fitted(name: &str, text: &str) -> Result<Map<String, Value>, String> {
    let shipped = behaviours::shipped();
    let found =
        shipped.find(name, None).map_err(|_| format!("`{name}` is no blueprint that ships in Rust"))?;
    let params = runs::asked::shape_of(found.meta(), Vec::new()).params;
    let said = crate::catalog::read_settings(text)?;
    let mut wrong = Vec::new();
    for (setting, value) in &said {
        let Some(param) = params.iter().find(|param| &param.name == setting) else {
            let known: Vec<&str> = params.iter().map(|param| param.name.as_str()).collect();
            wrong.push(format!("`{name}` takes no setting `{setting}`; it takes {}", known.join(", ")));
            continue;
        };
        if !param.ty.accepts(value) {
            wrong.push(format!("`{setting}` is to be {}, and is {value}", param.ty.name()));
        } else if !param.choices.is_empty() && !param.choices.contains(value) {
            let choices: Vec<String> = param.choices.iter().map(Value::to_string).collect();
            wrong.push(format!("`{setting}` is to be one of {}, and is {value}", choices.join(", ")));
        }
    }
    match wrong.is_empty() {
        true => Ok(said),
        false => Err(wrong.join("; ")),
    }
}
