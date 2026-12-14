//! What a package says of its own version and of what it needs (`version`
//! and `requires` of its manifest), and whether a program and the packages
//! installed beside it meet that, each miss a sentence.
//!
//! ```yaml
//! version: 1.2.0
//! requires:
//!   version: ">= 0.5"            # of the program it is installed into
//!   packages:
//!     tracker: ">= 1.0, < 2"     # another package, at a version
//!     helper: "*"                # another package, at any version
//! ```
//!
//! What is checked is said as it is installed: one whose needs are not met
//! is refused, and so is one put in place of a package another installed
//! one needs at a version it is not, and nothing is installed
//! (`agents::Agents::add_package_from`). Several installed in one step are
//! checked against each other as if all were in place, and against the
//! packages left as they are ([`unmet_together`]): where one of them is
//! not met, none is installed.

use std::collections::BTreeMap;

use kernel::versions::{self, Version};
use serde_json::{Value, json};

use crate::checked::Check;
use crate::reading::expr;

/// A package's version and what it needs, as its manifest says them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Versioned {
    /// Its own version, as written (`1.2.0`); none where it says none.
    pub version: Option<String>,
    /// What it needs of the program's version, as written (`>= 0.5`).
    pub program: Option<String>,
    /// Each package it needs, and what it needs of that one's version (`*` for any).
    pub packages: BTreeMap<String, String>,
}

/// Reads `version` and `requires`, each wrong thing said where it is.
pub(crate) fn read(check: &mut Check, version: Option<&Value>, requires: Option<&Value>) -> Versioned {
    let mut read = Versioned::default();
    match version {
        None | Some(Value::Null) => {}
        Some(Value::String(text)) => match versions::version(text) {
            Ok(_) => read.version = Some(text.trim().to_string()),
            Err(why) => check.problem("version", format!("cannot be read: {why}")),
        },
        Some(_) => check.problem("version", "must be three numbers with dots between, such as 1.2.0"),
    }
    let Some(requires) = requires.filter(|value| !value.is_null()) else { return read };
    let Some(map) = check.fields("requires", requires, &["version", "packages"]) else { return read };
    let wanted = |check: &mut Check, at: &str, value: &Value| -> Option<String> {
        let Some(text) = value.as_str() else {
            check.problem(at, "must be what is wanted of a version in quotes, such as \">= 1.2\", or \"*\"");
            return None;
        };
        match versions::wanted(text) {
            Ok(_) => Some(text.trim().to_string()),
            Err(why) => {
                check.problem(at, format!("cannot be read: {why}"));
                None
            }
        }
    };
    if let Some(value) = map.get("version").filter(|value| !value.is_null()) {
        read.program = wanted(check, "requires.version", value);
    }
    match map.get("packages") {
        None | Some(Value::Null) => {}
        Some(Value::Object(packages)) => {
            for (name, value) in packages {
                let at = format!("requires.packages.{name}");
                if *name != expr::slug(name) {
                    check.problem(&at, "must be a package's name: lowercase letters, digits and dashes");
                } else if let Some(text) = wanted(check, &at, value) {
                    read.packages.insert(name.clone(), text);
                }
            }
        }
        Some(_) => check.problem(
            "requires.packages",
            "must be a mapping from each package needed to what is wanted of its version, such as \
             `tracker: \">= 1.0\"`",
        ),
    }
    read
}

impl Versioned {
    /// What it says, as it is listed: its version and what it needs.
    pub fn listed(&self) -> (Value, Value) {
        let requires = match (&self.program, self.packages.is_empty()) {
            (None, true) => Value::Null,
            _ => json!({ "version": self.program, "packages": self.packages }),
        };
        (json!(self.version), requires)
    }

    /// What of its needs `program` (the program's version) and the packages
    /// installed do not meet, each a sentence; nothing where all are met.
    /// `installed` says, of a package's name, whether it is installed and
    /// at what version (none where its manifest says none).
    pub fn unmet(
        &self,
        name: &str,
        program: &str,
        installed: &dyn Fn(&str) -> Option<Option<String>>,
    ) -> Vec<String> {
        self.unmet_beside(name, program, installed, &|_| None)
    }

