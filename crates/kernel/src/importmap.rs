//! The import map a page is given where it is served for a frame (card 910,
//! C7): `three` and `three/addons/` named to the three this program ships
//! (`_app/three/`, under the way in, or beside an exported site), so that a
//! page's script may say `import * as THREE from 'three'` and be served
//! nothing from anywhere else.
//!
//! **One map.** A browser honours one import map, before the first module
//! is read; a second is not honoured everywhere. So a map the page carries
//! is laid over this one (what it names stands), taken out, and the one map
//! put before the page's first script, wherever its own was. A page with no
//! script is sent as it is, and so is one whose own map is not a map (it
//! does not read as JSON with an object of `imports`): what it meant is
//! left to it, rather than guessed.

use serde_json::{Map, Value, json};

/// Where three is, under a way in or at the top of an exported site.
pub const THREE: &str = "_app/three/";

/// The page `html` with one import map that names three under `base` (an
/// address ending in `/`, of `_app/three/` itself), laid under the page's
/// own; nothing where it is to be sent as it is.
pub fn mapped(html: &str, base: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    lower.find("<script")?;
    let own = own_map(html, &lower);
    let mut imports = Map::new();
    imports.insert("three".into(), json!(format!("{base}three.module.js")));
    imports.insert("three/addons/".into(), json!(format!("{base}addons/")));
    let mut map = Map::new();
    let mut rest = html.to_string();
    if let Some((start, end)) = own {
        let said: Value = serde_json::from_str(script_body(&html[start..end])?).ok()?;
        let Value::Object(said) = said else { return None };
        for (key, value) in said {
            match (key.as_str(), value) {
                ("imports", Value::Object(theirs)) => imports.extend(theirs),
                ("imports", _) => return None,
                (_, value) => {
                    map.insert(key, value);
                }
            }
        }
        rest = format!("{}{}", &html[..start], &html[end..]);
    }
    map.insert("imports".into(), Value::Object(imports));
    // Written so that nothing in it can end the script it is in.
    let text = Value::Object(map).to_string().replace("</", "<\\/");
    let tag = format!("<script type=\"importmap\">{text}</script>");
    let at = rest.to_ascii_lowercase().find("<script").unwrap_or(0);
    Some(format!("{}{tag}{}", &rest[..at], &rest[at..]))
}

/// Where the page's own import map is, start of its tag to the end of its
/// closing one, where it carries one.
fn own_map(html: &str, lower: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(found) = lower[from..].find("<script") {
        let start = from + found;
        let open_end = start + lower[start..].find('>')?;
        let attributes = &lower[start..open_end];
        let close = open_end + lower[open_end..].find("</script")?;
        let end = close + lower[close..].find('>')? + 1;
        let typed = attributes.split_whitespace().any(|part| {
            let part = part.trim_end_matches('/');
            matches!(part, "type=importmap" | "type=\"importmap\"" | "type='importmap'")
        });
        if typed {
            return Some((start, end.min(html.len())));
        }
        from = end;
    }
    None
}

/// What a script's tag holds between its opening and its closing.
fn script_body(tag: &str) -> Option<&str> {
    let open = tag.find('>')? + 1;
    let close = tag.to_ascii_lowercase().rfind("</script")?;
    tag.get(open..close)
}

/// Where `_app/three/` is from a file written at `path` of an exported site (its path from the site's top): by a path
/// from it, since a site may be served from anywhere, or opened from the disk.
pub fn exported_base(path: &str) -> String {
    format!("{}{THREE}", "../".repeat(path.matches('/').count()))
}

/// Each name of three a file says, as a module it imports (`three`, `three/addons/<path>`): what an exported site is
/// to be given of it.
pub fn three_named(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for quote in ['\'', '"', '`'] {
        let mark = format!("{quote}three");
        for (at, _) in text.match_indices(&mark) {
            let rest = &text[at + 1..];
            let Some(end) = rest.find(quote) else { continue };
            let said = &rest[..end];
            let fits = said == "three" || said.starts_with("three/addons/");
            if fits && !found.iter().any(|one: &String| one == said) {
                found.push(said.to_string());
            }
        }
    }
    found.sort();
    found
}

/// Why the folder of a page run in a frame (`page`, from the top of its project) is not written whole beside an
/// exported site, where it is not: it is the project's top, or holds the folder the site is published into
/// (`publish`), or is in it, or is the design's.
pub fn folder_refused(page: &str, publish: Option<&str>) -> Option<&'static str> {
    let folder = page.rsplit_once('/').map_or("", |(folder, _)| folder);
    if folder.is_empty() {
        return Some("is the project's top");
    }
    if folder == "design" || folder.starts_with("design/") {
        return Some("is the design's");
    }
    let publish = publish?.trim_matches('/');
    let holds = publish.starts_with(&format!("{folder}/"));
    let within = folder == publish || folder.starts_with(&format!("{publish}/"));
    (holds || within).then_some("is where the site is published, or holds it")
}

/// `html` with no import map in it: what a page says of itself, beside the map it was given.
pub fn unmapped(html: &str) -> String {
    let mut rest = html.to_string();
    while let Some((start, end)) = own_map(&rest, &rest.to_ascii_lowercase()) {
        rest = format!("{}{}", &rest[..start], &rest[end..]);
    }
    rest
}
