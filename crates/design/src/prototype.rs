//! A design as a prototype (D5): what a node does when it is tapped,
//! hovered, pressed, waited on or keyed (its `interactions`), how one
//! screen gives way to another (a `transition`), and where a flow starts
//! (a page's `flows`, [`crate::canvas`]).
//!
//! An interaction is said on any node of a screen or a component (on a
//! component, every instance of it has it), and on a node inside an
//! instance by its override (`overrides.<path>.interactions`). Its form is
//! checked with the tree ([`interactions_checked`]); what it names (a
//! screen to go to or open over this one, a node to scroll to, a variant to
//! swap to) is checked against the project where it is known ([`reaches`]).
//! Each refusal is one sentence naming the node, which interaction of it,
//! and why, the same as the client's (the classic client's `src/designprototype.ts`), held to
//! the same cases (`crates/design/tests/cases/designcases.json`).

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::tokens::listed;
use crate::tree::Against;
use crate::values::{self, Type};

/// What starts an interaction: a tap (or a click), the pointer over it, a press held, a time after the screen is shown, a key.
pub const TRIGGERS: &[&str] = &["tap", "hover", "press", "after", "key"];
/// What an interaction does.
pub const ACTIONS: &[&str] = &["navigate", "overlay", "close", "back", "scroll", "swap", "link"];
/// Everything an interaction may say, in the order a sentence lists them.
pub const SAID: &[&str] = &[
    "on",
    "delay",
    "key",
    "do",
    "to",
    "route",
    "variant",
    "url",
    "position",
    "backdrop",
    "closeOutside",
    "transition",
];
/// How one screen gives way to another.
pub const TRANSITIONS: &[&str] =
    &["instant", "dissolve", "move-in", "move-out", "push", "slide-in", "slide-out", "smart"];
/// Which way a transition that moves goes.
pub const DIRECTIONS: &[&str] = &["left", "right", "up", "down"];
/// What a transition says.
pub const TRANSITION_SAID: &[&str] = &["type", "direction", "duration", "easing"];
/// The easings CSS names.
pub const EASINGS: &[&str] = &["linear", "ease", "ease-in", "ease-out", "ease-in-out"];
/// Where an overlay is put: in the middle of the screen, or under what opened it.
pub const POSITIONS: &[&str] = &["centre", "anchored"];
/// The keys named by a word that an interaction may be on, beside one letter, figure or sign.
pub const KEYS: &[&str] = &[
    "Escape",
    "Enter",
    "Tab",
    "Space",
    "Backspace",
    "Delete",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
    "Home",
    "End",
    "PageUp",
    "PageDown",
];
/// The longest a delay or a transition may take, in milliseconds.
pub const LONGEST: f64 = 60_000.0;

/// What an interaction that does `action` may say beside `on` and `do`.
fn takes(action: &str) -> &'static [&'static str] {
    match action {
        "navigate" => &["to", "route", "transition"],
        "overlay" => &["to", "position", "backdrop", "closeOutside", "transition"],
        "close" | "back" => &["transition"],
        "scroll" => &["to"],
        "swap" => &["variant"],
        "link" => &["url"],
        _ => &[],
    }
}

/// Whether `text` is a key an interaction may be on: one letter, figure or sign, or a key of [`KEYS`].
pub fn is_key(text: &str) -> bool {
    let mut letters = text.chars();
    let one =
        matches!((letters.next(), letters.next()), (Some(c), None) if !c.is_whitespace() && !c.is_control());
    one || KEYS.contains(&text)
}

/// Whether `text` is an address a link may open.
pub fn is_link(text: &str) -> bool {
    ["https://", "http://", "mailto:"].iter().any(|start| text.len() > start.len() && text.starts_with(start))
        && !text.chars().any(|c| c.is_whitespace() || c.is_control() || "<>\"\\".contains(c))
}

/// Whether the token `to`, said by `by`, is one of `kind`, where the tokens are known.
fn token(by: &str, to: &str, kind: Type, against: Against) -> Result<(), String> {
    let Some(tokens) = against.tokens else { return Ok(()) };
    if let Some(missing) = tokens.missing(by, to) {
        return Err(missing);
    }
    match tokens.kind_of(to) {
        Some(is) if is != kind => Err(format!(
            "{by} refers to `{to}`, which is a `{}`, where a `{}` is wanted.",
            is.word(),
            kind.word()
        )),
        _ => Ok(()),
    }
}