    /// The same, with the packages installed with it in one step (`with`,
    /// said as `installed` is) taken in place of those of their names that
    /// are installed: what it needs of one of them is said of the one
    /// installed with it.
    pub fn unmet_beside(
        &self,
        name: &str,
        program: &str,
        installed: &dyn Fn(&str) -> Option<Option<String>>,
        with: &dyn Fn(&str) -> Option<Option<String>>,
    ) -> Vec<String> {
        let mut unmet = Vec::new();
        let read = |text: &str| versions::wanted(text).ok();
        if let Some(wanted) = self.program.as_deref()
            && let Some(rule) = read(wanted)
            && !versions::version(program).is_ok_and(|have| rule.meets(&have))
        {
            unmet.push(format!(
                "`{name}` needs {} at {wanted}, and this is {program}: install a version of `{name}` made for \
                 this one, or the program it needs",
                brand::DISPLAY
            ));
        }
        for (needed, wanted) in &self.packages {
            let Some(rule) = read(wanted) else { continue };
            if let Some(given) = with(needed) {
                match given {
                    None if !rule.all.is_empty() => unmet.push(format!(
                        "`{name}` needs `{needed}` at {wanted}, and the `{needed}` installed with it says no \
                         version: install one that says it"
                    )),
                    Some(have) if !versions::version(&have).is_ok_and(|have: Version| rule.meets(&have)) => {
                        unmet.push(format!(
                            "`{name}` needs `{needed}` at {wanted}, and the `{needed}` installed with it is \
                             {have}: install versions of the two that meet each other"
                        ))
                    }
                    _ => {}
                }
                continue;
            }
            match installed(needed) {
                None => unmet.push(format!(
                    "`{name}` needs the package `{needed}` ({wanted}), which is not installed: install it first \
                     (`{} package add`)",
                    brand::CLI
                )),
                Some(None) if !rule.all.is_empty() => unmet.push(format!(
                    "`{name}` needs `{needed}` at {wanted}, and the `{needed}` installed says no version: \
                     install one that says it"
                )),
                Some(Some(have)) if !versions::version(&have).is_ok_and(|have: Version| rule.meets(&have)) => {
                    unmet.push(format!(
                        "`{name}` needs `{needed}` at {wanted}, and `{needed}` {have} is installed: install a \
                         version of `{needed}` that meets it first"
                    ))
                }
                Some(_) => {}
            }
        }
        unmet
    }

    /// Whether `version` of the package `needed` (none where it says none),
    /// put in place of the one installed, would still meet what this package,
    /// `name`, needs of it: a sentence where it would not, as a removal of
    /// one it needs is refused; none where it would, or where this needs
    /// nothing of `needed`.
    pub fn broken_by(&self, name: &str, needed: &str, version: Option<&str>) -> Option<String> {
        let wanted = self.packages.get(needed)?;
        let rule = versions::wanted(wanted).ok()?;
        if rule.all.is_empty() {
            return None;
        }
        let given = match version {
            None => format!("a `{needed}` that says no version"),
            Some(have) if versions::version(have).is_ok_and(|have: Version| rule.meets(&have)) => {
                return None;
            }
            Some(have) => format!("`{needed}` {have}"),
        };
        Some(format!(
            "{given} would not meet what `{name}` needs of it, `{needed}` at {wanted}, which `{name}` says in its \
             `requires`: install a version of `{needed}` that does, or update or remove `{name}` first"
        ))
    }
}

/// What of the needs of packages installed together in one step is not
/// met, each a sentence: each of `together` (by its name) asked as if all
/// of them were already in place, beside the packages `installed` that
/// are not among them; and each of those asked whether one of the set
/// would break what it needs. Nothing where all are met.
pub fn unmet_together(
    together: &[(&str, &Versioned)],
    program: &str,
    installed: &[(&str, &Versioned)],
) -> Vec<String> {
    let with = |name: &str| together.iter().find(|(one, _)| *one == name).map(|(_, it)| it.version.clone());
    let left = |name: &str| installed.iter().find(|(one, _)| *one == name).map(|(_, it)| it.version.clone());
    let mut unmet = Vec::new();
    for (name, versioned) in together {
        unmet.extend(versioned.unmet_beside(name, program, &left, &with));
    }
    for (name, versioned) in installed.iter().filter(|(name, _)| with(name).is_none()) {
        for (needed, given) in together {
            unmet.extend(versioned.broken_by(name, needed, given.version.as_deref()));
        }
    }
    unmet
}
