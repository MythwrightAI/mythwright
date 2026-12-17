//! What a value of a design token may be, by its type, and what a token
//! is referred to by: plain functions of text and values, each with its
//! cases in the suite and the same rules as the client's
//! (the classic client's `src/designvalues.ts`).

use serde_json::Value;

/// The types a token may be of, as the design-tokens form writes them.
pub const TYPES: &[&str] = &[
    "color",
    "dimension",
    "fontFamily",
    "fontWeight",
    "number",
    "duration",
    "cubicBezier",
    "shadow",
    "typography",
];

/// What a token is: the kind of value it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Color,
    Dimension,
    FontFamily,
    FontWeight,
    Number,
    Duration,
    /// An easing: the four numbers of a cubic Bézier curve, `[x1, y1, x2, y2]`.
    CubicBezier,
    Shadow,
    Typography,
}

impl Type {
    /// The type as the form writes it (`fontFamily`).
    pub fn word(self) -> &'static str {
        match self {
            Type::Color => "color",
            Type::Dimension => "dimension",
            Type::FontFamily => "fontFamily",
            Type::FontWeight => "fontWeight",
            Type::Number => "number",
            Type::Duration => "duration",
            Type::CubicBezier => "cubicBezier",
            Type::Shadow => "shadow",
            Type::Typography => "typography",
        }
    }

    /// The type a word of the form is, where it is one.
    pub fn read(word: &str) -> Option<Type> {
        Some(match word {
            "color" => Type::Color,
            "dimension" => Type::Dimension,
            "fontFamily" => Type::FontFamily,
            "fontWeight" => Type::FontWeight,
            "number" => Type::Number,
            "duration" => Type::Duration,
            "cubicBezier" => Type::CubicBezier,
            "shadow" => Type::Shadow,
            "typography" => Type::Typography,
            _ => return None,
        })
    }
}

/// The most letters a token's, a group's or a node's name has.
pub const LONGEST_NAME: usize = 64;

/// Whether `name` can name a token, a group, a node or a prop: letters,
/// digits, `-` and `_`, which a name in CSS can be written with as it is.
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_NAME
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Whether `path` is names joined by `.`: what a reference names.
pub fn is_path(path: &str) -> bool {
    !path.is_empty() && path.split('.').all(is_name)
}

/// What `text` refers to where it is one reference and nothing else
/// (`{color.accent}` is `color.accent`).
pub fn reference(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('{')?.strip_suffix('}')?;
    is_path(inner).then_some(inner)
}

/// A value as a sentence shows it: text as it is, anything else as JSON.
pub fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// What a value is, in a word or two, for a sentence that says it is not
/// what was wanted.
pub fn kind_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "nothing",
        Value::Bool(_) => "true or false",
        Value::Number(_) => "a number",
        Value::String(_) => "text",
        Value::Array(_) => "a list",
        Value::Object(_) => "a mapping",
    }
}

/// The letters no literal value may hold, so that what is written in
/// CSS stays one value of one declaration.
pub const FORBIDDEN: &[char] = &[';', '{', '}', '<', '>', '\\', '\n', '\r'];

const COLOUR_FUNCTIONS: &[&str] = &["rgb", "rgba", "hsl", "hsla", "hwb", "lab", "lch", "oklab", "oklch"];

/// Whether `text` is a colour: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, a
/// colour function (`rgb(…)`, `hsl(…)`, `oklch(…)` and the like) or
/// `transparent`.
pub fn is_colour(text: &str) -> bool {
    if let Some(hex) = text.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    if text == "transparent" {
        return true;
    }
    let Some((name, rest)) = text.split_once('(') else { return false };
    let Some(inside) = rest.strip_suffix(')') else { return false };
    COLOUR_FUNCTIONS.contains(&name)
        && !inside.trim().is_empty()
        && inside.bytes().all(|b| b.is_ascii_alphanumeric() || b" .,%/+-".contains(&b))
}

/// The units a dimension may be written in.
pub const DIMENSION_UNITS: &[&str] = &["px", "rem", "em", "%", "vw", "vh", "ch"];

