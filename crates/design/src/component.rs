//! A component of a project's design library
//! (`design/components/<name>.json`): its name, what it is called and
//! what is said of it, the props it takes (each a name, a type and a
//! default), its variants (named settings of its props, each drawn on the
//! library page) and the tree of nodes it is drawn from ([`crate::tree`]).
//!
//! [`checked`] reads one and refuses it in a sentence, as the client does
//! (the classic client's `src/designtree.ts`), case for case (`crates/design/tests/cases/designcases.json`).

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::tokens::{Tokens, listed};
use crate::tree::{self, Against, Node};
use crate::values;

/// What a component's file may say.
pub const SAID: &[&str] = &["name", "title", "notes", "props", "variants", "root"];
/// The types a prop may be of.
pub const PROP_TYPES: &[&str] = &["text", "flag", "choice", "number"];

/// Whether `name` can be a component's: small letters, digits and `-`, as
/// its file is named, beginning with a letter.
pub fn is_name(name: &str) -> bool {
    name.len() <= values::LONGEST_NAME
        && name.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// What a prop holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropType {
    Text,
    Flag,
    Choice,
    Number,
}

/// One prop a component takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub name: String,
    pub kind: PropType,
    /// What it may be, where it is a choice.
    pub of: Vec<String>,
    pub default: Value,
    pub says: Option<String>,
}

impl Prop {
    /// Whether `value` is something this prop can be.
    pub fn fits(&self, value: &Value) -> bool {
        match self.kind {
            PropType::Text => value.is_string(),
            PropType::Flag => value.is_boolean(),
            PropType::Number => value.is_number(),
            PropType::Choice => value.as_str().is_some_and(|word| self.of.iter().any(|one| one == word)),
        }
    }
}

/// A named setting of some of a component's props.
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: String,
    pub props: Map<String, Value>,
}

/// A component, checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Component {
    pub name: String,
    pub title: Option<String>,
    pub notes: Option<String>,
    pub props: Vec<Prop>,
    pub variants: Vec<Variant>,
    pub root: Node,
}

/// The component `text` holds, kept as `name`, or why it cannot be read.
pub fn read(name: &str, text: &str, tokens: Option<&Tokens>) -> Result<Component, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|err| format!("The component `{name}` is not JSON: {err}."))?;
    checked(name, &value, tokens)
}

/// The component `value` is, kept under `name`, checked against `tokens`
/// where they are known, or the first reason it is not one.
pub fn checked(name: &str, value: &Value, tokens: Option<&Tokens>) -> Result<Component, String> {
    let Value::Object(map) = value else {
        return Err(
            "A component is a mapping with its `name`, its `props` and its `root`, and this is not one."
                .into(),
        );
    };
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| !SAID.contains(&key.as_str())) {
        return Err(format!(
            "The component says `{other}`, which a component does not: it says {}.",
            listed(SAID, "and")
        ));
    }
    let called = map.get("name").map(values::shown).unwrap_or_default();
    if !is_name(&called) {
        return Err(format!(
            "`{called}` is no component's name: a name is small letters, digits and `-`, beginning with a letter."
        ));
    }
    if called != name {
        return Err(format!(
            "The component is called `{called}` and is kept as `{name}`: its name is its file's."
        ));
    }
    let text = |key: &str| -> Result<Option<String>, String> {
        match map.get(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(format!("The component's `{key}` is text.")),
        }
    };
    let (title, notes) = (text("title")?, text("notes")?);
    let props = props_of(map.get("props"))?;
    let variants = variants_of(map.get("variants"), &props)?;
    let Some(root) = map.get("root") else {
        return Err("The component has no `root`: the node it is drawn from.".into());
    };
    let root = tree::checked(root, Against { props: &props, tokens })?;
    Ok(Component { name: called, title, notes, props, variants, root })
}

