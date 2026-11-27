//! The behaviours that ship written as JavaScript: texts built into the
//! program (`behaviours/std/`, handed here by `behaviours::SCRIPTS`), each
//! compiled the first time something asks for it by name and held
//! compiled for the program after that.
//!
//! What ships in JavaScript is what a team is likely to copy and change:
//! the text is the same a person loads as their own (`mw behaviour load`),
//! under a name of their own. Nothing is compiled for a program that
//! never asks one, so a factory that runs none pays nothing for them.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, Behaviours, Kind, Loads};

/// The behaviours that ship as texts, found by name.
pub struct Scripts {
    texts: BTreeMap<&'static str, &'static str>,
    loads: Arc<dyn Loads>,
    compiled: Mutex<BTreeMap<String, Arc<dyn Behaviour>>>,
}

impl Scripts {
    /// The texts `texts` (each its name and its text), loaded by `loads`.
    pub fn new(texts: &[(&'static str, &'static str)], loads: Arc<dyn Loads>) -> Scripts {
        Scripts { texts: texts.iter().copied().collect(), loads, compiled: Mutex::new(BTreeMap::new()) }
    }

    /// The names of those that ship.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.texts.keys().copied()
    }

    /// The behaviour `name`, compiled once.
    pub fn compiled(&self, name: &str) -> Result<Arc<dyn Behaviour>, String> {
        let Some(text) = self.texts.get(name) else {
            return Err(format!("there is no behaviour called `{name}`"));
        };
        // Held while it is compiled: two askings at once compile it once.
        let mut compiled = self.compiled.lock().expect("scripts lock");
        if let Some(found) = compiled.get(name) {
            return Ok(found.clone());
        }
        let loaded = self
            .loads
            .load(Kind::Script, text)
            .map_err(|why| format!("the behaviour `{name}` that ships could not be loaded: {why}"))?;
        if loaded.meta().name != name {
            return Err(format!(
                "the behaviour that ships as `{name}` calls itself `{}`, and a text is called what it ships as",
                loaded.meta().name
            ));
        }
        compiled.insert(name.to_string(), loaded.clone());
        Ok(loaded)
    }
}

impl Behaviours for Scripts {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let found = self.compiled(name)?;
        match version {
            Some(asked) if asked != found.meta().version => Err(format!(
                "there is no version {asked} of the behaviour `{name}`; there is {}",
                found.meta().version
            )),
            _ => Ok(found),
        }
    }
}
