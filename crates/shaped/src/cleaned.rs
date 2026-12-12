//! An SVG and a sheet as the daemon puts them in the client's own page
//! (`booted`): read, and written again from what was read, with only what
//! draws and moves by itself let through. Nothing in the page's policy stops
//! a script written into the page itself, so nothing that could run one is
//! kept: no element but those of a list that draw, group, paint, filter or
//! animate; no attribute but those of a list that say how, never one that
//! begins `on`; a link only to a place in the same picture (`#x`), or, on
//! an `<image>`, to a picture; an animation of a link or a handler taken out
//! whole. What it names by `url()` is made what `reach` says, in the sheet,
//! in a `style` and in every attribute alike. Written again, every name
//! is one of the list and every value and text is escaped, so what the
//! browser reads is what was let through and nothing more.
//!
//! Plain functions with their cases in the crate's suite (`cleaned.rs`).

use crate::sheet::Reached;

/// How deep a picture's elements may be.
const DEEPEST: usize = 64;
/// How many elements a picture may have.
const MOST_ELEMENTS: usize = 20_000;

/// The elements that are let through: shapes, groups, paint, filters and
/// animation. Anything else (`script`, `foreignObject`, `a`, `iframe`) is
/// left out with all it holds.
const ELEMENTS: &[&str] = &[
    "svg",
    "g",
    "defs",
    "symbol",
    "use",
    "title",
    "desc",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "text",
    "tspan",
    "textPath",
    "linearGradient",
    "radialGradient",
    "stop",
    "pattern",
    "clipPath",
    "mask",
    "marker",
    "filter",
    "feBlend",
    "feColorMatrix",
    "feComponentTransfer",
    "feComposite",
    "feConvolveMatrix",
    "feDiffuseLighting",
    "feDisplacementMap",
    "feDistantLight",
    "feDropShadow",
    "feFlood",
    "feFuncA",
    "feFuncB",
    "feFuncG",
    "feFuncR",
    "feGaussianBlur",
    "feMerge",
    "feMergeNode",
    "feMorphology",
    "feOffset",
    "fePointLight",
    "feSpecularLighting",
    "feSpotLight",
    "feTile",
    "feTurbulence",
    "animate",
    "animateTransform",
    "animateMotion",
    "mpath",
    "set",
    "style",
    "image",
];

/// What an editor keeps in a picture for itself, left out with nothing said.
const QUIETLY: &[&str] = &["metadata"];

/// Elements that hold words and nothing else: what they hold is read as
/// the page's own where the picture is in a page, so no element of theirs is
/// let through.
const WORDS_ONLY: &[&str] = &["title", "desc", "style"];

/// The animations, whose `attributeName` is looked at.
const ANIMATIONS: &[&str] = &["animate", "animateTransform", "animateMotion", "set"];

