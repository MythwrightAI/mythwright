//! The behaviours that ship written as JavaScript: texts built into the
//! program (`behaviours/std/`, handed here by `behaviours::SCRIPTS`), each
//! compiled the first time something asks for it by name and held
//! compiled for the program after that.
//!
//! What ships in JavaScript is what a team is likely to copy and change:
//! the text is the same a person loads as their own (`mw behaviour load`),
//! under a name of their own. Nothing is compiled for a program that
//! never asks one, so a factory that runs none pays nothing for them.
//!
//! Each ships at one version. A version it shipped at before may be named
//! as one it was (`was`): an instance begun under it is then answered by
//! what ships now, under the version it names, as a behaviour that ships
//! in Rust keeps a version it was (`std/reviewing` 18 beside 19).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, Behaviours, Kind, Loads};

/// The behaviours that ship as texts, found by name.
pub struct Scripts {
    texts: BTreeMap<&'static str, &'static str>,
    /// Each name, and the versions it shipped at before that are found still.
    was: BTreeMap<&'static str, Vec<&'static str>>,
    loads: Arc<dyn Loads>,
    compiled: Mutex<BTreeMap<String, Arc<dyn Behaviour>>>,
}

impl Scripts {
    /// The texts `texts` (each its name and its text), loaded by `loads`.
    pub fn new(texts: &[(&'static str, &'static str)], loads: Arc<dyn Loads>) -> Scripts {
        Scripts {
            texts: texts.iter().copied().collect(),
            was: BTreeMap::new(),
            loads,
            compiled: Mutex::new(BTreeMap::new()),
        }
    }

    /// The same, with versions each shipped at before found still (each a
    /// name and a version), answered by what ships now.
    pub fn was(mut self, was: &[(&'static str, &'static str)]) -> Scripts {
        for (name, version) in was {
            self.was.entry(name).or_default().push(version);
        }
        self
    }

    /// The names of those that ship.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.texts.keys().copied()
    }

    /// The behaviour `name`, compiled once.
    pub fn compiled(&self, name: &str) -> Result<Arc<dyn Behaviour>, String> {
        let Some(text) = self.texts.get(name) else {
            return Err(format!("there is no blueprint called `{name}`"));
        };
        // Held while it is compiled: two askings at once compile it once.
        let mut compiled = self.compiled.lock().expect("scripts lock");
        if let Some(found) = compiled.get(name) {
            return Ok(found.clone());
        }
        let loaded = self
            .loads
            .load(Kind::Script, text)
            .map_err(|why| format!("the blueprint `{name}` that ships could not be loaded: {why}"))?;
        if loaded.meta().name != name {
            return Err(format!(
                "the blueprint that ships as `{name}` calls itself `{}`, and a text is called what it ships as",
                loaded.meta().name
            ));
        }
        compiled.insert(name.to_string(), loaded.clone());
        Ok(loaded)
    }
}

impl Behaviours for Scripts {
    fn ships(&self, name: &str, version: &str) -> bool {
        self.find(name, Some(version)).is_ok()
    }

    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let found = self.compiled(name)?;
        match version {
            Some(asked) if self.was.get(name).is_some_and(|was| was.contains(&asked)) => {
                let mut meta = found.meta().clone();
                meta.version = asked.to_string();
                Ok(Arc::new(Was { meta, now: found }))
            }
            Some(asked) if asked != found.meta().version => Err(format!(
                "there is no version {asked} of the blueprint `{name}`; there is {}",
                found.meta().version
            )),
            _ => Ok(found),
        }
    }
}

/// What ships now, found under a version it shipped at before.
struct Was {
    meta: behaviour::Meta,
    now: Arc<dyn Behaviour>,
}

impl Behaviour for Was {
    fn meta(&self) -> &behaviour::Meta {
        &self.meta
    }

    fn next(&self, view: &serde_json::Value) -> Result<serde_json::Value, behaviour::Failed> {
        self.now.next(view)
    }

    fn next_spending(
        &self,
        view: &serde_json::Value,
    ) -> (Result<serde_json::Value, behaviour::Failed>, Option<u64>) {
        self.now.next_spending(view)
    }
}
