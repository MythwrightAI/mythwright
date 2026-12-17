//! An instance of a component, anywhere a tree has one: in a screen, or
//! inside another component. What it is given beside its component's name
//! (`variant`, its `props`, its `overrides`, and children each in a slot),
//! and what it comes to drawn ([`resolve`]): the component's tree with the
//! variant's and the instance's props laid over its defaults, `if`, `when`
//! and `binds` worked out, each override laid over the node its path names,
//! and each child given put in the slot it says (the first slot where it
//! says none). What it comes to is plain nodes a screen may hold, which is
//! what detaching an instance writes in its place; an instance inside the
//! component stays one, with what was said of the nodes inside it carried
//! down to it.
//!
//! An override is kept by the path of the node it changes (its id, and
//! below an instance inside the component that instance's id and the id
//! inside, joined by `/`), never as a copy of the tree, so that a change of
//! the main component reaches every instance and each keeps its own. One
//! whose node is gone from the component is kept and said to be unused
//! ([`Resolved::unused`]), not lost.
//!
//! A component may not hold an instance of itself, directly or through
//! others ([`loops`]). Each rule is the client's too (the classic client's `src/designinstance.ts`),
//! held to the same cases (`crates/design/tests/cases/designcases.json`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::tokens::listed;
use crate::tree::{self, Against, Kind};
use crate::values;

/// What an override of a node may change, in the order a sentence says them.
pub const OVERRIDDEN: &[&str] = &["text", "src", "alt", "href", "style", "props", "variant", "interactions"];
/// The props of a node an override sets as they are said, where its kind takes them.
pub const TEXTS: &[&str] = &["text", "src", "alt", "href"];
/// How many components deep a path or a drawing goes inside others.
pub const DEEPEST: usize = 8;

/// Whether `path` names a node inside an instance: ids joined by `/`.
pub fn is_path(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() <= DEEPEST && parts.iter().all(|part| values::is_name(part))
}

