//! A page's cover, as plain values: the wide picture across the top of a
//! topic's page, above its icon and title, as Notion has one.
//!
//! It is two fields of the topic. `cover` says what is drawn, one of three
//! kinds, each written as a word and what it names after a colon:
//!
//! ```text
//! attachment:ratt_1a2b       a picture attached to the topic itself
//! library:guides/map.png     a picture of the project's library, from the top of the project
//! gradient:dusk              one of the gallery's, made of the theme's colours
//! colour:blue
//! ```
//!
//! and `cover_position` says how far down the picture its band shows, from
//! 0 (its top) to 100 (its foot), the middle where nothing is said. They
//! are apart, and not one text, because a library's path may hold any
//! letter, so nothing written after it could be told from it; because the
//! position is a number, held to its range as a number is; and because
//! moving the band is said in the row's history as itself ("changed its
//! cover position from 50 to 30"), not as a new cover.
//!
//! Nothing written here is ever an address to fetch: a picture is the
//! topic's attachment, read by whoever may read the topic, or the
//! project's file, read by whoever may read its library; the gallery is
//! drawn by the client from the theme's own colours. What else is written
//! in the field is refused at every door that writes a record
//! ([`fits`]). The client reads the field the same way
//! (the classic client's `src/pagecover.ts`).

use serde_json::{Map, Value};

/// The field of a topic that says what its cover is.
pub const COVER: &str = "cover";
/// The field of a topic that says how far down its cover's picture the band shows.
pub const COVER_POSITION: &str = "cover_position";
/// Where the band stands on a picture where nothing is said: its middle.
pub const MIDDLE: f64 = 50.0;

/// How a picture attached to the topic is named, as its text names one.
pub const ATTACHED: &str = "attachment:";
/// How a picture of the project's library is named.
pub const LIBRARY: &str = "library:";
/// How one of the gallery's gradients is named.
pub const GRADIENT: &str = "gradient:";
/// How one of the gallery's plain colours is named.
pub const COLOUR: &str = "colour:";

/// The gallery's gradients, by name, each made by the client of two or
/// three of the theme's colours, so that each reads in the light and the dark.
pub const GRADIENTS: &[&str] = &["dusk", "dawn", "sea", "forest", "ember", "orchid", "slate", "meadow"];

/// The endings of a library's file that is a picture a page draws.
pub const PICTURES: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "avif", "svg"];

/// The most characters a path of the library holds.
pub const MOST_PATH: usize = 512;

/// What a page's cover is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cover {
    /// A picture attached to the topic, by the attachment's id.
    Attached(String),
    /// A picture of the project's library, by its path from the top of the project.
    Library(String),
    /// One of [`GRADIENTS`].
    Gradient(String),
    /// One of the theme's colours ([`super::ICON_COLOURS`]).
    Colour(String),
}

impl Cover {
    /// The cover as the field keeps it.
    pub fn written(&self) -> String {
        match self {
            Cover::Attached(id) => format!("{ATTACHED}{id}"),
            Cover::Library(path) => format!("{LIBRARY}{path}"),
            Cover::Gradient(name) => format!("{GRADIENT}{name}"),
            Cover::Colour(name) => format!("{COLOUR}{name}"),
        }
    }
}

fn refused(said: &str) -> String {
    format!(
        "a cover is a picture attached to the page (`attachment:<id>`), a picture of its project's library \
         (`library:<path>`), one of the gallery's gradients ({}, as `gradient:dusk`) or a colour of the theme's \
         ({}, as `colour:blue`), or nothing; `{said}` is none of them",
        GRADIENTS.join(", "),
        super::ICON_COLOURS.join(", ")
    )
}

/// A path of the project, from its top, that names a picture: no part of
/// it empty, `.` or `..`, no `\` or letter that is not printed, and an
/// ending of [`PICTURES`].
fn picture_path(path: &str) -> bool {
    let parts_said = path.split('/').all(|part| !part.is_empty() && part != "." && part != "..");
    let ending = path.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase());
    parts_said
        && path.chars().count() <= MOST_PATH
        && !path.chars().any(|letter| letter == '\\' || letter.is_control())
        && ending.is_some_and(|ending| PICTURES.contains(&ending.as_str()))
}

