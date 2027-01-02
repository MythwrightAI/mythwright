//! The behaviours a program has of its own, found by name and version.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{Behaviour, Behaviours};

/// Behaviours by name, each with every version there is of it here.
#[derive(Clone, Default)]
pub struct Shipped {
    by_name: BTreeMap<String, BTreeMap<String, Arc<dyn Behaviour>>>,
}

impl Shipped {
    pub fn new() -> Shipped {
        Shipped::default()
    }

    /// Adds `behaviour` under its name and version. One already there
    /// under both is replaced.
    pub fn add(&mut self, behaviour: Arc<dyn Behaviour>) {
        let meta = behaviour.meta();
        let versions = self.by_name.entry(meta.name.clone()).or_default();
        versions.insert(meta.version.clone(), behaviour);
    }

    /// Every behaviour, by name and then version.
    pub fn all(&self) -> impl Iterator<Item = &Arc<dyn Behaviour>> {
        self.by_name.values().flat_map(BTreeMap::values)
    }
}

impl Behaviours for Shipped {
    fn ships(&self, name: &str, version: &str) -> bool {
        self.by_name.get(name).is_some_and(|versions| versions.contains_key(version))
    }

    /// The behaviour `name` at `version`; where no version is said, the
    /// latest, by number where versions are numbers.
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let Some(versions) = self.by_name.get(name) else {
            return Err(format!("there is no blueprint called `{name}`"));
        };
        let found = match version {
            Some(version) => versions.get(version),
            None => versions
                .iter()
                .max_by_key(|(version, _)| (version.parse::<u64>().ok(), *version))
                .map(|(_, one)| one),
        };
        found.cloned().ok_or_else(|| {
            let there: Vec<&str> = versions.keys().map(String::as_str).collect();
            format!(
                "there is no version {} of the blueprint `{name}`; there is {}",
                version.unwrap_or_default(),
                there.join(", ")
            )
        })
    }
}

/// Behaviours found in several places, the first that has a name
/// answering for it, in the order given: the factory's keeper first (what
/// a project or the factory loaded, under a name of its own or of one that
/// ships), then what ships in Rust, in JavaScript and with the packages.
/// A version is one text wherever it is kept, so a name and a version is
/// found by whichever has it. Where none has it, what is said is the
/// sentence of the last that has the name, whose versions it lists, or
/// else that there is none.
#[derive(Clone, Default)]
pub struct Among(pub Vec<Arc<dyn Behaviours>>);

impl Among {
    fn first(
        &self,
        name: &str,
        found: impl Fn(&dyn Behaviours) -> Result<Arc<dyn Behaviour>, String>,
    ) -> Result<Arc<dyn Behaviour>, String> {
        let mut why = None;
        for one in &self.0 {
            match found(one.as_ref()) {
                Ok(found) => return Ok(found),
                Err(said) if !said.contains("no blueprint called") => why = Some(said),
                Err(said) => {
                    why.get_or_insert(said);
                }
            }
        }
        Err(why.unwrap_or_else(|| format!("there is no blueprint called `{name}`")))
    }
}

impl Behaviours for Among {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        self.first(name, |one| one.find(name, version))
    }

    fn find_for(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> Result<Arc<dyn Behaviour>, String> {
        self.first(name, |one| one.find_for(project, name, version))
    }

    fn loaded(&self, name: &str, version: &str) -> bool {
        self.0.iter().any(|one| one.loaded(name, version))
    }

    /// Asked of the first that has it, which is the one that answers for it.
    fn ships(&self, name: &str, version: &str) -> bool {
        let found = self.0.iter().find(|one| one.find(name, Some(version)).is_ok());
        found.is_some_and(|one| one.ships(name, version))
    }

    fn hidden_from(&self, name: &str, version: &str, who: &kernel::Principal) -> bool {
        self.0.iter().any(|one| one.hidden_from(name, version, who))
    }
}
