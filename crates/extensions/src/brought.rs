//! What a package brings besides its program and its actions: the
//! blueprints it carries as JavaScript, each a file of its `blueprints/`
//! folder that the manifest names under `blueprints`, and what a manifest
//! of 0.1.0 still says that is no longer read (the texts its `blueprints`
//! held, written in the language of then, and the `prompts` they linked),
//! which is passed over and said once where the package is loaded
//! (`package.retired`, the agents').
//!
//! A manifest says `blueprints` for both: an entry that is a text of more
//! than one line is one of 0.1.0's, and one of a line names a file. A
//! package installed by a build of 0.2.0 before blueprints were called
//! that says `behaviours`, with its files in `behaviours/`, and is read
//! alike.
//!
//! Whether a blueprint loads is asked where the program that runs
//! behaviours is, as the package is installed (`modules::Brought`).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::reading::expr;
use serde_json::Value;

use crate::extension::{Check, Extension, MANIFEST};

/// Whether an entry under a manifest's `blueprints` is a text of 0.1.0's
/// language, which was written in the manifest, and not a file it names.
pub fn is_text(entry: &Value) -> bool {
    entry.as_str().is_some_and(|text| text.contains('\n'))
}

/// What a manifest of 0.1.0 says under `blueprints` and `prompts`, which
/// is no longer read: each text by the name it was found by
/// (`<package>/<name>`), and each file they linked
/// (`<package>/prompts/<file>`). Nothing of it is checked: a package
/// somebody has had for a while loads whatever its texts say, and runs
/// its blueprints and actions as before.
pub fn retired(package: &str, texts: Option<&Value>, prompts: Option<&Value>) -> Vec<String> {
    let mut retired: Vec<String> = match texts {
        Some(Value::Object(entries)) => entries
            .iter()
            .filter(|(_, entry)| is_text(entry))
            .map(|(key, _)| format!("{package}/{key}"))
            .collect(),
        _ => Vec::new(),
    };
    if let Some(Value::Object(entries)) = prompts {
        retired.extend(entries.keys().map(|key| format!("{package}/prompts/{key}")));
    }
    retired
}

/// The folder of a package that its blueprints are in.
pub const BLUEPRINTS: &str = "blueprints";

/// The folder a package installed by a build before blueprints were
/// called that kept them in, under its manifest's `behaviours`.
pub const BEHAVIOURS: &str = "behaviours";

/// The folders of a package that the words files its blueprints read are
/// in (a blueprint's meta's `words`): `prompts/` beside them, as the words
/// of those that ship are beside them.
pub const WORDS: &[&str] = &["blueprints/prompts", "behaviours/prompts"];

/// Adds to `found` the words files of the package's folder `folder` (each
/// `.md` of `blueprints/prompts/`), by where each is in the folder.
pub fn words_in(folder: &std::path::Path, found: &mut BTreeMap<String, String>) {
    for words in WORDS {
        for entry in std::fs::read_dir(folder.join(words)).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".md") || name.starts_with('.') {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                found.insert(format!("{words}/{name}"), text);
            }
        }
    }
}

/// Of a package's files, its words files by their names (`ask.md`).
pub fn words_of(files: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut words = BTreeMap::new();
    for folder in WORDS.iter().rev() {
        let within = format!("{folder}/");
        words.extend(
            files
                .iter()
                .filter_map(|(at, text)| Some((at.strip_prefix(&within)?.to_string(), text.clone())))
                .filter(|(name, _)| !name.contains(['/', '\\']) && name.ends_with(".md")),
        );
    }
    words
}

/// Whether a file's name is that of a blueprint's text.
pub fn is_script(name: &str) -> bool {
    name.ends_with(".js") && name.len() > 3 && !name.starts_with('.')
}

