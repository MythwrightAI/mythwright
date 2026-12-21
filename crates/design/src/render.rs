//! The daemon's renderer: a tree of nodes and the tokens as HTML and CSS,
//! as the client's (the classic client's `src/designrender.ts`) draws them, mark for mark,
//! held to it by the cases of `designsitecases.json` (`drawn`). The
//! canvas draws with the client's; a site published, and its live
//! preview, with this one, so that what is published is what was designed.
//!
//! Beside what the canvas draws, a site's page is drawn with what it is
//! for ([`Context`]): the record it shows and the records of the tables its
//! repeated nodes are drawn for (as its reader may read them), where links
//! and pictures lead from where it is, where its forms are sent, and what
//! a tap that goes somewhere does. A node's style at each breakpoint is
//! drawn under the media query of that breakpoint ([`crate::breakpoints`]),
//! widest first, so that the narrowest that applies wins.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::bound::{self, Data};
use crate::breakpoints::{self, Breakpoint};
use crate::forms::{self, Field};
use crate::site::Site;
use crate::tokens::Tokens;
use crate::tree::{self, Kind, Takes};
use crate::values::{self, Type};

/// What a tree is drawn with: the tokens, the components an instance may
/// name (each as its file holds it), and the breakpoints.
#[derive(Clone, Debug, Default)]
pub struct Library {
    pub tokens: Option<Tokens>,
    pub components: BTreeMap<String, Value>,
    pub breakpoints: Vec<Breakpoint>,
}

impl Library {
    /// A library of `tokens` (where they read) and `components` (where each reads).
    pub fn of(tokens: Option<&str>, components: &[(String, String)]) -> Library {
        let tokens = tokens.and_then(|text| crate::tokens::read(text).ok());
        let breakpoints = tokens.as_ref().map(breakpoints::of).unwrap_or_default();
        let components = components
            .iter()
            .filter_map(|(name, text)| Some((name.clone(), serde_json::from_str(text).ok()?)))
            .collect();
        Library { tokens, components, breakpoints }
    }
}

/// Where a page's forms are sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sending<'a> {
    /// Nowhere: a design drawn.
    #[default]
    Design,
    /// To each form's `url`: a site published.
    Published,
    /// Into each form's `table`, through the factory serving the site:
    /// `<prefix>_forms/<screen>/<form>?back=<address>`.
    Live { screen: &'a str, back: &'a str },
}

/// What a site's page is drawn for. The default is a design: no record, no
/// tables (a repeated node drawn once, `{{field}}` as written), nothing sent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Context<'a> {
    pub record: Option<&'a Map<String, Value>>,
    /// The records of each table, as whoever reads the page may read them.
    pub tables: Option<&'a BTreeMap<String, Vec<Map<String, Value>>>>,
    pub site: Option<&'a Site>,
    /// What leads from this page to the top of the site (`../../`).
    pub prefix: &'a str,
    pub sending: Sending<'a>,
    /// The form just sent, which says so.
    pub sent: Option<&'a str>,
    /// What a frame holds that was drawn elsewhere, by the frame's id: HTML
    /// put in as it is (a topic drawn by its renderer, in a template's slot).
    pub held: Option<&'a BTreeMap<String, String>>,
    /// How many nodes of the page were drawn before, whose classes this
    /// one's go on from (`n<first + 1>`): what is drawn apart and put into
    /// the page with them (a component or a form among a topic's words).
    pub first: usize,
}

impl Context<'_> {
    fn is_site(&self) -> bool {
        self.sending != Sending::Design
    }
}

/// A form drawn, and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub name: String,
    pub url: Option<String>,
    pub table: Option<String>,
    pub fields: Vec<Field>,
}

/// What a draw comes to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub html: String,
    pub css: String,
    pub forms: Vec<Form>,
    /// The project's files the page shows as pictures, each from the top of the project.
    pub assets: Vec<String>,
    /// Whether a node goes somewhere when tapped, which takes the page's one script.
    pub goes: bool,
    /// The pictures of a site's page that say no `alt`, by their ids.
    pub unsaid: Vec<String>,
    /// How many nodes have classes so far, which a draw put beside it goes on from ([`Context::first`]).
    pub next: usize,
}

pub fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn escape_attr(text: &str) -> String {
    escape_text(text).replace('"', "&quot;")
}

