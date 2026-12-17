//! A screen of a project's design (`design/screens/<name>.json`): its
//! name, what it is called and said to be, the device it is drawn at (a
//! phone, a tablet, a desktop, or a width and height of its own) and the
//! tree it is drawn from ([`crate::tree`], with no props: a screen is no
//! component). [`checked`] refuses one in a sentence, as the client does
//! (the classic client's `src/designscreen.ts`), case for case (`crates/design/tests/cases/designcases.json`).

use serde_json::{Map, Value};

use crate::component::is_name;
use crate::tokens::{Tokens, listed};
use crate::tree::{self, Against, Node};
use crate::values;

/// What a screen's file may say.
pub const SAID: &[&str] = &["name", "title", "notes", "device", "root"];

/// The devices a screen may be drawn at by name, each its width and height.
pub const DEVICES: &[(&str, u32, u32)] =
    &[("phone", 390, 844), ("tablet", 834, 1194), ("desktop", 1440, 900)];

/// The narrowest and widest, and the shortest and tallest, a device of a screen's own may be.
pub const SMALLEST: u32 = 120;
pub const LARGEST: u32 = 4000;

/// What a screen is drawn at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Its name, where it is one of [`DEVICES`].
    pub preset: Option<String>,
    pub width: u32,
    pub height: u32,
}

/// A screen, checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub name: String,
    pub title: Option<String>,
    pub notes: Option<String>,
    pub device: Device,
    pub root: Node,
}

/// The screen `text` holds, kept as `name`, or why it cannot be read.
pub fn read(name: &str, text: &str, tokens: Option<&Tokens>) -> Result<Screen, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|err| format!("The screen `{name}` is not JSON: {err}."))?;
    checked(name, &value, tokens)
}

const DEVICE_SAID: &str = "`phone`, `tablet`, `desktop`, or its `width` and `height`";

/// The device a screen's `device` says.
pub fn device_of(said: Option<&Value>) -> Result<Device, String> {
    match said {
        None => Err(format!("The screen has no `device`: say {DEVICE_SAID}.")),
        Some(Value::String(word)) => DEVICES
            .iter()
            .find(|(name, ..)| name == word)
            .map(|(name, width, height)| Device {
                preset: Some(name.to_string()),
                width: *width,
                height: *height,
            })
            .ok_or_else(|| {
                format!("The screen's device is `{word}`, which is none here: it is {DEVICE_SAID}.")
            }),
        Some(other) => {
            let size = |key: &str| {
                other
                    .get(key)
                    .and_then(Value::as_u64)
                    .filter(|n| (SMALLEST as u64..=LARGEST as u64).contains(n))
            };
            match (other.as_object().map(Map::len), size("width"), size("height")) {
                (Some(2), Some(width), Some(height)) => {
                    Ok(Device { preset: None, width: width as u32, height: height as u32 })
                }
                _ => Err(format!(
                    "The screen's device is no device: a device of its own is its `width` and `height`, and \
                     nothing else, whole pixels from {SMALLEST} to {LARGEST}."
                )),
            }
        }
    }
}

/// The screen `value` is, kept under `name`, checked against `tokens`
/// where they are known, or the first reason it is not one.
pub fn checked(name: &str, value: &Value, tokens: Option<&Tokens>) -> Result<Screen, String> {
    let Value::Object(map) = value else {
        return Err(
            "A screen is a mapping with its `name`, its `device` and its `root`, and this is not one.".into(),
        );
    };
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| !SAID.contains(&key.as_str())) {
        return Err(format!(
            "The screen says `{other}`, which a screen does not: it says {}.",
            listed(SAID, "and")
        ));
    }
    let called = map.get("name").map(values::shown).unwrap_or_default();
    if !is_name(&called) {
        return Err(format!(
            "`{called}` is no screen's name: a name is small letters, digits and `-`, beginning with a letter."
        ));
    }
    if called != name {
        return Err(format!(
            "The screen is called `{called}` and is kept as `{name}`: its name is its file's."
        ));
    }
    let text = |key: &str| -> Result<Option<String>, String> {
        match map.get(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(format!("The screen's `{key}` is text.")),
        }
    };
    let (title, notes) = (text("title")?, text("notes")?);
    let device = device_of(map.get("device"))?;
    let Some(root) = map.get("root") else {
        return Err("The screen has no `root`: the node it is drawn from.".into());
    };
    let root = tree::checked(root, Against { props: &[], tokens })?;
    Ok(Screen { name: called, title, notes, device, root })
}
