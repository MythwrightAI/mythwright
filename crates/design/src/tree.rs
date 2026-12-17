//! A tree of nodes: what a component is drawn from now, and a screen
//! later. Each node has an `id`, a `kind` (`frame`, `text`, `image`,
//! `instance` or `slot`), its `props` as its kind takes them, its `style`
//! (CSS properties, each a token, a literal, or literal parts and tokens
//! together), what changes of its style with the component's props
//! (`when`), whether it is drawn at all (`if`), which of its props are the
//! component's (`binds`), which slot of an instance it is given to
//! (`slot`), what it does as a prototype is played (`interactions`,
//! [`crate::prototype`]), and its `children`. An instance's `variant` and `overrides`
//! are checked as [`crate::instance`] says.
//!
//! [`checked`] reads a tree and refuses it with one sentence naming the
//! node and why, in the same words as the client's (the classic client's `src/designtree.ts`),
//! held to the same cases (`crates/design/tests/cases/designcases.json`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::component::Prop;
use crate::tokens::{Tokens, listed};
use crate::values::{self, Type};

/// How many nodes deep a tree goes at most.
pub const DEEPEST: usize = 32;
/// The most nodes one tree holds.
pub const MOST_NODES: usize = 2000;

/// What a node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A box that lays out what is in it: a `div`, or the element its `tag` says.
    Frame,
    Text,
    Image,
    /// A component drawn here, with props of its own.
    Instance,
    /// Where an instance's children are put in a component; what it holds is drawn where it is given none.
    Slot,
    /// A form: what its fields hold is sent together, by its `name` ([`crate::forms`]).
    Form,
    /// A field of a form that is written in.
    Input,
    /// A field of a form that is one of its `options`.
    Select,
    /// A field of a form that is ticked or not.
    Checkbox,
    /// What sends a form.
    Submit,
}

pub const KINDS: &[&str] =
    &["frame", "text", "image", "instance", "slot", "form", "input", "select", "checkbox", "submit"];

impl Kind {
    pub fn read(word: &str) -> Option<Kind> {
        Some(match word {
            "frame" => Kind::Frame,
            "text" => Kind::Text,
            "image" => Kind::Image,
            "instance" => Kind::Instance,
            "slot" => Kind::Slot,
            "form" => Kind::Form,
            "input" => Kind::Input,
            "select" => Kind::Select,
            "checkbox" => Kind::Checkbox,
            "submit" => Kind::Submit,
            _ => return None,
        })
    }

    pub fn word(self) -> &'static str {
        KINDS[self as usize]
    }

    /// The props a node of this kind takes.
    pub fn props(self) -> &'static [&'static str] {
        match self {
            Kind::Frame => &["tag", "href", "label", "placeholder", "type"],
            Kind::Text => &["text", "tag", "href"],
            Kind::Image => &["src", "alt"],
            Kind::Instance => &["component", "props", "variant", "overrides"],
            Kind::Slot => &["name"],
            Kind::Form => &["name", "url", "table", "sent"],
            Kind::Input => {
                &["name", "label", "type", "placeholder", "required", "minLength", "maxLength", "pattern"]
            }
            Kind::Select => &["name", "label", "options", "placeholder", "required"],
            Kind::Checkbox => &["name", "label", "required"],
            Kind::Submit => &["text"],
        }
    }

    /// Whether a node of this kind is a field of a form: what is sent is its value, by its `name`.
    pub fn is_field(self) -> bool {
        matches!(self, Kind::Input | Kind::Select | Kind::Checkbox)
    }

    /// Whether a node of this kind holds other nodes.
    pub fn holds(self) -> bool {
        matches!(self, Kind::Frame | Kind::Instance | Kind::Slot | Kind::Form)
    }

    /// The elements a node of this kind may be drawn as, the first where it says none.
    pub fn tags(self) -> &'static [&'static str] {
        match self {
            Kind::Frame => &[
                "div", "section", "header", "footer", "nav", "main", "aside", "article", "form", "button",
                "a", "ul", "ol", "li", "label", "input", "textarea",
            ],
            Kind::Text => &[
                "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", "label", "strong", "em", "small", "a", "li",
                "code",
            ],
            _ => &[],
        }
    }
}