/// A token's name in CSS: its path with `-` for `.` (`--color-accent`).
pub fn css_name(path: &str) -> String {
    format!("--{}", path.replace('.', "-"))
}

/// What a typography token sets: each property of CSS and the field it comes from.
pub const TYPOGRAPHY_CSS: &[(&str, &str)] = &[
    ("font-family", "fontFamily"),
    ("font-size", "fontSize"),
    ("font-weight", "fontWeight"),
    ("line-height", "lineHeight"),
    ("letter-spacing", "letterSpacing"),
];

/// A number as the client writes it.
fn number(value: &Value) -> String {
    match value.as_f64() {
        Some(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{}", n as i64),
        Some(n) => format!("{n}"),
        None => value.to_string(),
    }
}

/// A value as JavaScript's `String` writes it.
fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(_) => number(value),
        Value::Array(items) => items.iter().map(plain).collect::<Vec<_>>().join(","),
        Value::Null => "null".into(),
        Value::Object(_) => "[object Object]".into(),
        Value::Bool(flag) => flag.to_string(),
    }
}

/// A style value as CSS writes it: each token named in it its variable; a
/// number pixels where the property is a measure.
pub fn css_value(property: &str, value: &Value) -> String {
    if value.is_number() {
        let measure = matches!(tree::takes(property), Some(Takes::Tokens(types)) if types.contains(&Type::Dimension) && !types.contains(&Type::Number));
        return if measure { format!("{}px", number(value)) } else { number(value) };
    }
    let text = value.as_str().unwrap_or_default();
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) if values::is_path(&after[..end]) => {
                out.push_str(&rest[..start]);
                out.push_str(&format!("var({})", css_name(&after[..end])));
                rest = &after[end + 1..];
            }
            _ => {
                out.push_str(&rest[..=start]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A style as declarations.
pub fn declarations(style: &Map<String, Value>) -> Vec<String> {
    let mut said = Vec::new();
    for (property, value) in ordered(style) {
        if property == "typography" {
            if let Some(to) = value.as_str().and_then(values::reference) {
                for (css, _) in TYPOGRAPHY_CSS {
                    said.push(format!("{css}: var({}-{css})", css_name(to)));
                }
            }
            continue;
        }
        said.push(format!("{property}: {}", css_value(property, value)));
    }
    said
}

/// A style's entries in the order of their names, but that a side's border
/// comes after the whole box's ([`crate::border::order`]), as the client
/// draws them: what is short for another comes before it.
fn ordered(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    entries.sort_by_cached_key(|(property, _)| crate::border::order(property));
    entries
}

// ---- The tokens as CSS ------------------------------------------------------------

/// A literal or a reference of `kind` as CSS writes it.
fn css_of(kind: Type, value: &Value) -> String {
    if let Some(to) = value.as_str().and_then(values::reference) {
        return format!("var({})", css_name(to));
    }
    if let (Some(n), Some(unit)) =
        (value.get("value").filter(|n| n.is_number()), value.get("unit").and_then(Value::as_str))
    {
        return format!("{}{unit}", number(n));
    }
    match kind {
        Type::FontFamily => {
            let names: Vec<Value> = value.as_array().cloned().unwrap_or_else(|| vec![value.clone()]);
            let bare =
                |name: &str| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic() || c == '-');
            names
                .iter()
                .map(plain)
                .map(|name| if bare(&name) { name } else { format!("\"{name}\"") })
                .collect::<Vec<_>>()
                .join(", ")
        }
        Type::FontWeight => match value.as_str() {
            Some(word) => values::WEIGHTS
                .iter()
                .find(|(name, _)| *name == word)
                .map_or_else(|| "400".to_string(), |(_, n)| n.to_string()),
            None => plain(value),
        },
        Type::CubicBezier => match value.as_array() {
            Some(list) => format!("cubic-bezier({})", list.iter().map(plain).collect::<Vec<_>>().join(", ")),
            None => plain(value),
        },
        Type::Shadow => {
            let one = |shadow: &Value| {
                let part = |field: &str| match shadow.get(field) {
                    None => "0px".to_string(),
                    Some(said) => css_of(if field == "color" { Type::Color } else { Type::Dimension }, said),
                };
                let inset = if shadow.get("inset") == Some(&Value::Bool(true)) { "inset " } else { "" };
                format!(
                    "{inset}{} {} {} {} {}",
                    part("offsetX"),
                    part("offsetY"),
                    part("blur"),
                    part("spread"),
                    part("color")
                )
            };
            match value.as_array() {
                Some(list) => list.iter().map(one).collect::<Vec<_>>().join(", "),
                None => one(value),
            }
        }
        _ => plain(value),
    }
}

/// What a typography token's property is where it says none.
fn unsaid(property: &str) -> &'static str {
    match property {
        "font-weight" => "400",
        "line-height" | "letter-spacing" => "normal",
        _ => "inherit",
    }
}