/// Whether `text` is a number written plainly (`-1.5`).
fn is_number(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
    !whole.is_empty()
        && !part.is_empty()
        && whole.bytes().all(|b| b.is_ascii_digit())
        && part.bytes().all(|b| b.is_ascii_digit())
}

/// Whether `text` is a number followed by one of `units`.
fn is_measure(text: &str, units: &[&str]) -> bool {
    units.iter().any(|unit| text.strip_suffix(unit).is_some_and(is_number))
}

/// Whether `value` is a measure in `units`: written as text (`16px`), or
/// as the form's mapping of a number and its unit.
fn measure(value: &Value, units: &[&str]) -> bool {
    match value {
        Value::String(text) => is_measure(text, units),
        Value::Object(map) => {
            map.len() == 2
                && map.get("value").is_some_and(Value::is_number)
                && map.get("unit").and_then(Value::as_str).is_some_and(|unit| units.contains(&unit))
        }
        _ => false,
    }
}

/// Whether `value` is a dimension: `16px`, `1.5rem`, `50%`, `0`, or
/// `{ "value": 16, "unit": "px" }`.
pub fn is_dimension(value: &Value) -> bool {
    value.as_str() == Some("0") || measure(value, DIMENSION_UNITS)
}

/// Whether `value` is a duration: `200ms`, `0.2s`, or the form's mapping.
pub fn is_duration(value: &Value) -> bool {
    measure(value, &["ms", "s"])
}

/// Whether `value` is a cubic Bézier curve as the form writes one: four
/// numbers, `[x1, y1, x2, y2]`, the two `x` from 0 to 1 (so that time only
/// goes forward), the two `y` anything.
pub fn is_cubic_bezier(value: &Value) -> bool {
    let Some(list) = value.as_array() else { return false };
    let numbers: Vec<f64> = list.iter().filter_map(Value::as_f64).collect();
    numbers.len() == 4
        && list.len() == 4
        && (0.0..=1.0).contains(&numbers[0])
        && (0.0..=1.0).contains(&numbers[2])
}

/// Whether `text` can be the name of a font as CSS writes it.
fn is_font(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains(FORBIDDEN) && !text.contains('"')
}

/// Whether `value` is a font family: a name, or a list of names to fall
/// back on.
pub fn is_font_family(value: &Value) -> bool {
    match value {
        Value::String(text) => is_font(text),
        Value::Array(list) => !list.is_empty() && list.iter().all(|one| one.as_str().is_some_and(is_font)),
        _ => false,
    }
}

/// The names of a font weight the form allows, each with its number.
pub const WEIGHTS: &[(&str, u32)] = &[
    ("thin", 100),
    ("hairline", 100),
    ("extra-light", 200),
    ("ultra-light", 200),
    ("light", 300),
    ("normal", 400),
    ("regular", 400),
    ("book", 400),
    ("medium", 500),
    ("semi-bold", 600),
    ("demi-bold", 600),
    ("bold", 700),
    ("extra-bold", 800),
    ("ultra-bold", 800),
    ("black", 900),
    ("heavy", 900),
    ("extra-black", 950),
    ("ultra-black", 950),
];

/// Whether `value` is a font weight: a number from 1 to 1000, or one of
/// [`WEIGHTS`].
pub fn is_font_weight(value: &Value) -> bool {
    match value {
        Value::Number(number) => number.as_f64().is_some_and(|n| (1.0..=1000.0).contains(&n)),
        Value::String(text) => WEIGHTS.iter().any(|(name, _)| name == text),
        _ => false,
    }
}

/// Every reference written in `text`, in order, where `text` is literal
/// parts and references (`{space.2} {space.4}`); nothing where it is not.
pub fn references_in(text: &str) -> Option<Vec<&str>> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}')?;
        let inner = &rest[open + 1..open + close];
        if !is_path(inner) || rest[..open].contains(FORBIDDEN) {
            return None;
        }
        found.push(inner);
        rest = &rest[open + close + 1..];
    }
    (!rest.contains(FORBIDDEN)).then_some(found)
}
