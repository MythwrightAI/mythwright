//! A border said on one side, or all four in one value.
//!
//! A node's border is said as CSS says it: the whole box's `border-width`,
//! `border-style` and `border-color`, each side's own (`border-bottom-width`
//! and the rest), and, as CSS's shorthand, `border` or a side's
//! `border-bottom` holding a width, a style and a colour in one value
//! (`1px solid {color.border}`). The shorthand is what a person or an
//! agent writes for a separator; the longhands are what the inspector
//! edits, a field each, so that each is checked as one value of its type.
//!
//! A shorthand is read into its parts here: each part a width, a style or
//! a colour (a token stands for the one its type is), each at most once,
//! and a style always, since a border with none is not drawn. The client
//! reads it the same way (the classic client's `src/designborder.ts`), held to the same cases.
//!
//! What a node says is drawn in the order of the properties' names, but
//! that a side's own comes after the whole box's ([`order`]), so that
//! `border-color` never undoes what `border-bottom` says.

use crate::values::{self, Type};

/// The sides a border may be said on, as CSS names them.
pub const SIDES: &[&str] = &["top", "right", "bottom", "left"];
/// The corners a radius may be said on.
pub const CORNERS: &[&str] = &["top-left", "top-right", "bottom-right", "bottom-left"];
/// What a border's style may be.
pub const STYLES: &[&str] = &["none", "solid", "dashed", "dotted", "double"];
/// The words CSS has for a border's width.
const WIDTHS: &[&str] = &["thin", "medium", "thick"];

/// What a part of a shorthand is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Width,
    Style,
    Colour,
}

impl Role {
    pub fn word(self) -> &'static str {
        match self {
            Role::Width => "width",
            Role::Style => "style",
            Role::Colour => "colour",
        }
    }
}

/// What a part of a shorthand is, where it is not a token: nothing where
/// it is no width, style or colour.
pub fn role_of_literal(part: &str) -> Option<Role> {
    if STYLES.contains(&part) {
        Some(Role::Style)
    } else if WIDTHS.contains(&part) || values::is_dimension(&serde_json::Value::String(part.into())) {
        Some(Role::Width)
    } else if values::is_colour(part) || (!part.is_empty() && part.bytes().all(|b| b.is_ascii_alphabetic())) {
        // A colour's name (`red`, `currentColor`) is letters; any word that is no style or width is taken for one.
        Some(Role::Colour)
    } else {
        None
    }
}

/// What a token of `kind` stands for in a shorthand.
pub fn role_of_token(kind: Type) -> Option<Role> {
    match kind {
        Type::Dimension => Some(Role::Width),
        Type::Color => Some(Role::Colour),
        _ => None,
    }
}

/// A shorthand's parts: split where there is a space or a tab, but not
/// inside brackets (`rgb(0 0 0 / 50%)` is one part).
pub fn parts(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut depth = 0usize;
    let mut start = None;
    for (at, letter) in text.char_indices() {
        match letter {
            ' ' | '\t' if depth == 0 => {
                if let Some(from) = start.take() {
                    found.push(&text[from..at]);
                }
                continue;
            }
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        start.get_or_insert(at);
    }
    if let Some(from) = start {
        found.push(&text[from..]);
    }
    found
}

/// Whether `property` is a border said of one side or corner: drawn after the whole box's.
fn of_one_side(property: &str) -> bool {
    property
        .strip_prefix("border-")
        .is_some_and(|rest| SIDES.iter().any(|side| rest == *side || rest.starts_with(&format!("{side}-"))))
}

/// What a property is put in order by as it is drawn: its name, but that a
/// side's or a corner's border comes after the whole box's (`~` comes after
/// every letter), so that what is short for it comes first.
pub fn order(property: &str) -> String {
    if of_one_side(property) {
        format!("border-~{}", &property["border-".len()..])
    } else {
        property.to_string()
    }
}