/// The attributes that are let through, beside `href` (`linked`) and
/// `style` (a sheet's declarations).
const ATTRIBUTES: &[&str] = &[
    // Where and how big.
    "id",
    "class",
    "transform",
    "viewBox",
    "preserveAspectRatio",
    "width",
    "height",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "d",
    "points",
    "pathLength",
    "transform-origin",
    // Paint.
    "fill",
    "fill-opacity",
    "fill-rule",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-dasharray",
    "stroke-dashoffset",
    "stroke-opacity",
    "opacity",
    "color",
    "display",
    "visibility",
    "overflow",
    "clip-path",
    "clip-rule",
    "clipPathUnits",
    "mask",
    "maskUnits",
    "maskContentUnits",
    "filter",
    "filterUnits",
    "primitiveUnits",
    "marker-start",
    "marker-mid",
    "marker-end",
    "markerWidth",
    "markerHeight",
    "markerUnits",
    "refX",
    "refY",
    "orient",
    "gradientUnits",
    "gradientTransform",
    "spreadMethod",
    "fx",
    "fy",
    "fr",
    "offset",
    "stop-color",
    "stop-opacity",
    "patternUnits",
    "patternContentUnits",
    "patternTransform",
    "vector-effect",
    "paint-order",
    "shape-rendering",
    "text-rendering",
    "image-rendering",
    "color-interpolation",
    "color-interpolation-filters",
    "mix-blend-mode",
    "isolation",
    // Words.
    "font-family",
    "font-size",
    "font-weight",
    "font-style",
    "font-variant",
    "letter-spacing",
    "word-spacing",
    "text-anchor",
    "dominant-baseline",
    "alignment-baseline",
    "baseline-shift",
    "text-decoration",
    "writing-mode",
    "dx",
    "dy",
    "rotate",
    "lengthAdjust",
    "textLength",
    "startOffset",
    "method",
    "spacing",
    "side",
    "xml:space",
    "lang",
    "role",
    "aria-label",
    "aria-hidden",
    // Filters.
    "in",
    "in2",
    "result",
    "mode",
    "type",
    "values",
    "tableValues",
    "slope",
    "intercept",
    "amplitude",
    "exponent",
    "operator",
    "k1",
    "k2",
    "k3",
    "k4",
    "order",
    "kernelMatrix",
    "divisor",
    "bias",
    "targetX",
    "targetY",
    "edgeMode",
    "preserveAlpha",
    "surfaceScale",
    "diffuseConstant",
    "specularConstant",
    "specularExponent",
    "kernelUnitLength",
    "scale",
    "xChannelSelector",
    "yChannelSelector",
    "stdDeviation",
    "radius",
    "flood-color",
    "flood-opacity",
    "lighting-color",
    "azimuth",
    "elevation",
    "z",
    "pointsAtX",
    "pointsAtY",
    "pointsAtZ",
    "limitingConeAngle",
    "baseFrequency",
    "numOctaves",
    "seed",
    "stitchTiles",
    // Animation.
    "attributeName",
    "attributeType",
    "begin",
    "dur",
    "end",
    "min",
    "max",
    "restart",
    "repeatCount",
    "repeatDur",
    "calcMode",
    "keyTimes",
    "keySplines",
    "keyPoints",
    "from",
    "to",
    "by",
    "additive",
    "accumulate",
    "path",
];

/// The ids the client's page has of its own, which an element of the
/// picture would be found by in their place.
const PAGE_IDS: &[&str] =
    &["app", "booting", "booting-own", "booting-lines", "booting-lines-sheet", "own-style"];

/// What is made of a sheet or a picture: its text as it goes in the page,
/// and a sentence for each kind of thing that was left out of it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Cleaned {
    pub text: String,
    pub left: Vec<String>,
    /// Whether a picture moves by its own animations (`<animate>`, `<set>`
    /// and the others), which a browser begins in a picture in the page
    /// only once the page has loaded.
    pub animated: bool,
}

impl Cleaned {
    fn says(&mut self, said: String) {
        if !self.left.contains(&said) {
            self.left.push(said);
        }
    }
}

/// A sheet (or a `style`'s declarations) with each `url()` made what
/// `reach` says, and each it leaves out said; `None`, with why, where it
/// escapes a letter outside a string or a comment (`\75 rl(` is a `url(`
/// to the browser), which would hide an address from being read.
pub fn sheet(text: &str, reach: &mut impl FnMut(&str) -> Reached) -> Result<Cleaned, String> {
    if escapes_outside_strings(text) {
        return Err("it escapes a letter outside a string or a comment (a `\\`), which a loading screen's \
                    sheet may not, so that every address it names can be read"
            .into());
    }
    let mut left = Vec::new();
    let text = crate::sheet::each_url(text, |said| {
        let Some(said) = said else { return Reached::Gone };
        let reached = reach(said);
        if reached == Reached::Gone {
            left.push(format!(
                "`url({})` is left out: only a picture or a font of the application project, a place in the \
                 picture (`#x`) or a `data:` address is drawn",
                shortened(said)
            ));
        }
        reached
    });
    let mut cleaned = Cleaned { text, left: Vec::new(), animated: false };
    for said in left {
        cleaned.says(said);
    }
    Ok(cleaned)
}

/// A sheet as it goes in the page's own `<style>`: nothing in it can end
/// that element (`<` is written as the sheet's own escape of it, which
/// means the same in a string and is nothing anywhere else).
pub fn in_style(sheet: &str) -> String {
    sheet.replace('<', "\\3c ")
}

/// Whether `text` has a `\` outside its strings and comments.
fn escapes_outside_strings(text: &str) -> bool {
    let mut at = 0;
    let bytes = text.as_bytes();
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = text[at + 2..].find("*/").map_or(bytes.len(), |end| at + 2 + end + 2);
            }
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < bytes.len() && bytes[at] != quote {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
            }
            b'\\' => return true,
            _ => at += 1,
        }
    }
    false
}

