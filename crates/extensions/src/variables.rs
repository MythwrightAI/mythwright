//! The variables of the person's environment a package's program may take
//! (`variables` of its manifest; card 1188, decision 0027).
//!
//! A package's program run for one of its actions starts from a clean
//! environment, as everything the factory starts for a project does
//! (`hosting::clean_keeping`): what any program needs, what the
//! application tells it, and the key its blueprint hands it. Of the rest
//! of the environment the daemon was started in, it is handed only the
//! variables its manifest names here, and those are said where the
//! package is added and listed: a package somebody else wrote does not
//! quietly receive every secret of whoever installed it. A grant list
//! fails closed, where a list of what to keep out could never be whole.

use serde_json::Value;

use crate::checked::Check;

/// Whether `name` could name a variable on every system: letters, digits
/// and `_`, not starting with a digit.
fn named(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|next| next.is_ascii_alphanumeric() || next == '_')
}

/// Whether the application sets `name` itself for what it starts, or takes
/// it out: where the daemon and its program are, the profile's name and the
/// environment's, and its own (`<PREFIX>_…`, among them its credentials).
fn the_applications(name: &str) -> bool {
    let own = [hosting::ADDRESS_ENV, hosting::PROGRAM_ENV, hosting::PROFILE_ENV, hosting::ENVIRONMENT_ENV];
    let prefix = format!("{}_", brand::ENV_PREFIX);
    own.iter().any(|set| set.eq_ignore_ascii_case(name))
        || name.to_ascii_uppercase().starts_with(&prefix.to_ascii_uppercase())
}

/// Reads `variables`: a list of the names of variables, each said once,
/// none the application's own. Everything wrong is said, each in a sentence.
pub(crate) fn read(check: &mut Check, value: Option<&Value>) -> Vec<String> {
    let items = match value {
        None | Some(Value::Null) => return Vec::new(),
        Some(Value::Array(items)) => items,
        Some(_) => {
            check.problem(
                "variables",
                "must be a list of the variables its program may take from the environment of whoever runs \
                 the daemon, such as [EXAMPLE_TOKEN]",
            );
            return Vec::new();
        }
    };
    let mut names: Vec<String> = Vec::new();
    for item in items {
        let Some(name) = item.as_str().map(str::trim) else {
            check.problem("variables", format!("lists {item}, which is not a variable's name"));
            continue;
        };
        if !named(name) {
            check.problem(
                "variables",
                format!(
                    "lists `{name}`, which is not a variable's name: letters, digits and `_`, not starting \
                     with a digit"
                ),
            );
        } else if the_applications(name) {
            check.problem(
                "variables",
                format!(
                    "lists `{name}`, which the application sets itself for what it starts, or keeps from it: \
                     take it out"
                ),
            );
        } else if names.iter().any(|said| said.eq_ignore_ascii_case(name)) {
            check.problem("variables", format!("lists `{name}` twice"));
        } else {
            names.push(name.to_string());
        }
    }
    names
}
