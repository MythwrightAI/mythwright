//! A topic's page settings, as plain values: how its page is drawn where a
//! project's site shows it (`design::topical`), as the author of the topic
//! says it, kept with the topic as fields of its row and changed in its
//! drawer's Page tab, a cell, or `record set`:
//!
//! ```text
//! page_template      article-page                           a component of the design library with a slot
//! page_width         width.wide | full                      a dimension token, or the whole width
//! page_hero          band | title | none                    how its cover is shown
//! page_backgrounds   header=color.surface-raised; footer=color.accent
//!                                                           a colour token for each part of the template
//! page_web           true | false                           drawn as a web page in the factory (card 1221)
//! page_scheme        scheme.dark                            a colour scheme of the design library (card 1221)
//! page_typeface      font.family.serif                      a typeface (a font family token) of the library
//! page_text          text.large                             a text size of the library (a typography or a dimension)
//! ```
//!
//! Nothing said is the template's own: no template but the route's, the
//! width the template draws, the cover as a band where there is one, and
//! each part of the template its own colour. What a name names (a
//! component, a token, a part of a template) is the design library's,
//! which this does not know: the site says what names nothing there, and
//! draws it as nothing said. The client reads the fields the same way
//! (the classic client's `src/pagesettings.ts`), case for case (`crates/kernel/tests/cases/pagesettingcases.json`).

use serde_json::{Map, Value};

/// The component of the design library the page is drawn in.
pub const TEMPLATE: &str = "page_template";
/// How wide its words are drawn.
pub const WIDTH: &str = "page_width";
/// How its cover is shown.
pub const HERO: &str = "page_hero";
/// A colour of the design library for each part of its template.
pub const BACKGROUNDS: &str = "page_backgrounds";
/// Whether the page is drawn as a web page where it is read in the factory, in its template and its design library's
/// tokens, its sections across it (card 1221, the Web page switch): a flag, off where it says nothing. A site draws a
/// page so whatever it says.
pub const WEB: &str = "page_web";
/// The colour scheme the page is drawn in, its ground and its words (card 1221, the page builder's This page): a scheme
/// of the design library (`scheme.dark`), as a block's `scheme` key names one.
pub const SCHEME: &str = "page_scheme";
/// The typeface its words are written in: a font family token of the library (`font.family.serif`).
pub const TYPEFACE: &str = "page_typeface";
/// The size its words are written at: a text size of the library (`text.large`), as a block's `text` key names one.
pub const TEXT: &str = "page_text";
/// Every field of a page's settings that is text.
pub const FIELDS: &[&str] = &[TEMPLATE, WIDTH, HERO, BACKGROUNDS, SCHEME, TYPEFACE, TEXT];

/// The width that is the page's whole width, no token's.
pub const FULL: &str = "full";
/// How a cover is shown: a band over the words, the title over it, or none.
pub const HEROES: &[&str] = &["band", "title", "none"];
/// The most parts a page colours.
pub const MOST_BACKGROUNDS: usize = 24;
/// The longest a name it says is.
pub const LONGEST: usize = 120;

/// Whether `name` is a name of the design library: a token's path, a component's or a node's id.
fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= LONGEST
        && chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// Each part of a template and the colour token it is given, in the order written: `header=color.surface-raised;
/// footer=color.accent`, spaces round each allowed. Nothing is none.
pub fn backgrounds_of(said: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for part in said.split(';').map(str::trim).filter(|part| !part.is_empty()) {
        let Some((node, token)) = part.split_once('=').map(|(a, b)| (a.trim(), b.trim())) else {
            return Err(format!(
                "`{part}` is no part's colour: write each as <part>=<colour token>, `header=color.surface-raised`, apart by `;`."
            ));
        };
        if !is_name(node) || !is_name(token) {
            return Err(format!(
                "`{part}` is no part's colour: a part and a token are named by letters, digits, `.`, `-` and `_`."
            ));
        }
        if pairs.iter().any(|(one, _)| one == node) {
            return Err(format!("`{node}` is given two colours: a part has one."));
        }
        pairs.push((node.to_string(), token.to_string()));
    }
    if pairs.len() > MOST_BACKGROUNDS {
        return Err(format!("A page colours {MOST_BACKGROUNDS} parts at most."));
    }
    Ok(pairs)
}

