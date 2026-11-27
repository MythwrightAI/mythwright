//! The behaviours the factory keeps: each version a row of the factory's
//! small durable state, written with what is said of it in one write, and
//! each found again by name and version for whoever asks one.
//!
//! A version is one text: its row keeps the text whole, its kind, its
//! meta as it was read, who loaded it and when. Loading the same text
//! again under its version is nothing new; loading another text under a
//! version that is kept is refused. Which version is current is a row of
//! its own for each name, and is what a run that names no version asks;
//! a running instance names its version and keeps asking it whatever is
//! loaded since.
//!
//! What is kept is compiled again as it is first asked for after a
//! start (a few milliseconds, once the engine is), and held compiled for
//! the program after that.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, Behaviours, Kind, Loads};
use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};

use crate::said::{kind_of, kind_word, meta_json};

/// Where each version's row is kept, by `name@version`.
pub const VERSIONS: &str = "behaviours";
/// Where the version that is current is kept, by name.
pub const CURRENT: &str = "behaviours.current";

/// One version as it is kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    pub name: String,
    pub version: String,
    pub kind: Kind,
    pub source: String,
    pub meta: Value,
    pub by: Option<String>,
    pub at: i64,
    /// Which of its name's versions it is, counted from one as they were loaded.
    pub nth: u64,
}

impl Version {
    fn kept(&self) -> Value {
        json!({
            "name": self.name, "version": self.version, "kind": kind_word(self.kind), "source": self.source,
            "meta": self.meta, "by": self.by, "at": self.at, "nth": self.nth,
        })
    }

    fn read(kept: &Value) -> Option<Version> {
        Some(Version {
            name: kept["name"].as_str()?.to_string(),
            version: kept["version"].as_str()?.to_string(),
            kind: kind_of(kept["kind"].as_str()?).ok()?,
            source: kept["source"].as_str()?.to_string(),
            meta: kept["meta"].clone(),
            by: kept["by"].as_str().map(str::to_string),
            at: kept["at"].as_i64().unwrap_or_default(),
            nth: kept["nth"].as_u64().unwrap_or_default(),
        })
    }

    /// The version as it is handed out: everything but its text.
    pub fn shown(&self, current: bool) -> Value {
        json!({
            "name": self.name, "version": self.version, "kind": kind_word(self.kind), "meta": self.meta,
            "by": self.by, "at": self.at, "nth": self.nth, "current": current,
        })
    }
}

