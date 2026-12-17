//! A page's blocks styled from its design library (card 1221, spec 1246 q5
//! and q10): the keys at the top of a section, of columns and of cards, each
//! a token of the library with an override at each of its widths, read as
//! the client reads them (the classic client's `src/blockstyles.ts`), case for case
//! (`crates/kernel/tests/cases/blockstylecases.json`): first as written, then against the
//! library where there is one. A key that does not read is kept as written
//! and said in a sentence (`mw page blocks`, a site's publish), and drawn as
//! if it were not there.
//!
//! [`sheet`] is what a site lays them out by at each of the library's
//! breakpoints, the same text the client writes for a page in the factory.

/// The keys a block's style is said in, in the order the Design panel shows them.
pub const KEYS: &[&str] = &["background", "spacing", "align", "width", "columns", "text", "scheme"];
/// How a block's words are aligned.
pub const ALIGNS: &[&str] = &["start", "centre", "end"];
/// The width that is no token: what the block is in, whole.
pub const FULL: &str = "full";
/// The colours a scheme says, the first two of which it must.
pub const SCHEME_COLOURS: &[&str] =
    &["background", "text", "muted", "accent", "on-accent", "border", "raised"];

/// A key of a block as it is written, and what is wrong with it where something is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleKey {
    pub key: String,
    pub value: String,
    pub wrong: Option<String>,
}

impl StyleKey {
    /// As the API says it, and the cases the client reads: `{ "key", "value", "wrong" }`, `wrong` only where it is.
    pub fn as_value(&self) -> serde_json::Value {
        let mut said = serde_json::json!({ "key": self.key, "value": self.value });
        if let Some(wrong) = &self.wrong {
            said["wrong"] = serde_json::json!(wrong);
        }
        said
    }
}

/// What a block knows of its project's design library: each token's type by its path, and its widths, narrowest first.
pub struct Library<'a> {
    pub kind_of: &'a dyn Fn(&str) -> Option<String>,
    pub breakpoints: &'a [String],
}