/// What an input may be.
pub const INPUT_TYPES: &[&str] = &["text", "email", "password", "search", "number", "tel", "url"];
/// What a form's input may be: an input's, or a box of several lines.
pub const FIELD_TYPES: &[&str] = &["text", "email", "password", "search", "number", "tel", "url", "textarea"];

/// What a node may say.
pub const SAID: &[&str] = &[
    "id",
    "kind",
    "name",
    "props",
    "binds",
    "style",
    "at",
    "when",
    "if",
    "slot",
    "repeat",
    "interactions",
    "children",
];

/// What a style property takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// Tokens of these types, or literals; a number is a measure in pixels where a dimension is one of them.
    Tokens(&'static [Type]),
    /// One of these words and nothing else.
    Words(&'static [&'static str]),
    /// Literal CSS, with no token in it.
    Free,
    /// One token of `typography`, which sets the font's family, size, weight, line height and spacing.
    Typography,
    /// A border as CSS's shorthand says it: a width, a style and a colour, each a token or a literal ([`crate::border`]).
    Border,
}

const COLOUR: Takes = Takes::Tokens(&[Type::Color]);
const SIZE: Takes = Takes::Tokens(&[Type::Dimension]);
const BORDER_STYLE: Takes = Takes::Words(crate::border::STYLES);
const ALIGNED: Takes =
    Takes::Words(&["start", "end", "center", "stretch", "baseline", "flex-start", "flex-end"]);

/// Every style property a node may set, and what each takes.
pub const PROPERTIES: &[(&str, Takes)] = &[
    ("color", COLOUR),
    ("background", COLOUR),
    ("border-color", COLOUR),
    ("outline-color", COLOUR),
    ("width", SIZE),
    ("height", SIZE),
    ("min-width", SIZE),
    ("max-width", SIZE),
    ("min-height", SIZE),
    ("max-height", SIZE),
    ("padding", SIZE),
    ("padding-top", SIZE),
    ("padding-right", SIZE),
    ("padding-bottom", SIZE),
    ("padding-left", SIZE),
    ("padding-inline", SIZE),
    ("padding-block", SIZE),
    ("margin", SIZE),
    ("margin-top", SIZE),
    ("margin-right", SIZE),
    ("margin-bottom", SIZE),
    ("margin-left", SIZE),
    ("margin-inline", SIZE),
    ("margin-block", SIZE),
    ("gap", SIZE),
    ("row-gap", SIZE),
    ("column-gap", SIZE),
    ("border-width", SIZE),
    ("border-radius", SIZE),
    ("border", Takes::Border),
    ("border-top", Takes::Border),
    ("border-right", Takes::Border),
    ("border-bottom", Takes::Border),
    ("border-left", Takes::Border),
    ("border-top-width", SIZE),
    ("border-right-width", SIZE),
    ("border-bottom-width", SIZE),
    ("border-left-width", SIZE),
    ("border-top-style", BORDER_STYLE),
    ("border-right-style", BORDER_STYLE),
    ("border-bottom-style", BORDER_STYLE),
    ("border-left-style", BORDER_STYLE),
    ("border-top-color", COLOUR),
    ("border-right-color", COLOUR),
    ("border-bottom-color", COLOUR),
    ("border-left-color", COLOUR),
    ("border-top-left-radius", SIZE),
    ("border-top-right-radius", SIZE),
    ("border-bottom-right-radius", SIZE),
    ("border-bottom-left-radius", SIZE),
    ("outline-width", SIZE),
    ("outline-offset", SIZE),
    ("font-size", SIZE),
    ("letter-spacing", SIZE),
    ("top", SIZE),
    ("right", SIZE),
    ("bottom", SIZE),
    ("left", SIZE),
    ("font-family", Takes::Tokens(&[Type::FontFamily])),
    ("font-weight", Takes::Tokens(&[Type::FontWeight])),
    ("box-shadow", Takes::Tokens(&[Type::Shadow])),
    ("line-height", Takes::Tokens(&[Type::Number, Type::Dimension])),
    ("opacity", Takes::Tokens(&[Type::Number])),
    ("flex-grow", Takes::Tokens(&[Type::Number])),
    ("flex-shrink", Takes::Tokens(&[Type::Number])),
    ("z-index", Takes::Tokens(&[Type::Number])),
    (
        "display",
        Takes::Words(&[
            "block",
            "inline",
            "inline-block",
            "flex",
            "inline-flex",
            "grid",
            "inline-grid",
            "none",
            "contents",
        ]),
    ),
    ("flex-direction", Takes::Words(&["row", "column", "row-reverse", "column-reverse"])),
    ("flex-wrap", Takes::Words(&["nowrap", "wrap", "wrap-reverse"])),
    ("align-items", ALIGNED),
    ("align-self", ALIGNED),
    (
        "justify-content",
        Takes::Words(&[
            "start",
            "end",
            "center",
            "space-between",
            "space-around",
            "space-evenly",
            "flex-start",
            "flex-end",
            "stretch",
        ]),
    ),
    ("text-align", Takes::Words(&["left", "right", "center", "justify", "start", "end"])),
    ("border-style", BORDER_STYLE),
    ("position", Takes::Words(&["static", "relative", "absolute", "sticky", "fixed"])),
    ("overflow", Takes::Words(&["visible", "hidden", "auto", "scroll", "clip"])),
    ("cursor", Takes::Words(&["default", "pointer", "text", "not-allowed", "grab"])),
    ("white-space", Takes::Words(&["normal", "nowrap", "pre", "pre-wrap", "pre-line"])),
    ("text-decoration", Takes::Words(&["none", "underline", "line-through"])),
    ("font-style", Takes::Words(&["normal", "italic"])),
    ("text-transform", Takes::Words(&["none", "uppercase", "lowercase", "capitalize"])),
    ("box-sizing", Takes::Words(&["border-box", "content-box"])),
    ("object-fit", Takes::Words(&["fill", "contain", "cover", "none", "scale-down"])),
    ("grid-template-columns", Takes::Free),
    ("grid-template-rows", Takes::Free),
    ("grid-column", Takes::Free),
    ("grid-row", Takes::Free),
    ("flex", Takes::Free),
    ("flex-basis", Takes::Free),
    ("aspect-ratio", Takes::Free),
    ("transition", Takes::Free),
    ("transform", Takes::Free),
    ("typography", Takes::Typography),
];

