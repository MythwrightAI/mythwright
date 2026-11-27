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
    /// The behaviour `name` at `version`; where no version is said, the
    /// latest, by number where versions are numbers.
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let Some(versions) = self.by_name.get(name) else {
            return Err(format!("there is no behaviour called `{name}`"));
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
                "there is no version {} of the behaviour `{name}`; there is {}",
                version.unwrap_or_default(),
                there.join(", ")
            )
        })
    }
}
