//! What a topic's page settings (`kernel::topics::page`) and its layout
//! blocks (the classic client's `src/layouts.ts`) come to on a project's site, beside what
//! [`crate::topical`] draws:
//!
//! - **The template's parts coloured, and the words' width**, as overrides
//!   of the template's instance ([`laid`]): a part's `background` is the
//!   colour token named (the template's top part, the instance's own
//!   style); the width is the `max-width` of the node that holds the slot
//!   the words go in, `none` for `full` (and of every node above it that
//!   says one, so that nothing round it holds it in). What names nothing of
//!   the library is said, and drawn as nothing said.
//! - **Its cover**, as the client's renderer is asked to draw it as the
//!   page's hero ([`cover_asked`]): a picture the site writes beside it, or
//!   one of the gallery's.
//! - **A component or a form among its words** is drawn by this crate's
//!   renderer, as a screen's are, into the element the topic's renderer
//!   left for it (`data-embed`), its classes going on from the page's
//!   ([`embedded`]); a form is sent as the site's forms are (`Sending`),
//!   in the live preview to `_forms/<topic>/<form>`.

use std::collections::BTreeMap;

use kernel::topics::Cover;
use kernel::topics::page::{FULL, Settings};
use serde_json::{Map, Value, json};

use crate::render::{self, Context, Drawn, Library, Sending};
use crate::topical::{Topic, picture_path};

/// Every node of a component's own tree, by its id, with the ids of the nodes above it, the top first.
fn nodes_of(node: &Value, above: &mut Vec<String>, into: &mut Vec<(String, Vec<String>, Value)>) {
    let id = node.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    into.push((id.clone(), above.clone(), node.clone()));
    if node.get("kind").and_then(Value::as_str) == Some("instance") {
        return;
    }
    above.push(id);
    for child in node.get("children").and_then(Value::as_array).into_iter().flatten() {
        nodes_of(child, above, into);
    }
    above.pop();
}

/// Whether a node is the slot called `name`.
fn is_slot(node: &Value, name: &str) -> bool {
    node.get("kind").and_then(Value::as_str) == Some("slot")
        && node.get("props").and_then(|props| props.get("name")).and_then(Value::as_str) == Some(name)
}

/// What a template's instance is given by a page's settings: the overrides of its parts, and the instance's own
/// style (its top part's); and what names nothing of the library, said.
pub struct Laid {
    pub overrides: Map<String, Value>,
    pub style: Map<String, Value>,
    pub notes: Vec<String>,
}

/// A page's colours and width as overrides of `template` (`component`), whose words go in the slot `content`.
pub fn laid(
    address: &str,
    template: &str,
    component: &Value,
    content: &str,
    settings: &Settings,
    library: &Library,
) -> Laid {
    let mut laid = Laid { overrides: Map::new(), style: Map::new(), notes: Vec::new() };
    let root = component.get("root").cloned().unwrap_or_default();
    let mut nodes = Vec::new();
    nodes_of(&root, &mut Vec::new(), &mut nodes);
    let top = root.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let token = |path: &str, of: &str| {
        library.tokens.as_ref().and_then(|tokens| tokens.kind_of(path)).is_some_and(|kind| kind.word() == of)
    };
    let mut styled: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    for (part, colour) in &settings.backgrounds {
        if !nodes.iter().any(|(id, _, _)| id == part) {
            laid.notes.push(format!(
                "The page `{address}` colours `{part}`, which is no part of `{template}`: it is drawn as `{template}` has it."
            ));
        } else if !token(colour, "color") {
            laid.notes.push(format!(
                "The page `{address}` colours `{part}` `{colour}`, which is no colour token of the design library: it is drawn as `{template}` has it."
            ));
        } else {
            styled
                .entry(part.clone())
                .or_default()
                .insert("background".into(), json!(format!("{{{colour}}}")));
        }
    }
    if let Some(width) = &settings.width {
        let holder =
            nodes.iter().find(|(_, _, node)| is_slot(node, content)).and_then(|(_, above, _)| above.last());
        let value = match width.as_str() {
            FULL => Some("none".to_string()),
            path if token(path, "dimension") => Some(format!("{{{path}}}")),
            _ => {
                laid.notes.push(format!(
                    "The page `{address}` is `{width}` wide, which is no dimension token of the design library: it is drawn as wide as `{template}` has it."
                ));
                None
            }
        };
        if let (Some(holder), Some(value)) = (holder, value) {
            let above = nodes
                .iter()
                .find(|(id, _, _)| id == holder)
                .map(|(_, above, _)| above.clone())
                .unwrap_or_default();
            // What is above it and holds its width in is let go, so that the words are as wide as is said.
            for (id, _, node) in nodes.iter().filter(|(id, _, _)| above.contains(id)) {
                if node.get("style").and_then(|style| style.get("max-width")).is_some() {
                    styled.entry(id.clone()).or_default().insert("max-width".into(), json!("none"));
                }
            }
            let style = styled.entry(holder.clone()).or_default();
            style.insert("max-width".into(), json!(value));
            style.insert("margin-left".into(), json!("auto"));
            style.insert("margin-right".into(), json!("auto"));
        }
    }
    for (id, style) in styled {
        if id == top {
            laid.style.extend(style);
        } else {
            laid.overrides.insert(id, json!({ "style": style }));
        }
    }
    laid
}

