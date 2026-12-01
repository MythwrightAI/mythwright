//! A designer's file landed over what a person did to the same file
//! meanwhile: a three-way merge from what the file was when the designer
//! was asked (`base`), what it is now (`mine`, the person's) and what the
//! designer made of it (`theirs`).
//!
//! A screen's or a component's tree is merged **by node id**: a node only
//! one side changed is taken from that side, a node both changed is the
//! person's, and that is said ([`Merged::kept`]); a node one side added
//! is kept, and one side took away is gone, unless the other changed it,
//! when the person's side wins again. What a node is, for this, is all it
//! says but its children, so a change to a child is no change to its
//! parent. Its other fields (`title`, `device`, `props`, …) are merged
//! one by one the same way. The canvas is merged by its pages, frames and
//! flows (by `id`, by the screen or component a frame shows, by `name`),
//! and anything else in it value by value.
//!
//! Two people's edits of one file saved at once (D8) are merged the same
//! way by a [`Mode`] of their own ([`TOGETHER`]): a node both changed is
//! merged field by field, its style property by property, and where both
//! changed the same one the later save's is kept. A person's undo
//! ([`UNDOING`]) is the merge from what their edit made back to what was
//! before it, over the file as it is now: only what still is as they left
//! it goes back, and what anybody changed since stays.
//!
//! Nothing here reads or writes: texts in, text and what was kept out.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::{File, file_of};

/// What the merge comes to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Merged {
    /// The file as it is to be written; none where it is to be left away
    /// (the person took it away, and it is theirs to have done).
    pub text: Option<String>,
    /// What both changed, where the person's change was kept: a node by
    /// its id, another field by its name, a part of the canvas by where it
    /// is (`pages/page-1/frames/sign-in`).
    pub kept: Vec<String>,
}

/// How what both sides changed is settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    /// A node both changed is merged field by field, its style property by
    /// property, rather than taken whole from one side.
    pub by_property: bool,
    /// What both changed is `theirs` (the later), rather than `mine`.
    pub later_wins: bool,
}

/// A designer's file landing over a person's (D6): a node both changed is the person's, whole.
pub const LANDING: Mode = Mode { by_property: false, later_wins: false };
/// A save of one person's over another's made meanwhile (D8): property by property, the later save's where both changed one.
pub const TOGETHER: Mode = Mode { by_property: true, later_wins: true };
/// An undo or a redo of one person's edit over the file as it is now: property by property, what is there now kept where
/// anybody changed it since.
pub const UNDOING: Mode = Mode { by_property: true, later_wins: false };

/// Merges the designer's `theirs` for the file at `path` over `mine`, from
/// `base`. A side that does not read as JSON is taken whole: the person's
/// where it is theirs that does not read, the designer's where nothing has
/// been changed since it was asked.
pub fn merge(path: &str, base: Option<&str>, mine: Option<&str>, theirs: &str) -> Merged {
    merge_as(path, base, mine, theirs, LANDING)
}

/// A save of `saved`, made from `base`, over the file as it is now (`now`, which another's save changed meanwhile): what
/// is to be written (`TOGETHER`).
pub fn together(path: &str, base: Option<&str>, now: Option<&str>, saved: &str) -> Merged {
    merge_as(path, base, now, saved, TOGETHER)
}

/// What undoing one's edit of a file comes to: from what it made (`after`) back to what it was (`before`), over the file
/// as it is now. Redone, `before` and `after` change places.
pub fn undone(path: &str, now: &str, before: &str, after: &str) -> Merged {
    merge_as(path, Some(after), Some(now), before, UNDOING)
}