/// Whether `id` is a name as a width is: letters, digits, `-` and `_`, beginning with a letter or digit.
fn is_name(said: &str) -> bool {
    said.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && said.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// A key as written, read: which it is, and the width it is said at (none: every width).
pub fn key_of(key: &str) -> Option<(&'static str, Option<&str>)> {
    if let Some(name) = KEYS.iter().find(|one| **one == key) {
        return Some((name, None));
    }
    let rest = key.strip_prefix("at.")?;
    let (at, name) = rest.split_once('.')?;
    let name = KEYS.iter().find(|one| **one == name)?;
    is_name(at).then_some((name, Some(at)))
}

/// Whether a line's key belongs to a block's head: one of the keys, or anything said at a width.
pub fn is_style_key(key: &str) -> bool {
    KEYS.contains(&key) || key.starts_with("at.")
}

/// What each key wants, as a sentence says it, and an example of it.
fn wants(name: &str) -> (&'static str, &'static str) {
    match name {
        "background" => ("a colour of the design library", "color.surface-raised"),
        "spacing" => ("a space of the design library", "space.5"),
        "align" => ("start, centre or end", "centre"),
        "width" => ("a width of the design library, or full", "width.reading"),
        "columns" => ("how many to a row", "2"),
        "text" => ("a text size of the design library", "text.large"),
        _ => ("a colour scheme of the design library", "scheme.dark"),
    }
}

/// A token's name: letters, digits, `.`, `-` and `_`.
fn is_token(said: &str) -> bool {
    said.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && said.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// What is wrong with a key of a block in `lang` as it is written, where something is.
pub fn written_wrong(lang: &str, key: &str, value: &str) -> Option<String> {
    let Some((name, _)) = key_of(key) else {
        return Some(format!(
            "{key} is no key: a block says {} and scheme, each at a width as at.phone.columns.",
            KEYS[..KEYS.len() - 1].join(", ")
        ));
    };
    if lang == "section" && name == "columns" {
        return Some(format!("A section says no {name}: columns and cards say how many to a row."));
    }
    let (wanted, example) = wants(name);
    if value.is_empty() {
        return Some(format!("{key} says nothing: say {wanted}, as {key}: {example}."));
    }
    match name {
        "align" => {
            (!ALIGNS.contains(&value)).then(|| format!("{value} is no alignment: say start, centre or end."))
        }
        "columns" => {
            let most = if lang == "cards" { 6 } else { 3 };
            let fine = value.len() == 1 && value.parse::<u32>().is_ok_and(|n| (1..=most).contains(&n));
            (!fine).then(|| format!("{value} is no number to a row: say 1 to {most}."))
        }
        "width" if value == FULL => None,
        _ => (!is_token(value)).then(|| format!("{value} is no token: say {wanted}, as {key}: {example}.")),
    }
}

/// `words` joined as a sentence does, the last by `last`.
fn listed(words: &[String], last: &str) -> String {
    match words.split_last() {
        Some((end, rest)) if !rest.is_empty() => format!("{} {last} {end}", rest.join(", ")),
        Some((end, _)) => end.clone(),
        None => String::new(),
    }
}

/// What is wrong with a key that reads as written, held to the library; none where the library has what it names.
pub fn library_wrong(key: &str, value: &str, library: &Library<'_>) -> Option<String> {
    let (name, at) = key_of(key)?;
    if let Some(at) = at
        && !library.breakpoints.iter().any(|one| one == at)
    {
        return Some(if library.breakpoints.is_empty() {
            format!(
                "{at} is no width of the design library: it has none, and a width is a token under breakpoint."
            )
        } else {
            format!(
                "{at} is no width of the design library: its widths are {}.",
                listed(library.breakpoints, "and")
            )
        });
    }
    let kind = |wanted: &[&str], called: &str| match (library.kind_of)(value) {
        None => Some(format!("{value} is no {called} of the design library.")),
        Some(is) if wanted.contains(&is.as_str()) => None,
        Some(is) => Some(format!("{value} is a {is} of the design library, not a {called}.")),
    };
    match name {
        "background" => kind(&["color"], "colour"),
        "spacing" => kind(&["dimension"], "space"),
        "width" if value == FULL => None,
        "width" => kind(&["dimension"], "width"),
        "text" => kind(&["typography", "dimension"], "text size"),
        "scheme" => {
            let colour = |of: &str| (library.kind_of)(&format!("{value}.{of}")).as_deref() == Some("color");
            (!(colour("background") && colour("text"))).then(|| {
                format!(
                    "{value} is no colour scheme of the design library: a scheme is a group of colours saying background \
                     and text, as scheme.dark."
                )
            })
        }
        _ => None,
    }
}

/// A block's keys in `lang` read: each with what is wrong with it as written, else against `library` where there is one.
pub fn read(lang: &str, pairs: &[(String, String)], library: Option<&Library<'_>>) -> Vec<StyleKey> {
    pairs
        .iter()
        .map(|(key, value)| StyleKey {
            key: key.clone(),
            value: value.clone(),
            wrong: written_wrong(lang, key, value)
                .or_else(|| library.and_then(|library| library_wrong(key, value, library))),
        })
        .collect()
}

/// The custom properties each key sets (`--laid-<prop>`).
pub fn props(name: &str) -> &'static [&'static str] {
    match name {
        "background" => &["bg"],
        "spacing" => &["space"],
        "align" => &["align", "place"],
        "width" => &["width"],
        "columns" => &["columns", "least"],
        "text" => &["text-size", "text-leading", "text-weight", "text-tracking"],
        _ => &[
            "scheme-bg",
            "scheme-text",
            "scheme-muted",
            "scheme-accent",
            "scheme-on-accent",
            "scheme-border",
            "scheme-raised",
        ],
    }
}

/// A rule of CSS on one line.
fn rule(selector: &str, pairs: &[(String, String)]) -> String {
    let said: Vec<String> = pairs.iter().map(|(name, value)| format!("{name}: {value};")).collect();
    format!("{selector} {{ {} }}", said.join(" "))
}

/// What each property is at the breakpoint `from` of `widths`: what is said there, else at each wider, else everywhere.
fn now_at(widths: &[(String, u32)], from: usize) -> Vec<(String, String)> {
    KEYS.iter()
        .flat_map(|name| props(name).iter())
        .map(|prop| {
            let mut value = format!("var(--laid-{prop})");
            for (name, _) in widths.iter().skip(from).rev() {
                value = format!("var(--laid-{prop}-{name}, {value})");
            }
            (format!("--laid-{prop}-now"), value)
        })
        .collect()
}

/// The sheet that says which of a block's keys holds at the width it is read at, for the library's breakpoints
/// (`widths`, each its name and the width it begins at, narrowest first), as a site's nodes are laid out: the widest's
/// everywhere, a narrower's below the next wider's width. What a block does not say is nothing, so that it is never the
/// block's it is in. The same text as the client's `laidSheet`.
pub fn sheet(widths: &[(String, u32)]) -> String {
    let mut lines = Vec::new();
    for name in KEYS {
        for at in std::iter::once(None).chain(widths.iter().map(|(at, _)| Some(at.as_str()))) {
            let said = at.map_or_else(|| name.to_string(), |at| format!("{at}:{name}"));
            let suffix = at.map(|at| format!("-{at}")).unwrap_or_default();
            let pairs: Vec<(String, String)> = props(name)
                .iter()
                .map(|prop| (format!("--laid-{prop}{suffix}"), "initial".to_string()))
                .collect();
            lines.push(rule(&format!(".laid:not([data-keys~=\"{said}\"])"), &pairs));
        }
    }
    lines.push(rule(".laid", &now_at(widths, widths.len().saturating_sub(1))));
    for at in (0..widths.len().saturating_sub(1)).rev() {
        let below = widths[at + 1].1.saturating_sub(1);
        lines.push(format!("@media (max-width: {below}.98px) {{ {} }}", rule(".laid", &now_at(widths, at))));
    }
    format!("{}\n", lines.join("\n"))
}