/// An SVG's text written again with only what is let through; `Err`, a
/// sentence, where it is not a picture that can be read.
pub fn svg(text: &str, reach: &mut impl FnMut(&str) -> Reached) -> Result<Cleaned, String> {
    let mut out = Cleaned::default();
    let mut open: Vec<String> = Vec::new();
    // How deep inside something left out the reading is, where it is.
    let mut skipping = 0usize;
    let mut elements = 0usize;
    let mut rooted = false;
    let mut rest = text.trim_start_matches('\u{feff}');
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            let end = after.find("-->").ok_or("a comment in it is not closed (`-->`)")?;
            rest = &after[end + 3..];
        } else if let Some(after) = rest.strip_prefix("<![CDATA[") {
            let end = after.find("]]>").ok_or("a `<![CDATA[` in it is not closed (`]]>`)")?;
            if skipping == 0 && !open.is_empty() {
                let words = words_of(open.last(), &after[..end], reach, &mut out)?;
                out.text.push_str(&escaped(&words, false));
            }
            rest = &after[end + 3..];
        } else if rest.starts_with("<?") {
            let end = rest.find("?>").ok_or("a `<?` in it is not closed (`?>`)")?;
            rest = &rest[end + 2..];
        } else if rest.starts_with("<!") {
            rest = &rest[declaration_end(rest).ok_or("a `<!` in it is not closed")?..];
        } else if let Some(after) = rest.strip_prefix("</") {
            let end = after.find('>').ok_or("an element's end in it is not closed (`>`)")?;
            let name = after[..end].trim();
            let Some(was) = open.pop() else {
                return Err(format!("`</{name}>` ends an element that was never begun"));
            };
            if was != name {
                return Err(format!("`</{name}>` ends `<{was}>`: it is not well formed"));
            }
            if skipping > 0 {
                skipping -= 1;
            } else {
                out.text.push_str(&format!("</{name}>"));
            }
            rest = &after[end + 1..];
        } else if let Some(after) = rest.strip_prefix('<') {
            let Tag { name, attributes, closed, used } = tag(after)?;
            rest = &after[used..];
            elements += 1;
            if elements > MOST_ELEMENTS {
                return Err(format!("it has more than {MOST_ELEMENTS} elements"));
            }
            if open.is_empty() {
                if rooted {
                    return Err("it has more than one element at its top".into());
                }
                if name != "svg" {
                    return Err(format!("it is not an SVG: its first element is `<{name}>`, not `<svg>`"));
                }
                rooted = true;
            }
            if open.len() >= DEEPEST {
                return Err(format!("its elements are more than {DEEPEST} deep"));
            }
            let inside = open.last().map(String::as_str);
            let words_only = inside.is_some_and(|inside| WORDS_ONLY.contains(&inside));
            let mut leave = skipping > 0 || words_only;
            if !leave && !ELEMENTS.contains(&name.as_str()) {
                leave = true;
                if !name.contains(':') && !QUIETLY.contains(&name.as_str()) {
                    out.says(format!("`<{name}>` is left out, with all it holds: a loading screen draws and moves, and runs nothing"));
                }
            }
            if !leave && ANIMATIONS.contains(&name.as_str()) && animates_a_link(&attributes) {
                leave = true;
                out.says(format!(
                    "a `<{name}>` of a link or a handler is left out: a loading screen's animations change how it looks"
                ));
            }
            if words_only && skipping == 0 {
                out.says(format!(
                    "`<{name}>` inside `<{}>` is left out: it holds words alone",
                    inside.unwrap_or_default()
                ));
            }
            if !leave && ANIMATIONS.contains(&name.as_str()) {
                out.animated = true;
            }
            if !leave {
                out.text.push('<');
                out.text.push_str(&name);
                let root = open.is_empty();
                for (attribute, value) in attributes {
                    if let Some(kept) = attribute_of(&name, &attribute, &value, reach, &mut out) {
                        out.text.push_str(&format!(" {}=\"{}\"", kept.0, escaped(&kept.1, true)));
                    }
                }
                if root {
                    out.text.push_str(" aria-hidden=\"true\"");
                }
                out.text.push('>');
            }
            if closed {
                if !leave {
                    out.text.push_str(&format!("</{name}>"));
                }
            } else {
                if leave {
                    skipping += 1;
                }
                open.push(name);
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            if skipping == 0 && !open.is_empty() {
                let said = decoded(&rest[..end]);
                let words = words_of(open.last(), &said, reach, &mut out)?;
                out.text.push_str(&escaped(&words, false));
            } else if open.is_empty() && !rest[..end].trim().is_empty() {
                return Err("it has words outside its `<svg>`".into());
            }
            rest = &rest[end..];
        }
    }
    if let Some(name) = open.last() {
        return Err(format!("`<{name}>` is never ended"));
    }
    if !rooted {
        return Err("it is not an SVG: it has no `<svg>`".into());
    }
    Ok(out)
}