/// What a style property takes, where it is one.
pub fn takes(property: &str) -> Option<Takes> {
    PROPERTIES.iter().find(|(name, _)| *name == property).map(|(_, takes)| *takes)
}

/// Some of a node's style, taken where its component's props are as `if` says.
#[derive(Clone, Debug, PartialEq)]
pub struct When {
    pub when: Map<String, Value>,
    pub style: Map<String, Value>,
}

/// One node, checked, and the nodes in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub kind: Kind,
    /// What it is called in a list of layers, where it is called anything.
    pub name: Option<String>,
    pub props: Map<String, Value>,
    /// Each of its props that is the component's, by the component's prop.
    pub binds: BTreeMap<String, String>,
    pub style: Map<String, Value>,
    /// What is laid over its style at each breakpoint, by the breakpoint's name ([`crate::breakpoints`]).
    pub at: BTreeMap<String, Map<String, Value>>,
    pub when: Vec<When>,
    /// What the component's props must be for it to be drawn.
    pub shown_if: Map<String, Value>,
    /// Which slot of the component it is given to, where it is a child of an instance and says.
    pub slot: Option<String>,
    /// What it does as a prototype is played, as it is written ([`crate::prototype`]).
    pub interactions: Vec<Value>,
    /// The table it is drawn once for each record of, as it is written ([`crate::bound`]).
    pub repeat: Option<Value>,
    pub children: Vec<Node>,
}

/// What a tree is checked against: the props of the component it draws
/// (none for a screen) and the tokens, where they are known.
#[derive(Clone, Copy)]
pub struct Against<'a> {
    pub props: &'a [Prop],
    pub tokens: Option<&'a Tokens>,
}

/// The tree `value` is, checked, or the first reason it is not one.
pub fn checked(value: &Value, against: Against) -> Result<Node, String> {
    let mut seen = Seen::default();
    node(value, "The top node", 1, None, against, &mut seen)
}

#[derive(Default)]
struct Seen {
    ids: BTreeSet<String>,
    count: usize,
}

