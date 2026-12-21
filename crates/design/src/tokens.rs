//! A project's design tokens (`design/tokens.json`), in the form of the
//! W3C design-tokens group: groups of tokens, each token a `$value` with
//! its `$type` (said by itself or by a group it is in), a `$description`,
//! and its value in other modes than the first in `$extensions.modes`
//! (`{ "dark": "#0b0b0f" }`). A value may be a reference to another token
//! (`{color.accent}`), of the same type.
//!
//! [`checked`] reads the tokens and refuses them with one sentence that
//! names the token and says why: every reference names a token, none
//! comes back to itself, and every value fits its type. The order things
//! are looked at is fixed (names in the order of their letters), so the
//! sentence is the same each time, and the same as the client's
//! (the classic client's `src/designtokens.ts`), case for case (`crates/design/tests/cases/designcases.json`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::values::{self, Type};

/// The most tokens one file holds.
pub const MOST_TOKENS: usize = 4000;
/// How many groups deep a token may be.
pub const DEEPEST: usize = 8;

/// One token, its type found and its value as it is written.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    /// Its names from the top, joined by `.` (`color.accent`).
    pub path: String,
    pub kind: Type,
    /// Its value in the first mode, as it is written.
    pub value: Value,
    /// Its value in each other mode it says, by the mode's name.
    pub modes: BTreeMap<String, Value>,
    pub description: Option<String>,
}

/// Every token of a file, by its path, and every group's path.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tokens {
    pub tokens: BTreeMap<String, Token>,
    pub groups: BTreeSet<String>,
}

impl Tokens {
    /// The type of the token `path`, where there is one.
    pub fn kind_of(&self, path: &str) -> Option<Type> {
        self.tokens.get(path).map(|token| token.kind)
    }

    /// Why `path`, referred to by `by`, is not a token: none where it is one.
    pub fn missing(&self, by: &str, path: &str) -> Option<String> {
        (!self.tokens.contains_key(path)).then(|| missing(&self.groups, by, path))
    }
}

/// What the top of the file may say.
const SAID_AT_TOP: &[&str] = &["$description", "$extensions", "$schema"];

/// A token as it was found, before its type is known for sure.
struct Found {
    path: String,
    kind: Option<Type>,
    value: Value,
    modes: BTreeMap<String, Value>,
    description: Option<String>,
}

/// `map`'s keys in the order of their letters.
fn keys(map: &Map<String, Value>) -> Vec<&String> {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    keys
}

fn joined(path: &str, name: &str) -> String {
    if path.is_empty() { name.to_string() } else { format!("{path}.{name}") }
}

/// The tokens `text` holds, or why they cannot be read.
pub fn read(text: &str) -> Result<Tokens, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|err| format!("The tokens are not JSON: {err}."))?;
    checked(&value)
}