/// [`merge`], settling what both changed as `mode` says.
pub fn merge_as(path: &str, base: Option<&str>, mine: Option<&str>, theirs: &str, mode: Mode) -> Merged {
    let whole = |text: Option<&str>, kept: Vec<String>| Merged { text: text.map(str::to_string), kept };
    // Nothing changed by the person since the designer was asked: the designer's, as it is.
    if mine == base {
        return whole(Some(theirs), Vec::new());
    }
    // Nothing changed by the designer, or both made the same: the person's.
    if base == Some(theirs) || mine == Some(theirs) {
        return whole(mine, Vec::new());
    }
    let Some(mine) = mine else {
        // Taken away by the person while the designer changed it: theirs to have taken away; a later save brings it back.
        return whole(mode.later_wins.then_some(theirs), vec![path.to_string()]);
    };
    let read = |text: &str| serde_json::from_str::<Value>(text).ok();
    let (Some(now), Some(made)) = (read(mine), read(theirs)) else {
        return whole(Some(if mode.later_wins { theirs } else { mine }), vec![path.to_string()]);
    };
    let was = base.and_then(read);
    let mut kept = Vec::new();
    let merged = match file_of(path) {
        Some(File::Screen(_) | File::Component(_)) => tree_file(was.as_ref(), &now, &made, &mut kept, mode),
        _ => value(was.as_ref(), Some(&now), Some(&made), "", &mut kept, mode).unwrap_or(Value::Null),
    };
    let text = serde_json::to_string_pretty(&merged).unwrap_or_default() + "\n";
    Merged { text: Some(text), kept }
}

/// A screen's or a component's file: its root by node id, the rest field by field.
fn tree_file(
    base: Option<&Value>,
    mine: &Value,
    theirs: &Value,
    kept: &mut Vec<String>,
    mode: Mode,
) -> Value {
    let (Some(m), Some(t)) = (mine.as_object(), theirs.as_object()) else {
        kept.push("the file".into());
        return if mode.later_wins { theirs.clone() } else { mine.clone() };
    };
    let b = base.and_then(Value::as_object);
    let mut out = Map::new();
    for key in keys(b, m, t) {
        let (bv, mv, tv) = (b.and_then(|b| b.get(&key)), m.get(&key), t.get(&key));
        let merged = if key == "root" {
            match (mv, tv) {
                (Some(mv), Some(tv)) => Some(Trees::new(bv, mv, tv, mode).root(kept)),
                _ => one_of(bv, mv, tv, &key, kept, mode),
            }
        } else if mode.by_property {
            value(bv, mv, tv, &key, kept, mode)
        } else {
            one_of(bv, mv, tv, &key, kept, mode)
        };
        if let Some(merged) = merged {
            out.insert(key, merged);
        }
    }
    Value::Object(out)
}

/// The keys of three mappings, in the order the person's has them and then the designer's new ones.
fn keys(b: Option<&Map<String, Value>>, m: &Map<String, Value>, t: &Map<String, Value>) -> Vec<String> {
    let mut all: Vec<String> = m.keys().cloned().collect();
    for key in t.keys().chain(b.into_iter().flat_map(|b| b.keys())) {
        if !all.contains(key) {
            all.push(key.clone());
        }
    }
    all
}

/// One value three ways, taken whole: one side's change, or the one `mode` says where both changed it.
fn one_of(
    b: Option<&Value>,
    m: Option<&Value>,
    t: Option<&Value>,
    at: &str,
    kept: &mut Vec<String>,
    mode: Mode,
) -> Option<Value> {
    if t == b || m == t {
        return m.cloned();
    }
    if m == b {
        return t.cloned();
    }
    kept.push(at.to_string());
    if mode.later_wins { t.cloned() } else { m.cloned() }
}

/// The three trees of a file, each node found by its id wherever it is.
struct Trees<'a> {
    base: BTreeMap<String, &'a Value>,
    mine: BTreeMap<String, &'a Value>,
    theirs: BTreeMap<String, &'a Value>,
    roots: (Option<&'a Value>, &'a Value, &'a Value),
    placed: BTreeSet<String>,
    mode: Mode,
}

fn id_of(node: &Value) -> Option<String> {
    node.get("id").and_then(Value::as_str).map(str::to_string)
}

fn children(node: &Value) -> Vec<&Value> {
    node.get("children").and_then(Value::as_array).map(|all| all.iter().collect()).unwrap_or_default()
}

fn ids(node: Option<&Value>) -> Vec<String> {
    node.map(|node| children(node).into_iter().filter_map(id_of).collect()).unwrap_or_default()
}