/// What a cover's field holds, as it is kept: nothing for no cover, and
/// otherwise one of the kinds written exactly as [`Cover::written`] writes
/// it; anything else is refused, in a sentence that says what a cover is.
pub fn cover_of(kept: &str) -> Result<Option<Cover>, String> {
    if kept.is_empty() {
        return Ok(None);
    }
    let cover = if let Some(id) = kept.strip_prefix(ATTACHED) {
        let named = id.strip_prefix("ratt_").is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
        });
        named.then(|| Cover::Attached(id.to_string()))
    } else if let Some(path) = kept.strip_prefix(LIBRARY) {
        picture_path(path).then(|| Cover::Library(path.to_string()))
    } else if let Some(name) = kept.strip_prefix(GRADIENT) {
        GRADIENTS.contains(&name).then(|| Cover::Gradient(name.to_string()))
    } else if let Some(name) = kept.strip_prefix(COLOUR) {
        super::ICON_COLOURS.contains(&name).then(|| Cover::Colour(name.to_string()))
    } else {
        None
    };
    cover.map(Some).ok_or_else(|| refused(kept))
}

/// What a cover is to be, of what was said on the command line (`topic
/// cover`): `none` or nothing for none; a gallery's name in any capitals,
/// with its kind (`gradient:dusk`, `colour:blue`, `color:blue`) or without
/// it (`dusk`, `blue`); or anything [`cover_of`] takes.
pub fn cover_said(said: &str) -> Result<Option<Cover>, String> {
    let said = said.trim();
    if said.is_empty() || said.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    let lower = said.to_ascii_lowercase();
    let (kind, name) = match lower.split_once(':') {
        Some(("gradient", name)) => (Some(GRADIENT), name),
        Some(("colour" | "color", name)) => (Some(COLOUR), name),
        // A picture's id and a path are kept as they were said.
        Some(_) => return cover_of(said),
        None => (None, lower.as_str()),
    };
    match kind {
        Some(GRADIENT) | None if GRADIENTS.contains(&name) => Ok(Some(Cover::Gradient(name.to_string()))),
        Some(COLOUR) | None if super::ICON_COLOURS.contains(&name) => {
            Ok(Some(Cover::Colour(name.to_string())))
        }
        _ => Err(refused(said)),
    }
}

/// Where the band stands on the cover's picture, as the field keeps it:
/// nothing for the middle, or a number from 0 to 100.
pub fn position_of(kept: &Value) -> Result<Option<f64>, String> {
    match kept {
        Value::Null => Ok(None),
        Value::Number(number) => match number.as_f64() {
            Some(at) if (0.0..=100.0).contains(&at) => Ok(Some(at)),
            _ => Err(format!(
                "a cover's position is how far down its picture the band shows, from 0 (its top) to 100 (its foot); \
                 not {number}"
            )),
        },
        other => Err(format!("a cover's position is a number from 0 to 100; not {other}")),
    }
}

/// Whether the field `name` of a topic, as `data` holds it once changed,
/// is what it may be: a cover of one of the kinds, of the library only
/// where the topic is a project's (a workspace has no library), and a
/// position in its range. Asked by every door that writes a record
/// (`typed::models::values_refused`); any other field is the table's.
pub fn fits(data: &Map<String, Value>, name: &str) -> Result<(), String> {
    let value = data.get(name).unwrap_or(&Value::Null);
    match name {
        COVER => {
            let cover = match value {
                Value::Null => None,
                Value::String(kept) => cover_of(kept)?,
                other => return Err(refused(&other.to_string())),
            };
            let project =
                data.get("project").and_then(Value::as_str).is_some_and(|project| !project.is_empty());
            if matches!(cover, Some(Cover::Library(_))) && !project {
                return Err(
                    "a page of a workspace has no library to take a cover from: upload the picture to \
                            the page, or move the page into a project"
                        .into(),
                );
            }
            Ok(())
        }
        COVER_POSITION => position_of(value).map(|_| ()),
        _ => Ok(()),
    }
}

/// The attachment of the topic itself its cover names, where it names one:
/// a cover names no attachment of another record, so the door that writes
/// it asks that this one is the topic's (`studio::records`).
pub fn attached_named(data: &Map<String, Value>) -> Option<String> {
    match data.get(COVER).and_then(Value::as_str).map(cover_of) {
        Some(Ok(Some(Cover::Attached(id)))) => Some(id),
        _ => None,
    }
}
