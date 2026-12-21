//! Where a project's screens are laid out (`design/canvas.json`): pages,
//! each an id, a name and its frames, and each frame a screen, or a main
//! component, at a place on the page's board. What a frame looks like is
//! its screen's or its component's; the canvas says only where it is. [`checked`] refuses one in a sentence,
//! as the client does (the classic client's `src/designscreen.ts`), case for case
//! (`crates/design/tests/cases/designcases.json`).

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

/// What a frame shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placed {
    /// A screen, by its name.
    Screen(String),
    /// A main component, by its name: where it is edited, and every instance of it follows.
    Component(String),
}

/// One frame: a screen or a component at a place on its page.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub of: Placed,
    /// The breakpoint a screen's frame is drawn at, where it says one: its
    /// width that breakpoint's, so that a screen is framed once at each
    /// breakpoint side by side ([`crate::breakpoints`]).
    pub breakpoint: Option<String>,
    pub x: f64,
    pub y: f64,
}

/// A flow of a prototype: a named starting point, a screen of its page that Play begins at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    pub name: String,
    /// The screen it starts at, by name: one framed on its page.
    pub start: String,
    pub description: Option<String>,
}

/// The most flows a page has.
pub const MOST_FLOWS: usize = 50;

/// One page of the canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub frames: Vec<Frame>,
    pub flows: Vec<Flow>,
}

/// The canvas `text` holds, or why it cannot be read; each frame's screen
/// one of `screens`, and its component one of `components`, where they are known.
pub fn read(
    text: &str,
    screens: Option<&[String]>,
    components: Option<&[String]>,
) -> Result<Vec<Page>, String> {
    let value: Value = serde_json::from_str(text).map_err(|err| format!("The canvas is not JSON: {err}."))?;
    checked(&value, screens, components)
}