/// Reads what a manifest says under `blueprints` (and, of a package a
/// build before installed, `behaviours`): each name and the file of the
/// package that is its text, as JavaScript (`issues:
/// blueprints/issues.js`), found among `beside`, passing over a text of
/// 0.1.0's ([`is_text`]). What it comes to is kept under the names they
/// are found by (`<package>/<name>`), and the files by where each is in
/// the package. Whether each text loads, and calls itself by its name, is
/// asked where the program that runs behaviours is, as the package is
/// installed.
pub fn scripts(
    check: &mut Check,
    package: &str,
    under: &[(&str, Option<&Value>)],
    beside: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let (mut brought, mut files) = (BTreeMap::new(), BTreeMap::new());
    for (folder, value) in under {
        let entries = match value {
            None | Some(Value::Null) => continue,
            Some(Value::Object(entries)) => entries,
            Some(_) => {
                check.problem(
                    folder,
                    "must be a mapping from a name to the file of the package that is its text",
                );
                continue;
            }
        };
        if entries.is_empty() {
            check.problem(folder, "is empty: leave it out if the package brings none");
        }
        for (key, file) in entries.iter().filter(|(_, entry)| !is_text(entry)) {
            let at = format!("{folder}.{key}");
            if key.is_empty() || *key != expr::slug(key) {
                check.problem(&at, "must be named in lowercase letters, digits and dashes");
                continue;
            }
            let Some(file) = file.as_str() else {
                check.problem(
                    &at,
                    format!("must be the file of the package that is its text, as `{folder}/{key}.js`"),
                );
                continue;
            };
            let within = file.strip_prefix(&format!("{folder}/")).unwrap_or_default();
            if within.contains(['/', '\\']) || !is_script(within) {
                check.problem(
                    &at,
                    format!("names `{file}`: a blueprint's text is a file of the package's `{folder}/` folder that ends `.js`"),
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
    }
    // The words its blueprints read go with them, kept beside the manifest.
    for words in WORDS {
        let within = format!("{words}/");
        for (at, text) in beside {
            let Some(name) = at.strip_prefix(&within) else { continue };
            if !name.contains(['/', '\\']) && name.ends_with(".md") {
                files.insert(at.clone(), text.clone());
            }
        }
    }
    (brought, files)
}

/// The files of a package's folder that a manifest may name beside it (its
/// blueprints, in `blueprints/`, and the words they read, in
/// `blueprints/prompts/`; or, installed by a build before, in
/// `behaviours/`), by where each is in the folder.
pub fn beside(folder: &std::path::Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for kept in [BLUEPRINTS, BEHAVIOURS] {
        for entry in std::fs::read_dir(folder.join(kept)).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !is_script(&name) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                found.insert(format!("{kept}/{name}"), text);
            }
        }
    }
    words_in(folder, &mut found);
    found
}

/// The packages in a folder, by name, and what is wrong with any that would
/// not load.
pub fn load_all(dir: &std::path::Path) -> (BTreeMap<String, Arc<Extension>>, Vec<String>) {
    load_all_with(dir, &|_| None)
}

/// The same, with the manifest of a package's folder said by `over` (by
/// the folder's name) where it says one, in place of the folder's own:
/// what a factory keeps of its own of the packages that came with it.
pub fn load_all_with(
    dir: &std::path::Path,
    over: &dyn Fn(&str) -> Option<String>,
) -> (BTreeMap<String, Arc<Extension>>, Vec<String>) {
    let mut problems = Vec::new();
    let found = load_reporting(dir, over, |_, problem| problems.push(problem));
    (found, problems)
}

/// Keep the folder name with a failure even when its manifest cannot be read.
pub fn load_reporting(
    dir: &std::path::Path,
    over: &dyn Fn(&str) -> Option<String>,
    mut report: impl FnMut(String, String),
) -> BTreeMap<String, Arc<Extension>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let manifest = entry.path().join(MANIFEST);
        let own = over(&entry.file_name().to_string_lossy());
        let Some(source) = own.or_else(|| std::fs::read_to_string(&manifest).ok()) else { continue };
        match Extension::load_package(&source, &beside(&entry.path())) {
            Ok(extension) => {
                found.insert(extension.name.clone(), Arc::new(extension));
            }
            Err(wrong) => report(
                entry.file_name().to_string_lossy().into_owned(),
                format!("{}: {}", manifest.display(), wrong.join("; ")),
            ),
        }
    }
    found
}

/// Whether a path names a package's archive, by its name: what `package add` and `package check` send or
/// read as one ([`crate::archived`]).
pub fn is_archive(path: &std::path::Path) -> bool {
    let name = path.file_name().map(|name| name.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    [".tar", ".tar.gz", ".tgz", ".zip"].iter().any(|ending| name.ends_with(ending))
}

/// A package's folder, its manifest, or its archive, read and checked here as installing it reads it, with no
/// daemon asked and nothing installed (`mw package check`, the step the guide's *Making one, step by step* checks
/// with): what it brings, its version and its SHA-256, in sentences; or every problem, each where it is, and
/// nothing else.
pub fn checked(given: &std::path::Path) -> Result<String, String> {
    let (source, beside, sha256) = if is_archive(given) {
        let bytes = std::fs::read(given).map_err(|err| format!("cannot read {}: {err}", given.display()))?;
        let unpacked = crate::archived::unpack(&bytes)?;
        let sha = format!("{}, the archive's, as `sha256sum` says it", crate::origin::sha256(&bytes));
        (unpacked.manifest, unpacked.beside, sha)
    } else {
        let manifest = if given.is_dir() { given.join(MANIFEST) } else { given.to_path_buf() };
        let source = std::fs::read_to_string(&manifest).map_err(|err| {
            format!(
                "cannot read {}: {err}. A package is a folder with an `{}` in it, or an archive of one.",
                manifest.display(),
                MANIFEST
            )
        })?;
        let beside = beside(manifest.parent().unwrap_or(std::path::Path::new(".")));
        let sha = format!("{}, of its files hashed as one", crate::origin::files(&source, &beside));
        (source, beside, sha)
    };
    let read = Extension::load_package(&source, &beside)
        .map_err(|problems| format!("the package does not check:\n  {}", problems.join("\n  ")))?;
    let mut brings = Vec::new();
    if read.agent {
        brings.push(format!("an agent, which runs `{}`", read.program));
    }
    if !read.actions.is_empty() {
        let named: Vec<&str> = read.actions.keys().map(String::as_str).collect();
        brings.push(format!("the actions {}", named.join(", ")));
    }
    if !read.behaviours.is_empty() {
        let named: Vec<&str> = read.behaviours.keys().map(String::as_str).collect();
        brings.push(format!("the blueprints {}", named.join(", ")));
    }
    let version = match &read.versioned.version {
        Some(version) => format!("Its version is {version}. "),
        None => String::new(),
    };
    Ok(format!(
        "`{}` checks: it brings {}. Installing it takes `admin` (`{} package add {} --sha256 <hex>`).\n{version}Its \
         SHA-256 is {sha256}.",
        read.name,
        brings.join("; "),
        brand::CLI,
        given.display()
    ))
}