fn index<'a>(node: &'a Value, into: &mut BTreeMap<String, &'a Value>) {
    if let Some(id) = id_of(node) {
        into.entry(id).or_insert(node);
    }
    for child in children(node) {
        index(child, into);
    }
}

/// What a node says but its children: what is changed when it is.
fn own(node: &Value) -> Value {
    match node {
        Value::Object(map) => Value::Object(
            map.iter().filter(|(key, _)| *key != "children").map(|(k, v)| (k.clone(), v.clone())).collect(),
        ),
        other => other.clone(),
    }
}

impl<'a> Trees<'a> {
    fn new(base: Option<&'a Value>, mine: &'a Value, theirs: &'a Value, mode: Mode) -> Trees<'a> {
        let mut trees = Trees {
            base: BTreeMap::new(),
            mine: BTreeMap::new(),
            theirs: BTreeMap::new(),
            roots: (base, mine, theirs),
            placed: BTreeSet::new(),
            mode,
        };
        if let Some(base) = base {
            index(base, &mut trees.base);
        }
        index(mine, &mut trees.mine);
        index(theirs, &mut trees.theirs);
        trees
    }

    fn root(&mut self, kept: &mut Vec<String>) -> Value {
        let (base, mine, theirs) = self.roots;
        self.node(base, mine, theirs, kept)
    }

    /// A node both sides have.
    fn node(
        &mut self,
        base: Option<&'a Value>,
        mine: &'a Value,
        theirs: &'a Value,
        kept: &mut Vec<String>,
    ) -> Value {
        let id = id_of(mine).unwrap_or_default();
        self.placed.insert(id.clone());
        let (om, ot, ob) = (own(mine), own(theirs), base.map(own));
        let mut merged = if Some(&ot) == ob.as_ref() || om == ot {
            om
        } else if Some(&om) == ob.as_ref() {
            ot
        } else if self.mode.by_property {
            // Both changed it: field by field, a style property by property.
            value(ob.as_ref(), Some(&om), Some(&ot), &id, kept, self.mode).unwrap_or(om)
        } else {
            kept.push(id.clone());
            if self.mode.later_wins { ot } else { om }
        };
        let order = self.order(base, mine, theirs);
        let mut out = Vec::new();
        for child in order {
            if self.placed.contains(&child) {
                continue;
            }
            if let Some(one) = self.child(&child, kept) {
                out.push(one);
            }
        }
        let had = mine.get("children").is_some() || theirs.get("children").is_some();
        if let (Value::Object(map), true) = (&mut merged, had || !out.is_empty()) {
            map.insert("children".into(), Value::Array(out));
        }
        merged
    }

    /// The order of a node's children: the side that changed it, or the
    /// person's with the designer's new ones put in after the one they
    /// came after.
    fn order(&self, base: Option<&Value>, mine: &Value, theirs: &Value) -> Vec<String> {
        let (b, m, t) = (ids(base), ids(Some(mine)), ids(Some(theirs)));
        let mut out = if t == b {
            m.clone()
        } else if m == b {
            t.clone()
        } else {
            let mut out = m.clone();
            for (at, id) in t.iter().enumerate() {
                if out.contains(id) || self.base.contains_key(id) || self.mine.contains_key(id) {
                    continue;
                }
                let after = t[..at].iter().rev().find_map(|before| out.iter().position(|one| one == before));
                out.insert(after.map_or(0, |place| place + 1), id.clone());
            }
            out
        };
        // What one side has and the order left out (taken away by the other) is still looked at, after the rest:
        // whether it stays is `child`'s to say, and where it does it is where the person's had it.
        for id in t.into_iter().chain(m) {
            if !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// The child `id`, by the rules of a node one side added or took away.
    fn child(&mut self, id: &str, kept: &mut Vec<String>) -> Option<Value> {
        let (b, m, t) =
            (self.base.get(id).copied(), self.mine.get(id).copied(), self.theirs.get(id).copied());
        match (m, t) {
            (Some(m), Some(t)) => Some(self.node(b, m, t, kept)),
            (None, Some(t)) => {
                self.placed.insert(id.to_string());
                match b {
                    // Added by the designer.
                    None => Some(t.clone()),
                    // Taken away by the person, and changed by the designer meanwhile: the person's, unless the later
                    // change is to win.
                    Some(b) if b != t => {
                        kept.push(id.to_string());
                        self.mode.later_wins.then(|| t.clone())
                    }
                    Some(_) => None,
                }
            }
            (Some(m), None) => {
                self.placed.insert(id.to_string());
                match b {
                    None => Some(m.clone()),
                    Some(b) if b != m => {
                        kept.push(id.to_string());
                        (!self.mode.later_wins).then(|| m.clone())
                    }
                    Some(_) => None,
                }
            }
            (None, None) => None,
        }
    }
}

/// What a member of a list is known by, where it is a mapping that says one.
fn key_of(item: &Value) -> Option<String> {
    let key = ["id", "route", "screen", "component", "name"]
        .iter()
        .find_map(|key| item.get(*key).and_then(Value::as_str).map(|said| format!("{key}:{said}")))?;
    // A screen framed at a breakpoint is another frame of it.
    Some(match item.get("breakpoint").and_then(Value::as_str) {
        Some(at) => format!("{key}@{at}"),
        None => key,
    })
}

fn shown_key(key: &str) -> &str {
    let said = key.split_once(':').map_or(key, |(_, said)| said);
    said.split_once('@').map_or(said, |(name, _)| name)
}

/// Any value three ways: mappings key by key, lists of mappings that each
/// say what they are by what they are, anything else whole.
fn value(
    b: Option<&Value>,
    m: Option<&Value>,
    t: Option<&Value>,
    at: &str,
    kept: &mut Vec<String>,
    mode: Mode,
) -> Option<Value> {
    if t == b || m == t {
        return m.cloned();
    }
    if m == b {
        return t.cloned();
    }
    let joined = |more: &str| if at.is_empty() { more.to_string() } else { format!("{at}/{more}") };
    match (m, t) {
        (Some(Value::Object(mm)), Some(Value::Object(tm))) if b.is_none_or(Value::is_object) => {
            let bm = b.and_then(Value::as_object);
            let mut out = Map::new();
            for key in keys(bm, mm, tm) {
                let merged = value(
                    bm.and_then(|bm| bm.get(&key)),
                    mm.get(&key),
                    tm.get(&key),
                    &joined(&key),
                    kept,
                    mode,
                );
                if let Some(merged) = merged {
                    out.insert(key, merged);
                }
            }
            Some(Value::Object(out))
        }
        (Some(Value::Array(ma)), Some(Value::Array(ta)))
            if ma.iter().chain(ta.iter()).all(|item| key_of(item).is_some())
                && b.is_none_or(|b| {
                    b.as_array().is_some_and(|ba| ba.iter().all(|item| key_of(item).is_some()))
                }) =>
        {
            let by = |list: &[Value]| -> Vec<(String, Value)> {
                list.iter().filter_map(|item| Some((key_of(item)?, item.clone()))).collect()
            };
            let (bl, ml, tl) =
                (by(b.and_then(Value::as_array).map_or(&[][..], Vec::as_slice)), by(ma), by(ta));
            let find = |list: &[(String, Value)], key: &str| {
                list.iter().find(|(one, _)| one == key).map(|(_, item)| item.clone())
            };
            let mut order: Vec<String> = ml.iter().map(|(key, _)| key.clone()).collect();
            for (key, _) in &tl {
                if !order.contains(key) {
                    order.push(key.clone());
                }
            }
            let mut out = Vec::new();
            for key in order {
                let (bv, mv, tv) = (find(&bl, &key), find(&ml, &key), find(&tl, &key));
                if let Some(merged) =
                    value(bv.as_ref(), mv.as_ref(), tv.as_ref(), &joined(shown_key(&key)), kept, mode)
                {
                    out.push(merged);
                }
            }
            Some(Value::Array(out))
        }
        _ => {
            kept.push(at.to_string());
            if mode.later_wins { t.cloned() } else { m.cloned() }
        }
    }
}