/// Whether `value` is a time: whole milliseconds, a duration (`300ms`), or a duration token.
fn timed(by: &str, value: &Value, against: Against) -> Result<(), String> {
    if let Some(to) = value.as_str().and_then(values::reference) {
        return token(by, to, Type::Duration, against);
    }
    let fine = match value {
        Value::Number(n) => n.as_f64().is_some_and(|n| (0.0..=LONGEST).contains(&n)),
        other => values::is_duration(other),
    };
    match fine {
        true => Ok(()),
        false => Err(format!(
            "{by} is `{}`, which is no duration: write milliseconds, a duration like `300ms`, or a duration token.",
            values::shown(value)
        )),
    }
}

/// Whether an interaction's `transition` is one.
fn transition(who: &str, value: &Value, against: Against) -> Result<(), String> {
    let Some(map) = value.as_object() else {
        return Err(format!(
            "{who}'s `transition` is a mapping of its `type`, `direction`, `duration` and `easing`."
        ));
    };
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| !TRANSITION_SAID.contains(&key.as_str())) {
        return Err(format!(
            "{who}'s transition says `{other}`, which a transition does not: it says {}.",
            listed(TRANSITION_SAID, "and")
        ));
    }
    let kind = map.get("type").map(values::shown).unwrap_or_default();
    if !TRANSITIONS.contains(&kind.as_str()) {
        return Err(format!(
            "{who}'s transition is `{kind}`, which is none here: it is {}.",
            listed(TRANSITIONS, "or")
        ));
    }
    if let Some(way) = map.get("direction") {
        if !["move-in", "move-out", "push", "slide-in", "slide-out"].contains(&kind.as_str()) {
            return Err(format!("{who}'s transition is `{kind}`, which goes no way, and says `direction`."));
        }
        let way = values::shown(way);
        if !DIRECTIONS.contains(&way.as_str()) {
            return Err(format!(
                "{who}'s transition goes `{way}`, which is no way: it goes {}.",
                listed(DIRECTIONS, "or")
            ));
        }
    }
    if let Some(duration) = map.get("duration") {
        timed(&format!("{who}'s `duration`"), duration, against)?;
    }
    if let Some(easing) = map.get("easing") {
        let by = format!("{who}'s `easing`");
        if let Some(to) = easing.as_str().and_then(values::reference) {
            return token(&by, to, Type::CubicBezier, against);
        }
        let fine =
            easing.as_str().is_some_and(|word| EASINGS.contains(&word)) || values::is_cubic_bezier(easing);
        if !fine {
            return Err(format!(
                "{by} is `{}`, which is no easing: write {}, the four numbers of a cubic Bézier, or a `cubicBezier` token.",
                values::shown(easing),
                listed(EASINGS, "or")
            ));
        }
    }
    Ok(())
}

/// Whether the `interactions` a node (or an override of a node inside an
/// instance, as `id`) says are what interactions are: each on a trigger,
/// doing one thing, saying only what that takes, each value of its kind.
pub(crate) fn interactions_checked(id: &str, said: Option<&Value>, against: Against) -> Result<(), String> {
    let list = match said {
        None => return Ok(()),
        Some(Value::Array(list)) => list,
        Some(_) => return Err(format!("`{id}`'s `interactions` is a list, each with `on` and `do`.")),
    };
    for (at, one) in list.iter().enumerate() {
        let who = format!("`{id}`'s interaction {}", at + 1);
        let Some(map) = one.as_object() else {
            return Err(format!("`{id}`'s `interactions` is a list, each with `on` and `do`."));
        };
        interaction(&who, map, against)?;
    }
    Ok(())
}

