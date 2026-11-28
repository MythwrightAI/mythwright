//! What a package brings beside its program: its behaviours (`behaviours:`,
//! files of its `behaviours/` folder, as JavaScript), and words they may
//! ask in (`prompts:`).
//!
//! A package from before brought blueprints, as texts in its one file
//! (`blueprints:`). Those are no longer run: what is under the word is
//! held only to being a mapping, so that a manifest written then still
//! reads, and is otherwise left unread.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::reading::expr;
use serde_json::Value;

use crate::declared::Declared;
use crate::extension::Check;

/// Reads what a manifest says under `blueprints`, which a package from
/// before brought texts under: held to being a mapping, and nothing of it
/// kept, since texts are no longer run.
pub fn read(
    check: &mut Check,
    package: &str,
    value: Option<&Value>,
    actions: &BTreeMap<String, Arc<Declared>>,
) -> BTreeMap<String, String> {
    let _ = (package, actions);
    if let Some(value) = value
        && !value.is_null()
        && !value.is_object()
    {
        check.problem("blueprints", "must be a mapping from a name to a blueprint's text");
    }
    BTreeMap::new()
}

/// Reads what a manifest says under `prompts`: the files its behaviours
/// name (`from:` of `text.put`), each by its name within `prompts/` and
/// its text. A package is one file, so what its blueprints would have
/// beside them in a folder is written here. They are kept under the names
/// the library finds them by, `<package>/prompts/<file>`, and come and go
/// with the package as its blueprints do. Whether one has the blanks a
/// blueprint hands is asked where it is linked, when that is applied.
pub fn linked(check: &mut Check, package: &str, value: Option<&Value>) -> BTreeMap<String, String> {
    let mut brought = BTreeMap::new();
    let entries = match value {
        None | Some(Value::Null) => return brought,
        Some(Value::Object(entries)) => entries,
        Some(_) => {
            check.problem("prompts", "must be a mapping from a file's name to its text");
            return brought;
        }
    };
    for (key, text) in entries {
        let at = format!("prompts.{key}");
        let name = format!("{package}/{}/{key}", conductor::words::FOLDER);
        if !projects::own::is_safe_name(&name) || !conductor::words::is_words(&name) {
            let kind = conductor::words::KIND;
            check.problem(&at, format!("must be the name of a file that ends `{kind}`, such as `ask{kind}`"));
            continue;
        }
        let Some(text) = text.as_str() else {
            check.problem(&at, "must be the file's text, written as a block after `|`");
            continue;
        };
        brought.insert(name, text.to_string());
    }
    brought
}

/// The folder of a package that its behaviours are in.
pub const BEHAVIOURS: &str = "behaviours";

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
    (brought, files)
}
