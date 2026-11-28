//! What a package brings besides its program and its actions: the
//! behaviours it carries as JavaScript, each a file of its `behaviours/`
//! folder that the manifest names, and what a manifest from before still
//! says that is no longer read (its `blueprints` and the `prompts` they
//! linked), which is passed over and said once where the package is
//! loaded (`extension.retired`, the agents').
//!
//! Whether a behaviour loads is asked where the program that runs
//! behaviours is, as the package is installed (`modules::Brought`).

use std::collections::BTreeMap;

use crate::reading::expr;
use serde_json::Value;

use crate::extension::Check;

/// What a manifest from before says under `blueprints` and `prompts`, which
/// is no longer read: each blueprint by the name it was found by
/// (`<package>/<name>`), and each file they linked
/// (`<package>/prompts/<file>`). Nothing of it is checked: a package
/// somebody has had for a while loads whatever its texts say, and runs
/// its behaviours and actions as before.
pub fn retired(package: &str, blueprints: Option<&Value>, prompts: Option<&Value>) -> Vec<String> {
    let names = |value: Option<&Value>, within: &str| -> Vec<String> {
        let Some(Value::Object(entries)) = value else { return Vec::new() };
        entries.keys().map(|key| format!("{package}/{within}{key}")).collect()
    };
    let mut retired = names(blueprints, "");
    retired.extend(names(prompts, "prompts/"));
    retired
}

/// The folder of a package that its behaviours are in.
pub const BEHAVIOURS: &str = "behaviours";

/// The folder of a package that the words files its behaviours read are in
/// (a behaviour's meta's `words`): `prompts/` beside them, as the words of
/// those that ship are beside them.
pub const WORDS: &str = "behaviours/prompts";

/// Adds to `found` the words files of the package's folder `folder` (each
/// `.md` of `behaviours/prompts/`), by where each is in the folder.
pub fn words_in(folder: &std::path::Path, found: &mut BTreeMap<String, String>) {
    for entry in std::fs::read_dir(folder.join(WORDS)).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".md") || name.starts_with('.') {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(entry.path()) {
            found.insert(format!("{WORDS}/{name}"), text);
        }
    }
}

/// Of a package's files, its words files by their names (`ask.md`).
pub fn words_of(files: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let within = format!("{WORDS}/");
    files
        .iter()
        .filter_map(|(at, text)| Some((at.strip_prefix(&within)?.to_string(), text.clone())))
        .filter(|(name, _)| !name.contains(['/', '\\']) && name.ends_with(".md"))
        .collect()
}

/// Whether a file's name is that of a behaviour's text.
pub fn is_script(name: &str) -> bool {
    name.ends_with(".js") && name.len() > 3 && !name.starts_with('.')
}

/// Reads what a manifest says under `behaviours`: each name and the file
/// of the package that is its text, as JavaScript (`issues:
/// behaviours/issues.js`), found among `beside`. What it comes to is kept
/// under the names they are found by (`<package>/<name>`), and the files
/// by where each is in the package. Whether each text loads, and calls
/// itself by its name, is asked where the program that runs behaviours
/// is, as the package is installed.
pub fn scripts(
    check: &mut Check,
    package: &str,
    value: Option<&Value>,
    beside: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let (mut brought, mut files) = (BTreeMap::new(), BTreeMap::new());
    let entries = match value {
        None | Some(Value::Null) => return (brought, files),
        Some(Value::Object(entries)) => entries,
        Some(_) => {
            check.problem(
                "behaviours",
                "must be a mapping from a name to the file of the package that is its text",
            );
            return (brought, files);
        }
    };
    if entries.is_empty() {
        check.problem("behaviours", "is empty: leave it out if the package brings none");
    }
    for (key, file) in entries {
        let at = format!("behaviours.{key}");
        if key.is_empty() || *key != expr::slug(key) {
            check.problem(&at, "must be named in lowercase letters, digits and dashes");
            continue;
        }
        let Some(file) = file.as_str() else {
            check.problem(
                &at,
                format!("must be the file of the package that is its text, as `{BEHAVIOURS}/{key}.js`"),
            );
            continue;
        };
        let within = file.strip_prefix(&format!("{BEHAVIOURS}/")).unwrap_or_default();
        if within.contains(['/', '\\']) || !is_script(within) {
            check.problem(
                &at,
                format!("names `{file}`: a behaviour's text is a file of the package's `{BEHAVIOURS}/` folder that ends `.js`"),
            );
            continue;
        }
        let Some(text) = beside.get(file) else {
            check.problem(&at, format!("names `{file}`, which is not in the package's folder"));
            continue;
        };
        brought.insert(format!("{package}/{key}"), text.clone());
        files.insert(file.to_string(), text.clone());
    }
    // The words its behaviours read go with them, kept beside the manifest.
    for name in words_of(beside).into_keys() {
        let at = format!("{WORDS}/{name}");
        files.insert(at.clone(), beside[&at].clone());
    }
    (brought, files)
}