fn props_of(said: Option<&Value>) -> Result<Vec<Prop>, String> {
    let list = match said {
        None => return Ok(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(_) => {
            return Err(
                "The component's `props` is a list, each with its `name`, `type` and `default`.".into()
            );
        }
    };
    let mut props = Vec::new();
    let mut names = BTreeSet::new();
    for one in list {
        let Some(map) = one.as_object() else {
            return Err(
                "The component's `props` is a list, each with its `name`, `type` and `default`.".into()
            );
        };
        let name = map.get("name").and_then(Value::as_str).filter(|name| values::is_name(name));
        let Some(name) = name else {
            return Err("A prop of the component has no `name` of letters, digits, `-` and `_`.".into());
        };
        if !names.insert(name.to_string()) {
            return Err(format!("Two props are called `{name}`."));
        }
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort();
        if let Some(other) =
            keys.iter().find(|key| !["name", "type", "default", "of", "says"].contains(&key.as_str()))
        {
            return Err(format!(
                "The prop `{name}` says `{other}`, which a prop does not: it says `name`, `type`, `default`, `of` and `says`."
            ));
        }
        let said = map.get("type").map(values::shown).unwrap_or_default();
        let kind = match said.as_str() {
            "text" => PropType::Text,
            "flag" => PropType::Flag,
            "choice" => PropType::Choice,
            "number" => PropType::Number,
            _ => {
                return Err(format!(
                    "The prop `{name}` is of type `{said}`, which is none here: a prop is {}.",
                    listed(PROP_TYPES, "or")
                ));
            }
        };
        let of: Vec<String> = match (kind, map.get("of")) {
            (PropType::Choice, Some(Value::Array(of)))
                if !of.is_empty() && of.iter().all(Value::is_string) =>
            {
                of.iter().filter_map(Value::as_str).map(str::to_string).collect()
            }
            (PropType::Choice, _) => {
                return Err(format!(
                    "The prop `{name}` is a choice with nothing to choose: say its choices in `of`."
                ));
            }
            (_, Some(_)) => return Err(format!("The prop `{name}` is no choice, and says `of`.")),
            (_, None) => Vec::new(),
        };
        let says = match map.get("says") {
            None => None,
            Some(Value::String(says)) => Some(says.clone()),
            Some(_) => return Err(format!("The prop `{name}`'s `says` is text.")),
        };
        let Some(default) = map.get("default").cloned() else {
            return Err(format!("The prop `{name}` has no `default`: say what it is where nothing says."));
        };
        let prop = Prop { name: name.to_string(), kind, of, default, says };
        if !prop.fits(&prop.default) {
            return Err(format!(
                "The prop `{name}`'s default, `{}`, is not what a {said} can be.",
                values::shown(&prop.default)
            ));
        }
        props.push(prop);
    }
    Ok(props)
}

fn variants_of(said: Option<&Value>, props: &[Prop]) -> Result<Vec<Variant>, String> {
    let list = match said {
        None => return Ok(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(_) => {
            return Err("The component's `variants` is a list, each with its `name` and `props`.".into());
        }
    };
    let mut variants = Vec::new();
    let mut names = BTreeSet::new();
    for one in list {
        let fine = one.as_object().filter(|map| {
            map.keys().all(|key| key == "name" || key == "props")
                && map.get("props").is_none_or(Value::is_object)
        });
        let Some(map) = fine else {
            return Err("The component's `variants` is a list, each with its `name` and `props`.".into());
        };
        let name = map.get("name").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty());
        let Some(name) = name else { return Err("A variant of the component has no `name`.".into()) };
        if !names.insert(name.to_string()) {
            return Err(format!("Two variants are called `{name}`."));
        }
        let set = map.get("props").and_then(Value::as_object).cloned().unwrap_or_default();
        let mut keys: Vec<&String> = set.keys().collect();
        keys.sort();
        for key in keys {
            let Some(prop) = props.iter().find(|prop| prop.name == *key) else {
                return Err(format!(
                    "The variant `{name}` sets `{key}`, which is none of the component's props."
                ));
            };
            if !prop.fits(&set[key.as_str()]) {
                return Err(format!(
                    "The variant `{name}` sets `{key}` to `{}`, which it can never be.",
                    values::shown(&set[key.as_str()])
                ));
            }
        }
        variants.push(Variant { name: name.to_string(), props: set });
    }
    Ok(variants)
}