fn node(
    value: &Value,
    called: &str,
    depth: usize,
    parent: Option<Kind>,
    against: Against,
    seen: &mut Seen,
) -> Result<Node, String> {
    let Value::Object(map) = value else {
        return Err(format!(
            "{called} is {}, and a node is a mapping with its `id` and `kind`.",
            values::kind_of(value)
        ));
    };
    let id = match map.get("id").and_then(Value::as_str) {
        Some(id) if values::is_name(id) => id.to_string(),
        Some(id) => return Err(format!("`{id}` is no node's id: an id is letters, digits, `-` and `_`.")),
        None => {
            return Err(format!(
                "{called} has no `id`: every node is called by an id of letters, digits, `-` and `_`."
            ));
        }
    };
    if !seen.ids.insert(id.clone()) {
        return Err(format!("Two nodes are called `{id}`: an id is one node's."));
    }
    seen.count += 1;
    if seen.count > MOST_NODES {
        return Err(format!("The tree has more than {MOST_NODES} nodes."));
    }
    if depth > DEEPEST {
        return Err(format!("`{id}` is more than {DEEPEST} nodes deep."));
    }
    let said = map.get("kind").map(values::shown).unwrap_or_default();
    let kind = Kind::read(&said).ok_or_else(|| {
        format!("`{id}` is of kind `{said}`, which is none here: a node is a {}.", listed(KINDS, "or"))
    })?;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| !SAID.contains(&key.as_str())) {
        return Err(format!(
            "`{id}` says `{other}`, which a node does not say: it says {}.",
            listed(SAID, "and")
        ));
    }
    let name = match map.get("name") {
        None => None,
        Some(Value::String(name)) => Some(name.clone()),
        Some(_) => return Err(format!("`{id}`'s `name` is text.")),
    };
    let props = props_of(&id, kind, map.get("props"), against)?;
    let binds = binds_of(&id, kind, map.get("binds"), against)?;
    let style = style_of(&id, map.get("style"), against)?;
    let at = at_of(&id, map.get("at"), against)?;
    let mut when = Vec::new();
    match map.get("when") {
        None => {}
        Some(Value::Array(list)) => {
            for one in list {
                let fine = one.as_object().filter(|one| {
                    one.len() == 2 && one.get("if").is_some_and(Value::is_object) && one.contains_key("style")
                });
                let Some(one) = fine else {
                    return Err(format!("`{id}`'s `when` is a list, each with `if` and `style`."));
                };
                when.push(When {
                    when: if_of(&id, one.get("if"), against)?,
                    style: style_of(&id, one.get("style"), against)?,
                });
            }
        }
        Some(_) => return Err(format!("`{id}`'s `when` is a list, each with `if` and `style`.")),
    }
    let shown_if = if_of(&id, map.get("if"), against)?;
    let slot = match map.get("slot") {
        None => None,
        Some(Value::String(slot)) if values::is_name(slot) => Some(slot.clone()),
        Some(_) => {
            return Err(format!("`{id}`'s `slot` is the name of a slot of the component it is given to."));
        }
    };
    if slot.is_some() && parent != Some(Kind::Instance) {
        return Err(format!("`{id}` says which slot it goes in, and is no child of an instance."));
    }
    if let Some(repeat) = map.get("repeat") {
        crate::bound::data_checked(&format!("`{id}`"), "repeat", repeat, false)?;
    }
    crate::prototype::interactions_checked(&id, map.get("interactions"), against)?;
    let interactions = map.get("interactions").and_then(Value::as_array).cloned().unwrap_or_default();
    let list = match map.get("children") {
        None => Vec::new(),
        Some(Value::Array(list)) => list.clone(),
        Some(_) => return Err(format!("`{id}`'s `children` is a list of nodes.")),
    };
    if !list.is_empty() {
        if !kind.holds() {
            return Err(format!("`{id}` is a {}, which holds no other nodes.", kind.word()));
        }
        if let Some(tag) =
            props.get("tag").and_then(Value::as_str).filter(|tag| ["input", "textarea"].contains(tag))
        {
            return Err(format!("`{id}` is drawn as `{tag}`, which holds no other nodes."));
        }
    }
    let mut children = Vec::new();
    for (at, child) in list.iter().enumerate() {
        children.push(node(
            child,
            &format!("Node {} of `{id}`", at + 1),
            depth + 1,
            Some(kind),
            against,
            seen,
        )?);
    }
    let repeat = map.get("repeat").cloned();
    Ok(Node { id, kind, name, props, binds, style, at, when, shown_if, slot, interactions, repeat, children })
}