/// The tokens `value` holds, every one checked, or the first reason it
/// cannot be, in a sentence.
pub fn checked(value: &Value) -> Result<Tokens, String> {
    let Value::Object(top) = value else {
        return Err("The tokens are a mapping of groups and tokens, and this is not one.".to_string());
    };
    let (mut found, mut groups) = (Vec::new(), BTreeSet::new());
    // The top is a group too: a type it says is every token's that says none.
    let mut kind = None;
    for key in keys(top) {
        if key == "$type" {
            let word = top[key.as_str()].as_str().unwrap_or_default();
            kind = Some(Type::read(word).ok_or_else(|| {
                format!(
                    "The top of the tokens says `$type` `{}`, which is no type here: a type is {}.",
                    values::shown(&top[key.as_str()]),
                    listed(values::TYPES, "or")
                )
            })?);
        } else if key.starts_with('$') {
            if !SAID_AT_TOP.contains(&key.as_str()) {
                return Err(format!(
                    "The top of the tokens says `{key}`, which it may not: it may say `$type`, `$description` and \
                     `$extensions`."
                ));
            }
        } else {
            walk(&top[key.as_str()], key, kind, 1, &mut found, &mut groups)?;
        }
    }
    if found.len() > MOST_TOKENS {
        return Err(format!("There are more than {MOST_TOKENS} tokens: keep a library to fewer."));
    }
    // A token's name in CSS is its path with `-` for `.`: two that come to one would be one.
    let mut css: BTreeMap<String, &str> = BTreeMap::new();
    for token in &found {
        let name = token.path.replace('.', "-");
        if let Some(was) = css.insert(name.clone(), &token.path) {
            return Err(format!(
                "`{was}` and `{}` would be one name in CSS, `--{name}`: call one of them something else.",
                token.path
            ));
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    let paths: BTreeSet<&str> = found.iter().map(|token| token.path.as_str()).collect();
    let refers = |token: &Found| -> Vec<String> {
        let mut all = Vec::new();
        refs(&token.value, &mut all);
        for value in token.modes.values() {
            refs(value, &mut all);
        }
        all
    };
    for token in &found {
        for to in refers(token) {
            if !paths.contains(to.as_str()) {
                return Err(missing(&groups, &format!("`{}`", token.path), &to));
            }
        }
    }
    let edges: BTreeMap<&str, Vec<String>> =
        found.iter().map(|token| (token.path.as_str(), refers(token))).collect();
    if let Some(cycle) = first_cycle(&edges) {
        let shown: Vec<String> = cycle.iter().map(|path| format!("`{path}`")).collect();
        return Err(format!(
            "`{}` comes back to itself: {}. A token cannot stand for itself.",
            cycle[0],
            shown.join(" → ")
        ));
    }
    // A token that says no type is of the type of the token it refers to.
    let by_path: BTreeMap<&str, &Found> = found.iter().map(|token| (token.path.as_str(), token)).collect();
    let mut tokens = Tokens { tokens: BTreeMap::new(), groups };
    for token in &found {
        let mut at = token;
        let kind = loop {
            if let Some(kind) = at.kind {
                break kind;
            }
            match at.value.as_str().and_then(values::reference) {
                Some(to) => at = by_path[to],
                None => {
                    return Err(format!(
                        "`{}` says no `$type`, and no group it is in says one: say what kind of value it is.",
                        token.path
                    ));
                }
            }
        };
        tokens.tokens.insert(
            token.path.clone(),
            Token {
                path: token.path.clone(),
                kind,
                value: token.value.clone(),
                modes: token.modes.clone(),
                description: token.description.clone(),
            },
        );
    }
    for token in tokens.tokens.values() {
        let what = format!("`{}`", token.path);
        fits(&tokens, &what, token.kind, &token.value)?;
        for (mode, value) in &token.modes {
            fits(&tokens, &format!("`{}` in `{mode}`", token.path), token.kind, value)?;
        }
    }
    Ok(tokens)
}

/// What is said of `by`, which refers to `to`, which is no token.
fn missing(groups: &BTreeSet<String>, by: &str, to: &str) -> String {
    match groups.contains(to) {
        true => format!("{by} refers to `{to}`, which is a group, not a token."),
        false => format!("{by} refers to `{to}`, which is no token."),
    }
}

/// Every reference in `value`, wherever it is in it, in order.
fn refs(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(text) => into.extend(values::reference(text).map(str::to_string)),
        Value::Array(list) => list.iter().for_each(|one| refs(one, into)),
        Value::Object(map) => keys(map).into_iter().for_each(|key| refs(&map[key.as_str()], into)),
        _ => {}
    }
}

/// The first cycle of references, looked for from each token in order
/// and along each reference in order: the tokens on it, the first again
/// at the end.
fn first_cycle(edges: &BTreeMap<&str, Vec<String>>) -> Option<Vec<String>> {
    fn visit(
        at: &str,
        edges: &BTreeMap<&str, Vec<String>>,
        done: &mut BTreeSet<String>,
        stack: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        if let Some(from) = stack.iter().position(|one| one == at) {
            let mut cycle = stack[from..].to_vec();
            cycle.push(at.to_string());
            return Some(cycle);
        }
        if done.contains(at) {
            return None;
        }
        stack.push(at.to_string());
        for to in edges.get(at).into_iter().flatten() {
            if let Some(cycle) = visit(to, edges, done, stack) {
                return Some(cycle);
            }
        }
        stack.pop();
        done.insert(at.to_string());
        None
    }
    let mut done = BTreeSet::new();
    edges.keys().find_map(|start| visit(start, edges, &mut done, &mut Vec::new()))
}

/// One group or token at `path`, and everything in it.
fn walk(
    value: &Value,
    path: &str,
    inherited: Option<Type>,
    depth: usize,
    found: &mut Vec<Found>,
    groups: &mut BTreeSet<String>,
) -> Result<(), String> {
    let name = path.rsplit('.').next().unwrap_or(path);
    if !values::is_name(name) {
        return Err(format!(
            "`{path}` is no token's or group's name: a name is letters, digits, `-` and `_`, {} at most.",
            values::LONGEST_NAME
        ));
    }
    let Value::Object(map) = value else {
        return Err(format!(
            "`{path}` is {}, and a group holds groups and tokens, each a mapping.",
            values::kind_of(value)
        ));
    };
    if depth > DEEPEST {
        return Err(format!("`{path}` is more than {DEEPEST} groups deep."));
    }
    let is_token = map.contains_key("$value");
    let mut kind = inherited;
    let mut modes = BTreeMap::new();
    let mut description = None;
    for key in keys(map) {
        let said = &map[key.as_str()];
        match key.as_str() {
            "$type" => {
                let word =
                    said.as_str().ok_or_else(|| format!("`{path}` says a `$type` that is not a word."))?;
                kind = Some(Type::read(word).ok_or_else(|| {
                    format!(
                        "`{path}` says `$type` `{word}`, which is no type here: a type is {}.",
                        listed(values::TYPES, "or")
                    )
                })?);
            }
            "$description" => {
                description = Some(
                    said.as_str()
                        .ok_or_else(|| format!("`{path}` says a `$description` that is not text."))?,
                );
            }
            "$extensions" => modes = modes_of(path, said)?,
            "$value" | "$deprecated" => {}
            other if other.starts_with('$') => {
                return Err(format!(
                    "`{path}` says `{other}`, which no token or group says: a token says `$value`, and either may say \
                     `$type`, `$description` and `$extensions`."
                ));
            }
            child if is_token => {
                return Err(format!(
                    "`{path}` is a token, with `$value`, and holds `{child}` too: a token holds no tokens."
                ));
            }
            child => walk(said, &joined(path, child), kind, depth + 1, found, groups)?,
        }
    }
    match is_token {
        true => found.push(Found {
            path: path.to_string(),
            kind,
            value: map["$value"].clone(),
            modes,
            description: description.map(str::to_string),
        }),
        false => {
            groups.insert(path.to_string());
        }
    }
    Ok(())
}

/// What `$extensions` says of a token's other modes.
fn modes_of(path: &str, extensions: &Value) -> Result<BTreeMap<String, Value>, String> {
    let Value::Object(extensions) = extensions else {
        return Err(format!("`{path}` says `$extensions` that is not a mapping."));
    };
    let Some(modes) = extensions.get("modes") else { return Ok(BTreeMap::new()) };
    let Value::Object(modes) = modes else {
        return Err(format!("`{path}` says `modes` that is not a mapping of each mode to its value."));
    };
    let mut kept = BTreeMap::new();
    for mode in keys(modes) {
        let word = !mode.is_empty()
            && mode.len() <= 32
            && mode.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !word {
            return Err(format!(
                "`{path}` has a mode called `{mode}`: a mode is called by a word of small letters, digits and `-`."
            ));
        }
        kept.insert(mode.clone(), modes[mode.as_str()].clone());
    }
    Ok(kept)
}

/// `words` in backticks, joined as a sentence does, the last by `last`.
pub fn listed(words: &[&str], last: &str) -> String {
    let quoted: Vec<String> = words.iter().map(|word| format!("`{word}`")).collect();
    match quoted.split_last() {
        Some((end, [])) => end.clone(),
        Some((end, rest)) => format!("{} {last} {end}", rest.join(", ")),
        None => String::new(),
    }
}

/// What a value of `kind` is told to be where it is not one.
fn wanted(kind: Type) -> &'static str {
    match kind {
        Type::Color => {
            "is a colour, and {} is not one: write `#rrggbb`, `#rrggbbaa`, or `rgb(…)`, `hsl(…)` or `oklch(…)`."
        }
        Type::Dimension => {
            "is a dimension, and {} is not one: write a number with `px`, `rem`, `em` or `%`, like `16px`."
        }
        Type::FontFamily => {
            "is a font family, and {} is not one: write its name, or a list of names to fall back on."
        }
        Type::FontWeight => {
            "is a font weight, and {} is not one: write a number from 1 to 1000, or `normal`, `bold` and the like."
        }
        Type::Number => "is a number, and {} is not one.",
        Type::Duration => "is a duration, and {} is not one: write a number with `ms` or `s`.",
        Type::CubicBezier => {
            "is a cubic Bézier, and {} is not one: write its four numbers, `[x1, y1, x2, y2]`, each `x` from 0 to 1."
        }
        Type::Shadow => {
            "is a shadow, and a shadow is a mapping of `color`, `offsetX`, `offsetY`, `blur` and `spread`, or a list of them."
        }
        Type::Typography => {
            "is a typography, and a typography is a mapping of `fontFamily`, `fontSize`, `fontWeight`, `lineHeight` and \
             `letterSpacing`."
        }
    }
}

