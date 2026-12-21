//! A project's breakpoints: the widths its screens are laid out again at,
//! named as tokens under `breakpoint` (`breakpoint.tablet` is `768px`), and
//! how a node's style at each comes to be.
//!
//! **From the widest down**, as Webflow and Framer have it. A node's own
//! `style` is what it is drawn with everywhere; what it says `at` a
//! breakpoint is laid over that from the width of the next wider breakpoint
//! down, and what a narrower one says is laid over that again. So the
//! widest frame (the desktop, where a site is drawn first) edits the style
//! itself, and a narrower one only what changes there: a phone is where
//! things are stacked and taken away, which is said as little as it is.
//! Each breakpoint applies below the width of the next wider one
//! (`@media (max-width: 1279.98px)` for a tablet under a desktop of
//! `1280px`); the widest has nothing wider, so what it says is the style.
//!
//! A breakpoint added wider than every other, or narrower, changes nothing
//! drawn: what was said at each stays where it was. Held to the client's
//! (the classic client's `src/designbreakpoints.ts`) by the cases of `designsitecases.json`.

use serde_json::{Map, Value};

use crate::tokens::Tokens;
use crate::values;

/// The group of tokens the breakpoints are.
pub const GROUP: &str = "breakpoint";

/// One breakpoint: its name and the width it begins at, in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakpoint {
    pub name: String,
    pub width: u32,
}

impl Breakpoint {
    pub fn as_value(&self) -> Value {
        serde_json::json!({ "name": self.name, "width": self.width })
    }
}

/// The pixels a dimension is, followed through references; none where it
/// is not said in pixels.
fn pixels(tokens: &Tokens, value: &Value, depth: usize) -> Option<f64> {
    if depth > crate::tokens::DEEPEST {
        return None;
    }
    match value {
        Value::String(text) => match values::reference(text) {
            Some(to) => pixels(tokens, &tokens.tokens.get(to)?.value, depth + 1),
            None => text.strip_suffix("px")?.trim().parse::<f64>().ok(),
        },
        Value::Object(map) if map.get("unit").and_then(Value::as_str) == Some("px") => {
            map.get("value").and_then(Value::as_f64)
        }
        _ => None,
    }
}

/// The breakpoints `tokens` name, narrowest first (by name where two are as
/// wide): each dimension directly under `breakpoint` said in pixels.
pub fn of(tokens: &Tokens) -> Vec<Breakpoint> {
    let mut found: Vec<Breakpoint> = tokens
        .tokens
        .values()
        .filter(|token| token.kind == values::Type::Dimension)
        .filter_map(|token| {
            let name = token.path.strip_prefix(GROUP)?.strip_prefix('.')?;
            let width = pixels(tokens, &token.value, 0).filter(|width| width.is_finite() && *width >= 0.0)?;
            (!name.contains('.')).then(|| Breakpoint { name: name.to_string(), width: width.round() as u32 })
        })
        .collect();
    found.sort_by(|a, b| a.width.cmp(&b.width).then_with(|| a.name.cmp(&b.name)));
    found
}

/// The breakpoint a frame `width` pixels wide is drawn at: the widest that
/// begins at or under it, else the narrowest.
pub fn at_width(list: &[Breakpoint], width: f64) -> Option<&Breakpoint> {
    list.iter().rev().find(|one| f64::from(one.width) <= width).or(list.first())
}

/// The width below which what is said at `name` applies: the next wider
/// breakpoint's. None for the widest, whose say is the style everywhere,
/// and for a name that is no breakpoint.
pub fn below(list: &[Breakpoint], name: &str) -> Option<u32> {
    let at = list.iter().position(|one| one.name == name)?;
    list.get(at + 1).map(|wider| wider.width)
}

/// The media query what is said at `name` is drawn under, where it is
/// drawn under one.
pub fn query(list: &[Breakpoint], name: &str) -> Option<String> {
    below(list, name).map(|width| format!("(max-width: {}.98px)", width.saturating_sub(1)))
}

/// The breakpoints a node says something at, widest first: the order they
/// are laid over its style in, and drawn in, so that the narrower wins.
pub fn widest_first<'a>(list: &'a [Breakpoint], at: &Map<String, Value>) -> Vec<&'a Breakpoint> {
    list.iter().rev().filter(|one| at.contains_key(&one.name)).collect()
}

/// A node's style at the breakpoint `name` (none: its own style): what it
/// says at each breakpoint as wide as that or wider laid over it, the
/// widest first.
pub fn style_at(
    style: &Map<String, Value>,
    at: &Map<String, Value>,
    list: &[Breakpoint],
    name: Option<&str>,
) -> Map<String, Value> {
    let mut out = style.clone();
    let Some(width) = name.and_then(|name| list.iter().find(|one| one.name == name)).map(|one| one.width)
    else {
        return out;
    };
    for one in widest_first(list, at).into_iter().filter(|one| one.width >= width) {
        if let Some(said) = at.get(&one.name).and_then(Value::as_object) {
            out.extend(said.clone());
        }
    }
    out
}