/// A page's colour scheme, typeface and text size as its renderer is asked to draw them (the classic client's `src/pagelook.ts`), each
/// only where the library has it; and what names nothing of the library, said, and drawn as nothing said.
pub fn look(address: &str, settings: &Settings, library: &Library) -> (Value, Vec<String>) {
    let mut notes = Vec::new();
    let mut asked = Map::new();
    let Some(tokens) = library.tokens.as_ref() else {
        // A site with no tokens draws a page so whatever it says: there is nothing for a token to name.
        return (Value::Object(asked), notes);
    };
    let kind_of = |path: &str| tokens.kind_of(path).map(|kind| kind.word().to_string());
    let held = kernel::topics::styled::Library { kind_of: &kind_of, breakpoints: &[] };
    for (name, said, key) in [("scheme", &settings.scheme, "scheme"), ("text", &settings.text, "text")] {
        let Some(said) = said else { continue };
        match kernel::topics::styled::library_wrong(key, said, &held) {
            Some(wrong) => notes.push(format!("The page `{address}` is drawn in its own {name}: {wrong}")),
            None => {
                asked.insert(name.into(), json!(said));
            }
        }
    }
    if let Some(said) = &settings.typeface {
        if kind_of(said).as_deref() == Some("fontFamily") {
            asked.insert("typeface".into(), json!(said));
        } else {
            notes.push(format!(
                "The page `{address}` is drawn in its own typeface: {said} is no font family of the design library."
            ));
        }
    }
    (Value::Object(asked), notes)
}

/// A file the site writes beside a page for its cover: an attachment (its id, and where the site keeps it), or a
/// project's file (its project, and its path).
pub enum Beside {
    Attached(String, String),
    Framed(String, String),
}

/// A topic's cover as its renderer is asked to draw it as its page's hero, from a page whose top is `prefix` away:
/// a picture where the site writes it (its attachment, or a file of its project beside the site), or one of the
/// gallery's; and the file the site writes beside it for that, where it writes one.
pub fn cover_asked(topic: &Topic, prefix: &str) -> (Value, Option<Beside>) {
    match kernel::topics::cover_of(&topic.cover) {
        Ok(Some(Cover::Attached(id))) => match topic.pictures.iter().find(|(one, _)| *one == id) {
            Some((id, name)) => {
                let path = picture_path(id, name);
                (json!({ "picture": format!("{prefix}{path}") }), Some(Beside::Attached(id.clone(), path)))
            }
            None => (Value::Null, None),
        },
        Ok(Some(Cover::Library(path))) => match &topic.project {
            Some(project) => (
                json!({ "picture": format!("{prefix}_frames/{project}/{path}") }),
                Some(Beside::Framed(project.clone(), path)),
            ),
            None => (Value::Null, None),
        },
        Ok(Some(Cover::Gradient(name))) => (json!({ "gradient": name }), None),
        Ok(Some(Cover::Colour(name))) => (json!({ "colour": name }), None),
        _ => (Value::Null, None),
    }
}

/// What the topic's renderer left to be drawn here: each component and form among its words, by the id of the element
/// it goes in, with the tree it is drawn from.
pub fn embeds_of(drawn: &Value) -> Vec<(String, Value)> {
    drawn["embeds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| Some((one["id"].as_str()?.to_string(), one["node"].clone())))
        .collect()
}

/// Each component and form among a page's words drawn into `drawn` (what the page came to), its classes going on
/// from the page's, and its forms sent as the page's are; a form of the live preview to `_forms/<topic>/<form>`.
pub fn embedded(
    drawn: &mut Drawn,
    embeds: &[(String, Value)],
    library: &Library,
    context: Context,
    topic: &str,
) {
    let sending = match context.sending {
        Sending::Live { back, .. } => Sending::Live { screen: topic, back },
        other => other,
    };
    for (id, node) in embeds {
        let at = Context { held: None, first: drawn.next, sending, ..context };
        let one = render::draw(node, &Map::new(), library, at);
        let empty = format!("<div class=\"laid-embed\" data-embed=\"{id}\"></div>");
        let filled = format!("<div class=\"laid-embed\" data-embed=\"{id}\">{}</div>", one.html);
        drawn.html = drawn.html.replacen(&empty, &filled, 1);
        if !one.css.is_empty() {
            drawn.css = if drawn.css.is_empty() { one.css } else { format!("{}\n{}", drawn.css, one.css) };
        }
        drawn.forms.extend(one.forms);
        drawn.assets.extend(one.assets);
        drawn.goes |= one.goes;
        drawn.unsaid.extend(one.unsaid);
        drawn.next = one.next;
    }
}