/// What a `style` holds as a sheet, cleaned; other words as they are.
fn words_of(
    inside: Option<&String>,
    words: &str,
    reach: &mut impl FnMut(&str) -> Reached,
    out: &mut Cleaned,
) -> Result<String, String> {
    if inside.map(String::as_str) != Some("style") {
        return Ok(words.to_string());
    }
    match sheet(words, reach) {
        Ok(cleaned) => {
            for said in cleaned.left {
                out.says(said);
            }
            Ok(cleaned.text)
        }
        Err(why) => {
            out.says(format!("a `<style>` in it is left out: {why}"));
            Ok(String::new())
        }
    }
}

/// An attribute as it is written again, its name and value, where it is
/// let through.
fn attribute_of(
    element: &str,
    name: &str,
    value: &str,
    reach: &mut impl FnMut(&str) -> Reached,
    out: &mut Cleaned,
) -> Option<(String, String)> {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("on") {
        out.says(format!("`{name}` is left out: a loading screen runs nothing"));
        return None;
    }
    if name == "xmlns" || name.starts_with("xmlns:") || name == "aria-hidden" {
        return None;
    }
    if name == "href" || name == "xlink:href" {
        return linked(element, value, reach, out).map(|value| ("href".to_string(), value));
    }
    if name == "id" && PAGE_IDS.contains(&value.trim()) {
        out.says(format!("`id=\"{}\"` is left out: the page has an element of that id itself", value.trim()));
        return None;
    }
    if name != "style" && !ATTRIBUTES.contains(&name) {
        if !name.contains(':') {
            out.says(format!(
                "`{name}` is left out: it is none of what a loading screen's picture is drawn with"
            ));
        }
        return None;
    }
    if !value.to_ascii_lowercase().contains("url") && !value.contains('\\') {
        return Some((name.to_string(), value.to_string()));
    }
    match sheet(value, reach) {
        Ok(cleaned) => {
            for said in cleaned.left {
                out.says(said);
            }
            Some((name.to_string(), cleaned.text))
        }
        Err(why) => {
            out.says(format!("`{name}` is left out: {why}"));
            None
        }
    }
}

/// What a link may be: a place in the picture, or on an `<image>` a
/// picture (`reach`, or a `data:` one of a picture).
fn linked(
    element: &str,
    value: &str,
    reach: &mut impl FnMut(&str) -> Reached,
    out: &mut Cleaned,
) -> Option<String> {
    let value = value.trim();
    if value.starts_with('#') && !value.contains(['(', '\\']) {
        return Some(value.to_string());
    }
    if element == "image" {
        let lower = value.to_ascii_lowercase();
        if lower.starts_with("data:image/") {
            return Some(value.to_string());
        }
        match reach(value) {
            Reached::At(address) => return Some(address),
            Reached::Kept | Reached::Gone => {}
        }
    }
    out.says(format!(
        "a link to `{}` is left out: a loading screen links only to a place in its picture (`#x`), and an \
         `<image>` to a picture of the application project",
        shortened(value)
    ));
    None
}

/// Whether an animation's attributes name a link or a handler to change.
fn animates_a_link(attributes: &[(String, String)]) -> bool {
    attributes.iter().any(|(name, value)| {
        let value = value.trim().to_ascii_lowercase();
        name == "attributeName" && (value.starts_with("on") || value.ends_with("href") || value.contains(':'))
    })
}

/// An element's beginning, read.
struct Tag {
    name: String,
    /// Its attributes, their values with what is escaped in them read.
    attributes: Vec<(String, String)>,
    /// Whether it ends where it begins (`/>`).
    closed: bool,
    /// How much of the text after its `<` it is.
    used: usize,
}