/// The pages `value` holds, checked, or the first reason it cannot be.
pub fn checked(
    value: &Value,
    screens: Option<&[String]>,
    components: Option<&[String]>,
) -> Result<Vec<Page>, String> {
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
        if let Some(other) =
            keys.iter().find(|key| !["id", "name", "frames", "flows"].contains(&key.as_str()))
        {
            return Err(format!(
                "The page `{id}` says `{other}`, which a page does not: it says `id`, `name`, `frames` and `flows`."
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
            Some(Value::Array(frames)) => frames_of(id, frames, screens, components)?,
            Some(_) => {
                return Err(format!("The page `{id}`'s `frames` is a list, each a screen and where it is."));
            }
        };
        let flows = flows_of(id, page.get("flows"), &frames)?;
        pages.push(Page { id: id.to_string(), name: name.to_string(), frames, flows });
    }
    Ok(pages)
}

fn frames_of(
    id: &str,
    list: &[Value],
    screens: Option<&[String]>,
    components: Option<&[String]>,
) -> Result<Vec<Frame>, String> {
    if list.len() > MOST_FRAMES {
        return Err(format!("The page `{id}` has more than {MOST_FRAMES} frames."));
    }
    let (mut frames, mut placed) = (Vec::new(), BTreeSet::new());
    for (at, one) in list.iter().enumerate() {
        let n = at + 1;
        let fine = one.as_object().filter(|frame| {
            frame.keys().all(|key| ["screen", "component", "x", "y", "breakpoint"].contains(&key.as_str()))
                && frame.contains_key("screen") != frame.contains_key("component")
                && !(frame.contains_key("component") && frame.contains_key("breakpoint"))
        });
        let Some(frame) = fine else {
            return Err(format!(
                "Frame {n} of the page `{id}` is a mapping of its `screen` or its `component`, `x` and `y`, and a screen's \
                 `breakpoint`, and nothing else."
            ));
        };
        let breakpoint = frame.get("breakpoint").map(values::shown);
        let of = if let Some(said) = frame.get("component") {
            let component = values::shown(said);
            if !is_name(&component) {
                return Err(format!(
                    "Frame {n} of the page `{id}` places the component `{component}`, which is no component's name."
                ));
            }
            if !placed.insert(format!("component:{component}")) {
                return Err(format!(
                    "The page `{id}` places the component `{component}` twice: a component is one frame of a page."
                ));
            }
            if let Some(known) = components
                && !known.contains(&component)
            {
                return Err(format!(
                    "The page `{id}` places the component `{component}`, which is no component of the project."
                ));
            }
            Placed::Component(component)
        } else {
            let screen = frame.get("screen").map(values::shown).unwrap_or_default();
            if !is_name(&screen) {
                return Err(format!(
                    "Frame {n} of the page `{id}` places `{screen}`, which is no screen's name."
                ));
            }
            if let Some(at) = breakpoint.as_deref().filter(|at| !values::is_name(at)) {
                return Err(format!(
                    "Frame {n} of the page `{id}` draws `{screen}` at `{at}`, which is no breakpoint's name."
                ));
            }
            let key = breakpoint.as_ref().map_or_else(|| screen.clone(), |at| format!("{screen}@{at}"));
            if !placed.insert(key) {
                return Err(match &breakpoint {
                    None => {
                        format!("The page `{id}` places `{screen}` twice: a screen is one frame of a page.")
                    }
                    Some(at) => format!(
                        "The page `{id}` places `{screen}` at `{at}` twice: a screen is one frame of a page at each breakpoint."
                    ),
                });
            }
            if let Some(known) = screens
                && !known.contains(&screen)
            {
                return Err(format!("The page `{id}` places `{screen}`, which is no screen of the project."));
            }
            Placed::Screen(screen)
        };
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
        frames.push(Frame { of, breakpoint, x: place[0], y: place[1] });
    }
    Ok(frames)
}

/// The flows a page says, each a name of its own and a screen framed on the page to start at.
fn flows_of(id: &str, said: Option<&Value>, frames: &[Frame]) -> Result<Vec<Flow>, String> {
    let list = match said {
        None => return Ok(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(_) => {
            return Err(format!("The page `{id}`'s `flows` is a list, each with its `name` and `start`."));
        }
    };
    if list.len() > MOST_FLOWS {
        return Err(format!("The page `{id}` has more than {MOST_FLOWS} flows."));
    }
    let mut flows: Vec<Flow> = Vec::new();
    for one in list {
        let Some(flow) = one.as_object() else {
            return Err(format!("The page `{id}`'s `flows` is a list, each with its `name` and `start`."));
        };
        let name = flow.get("name").and_then(Value::as_str).map(str::trim).filter(|name| {
            !name.is_empty() && name.chars().count() <= LONGEST_NAME && !name.chars().any(char::is_control)
        });
        let Some(name) = name else {
            return Err(format!(
                "A flow of the page `{id}` has no `name`: say what it is called, in {LONGEST_NAME} letters at most."
            ));
        };
        let mut keys: Vec<&String> = flow.keys().collect();
        keys.sort();
        if let Some(other) = keys.iter().find(|key| !["name", "start", "description"].contains(&key.as_str()))
        {
            return Err(format!(
                "The flow `{name}` says `{other}`, which a flow does not: it says `name`, `start` and `description`."
            ));
        }
        if flows.iter().any(|was| was.name == name) {
            return Err(format!("Two flows of the page `{id}` are called `{name}`."));
        }
        let start = flow.get("start").map(values::shown).unwrap_or_default();
        if !frames.iter().any(|frame| frame.of == Placed::Screen(start.clone())) {
            return Err(format!(
                "The flow `{name}` starts at `{start}`, which is no screen on the page `{id}`."
            ));
        }
        let description = match flow.get("description") {
            None => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(_) => return Err(format!("The flow `{name}`'s `description` is text.")),
        };
        flows.push(Flow { name: name.to_string(), start, description });
    }
    Ok(flows)
}