fn props_of(
    id: &str,
    kind: Kind,
    said: Option<&Value>,
    against: Against,
) -> Result<Map<String, Value>, String> {
    let props = match said {
        None => Map::new(),
        Some(Value::Object(props)) => props.clone(),
        Some(_) => return Err(format!("`{id}`'s `props` is a mapping.")),
    };
    let mut keys: Vec<&String> = props.keys().collect();
    keys.sort();
    for key in keys {
        let value = &props[key.as_str()];
        if !kind.props().contains(&key.as_str()) {
            return Err(takes_no(id, kind, key));
        }
        if key == "props" {
            if !value.is_object() {
                return Err(format!(
                    "`{id}`'s `props` is a mapping of the component's props to their values."
                ));
            }
            continue;
        }
        if key == "overrides" {
            crate::instance::overrides_checked(id, value, against)?;
            continue;
        }
        if (kind.is_field() || kind == Kind::Form) && crate::forms::prop_checked(id, kind, key, value)? {
            continue;
        }
        let Some(text) = value.as_str() else { return Err(format!("`{id}`'s `{key}` is text.")) };
        match key.as_str() {
            "tag" if !kind.tags().contains(&text) => {
                return Err(format!(
                    "`{id}` is drawn as `{text}`, which a {} is not: it is one of {}.",
                    kind.word(),
                    listed(kind.tags(), "or")
                ));
            }
            "type" if kind == Kind::Input && !FIELD_TYPES.contains(&text) => {
                return Err(format!(
                    "`{id}`'s `type` is `{text}`, which an input is not: it is one of {}.",
                    listed(FIELD_TYPES, "or")
                ));
            }
            "type" if kind != Kind::Input && !INPUT_TYPES.contains(&text) => {
                return Err(format!(
                    "`{id}`'s `type` is `{text}`, which an input is not: it is one of {}.",
                    listed(INPUT_TYPES, "or")
                ));
            }
            "component" if !crate::component::is_name(text) => {
                return Err(format!(
                    "`{id}` is an instance of `{text}`, which is no component's name: a name is small letters, digits and `-`."
                ));
            }
            _ => {}
        }
    }
    if kind == Kind::Instance && !props.contains_key("component") {
        return Err(format!("`{id}` is an instance of nothing: say which component in `component`."));
    }
    if kind == Kind::Slot && !props.contains_key("name") {
        return Err(format!("`{id}` is a slot with no `name`: say what is put in it."));
    }
    if kind.is_field() || kind == Kind::Form {
        crate::forms::props_checked(id, kind, &props)?;
    }
    Ok(props)
}

fn takes_no(id: &str, kind: Kind, key: &str) -> String {
    format!(
        "`{id}` is a {kind}, which takes no `{key}`: a {kind} takes {}.",
        listed(kind.props(), "and"),
        kind = kind.word()
    )
}

fn binds_of(
    id: &str,
    kind: Kind,
    said: Option<&Value>,
    against: Against,
) -> Result<BTreeMap<String, String>, String> {
    let binds = match said {
        None => return Ok(BTreeMap::new()),
        Some(Value::Object(binds)) => binds,
        Some(_) => return Err(format!("`{id}`'s `binds` is a mapping of its props to the component's.")),
    };
    let mut kept = BTreeMap::new();
    let mut keys: Vec<&String> = binds.keys().collect();
    keys.sort();
    for key in keys {
        if !kind.props().contains(&key.as_str()) || key == "props" {
            return Err(takes_no(id, kind, key));
        }
        let to = &binds[key.as_str()];
        let named = to.as_str().filter(|to| against.props.iter().any(|prop| prop.name == *to));
        let Some(to) = named else {
            if against.props.is_empty() {
                return Err(format!(
                    "`{id}` shows `{}` as its `{key}`, and there are no props here to show: `binds` are a component's.",
                    values::shown(to)
                ));
            }
            return Err(format!(
                "`{id}` shows `{}` as its `{key}`, which is none of the component's props.",
                values::shown(to)
            ));
        };
        kept.insert(key.clone(), to.to_string());
    }
    Ok(kept)
}

