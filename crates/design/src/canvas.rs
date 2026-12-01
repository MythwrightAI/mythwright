//! Where a project's screens are laid out (`design/canvas.json`): pages,
//! each an id, a name and its frames, and each frame a screen at a place
//! on the page's board. What a frame looks like is its screen's; the
//! canvas says only where it is. [`checked`] refuses one in a sentence,
//! as the client does (`ui/src/designscreen.ts`), case for case
//! (`ui/src/designcases.json`).

use std::collections::BTreeSet;

use serde_json::Value;

use crate::component::is_name;
use crate::values;

/// How many pages a canvas has at most, and frames a page.
pub const MOST_PAGES: usize = 100;
pub const MOST_FRAMES: usize = 500;
/// How far from the middle of a board a frame may be, either way.
pub const FARTHEST: f64 = 100_000.0;
/// The most letters a page's name has.
pub const LONGEST_NAME: usize = 60;

/// One frame: a screen, by its name, at a place on its page.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub screen: String,
    pub x: f64,
    pub y: f64,
}

/// One page of the canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub frames: Vec<Frame>,
}

/// The canvas `text` holds, or why it cannot be read; each frame's screen
/// one of `screens` where they are known.
pub fn read(text: &str, screens: Option<&[String]>) -> Result<Vec<Page>, String> {
    let value: Value = serde_json::from_str(text).map_err(|err| format!("The canvas is not JSON: {err}."))?;
    checked(&value, screens)
}

/// The pages `value` holds, checked, or the first reason it cannot be.
pub fn checked(value: &Value, screens: Option<&[String]>) -> Result<Vec<Page>, String> {
    let wrong = || "The canvas is a mapping with its `pages`, a list, and this is not one.".to_string();
    let map = value.as_object().ok_or_else(wrong)?;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| key.as_str() != "pages") {
        return Err(format!("The canvas says `{other}`, which a canvas does not: it says `pages`."));
    }
    let list = map.get("pages").and_then(Value::as_array).ok_or_else(wrong)?;
    if list.len() > MOST_PAGES {
        return Err(format!("The canvas has more than {MOST_PAGES} pages."));
    }
    let (mut pages, mut ids) = (Vec::new(), BTreeSet::new());
    for (at, one) in list.iter().enumerate() {
        let n = at + 1;
        let Some(page) = one.as_object() else {
            return Err(format!(
                "Page {n} of the canvas is {}, and a page is a mapping with its `id`, `name` and `frames`.",
                values::kind_of(one)
            ));
        };
        let id = page.get("id").and_then(Value::as_str).filter(|id| values::is_name(id));
        let Some(id) = id else {
            return Err(format!("Page {n} of the canvas has no `id` of letters, digits, `-` and `_`."));
        };
        if !ids.insert(id.to_string()) {
            return Err(format!("Two pages of the canvas are `{id}`."));
        }
        let mut keys: Vec<&String> = page.keys().collect();
        keys.sort();
        if let Some(other) = keys.iter().find(|key| !["id", "name", "frames"].contains(&key.as_str())) {
            return Err(format!(
                "The page `{id}` says `{other}`, which a page does not: it says `id`, `name` and `frames`."
            ));
        }
        let name = page.get("name").and_then(Value::as_str).map(str::trim).filter(|name| {
            !name.is_empty() && name.chars().count() <= LONGEST_NAME && !name.chars().any(char::is_control)
        });
        let Some(name) = name else {
            return Err(format!(
                "The page `{id}` has no `name`: say what it is called, in {LONGEST_NAME} letters at most."
            ));
        };
        let frames = match page.get("frames") {
            None => Vec::new(),
            Some(Value::Array(frames)) => frames_of(id, frames, screens)?,
            Some(_) => {
                return Err(format!("The page `{id}`'s `frames` is a list, each a screen and where it is."));
            }
        };
        pages.push(Page { id: id.to_string(), name: name.to_string(), frames });
    }
    Ok(pages)
}

fn frames_of(id: &str, list: &[Value], screens: Option<&[String]>) -> Result<Vec<Frame>, String> {
    if list.len() > MOST_FRAMES {
        return Err(format!("The page `{id}` has more than {MOST_FRAMES} frames."));
    }
    let (mut frames, mut placed) = (Vec::new(), BTreeSet::new());
    for (at, one) in list.iter().enumerate() {
        let n = at + 1;
        let fine = one
            .as_object()
            .filter(|frame| frame.keys().all(|key| ["screen", "x", "y"].contains(&key.as_str())));
        let Some(frame) = fine else {
            return Err(format!(
                "Frame {n} of the page `{id}` is a mapping of its `screen`, `x` and `y`, and nothing else."
            ));
        };
        let screen = frame.get("screen").map(values::shown).unwrap_or_default();
        if !is_name(&screen) {
            return Err(format!(
                "Frame {n} of the page `{id}` places `{screen}`, which is no screen's name."
            ));
        }
        if !placed.insert(screen.clone()) {
            return Err(format!("The page `{id}` places `{screen}` twice: a screen is one frame of a page."));
        }
        if let Some(known) = screens
            && !known.contains(&screen)
        {
            return Err(format!("The page `{id}` places `{screen}`, which is no screen of the project."));
        }
        let mut place = [0.0; 2];
        for (slot, key) in place.iter_mut().zip(["x", "y"]) {
            let said = frame.get(key).cloned().unwrap_or(Value::Null);
            *slot = said.as_f64().filter(|n| n.abs() <= FARTHEST).ok_or_else(|| {
                format!(
                    "`{key}` of frame {n} of the page `{id}` is `{}`: a place is a number from -100000 to 100000.",
                    values::shown(&said)
                )
            })?;
        }
        frames.push(Frame { screen, x: place[0], y: place[1] });
    }
    Ok(frames)
}
