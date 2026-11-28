//! The behaviours that packages bring, written as JavaScript in the
//! package (`behaviours/<name>.js`, named in its manifest), found under the
//! package's name (`<package>/<name>`) while the package is installed.
//!
//! What a package does with somebody else's service is what people are
//! likely to change, so it is a script they can read and copy, shipped with
//! the package and run by the same host as everything loaded. Each version
//! a package has brought is kept as the factory's own behaviours are (a row
//! of its small durable state, written with what is said of it in one
//! write), so that an instance started on a version goes on asking that
//! version after the package is updated, or taken away. A name alone finds
//! the version the package installed now brings; a version that is kept is
//! one text, and a package that brings another text under it is refused.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, Behaviours, Kind, Loads};
use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::json;

use crate::said::kind_word;

/// Where each version a package brought is kept, by `name@version`.
pub const BROUGHT: &str = "behaviours.brought";

/// The text of a behaviour the packages installed now bring, by its name.
pub type Texts = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// The behaviours the packages bring, as the runner finds them.
pub struct Brought {
    journal: Journal,
    loads: Arc<dyn Loads>,
    texts: Texts,
    /// Every version kept, its text by `name@version`.
    kept: Mutex<HashMap<String, String>>,
    /// Those compiled since the start, by `name@version`.
    compiled: Mutex<HashMap<String, Arc<dyn Behaviour>>>,
    /// Held from reading the rows to writing them.
    changing: tokio::sync::Mutex<()>,
}

fn key(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

impl Brought {
    /// The versions `journal` keeps, and `texts` for what the packages
    /// installed bring now; loaded by `loads` as each is asked.
    pub async fn open(journal: Journal, loads: Arc<dyn Loads>, texts: Texts) -> Result<Brought> {
        let rows = journal.kv_list(BROUGHT).await?;
        let kept = rows
            .into_iter()
            .filter_map(|(at, row)| Some((at, row["source"].as_str()?.to_string())))
            .collect();
        Ok(Brought {
            journal,
            loads,
            texts,
            kept: Mutex::new(kept),
            compiled: Mutex::new(HashMap::new()),
            changing: tokio::sync::Mutex::default(),
        })
    }

    /// Loads each of `behaviours` (a name a package finds it by, and its
    /// text) and keeps each version not kept before, saying so, in one
    /// write: refused, in a sentence and with nothing kept, where one does
    /// not load, calls itself by another name, or says a version kept with
    /// another text. Texts kept already are not loaded again.
    pub async fn keep(&self, behaviours: &[(String, String)], by: Option<&Principal>) -> Result<()> {
        let _turn = self.changing.lock().await;
        let fresh: Vec<(String, String)> = {
            let kept = self.kept.lock().expect("brought lock");
            behaviours
                .iter()
                .filter(|(name, text)| {
                    !kept.iter().any(|(at, had)| had == text && at.starts_with(&format!("{name}@")))
                })
                .cloned()
                .collect()
        };
        if fresh.is_empty() {
            return Ok(());
        }
        let loads = self.loads.clone();
        let loaded = tokio::task::spawn_blocking(move || {
            fresh
                .into_iter()
                .map(|(name, text)| {
                    let loaded = loads.load(Kind::Script, &text);
                    (name, text, loaded)
                })
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|_| Error::internal("loading the package's behaviours stopped before it was done"))?;
        let mut rows = Vec::new();
        for (name, text, loaded) in loaded {
            let behaviour = loaded.map_err(|why| {
                Error::invalid(format!("the package's behaviour `{name}` does not load: {why}"))
            })?;
            let meta = behaviour.meta();
            if meta.name != name {
                return Err(Error::invalid(format!(
                    "the package's behaviour `{name}` calls itself `{}`, and a behaviour is called what the package \
                     names it",
                    meta.name
                )));
            }
            let at = key(&name, &meta.version);
            if let Some(had) = self.kept.lock().expect("brought lock").get(&at)
                && had != &text
            {
                return Err(Error::conflict(format!(
                    "`{name}` was brought at version {} with another text: a version is one text. Give the new \
                     text the next version in its meta",
                    meta.version
                )));
            }
            rows.push((at, name, meta.version.clone(), text, behaviour.clone()));
        }
        let by = by.map(Principal::actor);
        let source = match &by {
            Some(actor) => Source::actor(actor.clone()),
            None => Source::actor("system"),
        };
        let (at_ms, written) = (self.journal.now_ms(), rows.clone());
        let by_said = by.clone();
        self.journal
            .write(move |writing| {
                for (at, name, version, text, _) in &written {
                    let row = json!({ "name": name, "version": version, "source": text, "by": by_said, "at": at_ms });
                    writing.keep(BROUGHT, at, &row)?;
                    let said = json!({ "name": name, "version": version, "kind": kind_word(Kind::Script), "by": by_said });
                    writing.say("behaviour.loaded", source.clone(), said)?;
                }
                Ok(())
            })
            .await?;
        let mut kept = self.kept.lock().expect("brought lock");
        let mut compiled = self.compiled.lock().expect("brought lock");
        for (at, _, _, text, behaviour) in rows {
            kept.insert(at.clone(), text);
            compiled.insert(at, behaviour);
        }
        Ok(())
    }

    /// `text` loaded as the behaviour `name`, compiled once a version.
    fn compiled(&self, name: &str, text: &str) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let at = self
            .kept
            .lock()
            .expect("brought lock")
            .iter()
            .find(|(at, had)| *had == text && at.starts_with(&format!("{name}@")))
            .map(|(at, _)| at.clone());
        if let Some(found) = at.and_then(|at| self.compiled.lock().expect("brought lock").get(&at).cloned()) {
            return Ok(found);
        }
        let loaded = self.loads.load(Kind::Script, text)?;
        if loaded.meta().name != name {
            return Err(format!(
                "the package's behaviour `{name}` calls itself `{}`, and a behaviour is called what the package names \
                 it",
                loaded.meta().name
            ));
        }
        let at = key(name, &loaded.meta().version);
        self.compiled.lock().expect("brought lock").insert(at, loaded.clone());
        Ok(loaded)
    }
}

impl Behaviours for Brought {
    fn find(&self, name: &str, version: Option<&str>) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let now = (self.texts)(name);
        if let Some(text) = &now {
            let found = self.compiled(name, text)?;
            if version.is_none_or(|asked| asked == found.meta().version) {
                return Ok(found);
            }
        }
        let Some(asked) = version else { return Err(format!("there is no behaviour called `{name}`")) };
        let at = key(name, asked);
        if let Some(found) = self.compiled.lock().expect("brought lock").get(&at) {
            return Ok(found.clone());
        }
        let kept = self.kept.lock().expect("brought lock").get(&at).cloned();
        match (kept, now) {
            (Some(text), _) => self.compiled(name, &text),
            (None, Some(_)) => {
                Err(format!("there is no version {asked} of the behaviour `{name}` its package brought"))
            }
            (None, None) => Err(format!("there is no behaviour called `{name}`")),
        }
    }
}