fn interaction(who: &str, map: &Map<String, Value>, against: Against) -> Result<(), String> {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| !SAID.contains(&key.as_str())) {
        return Err(format!(
            "{who} says `{other}`, which an interaction does not: it says {}.",
            listed(SAID, "and")
        ));
    }
    let on = map.get("on").map(values::shown).unwrap_or_default();
    if !TRIGGERS.contains(&on.as_str()) {
        return Err(format!("{who} is on `{on}`, which is none here: it is on {}.", listed(TRIGGERS, "or")));
    }
    for (key, trigger) in [("delay", "after"), ("key", "key")] {
        if map.contains_key(key) && on != trigger {
            return Err(format!("{who} says `{key}`, which an interaction on `{on}` does not."));
        }
    }
    match on.as_str() {
        "after" => match map.get("delay") {
            None => {
                return Err(format!(
                    "{who} is after a delay, and says no `delay`: say it in milliseconds, or as a duration."
                ));
            }
            Some(delay) => timed(&format!("{who}'s `delay`"), delay, against)?,
        },
        "key" => match map.get("key") {
            None => {
                return Err(format!(
                    "{who} is on a key, and says no `key`: say which, like `Escape` or `a`."
                ));
            }
            Some(key) if key.as_str().is_some_and(is_key) => {}
            Some(key) => {
                return Err(format!(
                    "{who} is on the key `{}`, which is none: a key is one letter, figure or sign, or {}.",
                    values::shown(key),
                    listed(KEYS, "or")
                ));
            }
        },
        _ => {}
    }
    let action = map.get("do").map(values::shown).unwrap_or_default();
    if !ACTIONS.contains(&action.as_str()) {
        return Err(format!(
            "{who} does `{action}`, which is nothing here: it does {}.",
            listed(ACTIONS, "or")
        ));
    }
    let own = takes(&action);
    if let Some(other) = keys
        .iter()
        .find(|key| !["on", "do", "delay", "key"].contains(&key.as_str()) && !own.contains(&key.as_str()))
    {
        return Err(format!("{who} says `{other}`, which an interaction that does `{action}` does not."));
    }
    if let (true, Some(route)) = (action == "navigate", map.get("route")) {
        if let Some(to) = map.get("to") {
            return Err(format!(
                "{who} goes to `{}` and to the route `{}`: say one, the screen in `to` or the page's route in `route`.",
                values::shown(to),
                values::shown(route)
            ));
        }
        let fine = route
            .as_str()
            .is_some_and(|route| crate::site::route_wrong(route).is_none() && !route.contains(':'));
        if !fine {
            return Err(format!(
                "{who}'s `route` is `{}`, which is no page's route: write one with no param, like `/pricing`.",
                values::shown(route)
            ));
        }
    } else if own.contains(&"to") {
        match map.get("to") {
            None => return Err(format!("{who} does `{action}` to nothing: say where in `to`.")),
            Some(Value::String(to)) if values::is_name(to) => {}
            Some(to) => {
                return Err(format!(
                    "{who}'s `to` is `{}`, which names nothing: it is a screen's name, or a node's id.",
                    values::shown(to)
                ));
            }
        }
    }
    if action == "swap" && !map.get("variant").and_then(Value::as_str).is_some_and(|v| !v.trim().is_empty()) {
        return Err(format!("{who} swaps to no variant: say which in `variant`."));
    }
    if action == "link" {
        match map.get("url") {
            None => return Err(format!("{who} opens no link: say its address in `url`.")),
            Some(url) if url.as_str().is_some_and(is_link) => {}
            Some(url) => {
                return Err(format!(
                    "{who} opens `{}`, which is no link: write an address beginning `https://`, `http://` or `mailto:`.",
                    values::shown(url)
                ));
            }
        }
    }
    if let Some(position) = map.get("position") {
        let position = values::shown(position);
        if !POSITIONS.contains(&position.as_str()) {
            return Err(format!(
                "{who} puts its overlay `{position}`, which is nowhere: it is {}.",
                listed(POSITIONS, "or")
            ));
        }
    }
    if let Some(backdrop) = map.get("backdrop") {
        let by = format!("{who}'s `backdrop`");
        match backdrop.as_str() {
            Some(text) if values::reference(text).is_some() => {
                token(&by, values::reference(text).unwrap_or_default(), Type::Color, against)?
            }
            Some(text) if text == "none" || values::is_colour(text) => {}
            _ => {
                return Err(format!(
                    "{by} is `{}`, which is no colour: write a colour, a colour token, or `none`.",
                    values::shown(backdrop)
                ));
            }
        }
    }
    if map.get("closeOutside").is_some_and(|said| !said.is_boolean()) {
        return Err(format!("{who}'s `closeOutside` is true or false."));
    }
    if let Some(said) = map.get("transition") {
        transition(who, said, against)?;
    }
    Ok(())
}

/// What file a tree is of, for what its interactions may name: a screen, or a component and its variants.
#[derive(Clone, Copy)]
pub enum Of<'a> {
    Screen,
    Component(&'a Value),
}

/// What a file's interactions are checked against, where it is known: the
/// project's screens, and its components (each its name and what its file holds).
#[derive(Clone, Copy, Default)]
pub struct Reach<'a> {
    pub screens: Option<&'a [String]>,
    pub components: Option<&'a [(String, Value)]>,
}

fn variants_of(component: &Value) -> Vec<&str> {
    let list = component.get("variants").and_then(Value::as_array);
    list.into_iter().flatten().filter_map(|one| one.get("name").and_then(Value::as_str)).collect()
}

fn ids_in<'a>(node: &'a Value, into: &mut BTreeSet<&'a str>) {
    if let Some(id) = node.get("id").and_then(Value::as_str) {
        into.insert(id);
    }
    for child in node.get("children").and_then(Value::as_array).into_iter().flatten() {
        ids_in(child, into);
    }
}

