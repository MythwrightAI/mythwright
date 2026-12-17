//! Where a comment pinned to a spot of a design stands now (D8). A pin is
//! kept by the frame it is on, the node it was put on (by its path, as the
//! canvas selects one: `card`, or `hero/title` inside an instance) and
//! where on that node it was put; never by where on the board that was,
//! so that it follows its node wherever the node is moved to in its tree.
//! A pin whose node is gone keeps the last place it was seen at and says
//! so; a pin on a frame, and on no node, is on the frame.
//!
//! Where the node is drawn is the client's to measure; what is here is
//! whether it is still there, and the nodes it stands in, held to the
//! client's (the classic client's `src/designtogether.ts`) by the cases of
//! `crates/design/tests/cases/designtogethercases.json`.

use serde_json::Value;

/// Where a pin stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pinned {
    /// On the frame as a whole.
    Frame,
    /// On its node, which is there: the ids of the nodes it stands in, its frame's top first and the node (or, inside
    /// an instance, the instance) last.
    Node { within: Vec<String> },
    /// Its node is gone from the frame.
    Gone,
}

/// Where a pin on `node` (none: on the frame) of the tree `root` stands.
pub fn pinned(root: &Value, node: Option<&str>) -> Pinned {
    let Some(node) = node.filter(|node| !node.is_empty()) else { return Pinned::Frame };
    // Inside an instance the instance is what the screen has; what is inside it is its component's to draw.
    let own = node.split('/').next().unwrap_or(node);
    let mut within = Vec::new();
    if found(root, own, &mut within) {
        within.reverse();
        Pinned::Node { within }
    } else {
        Pinned::Gone
    }
}

/// Whether `id` is `node` or under it; where it is, the ids from it up to `node`.
fn found(node: &Value, id: &str, within: &mut Vec<String>) -> bool {
    let here = node.get("id").and_then(Value::as_str).unwrap_or_default();
    let under = node
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(|child| found(child, id, within)));
    if here == id || under {
        within.push(here.to_string());
        return true;
    }
    false
}