fn variables(token: &crate::tokens::Token, mode: Option<&str>) -> Vec<(String, String)> {
    let value = mode.and_then(|mode| token.modes.get(mode)).unwrap_or(&token.value);
    let name = css_name(&token.path);
    if token.kind != Type::Typography {
        return vec![(name, css_of(token.kind, value))];
    }
    let to = value.as_str().and_then(values::reference);
    TYPOGRAPHY_CSS
        .iter()
        .map(|(property, field)| {
            let own = format!("{name}-{property}");
            if let Some(to) = to {
                return (own, format!("var({}-{property})", css_name(to)));
            }
            let Some(said) = value.get(*field) else { return (own, unsaid(property).to_string()) };
            let kind = match *field {
                "fontFamily" => Type::FontFamily,
                "fontWeight" => Type::FontWeight,
                "lineHeight"
                    if !said.is_number()
                        && !said.as_str().is_some_and(|text| values::reference(text).is_some()) =>
                {
                    Type::Dimension
                }
                "lineHeight" => Type::Number,
                _ => Type::Dimension,
            };
            (own, css_of(kind, said))
        })
        .collect()
}

/// The tokens as CSS, as the client's `tokensCss` writes them for a page:
/// every token a custom property, dark again under `[data-theme="dark"]`
/// and under the system's dark where the page says no theme.
pub fn tokens_css(tokens: &Tokens) -> String {
    let block = |selector: &str, pairs: &[(String, String)]| {
        if pairs.is_empty() {
            return String::new();
        }
        let lines: Vec<String> = pairs.iter().map(|(name, value)| format!("  {name}: {value};")).collect();
        format!("{selector} {{\n{}\n}}\n", lines.join("\n"))
    };
    let all: Vec<&crate::tokens::Token> = tokens.tokens.values().collect();
    let light: Vec<(String, String)> = all.iter().flat_map(|token| variables(token, Some("light"))).collect();
    let dark: Vec<(String, String)> = all
        .iter()
        .filter(|token| token.modes.contains_key("dark"))
        .flat_map(|token| variables(token, Some("dark")))
        .collect();
    let system = if dark.is_empty() {
        String::new()
    } else {
        format!(
            "@media (prefers-color-scheme: dark) {{\n{}}}\n",
            block(":root:not([data-theme=\"light\"])", &dark)
        )
    };
    format!("{}{}{system}", block(":root", &light), block(":root[data-theme=\"dark\"]", &dark))
}

// ---- Drawing ------------------------------------------------------------------------

/// Whose a node drawn is: the tree's own (no owner), or a node inside the
/// instance `owner`, by its path below it.
#[derive(Clone, Debug, Default)]
struct Place {
    owner: Option<String>,
    prefix: String,
}

/// What marks a child given to an instance's slot: the place it is drawn as, by its index.
const GIVEN: &str = "\u{1}given";

struct Drawing<'a> {
    library: &'a Library,
    context: Context<'a>,
    rules: Vec<String>,
    next: usize,
    within: Vec<String>,
    places: Vec<Place>,
    /// Drawing a repeated node again: its rules are the first one's.
    quiet: bool,
    record: Option<&'a Map<String, Value>>,
    drawn: Drawn,
}

fn mapping(value: Option<&Value>) -> Map<String, Value> {
    value.and_then(Value::as_object).cloned().unwrap_or_default()
}

fn matches(asked: &Map<String, Value>, props: &Map<String, Value>) -> bool {
    asked.iter().all(|(name, value)| props.get(name) == Some(value))
}

/// The style a node is drawn with where its component's props are `props`.
fn style_for(node: &Value, props: &Map<String, Value>) -> Map<String, Value> {
    let mut style = mapping(node.get("style"));
    for one in node.get("when").and_then(Value::as_array).into_iter().flatten() {
        if matches(&mapping(one.get("if")), props) {
            style.extend(mapping(one.get("style")));
        }
    }
    style
}