/// An element's beginning after its `<`.
fn tag(text: &str) -> Result<Tag, String> {
    let name_end = text.find(|c: char| c.is_whitespace() || c == '>' || c == '/').unwrap_or(text.len());
    let name = &text[..name_end];
    if !is_name(name) {
        return Err(format!("`<{}` begins no element that can be read", shortened(name)));
    }
    let mut at = name_end;
    let mut attributes: Vec<(String, String)> = Vec::new();
    loop {
        let rest = &text[at..];
        let trimmed = rest.trim_start();
        at += rest.len() - trimmed.len();
        if trimmed.starts_with("/>") || trimmed.starts_with('>') {
            let closed = trimmed.starts_with('/');
            let used = at + if closed { 2 } else { 1 };
            return Ok(Tag { name: name.to_string(), attributes, closed, used });
        }
        if trimmed.is_empty() {
            return Err(format!("`<{name}` is not closed (`>`)"));
        }
        let attribute_end = trimmed
            .find(|c: char| c.is_whitespace() || c == '=' || c == '>' || c == '/')
            .unwrap_or(trimmed.len());
        let attribute = &trimmed[..attribute_end];
        if !is_name(attribute) {
            return Err(format!(
                "`<{name}` has an attribute that cannot be read (`{}`)",
                shortened(attribute)
            ));
        }
        let rest = trimmed[attribute_end..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            return Err(format!(
                "`{attribute}` of `<{name}>` has no value: each is written `{attribute}=\"...\"`"
            ));
        };
        let rest = rest.trim_start();
        let quote = rest
            .chars()
            .next()
            .filter(|c| *c == '"' || *c == '\'')
            .ok_or_else(|| format!("the value of `{attribute}` of `<{name}>` is not in quotes"))?;
        let value_end = rest[1..]
            .find(quote)
            .ok_or_else(|| format!("the value of `{attribute}` of `<{name}>` is not closed"))?;
        let value = &rest[1..1 + value_end];
        if attributes.iter().any(|(had, _)| had == attribute) {
            return Err(format!("`<{name}>` says `{attribute}` twice"));
        }
        attributes.push((attribute.to_string(), decoded(value)));
        at = text.len() - rest.len() + 1 + value_end + 1;
    }
}

/// Whether `name` is a name as XML writes one.
fn is_name(name: &str) -> bool {
    let mut letters = name.chars();
    letters.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == ':')
        && letters.all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | ':' | '.' | '-'))
}

/// Where a `<!` declaration (a `DOCTYPE`, with what it declares between
/// `[` and `]`) ends, after its `>`.
fn declaration_end(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (at, letter) in text.char_indices() {
        match letter {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            '>' if depth == 0 => return Some(at + 1),
            _ => {}
        }
    }
    None
}

/// Text with what XML escapes in it read: the five it names, and a letter
/// by its number. Any other `&` is left as it is, and written again as
/// words.
fn decoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').filter(|end| *end <= 12);
        let named = end.map(|end| &rest[1..end]);
        let letter = match named {
            Some("lt") => Some('<'),
            Some("gt") => Some('>'),
            Some("amp") => Some('&'),
            Some("quot") => Some('"'),
            Some("apos") => Some('\''),
            Some(number) if number.starts_with("#x") || number.starts_with("#X") => {
                u32::from_str_radix(&number[2..], 16).ok().and_then(char::from_u32)
            }
            Some(number) if number.starts_with('#') => number[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match (letter, end) {
            (Some(letter), Some(end)) => {
                out.push(letter);
                rest = &rest[end + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `text` as words or a value of an attribute in the page.
fn escaped(text: &str, attribute: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\u{0}' => {}
            _ => out.push(letter),
        }
    }
    out
}

/// An address as a sentence says it: its first 80 letters.
fn shortened(said: &str) -> String {
    let short: String = said.chars().take(80).collect();
    if short.len() < said.len() { format!("{short}…") } else { short }
}

/// A picture written again (`svg`) as an image of its own, put in the page
/// by its address (`data:`): what a picture that moves by its own
/// animations is drawn as, since a browser begins them in a picture in the
/// page only once the page has loaded, and an image's own from the first
/// frame. Nothing in an image runs, whatever it holds.
pub fn as_image(picture: &str) -> String {
    use base64::Engine;
    let standalone = picture.replacen("<svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"", 1);
    let address = base64::engine::general_purpose::STANDARD.encode(standalone);
    format!("<img src=\"data:image/svg+xml;base64,{address}\" alt=\"\" aria-hidden=\"true\">")
}