/// The backgrounds as the field keeps them.
pub fn backgrounds_written(pairs: &[(String, String)]) -> String {
    pairs.iter().map(|(node, token)| format!("{node}={token}")).collect::<Vec<_>>().join("; ")
}

/// What a page's settings field may hold: a sentence of what it may be where it holds anything else.
pub fn said_fits(name: &str, said: &str) -> Result<(), String> {
    let said = said.trim();
    if said.is_empty() {
        return Ok(());
    }
    match name {
        TEMPLATE if !is_name(said) => Err(format!(
            "`{said}` is no template: a page is drawn in a component of the design library, named by small letters, digits and `-`."
        )),
        WIDTH if said != FULL && !is_name(said) => Err(format!(
            "`{said}` is no width: say a dimension token of the design library, `width.wide`, or `{FULL}`."
        )),
        HERO if !HEROES.contains(&said) => {
            Err(format!("`{said}` is no way to show a cover: it is `band`, `title` or `none`."))
        }
        BACKGROUNDS => backgrounds_of(said).map(|_| ()),
        SCHEME if !is_name(said) => {
            Err(format!("`{said}` is no colour scheme: say a scheme of the design library, `scheme.dark`."))
        }
        TYPEFACE if !is_name(said) => Err(format!(
            "`{said}` is no typeface: say a font family token of the design library, `font.family.serif`."
        )),
        TEXT if !is_name(said) => {
            Err(format!("`{said}` is no text size: say a text size of the design library, `text.large`."))
        }
        _ => Ok(()),
    }
}

/// Whether a field of a topic's page settings holds what it may, as the record holds it once changed: asked by every
/// door that writes a record (`typed::models::values_refused`); any other field is not one of these.
pub fn fits(data: &Map<String, Value>, name: &str) -> Result<(), String> {
    if name == WEB {
        return match data.get(name).unwrap_or(&Value::Null) {
            Value::Null | Value::Bool(_) => Ok(()),
            other => Err(format!("A page's `{WEB}` is true or false (on or off), and not `{other}`.")),
        };
    }
    if !FIELDS.contains(&name) {
        return Ok(());
    }
    match data.get(name).unwrap_or(&Value::Null) {
        Value::Null => Ok(()),
        Value::String(said) => said_fits(name, said),
        other => Err(format!("A page's `{name}` is text, and not `{other}`.")),
    }
}

/// A topic's page settings as its row holds them, each what was said, trimmed; nothing where it says nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub template: Option<String>,
    pub width: Option<String>,
    pub hero: Option<String>,
    pub backgrounds: Vec<(String, String)>,
    /// Whether it is drawn as a web page in the factory (`WEB`).
    pub web: bool,
    /// Its colour scheme, typeface and text size, each a token of the library (`SCHEME`, `TYPEFACE`, `TEXT`).
    pub scheme: Option<String>,
    pub typeface: Option<String>,
    pub text: Option<String>,
}

impl Settings {
    /// The settings a topic's row holds; what does not read is nothing said.
    pub fn read(data: &Map<String, Value>) -> Settings {
        let said = |name: &str| {
            data.get(name)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|said| !said.is_empty() && said_fits(name, said).is_ok())
                .map(str::to_string)
        };
        Settings {
            template: said(TEMPLATE),
            width: said(WIDTH),
            hero: said(HERO),
            backgrounds: said(BACKGROUNDS).and_then(|said| backgrounds_of(&said).ok()).unwrap_or_default(),
            web: data.get(WEB).and_then(Value::as_bool).unwrap_or(false),
            scheme: said(SCHEME),
            typeface: said(TYPEFACE),
            text: said(TEXT),
        }
    }
}