fn mark_of(id: &str, place: &Place) -> String {
    match &place.owner {
        None => format!("data-node=\"{}\"", escape_attr(id)),
        Some(owner) => {
            format!(
                "data-of=\"{}\" data-path=\"{}{}\"",
                escape_attr(owner),
                escape_attr(&place.prefix),
                escape_attr(id)
            )
        }
    }
}

impl<'a> Drawing<'a> {
    fn push(&mut self, rule: String) {
        if !self.quiet {
            self.rules.push(rule);
        }
    }

    /// A prop of `node` as it is drawn: the component's prop it binds, else
    /// its own; a field of the record it is drawn for where it says one.
    fn prop_of(&self, node: &Value, name: &str, props: &Map<String, Value>) -> Option<String> {
        let bound = node.get("binds").and_then(|binds| binds.get(name)).and_then(Value::as_str);
        let value = match bound {
            Some(bound) => props.get(bound),
            None => node.get("props").and_then(|own| own.get(name)),
        };
        let text = match value {
            None | Some(Value::Null) => return None,
            Some(Value::String(text)) => text.clone(),
            Some(other) => other.to_string(),
        };
        Some(bound::fill(&text, self.record))
    }

    fn href(&self, to: &str) -> String {
        link(&self.context, to)
    }

    /// Where a picture comes from on this page: a project's file is one of
    /// the site's (`assets/<path>`), anything else as it is.
    fn src(&mut self, src: &str) -> String {
        let elsewhere =
            ["https://", "http://", "data:", "//", "blob:"].iter().any(|start| src.starts_with(start));
        if !self.context.is_site() || elsewhere {
            return src.to_string();
        }
        let path = src.trim_start_matches('/').to_string();
        if !self.drawn.assets.contains(&path) {
            self.drawn.assets.push(path.clone());
        }
        format!("{}assets/{}", self.context.prefix, kernel::addressed::written(&path))
    }

    fn attr(&self, node: &Value, props: &Map<String, Value>, name: &str, as_: &str) -> String {
        match self.prop_of(node, name, props) {
            None => String::new(),
            Some(value) if name == "href" => format!(" {as_}=\"{}\"", escape_attr(&self.href(&value))),
            Some(value) => format!(" {as_}=\"{}\"", escape_attr(&value)),
        }
    }

    /// Where a tap on `node` goes on a site: a screen's route, a route, or an address.
    fn goes_to(&self, node: &Value) -> Option<String> {
        if !self.context.is_site() {
            return None;
        }
        node.get("interactions")?.as_array()?.iter().find_map(|one| {
            if one.get("on")?.as_str()? != "tap" {
                return None;
            }
            match one.get("do")?.as_str()? {
                "link" => one.get("url")?.as_str().map(str::to_string),
                "navigate" => {
                    let route = match one.get("route").and_then(Value::as_str) {
                        Some(route) => route.to_string(),
                        None => {
                            crate::site::route_of(self.context.site?, one.get("to")?.as_str()?)?.to_string()
                        }
                    };
                    Some(self.href(&route))
                }
                _ => None,
            }
        })
    }

    fn node(
        &mut self,
        node: &Value,
        props: &Map<String, Value>,
        place: &Place,
        root: Option<&str>,
    ) -> String {
        if let (Some(tables), Some(repeat)) = (self.context.tables, node.get("repeat")) {
            let Ok(data) = bound::data_checked("", "repeat", repeat, false) else { return String::new() };
            return self.repeated(node, props, place, root, &data, tables);
        }
        self.one(node, props, place, root)
    }

    /// A node drawn once for each record its table gives, each with the
    /// same classes and rules.
    fn repeated(
        &mut self,
        node: &Value,
        props: &Map<String, Value>,
        place: &Place,
        root: Option<&str>,
        data: &Data,
        tables: &'a BTreeMap<String, Vec<Map<String, Value>>>,
    ) -> String {
        let records: &'a [Map<String, Value>] =
            tables.get(&data.table).map(Vec::as_slice).unwrap_or_default();
        let (start, quiet, record) = (self.next, self.quiet, self.record);
        let mut end = start;
        let mut html = String::new();
        for (at, one) in bound::chosen(data, records).into_iter().enumerate() {
            self.next = start;
            self.quiet = quiet || at > 0;
            self.record = Some(one);
            html.push_str(&self.one(node, props, place, root));
            end = self.next;
        }
        (self.next, self.quiet, self.record) = (end, quiet, record);
        html
    }