fn refused(what: &str, kind: Type, value: &Value) -> String {
    let shown = format!("`{}`", values::shown(value));
    format!("{what} {}", wanted(kind).replace("{}", &shown))
}

/// The fields of a composite type: each its name, its type, and whether
/// it must be said. A line height is a number or a dimension, said here
/// as a number and allowed either.
const SHADOW: &[(&str, Type, bool)] = &[
    ("color", Type::Color, true),
    ("offsetX", Type::Dimension, true),
    ("offsetY", Type::Dimension, true),
    ("blur", Type::Dimension, true),
    ("spread", Type::Dimension, false),
];
const TYPOGRAPHY: &[(&str, Type, bool)] = &[
    ("fontFamily", Type::FontFamily, true),
    ("fontSize", Type::Dimension, true),
    ("fontWeight", Type::FontWeight, false),
    ("lineHeight", Type::Number, false),
    ("letterSpacing", Type::Dimension, false),
];

/// Whether `value` fits `kind`, as `what` is written: a reference to a
/// token of that type, or a value of it.
fn fits(tokens: &Tokens, what: &str, kind: Type, value: &Value) -> Result<(), String> {
    if let Some(to) = value.as_str().and_then(values::reference) {
        let is = tokens.kind_of(to).expect("every reference was found to name a token");
        if is != kind && !(kind == Type::Number && is == Type::Dimension && what.ends_with("`lineHeight`")) {
            return Err(format!(
                "{what} refers to `{to}`, which is a `{}`, where a `{}` is wanted.",
                is.word(),
                kind.word()
            ));
        }
        return Ok(());
    }
    let fine = match kind {
        Type::Color => value.as_str().is_some_and(values::is_colour),
        Type::Dimension => values::is_dimension(value),
        Type::FontFamily => values::is_font_family(value),
        Type::FontWeight => values::is_font_weight(value),
        Type::Number => value.is_number(),
        Type::Duration => values::is_duration(value),
        Type::CubicBezier => values::is_cubic_bezier(value),
        Type::Shadow => match value {
            Value::Array(list) if !list.is_empty() => {
                for one in list {
                    composite(tokens, what, kind, one, SHADOW)?;
                }
                true
            }
            Value::Object(_) => return composite(tokens, what, kind, value, SHADOW),
            _ => false,
        },
        Type::Typography => match value {
            Value::Object(_) => return composite(tokens, what, kind, value, TYPOGRAPHY),
            _ => false,
        },
    };
    if fine { Ok(()) } else { Err(refused(what, kind, value)) }
}

fn composite(
    tokens: &Tokens,
    what: &str,
    kind: Type,
    value: &Value,
    fields: &[(&str, Type, bool)],
) -> Result<(), String> {
    let Value::Object(map) = value else { return Err(refused(what, kind, value)) };
    for key in keys(map) {
        if !fields.iter().any(|(name, ..)| name == key) && !(kind == Type::Shadow && key == "inset") {
            return Err(format!("{what} says `{key}`, which a {} does not say.", kind.word()));
        }
    }
    for (name, field, needed) in fields {
        match map.get(*name) {
            None if *needed => return Err(format!("{what} is a {} without `{name}`.", kind.word())),
            None => {}
            Some(said) => {
                let inner = format!("{what}'s `{name}`");
                let line_height = *name == "lineHeight" && values::is_dimension(said);
                if !line_height {
                    fits(tokens, &inner, *field, said).map_err(|why| match (*name, said.as_str()) {
                        ("lineHeight", text) if text.and_then(values::reference).is_none() => format!(
                            "{inner} is a line height, and `{}` is not one: write a number, like `1.5`, or a dimension.",
                            values::shown(said)
                        ),
                        _ => why,
                    })?;
                }
            }
        }
    }
    Ok(())
}
