//! Things put in a folder of an outline named by its path, as a
//! behaviour asks it (`outline.put`): plain values over `kernel::outline`,
//! kept here, above the kernel, as only this crate asks them.

use kernel::outline::{Applied, At, Node, Op, Outline, apply, named_folder};
use serde_json::json;

/// What is in the folder at `path` (names from the top, each matched
/// whatever its capitals; the top where it is empty) and its id, where
/// every folder of it is there.
fn inside_at<'a>(items: &'a [Node], path: &[String]) -> Option<(&'a [Node], Option<String>)> {
    let (mut level, mut found) = (items, None);
    for name in path {
        let (id, inside) = level.iter().find_map(|node| match node {
            Node::Folder { id, name: called, items, .. } if called.to_lowercase() == name.to_lowercase() => {
                Some((id, items))
            }
            _ => None,
        })?;
        (level, found) = (inside.as_slice(), Some(id.clone()));
    }
    Some((level, found))
}

/// The folder at `path` (names from the top, each matched whatever its
/// capitals), by id, where every folder of it is there.
pub fn folder_at(items: &[Node], path: &[String]) -> Option<String> {
    inside_at(items, path).and_then(|(_, found)| found)
}

/// `things` put in the folder at `path` (names from the top; the top
/// where it is empty), each folder of the path that is not there made at
/// the end of the one before it, as a behaviour asks it: the same done
/// twice. A thing that is in that folder already stays where it is there,
/// so that asking again moves nothing. What is handed back says the
/// folder they were put in (`folder`, nothing for the top).
pub fn placed_in(kept: Option<&Outline>, path: &[String], things: &[String]) -> Result<Applied, String> {
    if things.is_empty() && path.is_empty() {
        return Err("Say what is to be put: a thing's key, or the folder it is to be put in.".to_string());
    }
    let names = path.iter().map(|name| named_folder(&json!(name))).collect::<Result<Vec<_>, _>>()?;
    let (mut now, mut changed, mut into) = (kept.cloned(), false, None::<String>);
    for (n, name) in names.iter().enumerate() {
        let items = now.as_ref().map(|outline| outline.items.as_slice()).unwrap_or_default();
        if let Some(there) = folder_at(items, &names[..=n]) {
            into = Some(there);
            continue;
        }
        let made = apply(now.as_ref(), &Op::Make { name: name.clone(), at: At { into, before: None } }, &[])?;
        into = made.done["made"].as_str().map(str::to_string);
        (now, changed) = (made.outline, true);
    }
    let level: Vec<String> = now
        .as_ref()
        .and_then(|outline| inside_at(&outline.items, &names))
        .map(|(level, _)| level.iter().map(|node| node.named().to_string()).collect())
        .unwrap_or_default();
    let nodes: Vec<String> = things.iter().filter(|thing| !level.contains(thing)).cloned().collect();
    if !nodes.is_empty() {
        let put = apply(now.as_ref(), &Op::Put { nodes, at: At { into: into.clone(), before: None } }, &[])?;
        changed |= put.changed;
        now = put.outline;
    }
    Ok(Applied {
        outline: if changed { now } else { kept.cloned() },
        changed,
        done: json!({ "folder": into }),
    })
}