    fn one(&mut self, node: &Value, props: &Map<String, Value>, place: &Place, root: Option<&str>) -> String {
        if !matches(&mapping(node.get("if")), props) {
            return String::new();
        }
        let kind = node.get("kind").and_then(Value::as_str).and_then(Kind::read).unwrap_or(Kind::Frame);
        if kind == Kind::Instance {
            return self.instance(node, place);
        }
        self.next += 1;
        let own = format!("n{}", self.next);
        let said = declarations(&style_for(node, props));
        let selector = if root.is_some() { format!(".{own}.{own}") } else { format!(".{own}") };
        if !said.is_empty() {
            self.push(format!("{selector} {{ {}; }}", said.join("; ")));
        }
        let at = mapping(node.get("at"));
        let list = self.library.breakpoints.clone();
        for one in breakpoints::widest_first(&list, &at) {
            let said = declarations(&mapping(at.get(&one.name)));
            if said.is_empty() {
                continue;
            }
            let rule = format!("{selector} {{ {}; }}", said.join("; "));
            match breakpoints::query(&list, &one.name) {
                Some(query) => self.push(format!("@media {query} {{ {rule} }}")),
                None => self.push(rule),
            }
        }
        let id = node.get("id").and_then(Value::as_str).unwrap_or_default();
        let mut marks =
            format!("class=\"{own}\" {}", root.map_or_else(|| mark_of(id, place), str::to_string));
        if let Some(to) = self.goes_to(node) {
            self.drawn.goes = true;
            marks.push_str(&format!(" data-go=\"{}\"", escape_attr(&to)));
            if !matches!(
                node.get("props").and_then(|props| props.get("tag")).and_then(Value::as_str),
                Some("a" | "button")
            ) {
                marks.push_str(" role=\"link\" tabindex=\"0\"");
            }
        }
        let tag = |default: &str| {
            plain(
                node.get("props")
                    .and_then(|props| props.get("tag"))
                    .unwrap_or(&Value::String(default.into())),
            )
        };
        let children: Vec<Value> =
            node.get("children").and_then(Value::as_array).cloned().unwrap_or_default();
        let inside = |drawing: &mut Self| {
            children.iter().map(|child| drawing.child(child, props, place)).collect::<Vec<_>>().join("")
        };
        match kind {
            Kind::Text => {
                let tag = tag("span");
                let href = if tag == "a" { self.attr(node, props, "href", "href") } else { String::new() };
                let text = escape_text(&self.prop_of(node, "text", props).unwrap_or_default());
                format!("<{tag} {marks}{href}>{text}</{tag}>")
            }
            Kind::Image => match self.prop_of(node, "src", props).filter(|src| !src.is_empty()) {
                Some(src) => {
                    let src = self.src(&src);
                    let alt = self.prop_of(node, "alt", props).unwrap_or_default();
                    let unsaid = alt.trim().is_empty() && self.context.is_site();
                    if unsaid && !self.quiet && !self.drawn.unsaid.iter().any(|one| one == id) {
                        self.drawn.unsaid.push(id.to_string());
                    }
                    let alt = if unsaid { " alt=\"\"".into() } else { self.attr(node, props, "alt", "alt") };
                    format!("<img {marks} src=\"{}\"{alt}>", escape_attr(&src))
                }
                None => {
                    format!("<div {marks} role=\"img\"{}></div>", self.attr(node, props, "alt", "aria-label"))
                }
            },
            Kind::Slot => {
                let name = plain(
                    node.get("props")
                        .and_then(|props| props.get("name"))
                        .unwrap_or(&Value::String(String::new())),
                );
                format!("<div {marks} data-slot=\"{}\">{}</div>", escape_attr(&name), inside(self))
            }
            Kind::Frame => {
                let tag = tag("div");
                let attrs = [
                    ("href", "href"),
                    ("label", "aria-label"),
                    ("placeholder", "placeholder"),
                    ("type", "type"),
                ]
                .iter()
                .map(|(name, as_)| self.attr(node, props, name, as_))
                .collect::<String>();
                if tag == "input" {
                    return format!("<input {marks}{attrs}>");
                }
                let given = self.context.held.and_then(|held| held.get(id));
                let held = match given {
                    Some(given) => given.clone(),
                    None if tag == "textarea" => String::new(),
                    None => inside(self),
                };
                format!("<{tag} {marks}{attrs}>{held}</{tag}>")
            }
            Kind::Form => {
                let held = inside(self);
                self.form(node, props, &marks, held)
            }
            Kind::Input | Kind::Select | Kind::Checkbox => self.field(node, kind, props, &marks),
            Kind::Submit => {
                let text = self.prop_of(node, "text", props).unwrap_or_else(|| "Send".into());
                format!("<button {marks} type=\"submit\">{}</button>", escape_text(&text))
            }
            Kind::Instance => String::new(),
        }
    }