/// The component a node at `path` inside an instance of `component` is a
/// node of: the component itself for a node of its own, and below an
/// instance inside it, that instance's, where every component is known.
fn holder<'a>(component: &str, path: &str, reach: Reach<'a>) -> Option<(String, &'a Value)> {
    let all = reach.components?;
    let find = |name: &str| all.iter().find(|(one, _)| one == name).map(|(_, value)| value);
    let mut name = component.to_string();
    let mut held = find(&name)?;
    let parts: Vec<&str> = path.split('/').collect();
    for part in &parts[..parts.len().saturating_sub(1)] {
        let mut found = None;
        let mut stack: Vec<&Value> = held.get("root").into_iter().collect();
        while let Some(node) = stack.pop() {
            if node.get("id").and_then(Value::as_str) == Some(part) {
                found = Some(node);
                break;
            }
            stack.extend(node.get("children").and_then(Value::as_array).into_iter().flatten());
        }
        name = found?.get("props")?.get("component")?.as_str()?.to_string();
        held = find(&name)?;
    }
    Some((name, held))
}

/// Whether what the interactions of the tree of the file `name` (a screen,
/// or a component) name is there: each screen gone to or opened over this
/// one a screen of the project, each node scrolled to a node of the tree,
/// each variant swapped to a variant of the component it swaps. The nodes
/// are looked at in the order of the tree, each override in the order of
/// its path's letters.
pub fn reaches(name: &str, root: &Value, of: Of, reach: Reach) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    ids_in(root, &mut ids);
    let mut stack = vec![root];
    let what = match of {
        Of::Screen => format!("the screen `{name}`"),
        Of::Component(_) => format!("the component `{name}`"),
    };
    while let Some(node) = stack.pop() {
        let id = node.get("id").and_then(Value::as_str).unwrap_or_default();
        let props = node.get("props");
        let component = props.and_then(|props| props.get("component")).and_then(Value::as_str);
        let instance = node.get("kind").and_then(Value::as_str) == Some("instance");
        // What a swap on a node of its own swaps: the component it is of, or the instance it is.
        let swaps = match of {
            Of::Component(value) => Some((name.to_string(), Some(value))),
            Of::Screen if instance => component.map(|component| {
                let known = reach.components.and_then(|all| all.iter().find(|(one, _)| one == component));
                (component.to_string(), known.map(|(_, value)| value))
            }),
            Of::Screen => None,
        };
        named(
            id,
            node.get("interactions"),
            swaps.as_ref().map(|(n, v)| (n.as_str(), *v)),
            &ids,
            &what,
            reach,
        )?;
        if let (true, Some(component), Some(overrides)) =
            (instance, component, props.and_then(|props| props.get("overrides")).and_then(Value::as_object))
        {
            let mut paths: Vec<&String> = overrides.keys().collect();
            paths.sort();
            for path in paths {
                let held = holder(component, path, reach);
                let swaps = Some(held.as_ref().map_or((component, None), |(n, v)| (n.as_str(), Some(*v))));
                let at = format!("{id}/{path}");
                named(&at, overrides[path.as_str()].get("interactions"), swaps, &ids, &what, reach)?;
            }
        }
        let children = node.get("children").and_then(Value::as_array);
        stack.extend(children.into_iter().flatten().rev());
    }
    Ok(())
}

fn named(
    id: &str,
    said: Option<&Value>,
    swaps: Option<(&str, Option<&Value>)>,
    ids: &BTreeSet<&str>,
    what: &str,
    reach: Reach,
) -> Result<(), String> {
    for (at, one) in said.and_then(Value::as_array).into_iter().flatten().enumerate() {
        let who = format!("`{id}`'s interaction {}", at + 1);
        let to = one.get("to").and_then(Value::as_str).unwrap_or_default();
        let gone = reach.screens.is_some_and(|screens| !screens.iter().any(|one| one == to));
        match one.get("do").and_then(Value::as_str).unwrap_or_default() {
            // A route is the site's, which is checked as it is published.
            "navigate" if gone && one.get("route").is_none() => {
                return Err(format!("{who} goes to `{to}`, which is no screen of the project."));
            }
            "overlay" if gone => {
                return Err(format!(
                    "{who} opens `{to}` as an overlay, and `{to}` is no screen of the project."
                ));
            }
            "scroll" if !ids.contains(to) => {
                return Err(format!("{who} scrolls to `{to}`, which is no node of {what}."));
            }
            "swap" => {
                let variant = one.get("variant").and_then(Value::as_str).unwrap_or_default();
                match swaps {
                    None => {
                        return Err(format!(
                            "{who} swaps a variant, and `{id}` is no instance: put it on an instance, or on a node of its component."
                        ));
                    }
                    Some((component, Some(value))) if !variants_of(value).contains(&variant) => {
                        return Err(format!(
                            "{who} swaps to `{variant}`, which is no variant of `{component}`."
                        ));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok(())
}
