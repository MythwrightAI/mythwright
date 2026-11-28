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

use std::collections::{BTreeMap, HashMap};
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
    /// The words files each version reads (its meta's `words`), by
    /// `name@version`, from the package's `behaviours/prompts/`.
    words: Mutex<HashMap<String, BTreeMap<String, String>>>,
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
        let words = rows
            .iter()
            .map(|(at, row)| (at.clone(), serde_json::from_value(row["words"].clone()).unwrap_or_default()))
            .collect();
        let kept = rows
            .into_iter()
            .filter_map(|(at, row)| Some((at, row["source"].as_str()?.to_string())))
            .collect();
        Ok(Brought {
            journal,
            loads,
            texts,
            kept: Mutex::new(kept),
            words: Mutex::new(words),
            compiled: Mutex::new(HashMap::new()),
            changing: tokio::sync::Mutex::default(),
        })
    }

    /// Loads each of `behaviours` (a name a package finds it by, and its
    /// text) and keeps each version not kept before, with the words files
    /// of `words` it reads, saying so, in one write: refused, in a sentence
    /// and with nothing kept, where one does not load, calls itself by
    /// another name, reads a words file the package has not, or says a
    /// version kept with another text or other words. Texts kept already
    /// with the same words are not loaded again.
    pub async fn keep(
        &self,
        behaviours: &[(String, String)],
        words: &BTreeMap<String, String>,
        by: Option<&Principal>,
    ) -> Result<()> {
        let _turn = self.changing.lock().await;
        let fresh: Vec<(String, String)> = {
            let kept = self.kept.lock().expect("brought lock");
            let read = self.words.lock().expect("brought lock");
            behaviours
                .iter()
                .filter(|(name, text)| {
                    !kept.iter().any(|(at, had)| {
                        had == text
                            && at.starts_with(&format!("{name}@"))
                            && read.get(at).is_none_or(|had| {
                                had.iter().all(|(file, text)| words.get(file) == Some(text))
                            })
                    })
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
            let mut read = BTreeMap::new();
            for file in &meta.words {
                let Some(said) = words.get(file) else {
                    return Err(Error::invalid(format!(
                        "the package's behaviour `{name}` reads the words file `{file}`, which the package has \
                         not: it is a file of its `behaviours/prompts/`"
                    )));
                };
                read.insert(file.clone(), said.clone());
            }
            let at = key(&name, &meta.version);
            let had_words = self.words.lock().expect("brought lock").get(&at).cloned().unwrap_or_default();
            if let Some(had) = self.kept.lock().expect("brought lock").get(&at)
                && (had != &text || had_words != read)
            {
                return Err(Error::conflict(format!(
                    "`{name}` was brought at version {} with another text, or other words: a version is one text. \
                     Give the new text the next version in its meta",
                    meta.version
                )));
            }
            rows.push((at, name, meta.version.clone(), text, read, behaviour.clone()));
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
                for (at, name, version, text, words, _) in &written {
                    let row = json!({
                        "name": name, "version": version, "source": text, "by": by_said, "at": at_ms, "words": words,
                    });
                    writing.keep(BROUGHT, at, &row)?;
                    let said = json!({ "name": name, "version": version, "kind": kind_word(Kind::Script), "by": by_said });
                    writing.say("behaviour.loaded", source.clone(), said)?;
                }
                Ok(())
            })
            .await?;
        let mut kept = self.kept.lock().expect("brought lock");
        let mut compiled = self.compiled.lock().expect("brought lock");
        let mut read = self.words.lock().expect("brought lock");
        for (at, _, _, text, words, behaviour) in rows {
            kept.insert(at.clone(), text);
            read.insert(at.clone(), words);
            compiled.insert(at, behaviour);
        }
        Ok(())
    }

    /// The words file `file` that `version` of `name` was brought with,
    /// where it was.
    pub fn words(&self, name: &str, version: &str, file: &str) -> Option<String> {
        self.words.lock().expect("brought lock").get(&key(name, version))?.get(file).cloned()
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