fn key(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

/// What came of a load.
#[derive(Clone, Debug, PartialEq)]
pub struct Loaded {
    pub name: String,
    pub version: String,
    pub kind: Kind,
    /// Whether it is a version that was not kept before.
    pub new: bool,
}

/// The factory's keeper of behaviours.
pub struct Kept {
    journal: Journal,
    loads: Arc<dyn Loads>,
    /// Every version kept, by `name@version`, and which is current by name.
    rows: Mutex<(HashMap<String, Version>, HashMap<String, String>)>,
    /// Those compiled since the start, by `name@version`.
    compiled: Mutex<HashMap<String, Arc<dyn Behaviour>>>,
    /// Held from reading the rows to writing them, by each change: two
    /// loads at once of one name are one after the other.
    changing: tokio::sync::Mutex<()>,
}

impl Kept {
    /// The behaviours `journal` keeps, loaded by `loads` as each is asked.
    pub async fn open(journal: Journal, loads: Arc<dyn Loads>) -> Result<Kept> {
        let versions = journal.kv_list(VERSIONS).await?;
        let versions: HashMap<String, Version> =
            versions.iter().filter_map(|(at, kept)| Some((at.clone(), Version::read(kept)?))).collect();
        let current = journal.kv_list(CURRENT).await?;
        let current: HashMap<String, String> = current
            .into_iter()
            .filter_map(|(name, kept)| Some((name, kept["version"].as_str()?.to_string())))
            .collect();
        // What is current is compiled now, off the runner's tasks, so that
        // the first asking after a start does not compile the engine on the
        // run's own: a factory that keeps no behaviour pays nothing.
        let current_rows: Vec<Version> =
            current.iter().filter_map(|(name, version)| versions.get(&key(name, version)).cloned()).collect();
        let warmed = {
            let loads = loads.clone();
            tokio::task::spawn_blocking(move || {
                let loaded = current_rows
                    .iter()
                    .map(|row| (key(&row.name, &row.version), loads.load(row.kind, &row.source)));
                loaded.filter_map(|(at, loaded)| Some((at, loaded.ok()?))).collect::<HashMap<_, _>>()
            })
            .await
            .unwrap_or_default()
        };
        Ok(Kept {
            journal,
            loads,
            rows: Mutex::new((versions, current)),
            compiled: Mutex::new(warmed),
            changing: tokio::sync::Mutex::default(),
        })
    }

    /// Loads `source` as a behaviour of `kind`, keeps it as a version and
    /// makes it current, and says both, in one write: refused, in a
    /// sentence, where it cannot be loaded or says a version kept with
    /// another text.
    pub async fn load(&self, kind: Kind, source: &str, by: &Principal) -> Result<Loaded> {
        let loads = self.loads.clone();
        let text = source.to_string();
        let behaviour = tokio::task::spawn_blocking(move || loads.load(kind, &text))
            .await
            .map_err(|_| Error::internal("loading the behaviour stopped before it was done"))?
            .map_err(|why| Error::invalid(format!("the behaviour was not loaded: {why}")))?;
        let meta = behaviour.meta().clone();
        if meta.name.contains('/') {
            return Err(Error::invalid(format!(
                "a behaviour the factory keeps is called by a name with no `/`, and this one says `{}`: a name \
                 with one is the program's own (`std/…`)",
                meta.name
            )));
        }
        let at = key(&meta.name, &meta.version);
        let _turn = self.changing.lock().await;
        let (had, was, nth) = {
            let rows = self.rows.lock().expect("behaviours lock");
            let nth = rows.0.values().filter(|one| one.name == meta.name).count() as u64 + 1;
            (rows.0.get(&at).cloned(), rows.1.get(&meta.name).cloned(), nth)
        };
        if let Some(had) = &had
            && (had.source != source || had.kind != kind)
        {
            return Err(Error::conflict(format!(
                "`{}` is kept at version {} with another text: a version is one text. Say another version in its \
                 meta, or none, and its text's hash is its version",
                meta.name, meta.version
            )));
        }
        let row = Version {
            name: meta.name.clone(),
            version: meta.version.clone(),
            kind,
            source: source.to_string(),
            meta: meta_json(&meta),
            by: Some(by.actor()),
            at: self.journal.now_ms(),
            nth,
        };
        let new = had.is_none();
        let current = was.as_deref() != Some(&meta.version);
        if new || current {
            let (kept, name, version) = (row.kept(), row.name.clone(), row.version.clone());
            let loaded = json!({ "name": name, "version": version, "kind": kind_word(kind), "by": row.by });
            let said = json!({ "name": name, "version": version, "was": was, "by": row.by });
            let (at2, source) = (at.clone(), Source::actor(by.actor()));
            self.journal
                .write(move |writing| {
                    if new {
                        writing.keep(VERSIONS, &at2, &kept)?;
                        writing.say("behaviour.loaded", source.clone(), loaded)?;
                    }
                    if current {
                        writing.keep(CURRENT, &name, &json!({ "version": version }))?;
                        writing.say("behaviour.current", source, said)?;
                    }
                    Ok(())
                })
                .await?;
        }
        let mut rows = self.rows.lock().expect("behaviours lock");
        rows.0.entry(at.clone()).or_insert(row);
        rows.1.insert(meta.name.clone(), meta.version.clone());
        self.compiled.lock().expect("behaviours lock").insert(at, behaviour);
        Ok(Loaded { name: meta.name.clone(), version: meta.version.clone(), kind, new })
    }

    /// Makes `version` of `name` the one what begins from now on asks, and
    /// says so, in one write.
    pub async fn make_current(&self, name: &str, version: &str, by: &Principal) -> Result<()> {
        let _turn = self.changing.lock().await;
        let was = {
            let rows = self.rows.lock().expect("behaviours lock");
            if !rows.0.contains_key(&key(name, version)) {
                return Err(Error::not_found(self.unkept(&rows.0, name, Some(version))));
            }
            rows.1.get(name).cloned()
        };
        if was.as_deref() == Some(version) {
            return Ok(());
        }
        let by_actor = by.actor();
        let said = json!({ "name": name, "version": version, "was": was, "by": by_actor });
        let (name2, version2, source) = (name.to_string(), version.to_string(), Source::actor(by_actor));
        self.journal
            .write(move |writing| {
                writing.keep(CURRENT, &name2, &json!({ "version": version2 }))?;
                writing.say("behaviour.current", source, said).map(|_| ())
            })
            .await?;
        self.rows.lock().expect("behaviours lock").1.insert(name.to_string(), version.to_string());
        Ok(())
    }

    /// Every behaviour kept, by name: its current version and how many it has.
    pub fn list(&self) -> Vec<Value> {
        let rows = self.rows.lock().expect("behaviours lock");
        let mut names: Vec<&String> = rows.1.keys().collect();
        names.sort();
        names
            .into_iter()
            .map(|name| {
                let current = &rows.1[name];
                let row = &rows.0[&key(name, current)];
                let versions = rows.0.values().filter(|one| &one.name == name).count();
                json!({ "name": name, "current": current, "kind": kind_word(row.kind), "versions": versions, "meta": row.meta })
            })
            .collect()
    }

    /// Every version of `name`, the first loaded first.
    pub fn versions(&self, name: &str) -> Result<Vec<Value>> {
        let rows = self.rows.lock().expect("behaviours lock");
        let mut versions: Vec<&Version> = rows.0.values().filter(|one| one.name == name).collect();
        if versions.is_empty() {
            return Err(Error::not_found(self.unkept(&rows.0, name, None)));
        }
        versions.sort_by_key(|one| one.nth);
        let current = rows.1.get(name);
        Ok(versions.into_iter().map(|one| one.shown(current == Some(&one.version))).collect())
    }

    /// The text of `version` of `name` (its current one, for none).
    pub fn source(&self, name: &str, version: Option<&str>) -> Result<String> {
        let rows = self.rows.lock().expect("behaviours lock");
        let version = version.map(str::to_string).or_else(|| rows.1.get(name).cloned());
        version
            .and_then(|version| rows.0.get(&key(name, &version)))
            .map(|row| row.source.clone())
            .ok_or_else(|| Error::not_found(self.unkept(&rows.0, name, None)))
    }

    /// Asks `version` of `name` (its current one, for none) once with
    /// `view`, and reads its answer: nothing is done of it.
    pub async fn ask(&self, name: &str, version: Option<&str>, view: &Value) -> Result<Value> {
        let behaviour = self.find(name, version).map_err(Error::not_found)?;
        let view_read: behaviour::View = serde_json::from_value(view.clone())
            .map_err(|error| Error::invalid(format!("it is not a view: {error}")))?;
        let asked = view.clone();
        let came = tokio::task::spawn_blocking(move || {
            let answer = behaviour.next(&asked);
            (behaviour, answer)
        })
        .await
        .map_err(|_| Error::internal("asking the behaviour stopped before it was done"))?;
        let (behaviour, answer) = came;
        let meta = behaviour.meta();
        Ok(match answer {
            Err(failed) => json!({ "name": meta.name, "version": meta.version, "failed": failed.0 }),
            Ok(answer) => match behaviour::read(meta, &view_read, &answer) {
                Ok(_) => json!({ "name": meta.name, "version": meta.version, "answer": answer }),
                Err(why) => {
                    json!({ "name": meta.name, "version": meta.version, "answer": answer, "refused": why })
                }
            },
        })
    }

    fn unkept(&self, rows: &HashMap<String, Version>, name: &str, version: Option<&str>) -> String {
        let has: Vec<&str> =
            rows.values().filter(|one| one.name == name).map(|one| one.version.as_str()).collect();
        match (version, has.is_empty()) {
            (_, true) => {
                format!("no behaviour called `{name}` is kept here: load one with `mw behaviour load <file>`")
            }
            (Some(version), false) => {
                format!("`{name}` has no version {version} kept; it has {}", has.join(", "))
            }
            (None, false) => format!("`{name}` has no version that is current"),
        }
    }
}

impl Behaviours for Kept {
    fn find(&self, name: &str, version: Option<&str>) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let row = {
            let rows = self.rows.lock().expect("behaviours lock");
            let asked = version.map(str::to_string).or_else(|| rows.1.get(name).cloned());
            match asked.and_then(|asked| rows.0.get(&key(name, &asked)).cloned()) {
                Some(row) => row,
                None => return Err(self.unkept(&rows.0, name, version)),
            }
        };
        let at = key(&row.name, &row.version);
        if let Some(found) = self.compiled.lock().expect("behaviours lock").get(&at) {
            return Ok(found.clone());
        }
        let loaded = self.loads.load(row.kind, &row.source)?;
        self.compiled.lock().expect("behaviours lock").insert(at, loaded.clone());
        Ok(loaded)
    }
}