    fn form(&mut self, node: &Value, props: &Map<String, Value>, marks: &str, inside: String) -> String {
        let own = |key: &str| {
            node.get("props").and_then(|props| props.get(key)).and_then(Value::as_str).map(str::to_string)
        };
        let name = own("name").unwrap_or_default();
        let mut fields = Vec::new();
        forms::fields_in(node, &mut fields);
        self.drawn.forms.push(Form { name: name.clone(), url: own("url"), table: own("table"), fields });
        let sending = match self.context.sending {
            Sending::Design => String::new(),
            Sending::Published => match own("url") {
                Some(url) => format!(" method=\"post\" action=\"{}\"", escape_attr(&url)),
                None => " method=\"post\"".into(),
            },
            Sending::Live { screen, back } => format!(
                " method=\"post\" action=\"{}_forms/{}/{}?back={}\"",
                self.context.prefix,
                escape_attr(&kernel::addressed::written(screen)),
                escape_attr(&kernel::addressed::written(&name)),
                escape_attr(&kernel::addressed::written(back))
            ),
        };
        let sent = match self.context.sent == Some(name.as_str()) {
            true => {
                let said = self.prop_of(node, "sent", props).unwrap_or_else(|| forms::SENT.into());
                format!("<p role=\"status\" data-sent>{}</p>", escape_text(&said))
            }
            false => String::new(),
        };
        format!("<form {marks} data-form=\"{}\"{sending}>{sent}{inside}</form>", escape_attr(&name))
    }