/// Whether an instance's `overrides` are what overrides are: each a path,
/// and a mapping of what it changes, its style checked as a node's is.
pub(crate) fn overrides_checked(id: &str, said: &Value, against: Against) -> Result<(), String> {
    let Some(map) = said.as_object() else {
        return Err(format!(
            "`{id}`'s `overrides` is a mapping of the paths of its component's nodes to what is changed of each."
        ));
    };
    let mut paths: Vec<&String> = map.keys().collect();
    paths.sort();
    for path in paths {
        if !is_path(path) {
            return Err(format!(
                "`{id}` overrides `{path}`, which is no path of a component's nodes: a path is their ids joined by `/`."
            ));
        }
        let Some(change) = map[path.as_str()].as_object() else {
            return Err(format!(
                "`{id}`'s override of `{path}` is a mapping of what is changed of that node."
            ));
        };
        let mut keys: Vec<&String> = change.keys().collect();
        keys.sort();
        for key in keys {
            let value = &change[key.as_str()];
            match key.as_str() {
                "style" => {
                    let Some(style) = value.as_object() else {
                        return Err(format!(
                            "`{id}`'s override of `{path}` sets `style`, which is a mapping of properties to values."
                        ));
                    };
                    let mut properties: Vec<&String> = style.keys().collect();
                    properties.sort();
                    let at = format!("{id}/{path}");
                    for property in properties {
                        tree::styled(&at, property, &style[property.as_str()], against)?;
                    }
                }
                "props" if !value.is_object() => {
                    return Err(format!(
                        "`{id}`'s override of `{path}` sets `props`, which is a mapping of a component's props to their values."
                    ));
                }
                "props" => {}
                "interactions" => {
                    crate::prototype::interactions_checked(&format!("{id}/{path}"), Some(value), against)?
                }
                word if OVERRIDDEN.contains(&word) => {
                    if !value.is_string() {
                        return Err(format!(
                            "`{id}`'s override of `{path}` sets `{word}` to something that is not text."
                        ));
                    }
                }
                other => {
                    return Err(format!(
                        "`{id}`'s override of `{path}` says `{other}`, which an override does not: it says {}.",
                        listed(OVERRIDDEN, "and")
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The components a tree holds instances of, by name, wherever in it.
pub fn instanced(node: &Value, into: &mut BTreeSet<String>) {
    if node.get("kind").and_then(Value::as_str) == Some("instance")
        && let Some(name) = node.get("props").and_then(|props| props.get("component")).and_then(Value::as_str)
    {
        into.insert(name.to_string());
    }
    for child in node.get("children").and_then(Value::as_array).into_iter().flatten() {
        instanced(child, into);
    }
}

/// Whether the component `name`, as `value` has it, would hold an instance
/// of itself, directly or through the components of `others` (each its
/// name and what its file holds): refused in a sentence naming the loop,
/// the components looked at in the order of their names.
pub fn loops(name: &str, value: &Value, others: &[(String, Value)]) -> Result<(), String> {
    let mut uses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (other, held) in others.iter().filter(|(other, _)| other != name) {
        let mut set = BTreeSet::new();
        if let Some(root) = held.get("root") {
            instanced(root, &mut set);
        }
        uses.insert(other.clone(), set);
    }
    let mut own = BTreeSet::new();
    if let Some(root) = value.get("root") {
        instanced(root, &mut own);
    }
    uses.insert(name.to_string(), own);
    let mut path = vec![name.to_string()];
    let mut seen = BTreeSet::new();
    if comes_back(name, &uses, &mut path, &mut seen) {
        let chain: Vec<String> = path.iter().map(|one| format!("`{one}`")).collect();
        return Err(format!(
            "The component `{name}` would hold itself: {}. An instance cannot be inside the component it is an instance of.",
            chain.join(" → ")
        ));
    }
    Ok(())
}

fn comes_back(
    to: &str,
    uses: &BTreeMap<String, BTreeSet<String>>,
    path: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
) -> bool {
    let at = path.last().cloned().unwrap_or_default();
    for next in uses.get(&at).into_iter().flatten() {
        if next == to {
            path.push(next.clone());
            return true;
        }
        if seen.insert(next.clone()) {
            path.push(next.clone());
            if comes_back(to, uses, path, seen) {
                return true;
            }
            path.pop();
        }
    }
    false
}

/// What an instance comes to.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    /// Its component's tree as plain nodes, with its id, or none where its
    /// component is none of those known or is not drawn with its props.
    pub root: Option<Value>,
    /// The paths of its overrides that name no node of its component.
    pub unused: Vec<String>,
    /// The ids of the children it is given that go in no slot of its component.
    pub unplaced: Vec<String>,
}

impl Resolved {
    /// As the table of cases says it.
    pub fn as_value(&self) -> Value {
        serde_json::json!({ "root": self.root, "unused": self.unused, "unplaced": self.unplaced })
    }
}

fn mapping(value: Option<&Value>) -> Map<String, Value> {
    value.and_then(Value::as_object).cloned().unwrap_or_default()
}

fn list(value: Option<&Value>) -> &[Value] {
    value.and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

fn matches(asked: &Map<String, Value>, props: &Map<String, Value>) -> bool {
    asked.iter().all(|(name, value)| props.get(name) == Some(value))
}

/// The names of the slots of a tree, in the order they come in it.
pub fn slots_in(node: &Value, into: &mut Vec<String>) {
    if node.get("kind").and_then(Value::as_str) == Some("slot")
        && let Some(name) = node.get("props").and_then(|props| props.get("name")).and_then(Value::as_str)
        && !into.iter().any(|one| one == name)
    {
        into.push(name.to_string());
    }
    for child in list(node.get("children")) {
        slots_in(child, into);
    }
}

/// Every path an override of an instance of the tree `node` may name: each
/// node's id, and below each instance in it the paths of its component.
pub fn paths_in(
    node: &Value,
    components: &BTreeMap<String, Value>,
    within: &[String],
    into: &mut BTreeSet<String>,
) {
    let Some(id) = node.get("id").and_then(Value::as_str) else { return };
    into.insert(id.to_string());
    let name = node.get("props").and_then(|props| props.get("component")).and_then(Value::as_str);
    if node.get("kind").and_then(Value::as_str) == Some("instance")
        && let Some(name) = name
        && let Some(root) = components.get(name).and_then(|component| component.get("root"))
        && !within.iter().any(|one| one == name)
        && within.len() < DEEPEST
    {
        let deeper: Vec<String> = within.iter().cloned().chain([name.to_string()]).collect();
        let mut below = BTreeSet::new();
        paths_in(root, components, &deeper, &mut below);
        into.extend(below.into_iter().map(|path| format!("{id}/{path}")));
    }
    for child in list(node.get("children")) {
        paths_in(child, components, within, into);
    }
}

/// One override laid over another: its style and props over theirs, the rest in their place.
fn laid(under: Option<&Value>, over: &Map<String, Value>) -> Value {
    let mut out = mapping(under);
    for (key, value) in over {
        match (key.as_str(), out.get(key).and_then(Value::as_object), value.as_object()) {
            ("style" | "props", Some(was), Some(now)) => {
                let mut both = was.clone();
                both.extend(now.clone());
                out.insert(key.clone(), Value::Object(both));
            }
            _ => {
                out.insert(key.clone(), value.clone());
            }
        }
    }
    Value::Object(out)
}

struct Flattening<'a> {
    props: &'a Map<String, Value>,
    overrides: &'a Map<String, Value>,
    given: &'a BTreeMap<String, Vec<Value>>,
}

/// A node of a component's tree as plain nodes: what its props make of it,
/// with what is overridden of it, its slots holding what was given them.
fn flat(node: &Value, with: &Flattening) -> Option<Value> {
    let map = node.as_object()?;
    if !matches(&mapping(map.get("if")), with.props) {
        return None;
    }
    let id = map.get("id").and_then(Value::as_str).unwrap_or_default();
    let said = map.get("kind").and_then(Value::as_str).unwrap_or("frame");
    let kind = Kind::read(said).unwrap_or(Kind::Frame);
    let mut style = mapping(map.get("style"));
    for one in list(map.get("when")) {
        if matches(&mapping(one.get("if")), with.props) {
            style.extend(mapping(one.get("style")));
        }
    }
    let mut props = mapping(map.get("props"));
    for (key, to) in mapping(map.get("binds")) {
        match to.as_str().and_then(|to| with.props.get(to)) {
            None | Some(Value::Null) => {
                props.remove(&key);
            }
            Some(Value::String(text)) => {
                props.insert(key, Value::String(text.clone()));
            }
            Some(other) => {
                props.insert(key, Value::String(other.to_string()));
            }
        }
    }
    if let Some(change) = with.overrides.get(id).and_then(Value::as_object) {
        for key in TEXTS.iter().filter(|key| kind.props().contains(key)) {
            if let Some(value) = change.get(*key) {
                props.insert(key.to_string(), value.clone());
            }
        }
        style.extend(mapping(change.get("style")));
        if kind == Kind::Instance {
            if let Some(given) = change.get("props").and_then(Value::as_object) {
                let mut now = mapping(props.get("props"));
                now.extend(given.clone());
                props.insert("props".into(), Value::Object(now));
            }
            if let Some(variant) = change.get("variant") {
                props.insert("variant".into(), variant.clone());
            }
        }
    }
    if kind == Kind::Instance {
        // What is said of the nodes inside an instance inside the component is carried down to it.
        let prefix = format!("{id}/");
        let mut inner = mapping(props.get("overrides"));
        for (path, change) in with.overrides {
            if let (Some(rest), Some(change)) = (path.strip_prefix(&prefix), change.as_object()) {
                let merged = laid(inner.get(rest), change);
                inner.insert(rest.to_string(), merged);
            }
        }
        if !inner.is_empty() {
            props.insert("overrides".into(), Value::Object(inner));
        }
    }
    let children: Vec<Value> = match (kind, props.get("name").and_then(Value::as_str)) {
        (Kind::Slot, Some(name)) if with.given.get(name).is_some_and(|given| !given.is_empty()) => {
            with.given[name].clone()
        }
        _ => list(map.get("children")).iter().filter_map(|child| flat(child, with)).collect(),
    };
    let mut out = Map::new();
    out.insert("id".into(), Value::String(id.to_string()));
    out.insert("kind".into(), Value::String(if kind == Kind::Slot { "frame" } else { said }.into()));
    if let Some(name) = map.get("name").filter(|name| name.is_string()) {
        out.insert("name".into(), name.clone());
    }
    if kind != Kind::Slot && !props.is_empty() {
        out.insert("props".into(), Value::Object(props));
    }
    if !style.is_empty() {
        out.insert("style".into(), Value::Object(style));
    }
    // What it says at each breakpoint, and the table it is repeated for, go with it as they are.
    for key in ["at", "repeat"] {
        if let Some(said) = map.get(key).filter(|said| said.is_object()) {
            out.insert(key.into(), said.clone());
        }
    }
    if let Some(slot) = map.get("slot").filter(|slot| slot.is_string()) {
        out.insert("slot".into(), slot.clone());
    }
    // What a node does as a prototype is played: an override's, else its own.
    let overridden = with.overrides.get(id).and_then(|change| change.get("interactions"));
    if let Some(interactions) = overridden.or(map.get("interactions")).filter(|said| said.is_array()) {
        out.insert("interactions".into(), interactions.clone());
    }
    if !children.is_empty() {
        out.insert("children".into(), Value::Array(children));
    }
    Some(Value::Object(out))
}

/// What the instance `instance` comes to with the components `components`
/// (each by its name, as its file holds it).
pub fn resolve(instance: &Value, components: &BTreeMap<String, Value>) -> Resolved {
    let empty = Map::new();
    let said = instance.get("props").and_then(Value::as_object).unwrap_or(&empty);
    let overrides = mapping(said.get("overrides"));
    let children = list(instance.get("children"));
    let ids = |nodes: &[Value]| -> Vec<String> {
        nodes.iter().filter_map(|node| node.get("id").and_then(Value::as_str)).map(str::to_string).collect()
    };
    let name = said.get("component").and_then(Value::as_str).unwrap_or_default();
    let Some(component) = components.get(name) else {
        let mut unused: Vec<String> = overrides.keys().cloned().collect();
        unused.sort();
        return Resolved { root: None, unused, unplaced: ids(children) };
    };
    let mut props: Map<String, Value> = list(component.get("props"))
        .iter()
        .filter_map(|prop| Some((prop.get("name")?.as_str()?.to_string(), prop.get("default")?.clone())))
        .collect();
    if let Some(variant) = said.get("variant").and_then(Value::as_str)
        && let Some(set) = list(component.get("variants"))
            .iter()
            .find(|one| one.get("name").and_then(Value::as_str) == Some(variant))
    {
        props.extend(mapping(set.get("props")));
    }
    props.extend(mapping(said.get("props")));
    let root = component.get("root").cloned().unwrap_or(Value::Null);
    let mut slots = Vec::new();
    slots_in(&root, &mut slots);
    let (mut given, mut unplaced) = (BTreeMap::<String, Vec<Value>>::new(), Vec::new());
    for child in children {
        let slot = child.get("slot").and_then(Value::as_str).or(slots.first().map(String::as_str));
        match slot.filter(|slot| slots.iter().any(|one| one == slot)) {
            Some(slot) => {
                let mut placed = child.clone();
                if let Some(placed) = placed.as_object_mut() {
                    placed.remove("slot");
                }
                given.entry(slot.to_string()).or_default().push(placed);
            }
            None => unplaced.extend(ids(std::slice::from_ref(child))),
        }
    }
    let mut known = BTreeSet::new();
    paths_in(&root, components, &[name.to_string()], &mut known);
    let unused = overrides.keys().filter(|path| !known.contains(*path)).cloned().collect();
    let drawn = flat(&root, &Flattening { props: &props, overrides: &overrides, given: &given });
    let root = drawn.map(|mut drawn| {
        if let Some(out) = drawn.as_object_mut() {
            out.insert("id".into(), instance.get("id").cloned().unwrap_or(Value::Null));
            if let Some(name) = instance.get("name").filter(|name| name.is_string()) {
                out.insert("name".into(), name.clone());
            }
            let mut style = mapping(out.get("style"));
            style.extend(mapping(instance.get("style")));
            if !style.is_empty() {
                out.insert("style".into(), Value::Object(style));
            }
            // The instance's own style at each breakpoint over its component's top node's there.
            let mut at = mapping(out.get("at"));
            for (name, said) in mapping(instance.get("at")) {
                let mut both = mapping(at.get(&name));
                both.extend(mapping(Some(&said)));
                at.insert(name, Value::Object(both));
            }
            if !at.is_empty() {
                out.insert("at".into(), Value::Object(at));
            }
            if let Some(repeat) = instance.get("repeat").filter(|said| said.is_object()) {
                out.insert("repeat".into(), repeat.clone());
            }
            match instance.get("slot").filter(|slot| slot.is_string()) {
                Some(slot) => out.insert("slot".into(), slot.clone()),
                None => out.remove("slot"),
            };
            // An instance's own interactions are what it does; else its component's top node's.
            if let Some(own) = instance.get("interactions").filter(|said| said.is_array()) {
                out.insert("interactions".into(), own.clone());
            }
        }
        drawn
    });
    Resolved { root, unused, unplaced }
}