fn if_of(id: &str, said: Option<&Value>, against: Against) -> Result<Map<String, Value>, String> {
    let asked = match said {
        None => return Ok(Map::new()),
        Some(Value::Object(asked)) => asked,
        Some(_) => {
            return Err(format!("`{id}`'s `if` is a mapping of the component's props to their values."));
        }
    };
    let mut keys: Vec<&String> = asked.keys().collect();
    keys.sort();
    for key in keys {
        let Some(prop) = against.props.iter().find(|prop| prop.name == *key) else {
            if against.props.is_empty() {
                return Err(format!(
                    "`{id}` asks after `{key}`, and there are no props here to ask after: `if` and `when` are a component's."
                ));
            }
            return Err(format!("`{id}` asks after `{key}`, which is none of the component's props."));
        };
        let value = &asked[key.as_str()];
        if !prop.fits(value) {
            return Err(format!(
                "`{id}` asks whether `{key}` is `{}`, which it can never be.",
                values::shown(value)
            ));
        }
    }
    Ok(asked.clone())
}

/// What a node says at each breakpoint: a mapping of the project's
/// breakpoints (where its tokens are known) to style, each checked as its
/// style is.
fn at_of(
    id: &str,
    said: Option<&Value>,
    against: Against,
) -> Result<BTreeMap<String, Map<String, Value>>, String> {
    let at = match said {
        None => return Ok(BTreeMap::new()),
        Some(Value::Object(at)) => at,
        Some(_) => {
            return Err(format!(
                "`{id}`'s `at` is a mapping of breakpoints to the style laid over its own there."
            ));
        }
    };
    let known = against.tokens.map(crate::breakpoints::of);
    let mut kept = BTreeMap::new();
    let mut keys: Vec<&String> = at.keys().collect();
    keys.sort();
    for key in keys {
        match &known {
            Some(list) if list.is_empty() => {
                return Err(format!(
                    "`{id}` has a style at `{key}`, and the project has no breakpoints: name them as `breakpoint` \
                     tokens, like `breakpoint.tablet`."
                ));
            }
            Some(list) if !list.iter().any(|one| one.name == *key) => {
                let names: Vec<&str> = list.iter().map(|one| one.name.as_str()).collect();
                return Err(format!(
                    "`{id}` has a style at `{key}`, which is no breakpoint of the project: they are {}.",
                    listed(&names, "and")
                ));
            }
            None if !values::is_name(key) => {
                return Err(format!("`{id}` has a style at `{key}`, which is no breakpoint's name."));
            }
            _ => {}
        }
        kept.insert(key.clone(), style_of(id, at.get(key.as_str()), against)?);
    }
    Ok(kept)
}

fn style_of(id: &str, said: Option<&Value>, against: Against) -> Result<Map<String, Value>, String> {
    let style = match said {
        None => return Ok(Map::new()),
        Some(Value::Object(style)) => style,
        Some(_) => return Err(format!("`{id}`'s `style` is a mapping of properties to values.")),
    };
    let mut keys: Vec<&String> = style.keys().collect();
    keys.sort();
    for key in keys {
        styled(id, key, &style[key.as_str()], against)?;
    }
    Ok(style.clone())
}