    fn field(&mut self, node: &Value, kind: Kind, props: &Map<String, Value>, marks: &str) -> String {
        let said = |key: &str| node.get("props").and_then(|props| props.get(key));
        let name = said("name").map(plain).unwrap_or_default();
        let label = self
            .prop_of(node, "label", props)
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| name.clone());
        let label = format!("<span data-label>{}</span>", escape_text(&label));
        let flag = |key: &str, as_: &str| {
            if said(key) == Some(&Value::Bool(true)) { format!(" {as_}") } else { String::new() }
        };
        let length = |key: &str, as_: &str| {
            said(key).and_then(Value::as_u64).map(|n| format!(" {as_}=\"{n}\"")).unwrap_or_default()
        };
        let named = format!(" name=\"{}\"", escape_attr(&name));
        let placeholder = self.attr(node, props, "placeholder", "placeholder");
        let says = "<small data-says aria-live=\"polite\"></small>";
        let control = match kind {
            Kind::Select => {
                let first = match self.prop_of(node, "placeholder", props) {
                    Some(words) => format!("<option value=\"\">{}</option>", escape_text(&words)),
                    None => String::new(),
                };
                let options: String = said("options")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .map(|one| format!("<option>{}</option>", escape_text(&plain(one))))
                    .collect();
                format!("{label}<select{named}{}>{first}{options}</select>", flag("required", "required"))
            }
            Kind::Checkbox => {
                format!(
                    "<input type=\"checkbox\"{named} value=\"on\"{}>{label}",
                    flag("required", "required")
                )
            }
            _ => {
                let kind = said("type").map(plain).unwrap_or_else(|| "text".into());
                let rules = format!(
                    "{}{}{}",
                    flag("required", "required"),
                    length("minLength", "minlength"),
                    length("maxLength", "maxlength")
                );
                if kind == "textarea" {
                    format!("{label}<textarea{named}{placeholder}{rules}></textarea>")
                } else {
                    let pattern = said("pattern")
                        .map(|one| format!(" pattern=\"{}\"", escape_attr(&plain(one))))
                        .unwrap_or_default();
                    format!(
                        "{label}<input{named} type=\"{}\"{placeholder}{rules}{pattern}>",
                        escape_attr(&kind)
                    )
                }
            }
        };
        format!("<label {marks} data-field=\"{}\">{control}{says}</label>", escape_attr(&name))
    }

    /// A child of a node: one given to an instance's slot is drawn where its instance is, as the node it was.
    fn child(&mut self, child: &Value, props: &Map<String, Value>, place: &Place) -> String {
        match child.get(GIVEN).and_then(Value::as_u64) {
            Some(at) => {
                let given = self.places.get(at as usize).cloned().unwrap_or_default();
                self.node(child, &Map::new(), &given, None)
            }
            None => self.node(child, props, place, None),
        }
    }

    fn instance(&mut self, node: &Value, place: &Place) -> String {
        let name = plain(
            node.get("props")
                .and_then(|props| props.get("component"))
                .unwrap_or(&Value::String(String::new())),
        );
        let id = node.get("id").and_then(Value::as_str).unwrap_or_default();
        let mut marks = mark_of(id, place);
        if place.owner.is_none() {
            marks.push_str(&format!(" data-instance=\"{}\"", escape_attr(id)));
        }
        let known = self.library.components.contains_key(&name);
        if !known || self.within.contains(&name) || self.within.len() >= crate::instance::DEEPEST {
            let why = if known {
                format!("{name} is drawn inside itself.")
            } else {
                format!("There is no component called {name}.")
            };
            self.next += 1;
            return format!(
                "<div class=\"n{}\" {marks} data-missing=\"{}\" style=\"border: 1px dashed currentColor; padding: 4px; font: 12px system-ui\">{}</div>",
                self.next,
                escape_attr(&name),
                escape_text(&why)
            );
        }
        // What is given to its slots is drawn as the nodes it was, where this instance is.
        self.places.push(place.clone());
        let at = self.places.len() - 1;
        let mut given = node.clone();
        if let Some(children) = given.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut().filter_map(Value::as_object_mut) {
                child.insert(GIVEN.into(), Value::from(at));
            }
        }
        let Some(top) = crate::instance::resolve(&given, &self.library.components).root else {
            return String::new();
        };
        let inner = match &place.owner {
            None => Place { owner: Some(id.to_string()), prefix: String::new() },
            Some(owner) => Place { owner: Some(owner.clone()), prefix: format!("{}{id}/", place.prefix) },
        };
        self.within.push(name.clone());
        let html = if top.get("kind").and_then(Value::as_str) == Some("instance") {
            let drawn = self.node(&top, &Map::new(), &inner, None);
            match drawn.find(' ').filter(|_| drawn.starts_with('<')) {
                Some(space) => format!("{} {marks} {}", &drawn[..space], &drawn[space + 1..]),
                None => drawn,
            }
        } else {
            let root = format!("{marks} data-component=\"{}\"", escape_attr(&name));
            self.node(&top, &Map::new(), &inner, Some(&root))
        };
        self.within.pop();
        html
    }
}

/// Where a link to `to` leads from a site's page: a route of the site from
/// where the page is (`../pricing/`), anything else as it is.
pub fn link(context: &Context, to: &str) -> String {
    if !context.is_site() || !to.starts_with('/') || to.starts_with("//") {
        return to.to_string();
    }
    let rest = to.trim_start_matches('/');
    let prefix = context.prefix;
    if rest.is_empty() {
        return if prefix.is_empty() { "./".into() } else { prefix.to_string() };
    }
    let last = rest.rsplit('/').next().unwrap_or_default();
    let folder = !last.contains(['.', '?', '#']);
    format!("{prefix}{rest}{}", if folder { "/" } else { "" })
}

/// `root` drawn where its component's props are `props`, for `context`.
pub fn draw(root: &Value, props: &Map<String, Value>, library: &Library, context: Context) -> Drawn {
    let mut drawing = Drawing {
        library,
        context,
        rules: Vec::new(),
        next: context.first,
        within: Vec::new(),
        places: Vec::new(),
        quiet: false,
        record: context.record,
        drawn: Drawn::default(),
    };
    let html = drawing.node(root, props, &Place::default(), None);
    let mut drawn = drawing.drawn;
    drawn.html = html;
    drawn.css = drawing.rules.join("\n");
    drawn.next = drawing.next;
    drawn
}
