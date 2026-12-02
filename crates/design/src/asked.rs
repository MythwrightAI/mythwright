//! What a designer is shown of a project's library as it is asked for
//! screens or for a change to what is selected (`std/design`): each
//! component with its props, variants and slots, each screen by its name,
//! title and device, the files the request is about whole, and each node
//! selected by where it is. Plain text, made from the files as they are;
//! a file that does not read is said so rather than left out, so that the
//! designer is not told of a library other than the one there is.

use serde_json::Value;

/// Where a selected node is: the file it is in and the node's path there
/// (its id, and below an instance the ids inside joined by `/`), written
/// `<file>#<path>` (`design/screens/sign-in.json#submit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picked {
    pub file: String,
    pub path: String,
}

/// A selection as it is said: `<file>#<path>`, where the file is a
/// screen's or a component's.
pub fn picked(said: &str) -> Result<Picked, String> {
    let (file, path) = said.split_once('#').unwrap_or((said, ""));
    let fits = matches!(crate::file_of(file), Some(crate::File::Screen(_) | crate::File::Component(_)));
    if !fits || path.is_empty() || !crate::instance::is_path(path) {
        return Err(format!(
            "`{said}` says no node: a node selected is said by its screen's or component's file and its path, \
             `design/screens/sign-in.json#submit`."
        ));
    }
    Ok(Picked { file: file.to_string(), path: path.to_string() })
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|said| !said.is_empty())
}

fn list(value: &Value, key: &str) -> Vec<Value> {
    value.get(key).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// Each component, a line each: its name and title, its props (each its
/// type, what a choice may be, and its default), its variants and slots.
pub fn components(components: &[(String, String)]) -> String {
    let mut sorted: Vec<&(String, String)> = components.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let lines: Vec<String> = sorted
        .into_iter()
        .map(|(name, file)| {
            let Ok(value) = serde_json::from_str::<Value>(file) else {
                return format!("- `{name}`: its file does not read as JSON, and is not to be used.");
            };
            let title = text(&value, "title").map(|title| format!(" ({title})")).unwrap_or_default();
            let props: Vec<String> = list(&value, "props")
                .iter()
                .map(|prop| {
                    let kind = text(prop, "type").unwrap_or("text");
                    let of = list(prop, "of").iter().filter_map(Value::as_str).collect::<Vec<_>>().join("|");
                    let of = if of.is_empty() { String::new() } else { format!(" {of}") };
                    let default =
                        prop.get("default").map(|said| format!(", default {said}")).unwrap_or_default();
                    format!("{} ({kind}{of}{default})", text(prop, "name").unwrap_or("?"))
                })
                .collect();
            let variants: Vec<String> = list(&value, "variants")
                .iter()
                .filter_map(|one| text(one, "name").map(str::to_string))
                .collect();
            let mut slots = Vec::new();
            if let Some(root) = value.get("root") {
                crate::instance::slots_in(root, &mut slots);
            }
            let said = |what: &str, all: &[String]| match all.is_empty() {
                true => format!("{what}: none"),
                false => format!("{what}: {}", all.join(", ")),
            };
            format!(
                "- `{name}`{title}; {}; {}; {}",
                said("props", &props),
                said("variants", &variants),
                said("slots", &slots)
            )
        })
        .collect();
    match lines.is_empty() {
        true => "There are no components yet.".to_string(),
        false => lines.join("\n"),
    }
}

/// Each screen, a line each: its name, title and device.
pub fn screens(screens: &[(String, String)]) -> String {
    let mut sorted: Vec<&(String, String)> = screens.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let lines: Vec<String> = sorted
        .into_iter()
        .map(|(name, file)| match serde_json::from_str::<Value>(file) {
            Ok(value) => {
                let title = text(&value, "title").map(|title| format!(" ({title})")).unwrap_or_default();
                let device = match value.get("device") {
                    Some(Value::String(word)) => word.clone(),
                    Some(other) => other.to_string(),
                    None => "no device".into(),
                };
                format!("- `{name}`{title}, {device}")
            }
            Err(_) => format!("- `{name}`: its file does not read as JSON"),
        })
        .collect();
    match lines.is_empty() {
        true => "There are no screens yet.".to_string(),
        false => lines.join("\n"),
    }
}

/// The node at `id` in a tree, where it is.
pub fn node_at<'a>(node: &'a Value, id: &str) -> Option<&'a Value> {
    if node.get("id").and_then(Value::as_str) == Some(id) {
        return Some(node);
    }
    node.get("children").and_then(Value::as_array)?.iter().find_map(|child| node_at(child, id))
}

/// What is said of one node selected, given the text of its file: the
/// node whole, or, inside an instance, the instance whole and the path
/// its override is said by.
pub fn selected(picked: &Picked, file: Option<&str>) -> String {
    let Some(value) = file.and_then(|file| serde_json::from_str::<Value>(file).ok()) else {
        return format!("- `{}#{}`: its file is not there, or does not read.", picked.file, picked.path);
    };
    let (top, inside) =
        picked.path.split_once('/').map_or((picked.path.as_str(), None), |(top, rest)| (top, Some(rest)));
    let Some(node) = value.get("root").and_then(|root| node_at(root, top)) else {
        return format!("- `{}#{}`: there is no node `{top}` in it now.", picked.file, picked.path);
    };
    let shown = serde_json::to_string(node).unwrap_or_default();
    match inside {
        None => format!("- `{}#{}`, in `{}`:\n  {shown}", picked.file, picked.path, picked.file),
        Some(inside) => format!(
            "- `{}#{}`: the node `{inside}` inside the instance `{top}`, changed by the instance's override \
             `overrides.{inside}`. The instance:\n  {shown}",
            picked.file, picked.path
        ),
    }
}