/// Whether `value` is something `property` may be set to.
pub(crate) fn styled(id: &str, property: &str, value: &Value, against: Against) -> Result<(), String> {
    let Some(takes) = takes(property) else {
        return Err(format!("`{id}` sets `{property}`, which is no style property here."));
    };
    let shown = values::shown(value);
    let text = match value {
        Value::String(text) => text.as_str(),
        Value::Number(_) => "",
        other => {
            return Err(format!(
                "`{id}` sets `{property}` to {}, which is no value: write text, a number, or a token like `{{color.accent}}`.",
                values::kind_of(other)
            ));
        }
    };
    let forbidden = || {
        format!(
            "`{id}` sets `{property}` to `{shown}`, which may not hold `;`, `{{`, `}}`, `<`, `>` or `\\` outside a token."
        )
    };
    match takes {
        Takes::Words(words) => {
            if !words.contains(&text) {
                return Err(format!(
                    "`{id}` sets `{property}` to `{shown}`, which it cannot be: it is one of {}.",
                    listed(words, "or")
                ));
            }
        }
        Takes::Free => {
            if text.contains(values::FORBIDDEN) {
                return Err(forbidden());
            }
        }
        Takes::Typography => {
            let Some(to) = values::reference(text) else {
                return Err(format!(
                    "`{id}` sets `typography` to `{shown}`: it is one token of `typography`, like `{{type.body}}`."
                ));
            };
            referred(id, property, to, &[Type::Typography], against)?;
        }
        Takes::Border => bordered(id, property, value, against)?,
        Takes::Tokens(types) => {
            if value.is_number() {
                let measured = types
                    .iter()
                    .any(|kind| matches!(kind, Type::Dimension | Type::Number | Type::FontWeight));
                if !measured {
                    return Err(format!(
                        "`{id}` sets `{property}` to `{shown}`, which a `{}` is not.",
                        types[0].word()
                    ));
                }
                return Ok(());
            }
            let found = values::references_in(text).ok_or_else(forbidden)?;
            for to in found {
                referred(id, property, to, types, against)?;
            }
        }
    }
    Ok(())
}

/// Whether `value` is a border as CSS's shorthand says one: a width, a
/// style and a colour, each at most once and in any order, the style
/// always ([`crate::border`]).
fn bordered(id: &str, property: &str, value: &Value, against: Against) -> Result<(), String> {
    use crate::border::{self, Role};
    let shown = values::shown(value);
    let Some(text) = value.as_str() else {
        return Err(format!(
            "`{id}` sets `{property}` to `{shown}`, which is no border: a border is its width, style and colour, like `1px solid {{color.border}}`."
        ));
    };
    if values::references_in(text).is_none() {
        return Err(format!(
            "`{id}` sets `{property}` to `{shown}`, which may not hold `;`, `{{`, `}}`, `<`, `>` or `\\` outside a token."
        ));
    }
    let mut said: Vec<Role> = Vec::new();
    for part in border::parts(text) {
        let role = if part.contains('{') {
            let Some(to) = values::reference(part) else { return Err(unread(id, property, &shown, part)) };
            referred(id, property, to, &[Type::Dimension, Type::Color], against)?;
            // With no tokens known, what a token stands for is not known either.
            against.tokens.and_then(|tokens| tokens.kind_of(to)).and_then(border::role_of_token)
        } else {
            Some(border::role_of_literal(part).ok_or_else(|| unread(id, property, &shown, part))?)
        };
        let Some(role) = role else { continue };
        if said.contains(&role) {
            return Err(format!(
                "`{id}` sets `{property}` to `{shown}`, which says its {} twice: a border is one width, one style and one colour, like `1px solid {{color.border}}`.",
                role.word()
            ));
        }
        said.push(role);
    }
    if !said.contains(&Role::Style) {
        return Err(format!(
            "`{id}` sets `{property}` to `{shown}`, which says no style, and a border with none is not drawn: say `solid`, `dashed`, `dotted` or `double` in it, or `none`."
        ));
    }
    Ok(())
}

fn unread(id: &str, property: &str, shown: &str, part: &str) -> String {
    format!(
        "`{id}` sets `{property}` to `{shown}`: `{part}` is no width, style or colour of a border, which is written like `1px solid {{color.border}}`."
    )
}

/// Whether the token `to`, set as `property`, is one, of one of `types`.
fn referred(id: &str, property: &str, to: &str, types: &[Type], against: Against) -> Result<(), String> {
    let Some(tokens) = against.tokens else { return Ok(()) };
    let by = format!("`{id}`'s `{property}`");
    if let Some(missing) = tokens.missing(&by, to) {
        return Err(missing);
    }
    let is = tokens.kind_of(to).expect("a token that is not missing");
    if !types.contains(&is) {
        let words: Vec<&str> = types.iter().map(|kind| kind.word()).collect();
        return Err(format!(
            "{by} refers to `{to}`, which is a `{}`, where a {} is wanted.",
            is.word(),
            listed(&words, "or")
        ));
    }
    Ok(())
}
