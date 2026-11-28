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
//! A project may keep its own under any name, a name that ships among
//! them (`std/lane-round`): what is current for the project is then what
//! begins there under that name, before the factory's and what ships,
//! and other projects go on as they were. Taken away, the name finds
//! the factory's or what ships again, for what begins from then; what
//! runs a version goes on with it, since versions are never taken away.
//! The factory may keep one under a name that ships too, for every
//! project. A version is one text wherever it is kept, and a version
//! that ships is never another text's: so a name and a version find one
//! behaviour, whoever asks.
//!
//! What is kept is compiled again as it is first asked for after a
//! start (a few milliseconds, once the engine is), and held compiled for
//! the program after that.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use behaviour::{Behaviour, Behaviours, Kind, Loads};
use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};

use crate::said::{kind_of, kind_word, meta_json};

/// Where each version's row is kept, by `name@version`.
pub const VERSIONS: &str = "behaviours";
/// Where the version that is current is kept, by name.
pub const CURRENT: &str = "behaviours.current";
/// Where the version a project runs under a name is kept, by the project
/// and the name (`shop std/lane-round`).
pub const OWN: &str = "behaviours.own";

fn own_key(project: &str, name: &str) -> String {
    format!("{project} {name}")
}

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
    /// The project it was first loaded for, where it was loaded for one.
    pub project: Option<String>,
}

impl Version {
    fn kept(&self) -> Value {
        json!({
            "name": self.name, "version": self.version, "kind": kind_word(self.kind), "source": self.source,
            "meta": self.meta, "by": self.by, "at": self.at, "nth": self.nth, "project": self.project,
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
            project: kept["project"].as_str().map(str::to_string),
        })
    }

    /// The version as it is handed out: everything but its text, with
    /// whether the factory makes it current and the projects that run it
    /// under its name.
    pub fn shown(&self, current: bool, projects: Vec<String>) -> Value {
        json!({
            "name": self.name, "version": self.version, "kind": kind_word(self.kind), "meta": self.meta,
            "by": self.by, "at": self.at, "nth": self.nth, "current": current, "project": self.project,
            "projects": projects,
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
    /// The project it is current for, where it was loaded for one.
    pub project: Option<String>,
    /// The version of what ships under its name that it is used in place
    /// of, where something ships under it.
    pub replaces: Option<String>,
}

/// What is asked of a load.
pub struct Loading<'a> {
    pub kind: Kind,
    pub source: &'a str,
    pub by: &'a Principal,
    /// The project it is loaded for, where it is that project's own.
    pub project: Option<&'a str>,
    /// What it is to be called, where that is said beside its text.
    pub name: Option<&'a str>,
    /// What is asked of what it says of itself before it is kept: that
    /// whoever loads it holds what running it takes, say.
    pub vouch: &'a (dyn Fn(&behaviour::Meta) -> Result<()> + Sync),
}

/// The rows the keeper holds in memory, as the journal has them.
#[derive(Default)]
struct Rows {
    /// Every version kept, by `name@version`.
    versions: HashMap<String, Version>,
    /// Which is current for the factory, by name.
    current: HashMap<String, String>,
    /// Which a project runs under a name, by the project and the name.
    own: HashMap<(String, String), String>,
}

/// The factory's keeper of behaviours.
pub struct Kept {
    journal: Journal,
    loads: Arc<dyn Loads>,
    /// What ships, by name: a name with a `/` is kept only as one of them
    /// is called, and never at a version one of them has.
    ships: OnceLock<Arc<dyn Behaviours>>,
    rows: Mutex<Rows>,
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
        let version_of = |kept: &Value| kept["version"].as_str().map(str::to_string);
        let current = journal.kv_list(CURRENT).await?;
        let current: HashMap<String, String> =
            current.into_iter().filter_map(|(name, kept)| Some((name, version_of(&kept)?))).collect();
        let own = journal.kv_list(OWN).await?;
        let own: HashMap<(String, String), String> = own
            .into_iter()
            .filter_map(|(_, kept)| {
                let (project, name) = (kept["project"].as_str()?, kept["name"].as_str()?);
                Some(((project.to_string(), name.to_string()), version_of(&kept)?))
            })
            .collect();
        // What is current is compiled now, off the runner's tasks, so that
        // the first asking after a start does not compile the engine on the
        // run's own: a factory that keeps no behaviour pays nothing.
        let current_rows: Vec<Version> = current
            .iter()
            .map(|(name, version)| key(name, version))
            .chain(own.iter().map(|((_, name), version)| key(name, version)))
            .collect::<std::collections::BTreeSet<String>>()
            .into_iter()
            .filter_map(|at| versions.get(&at).cloned())
            .collect();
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
            ships: OnceLock::new(),
            rows: Mutex::new(Rows { versions, current, own }),
            compiled: Mutex::new(warmed),
            changing: tokio::sync::Mutex::default(),
        })
    }

    /// Tells the keeper what ships, once: a behaviour loaded under one of
    /// its names is used in place of it. With nothing told, nothing ships.
    pub fn ships(&self, ships: Arc<dyn Behaviours>) {
        let _ = self.ships.set(ships);
    }

    /// What ships of `name`, where something does: its latest version.
    fn shipped(&self, name: &str) -> Option<String> {
        Some(self.shipped_of(name)?.meta().version.clone())
    }

    /// What ships under `name`, at its latest version, where something
    /// does: what a project's own or the factory's of the name is used in
    /// place of.
    pub fn shipped_of(&self, name: &str) -> Option<Arc<dyn Behaviour>> {
        self.ships.get()?.find(name, None).ok()
    }

    /// Loads `source` as a behaviour of `kind`, keeps it as a version and
    /// makes it current, and says both, in one write: refused, in a
    /// sentence, where it cannot be loaded or says a version kept with
    /// another text.
    pub async fn load(&self, kind: Kind, source: &str, by: &Principal) -> Result<Loaded> {
        self.load_in(Loading { kind, source, by, project: None, name: None, vouch: &|_| Ok(()) }).await
    }

    /// The same, made current for `project` alone where one is said (what
    /// begins there under its name from now on), refused where `name` is
    /// said and the text calls itself otherwise, and refused by `vouch`,
    /// shown what it says of itself, before anything is kept.
    pub async fn load_in(&self, loading: Loading<'_>) -> Result<Loaded> {
        let Loading { kind, source, by, project, name, vouch } = loading;
        let loads = self.loads.clone();
        let text = source.to_string();
        let behaviour = tokio::task::spawn_blocking(move || loads.load(kind, &text))
            .await
            .map_err(|_| Error::internal("loading the behaviour stopped before it was done"))?
            .map_err(|why| Error::invalid(format!("the behaviour was not loaded: {why}")))?;
        let meta = behaviour.meta().clone();
        if let Some(asked) = name.filter(|asked| *asked != meta.name) {
            return Err(Error::invalid(format!(
                "the text calls itself `{}`, and it was to be loaded as `{asked}`: say `name: \"{asked}\"` in its \
                 meta",
                meta.name
            )));
        }
        vouch(&meta)?;
        let replaces = self.shipped(&meta.name);
        if meta.name.contains('/') && replaces.is_none() {
            return Err(Error::invalid(format!(
                "`{}` is no behaviour that ships here: a behaviour of the factory's own or a project's own is \
                 called by a name with no `/`, or by the name of one that ships (`std/…`), which it is then used \
                 in place of",
                meta.name
            )));
        }
        if replaces.is_some()
            && let Some(ships) = self.ships.get()
            && ships.find(&meta.name, Some(&meta.version)).is_ok()
        {
            return Err(Error::conflict(format!(
                "`{}` ships at version {}, and a version is one text: say another version in its meta, or none, \
                 and its text's hash is its version",
                meta.name, meta.version
            )));
        }
        let at = key(&meta.name, &meta.version);
        let _turn = self.changing.lock().await;
        let (had, was, nth) = {
            let rows = self.rows.lock().expect("behaviours lock");
            let nth = rows.versions.values().filter(|one| one.name == meta.name).count() as u64 + 1;
            let was = match project {
                Some(project) => rows.own.get(&(project.to_string(), meta.name.clone())).cloned(),
                None => rows.current.get(&meta.name).cloned(),
            };
            (rows.versions.get(&at).cloned(), was, nth)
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
            project: project.map(str::to_string),
        };
        let new = had.is_none();
        let current = was.as_deref() != Some(&meta.version);
        if new || current {
            let (kept, name, version) = (row.kept(), row.name.clone(), row.version.clone());
            let loaded = json!({
                "name": name, "version": version, "kind": kind_word(kind), "by": row.by, "project": project,
                "replaces": replaces,
            });
            let said =
                json!({ "name": name, "version": version, "was": was, "by": row.by, "project": project });
            let (at2, source) = (at.clone(), Source::actor(by.actor()));
            let project = project.map(str::to_string);
            self.journal
                .write(move |writing| {
                    if new {
                        writing.keep(VERSIONS, &at2, &kept)?;
                        writing.say("behaviour.loaded", source.clone(), loaded)?;
                    }
                    if current {
                        let pointer = json!({ "version": version, "project": project, "name": name });
                        match &project {
                            Some(project) => writing.keep(OWN, &own_key(project, &name), &pointer)?,
                            None => writing.keep(CURRENT, &name, &json!({ "version": version }))?,
                        }
                        writing.say("behaviour.current", source, said)?;
                    }
                    Ok(())
                })
                .await?;
        }
        let mut rows = self.rows.lock().expect("behaviours lock");
        rows.versions.entry(at.clone()).or_insert(row);
        match project {
            Some(project) => rows.own.insert((project.to_string(), meta.name.clone()), meta.version.clone()),
            None => rows.current.insert(meta.name.clone(), meta.version.clone()),
        };
        self.compiled.lock().expect("behaviours lock").insert(at, behaviour);
        Ok(Loaded {
            name: meta.name.clone(),
            version: meta.version.clone(),
            kind,
            new,
            project: project.map(str::to_string),
            replaces,
        })
    }

    /// Makes `version` of `name` the one what begins from now on asks, and
    /// says so, in one write.
    pub async fn make_current(&self, name: &str, version: &str, by: &Principal) -> Result<()> {
        self.make_current_in(None, name, version, by).await
    }

    /// The same for `project` alone, where one is said: what begins there
    /// under `name` from now on.
    pub async fn make_current_in(
        &self,
        project: Option<&str>,
        name: &str,
        version: &str,
        by: &Principal,
    ) -> Result<()> {
        let _turn = self.changing.lock().await;
        let was = {
            let rows = self.rows.lock().expect("behaviours lock");
            if !rows.versions.contains_key(&key(name, version)) {
                return Err(Error::not_found(unkept(&rows.versions, name, Some(version))));
            }
            match project {
                Some(project) => rows.own.get(&(project.to_string(), name.to_string())).cloned(),
                None => rows.current.get(name).cloned(),
            }
        };
        if was.as_deref() == Some(version) {
            return Ok(());
        }
        let by_actor = by.actor();
        let said =
            json!({ "name": name, "version": version, "was": was, "by": by_actor, "project": project });
        let (name2, version2, source) = (name.to_string(), version.to_string(), Source::actor(by_actor));
        let project2 = project.map(str::to_string);
        self.journal
            .write(move |writing| {
                let pointer = json!({ "version": version2, "project": project2, "name": name2 });
                match &project2 {
                    Some(project) => writing.keep(OWN, &own_key(project, &name2), &pointer)?,
                    None => writing.keep(CURRENT, &name2, &json!({ "version": version2 }))?,
                }
                writing.say("behaviour.current", source, said).map(|_| ())
            })
            .await?;
        let mut rows = self.rows.lock().expect("behaviours lock");
        match project {
            Some(project) => rows.own.insert((project.to_string(), name.to_string()), version.to_string()),
            None => rows.current.insert(name.to_string(), version.to_string()),
        };
        Ok(())
    }

    /// Takes away what `project` (none: the factory) runs under `name`, and
    /// says so, in one write: what begins there from now on finds the
    /// factory's, or what ships. The versions stay kept, for what runs
    /// them. What was current is handed back.
    pub async fn remove(&self, project: Option<&str>, name: &str, by: &Principal) -> Result<String> {
        let _turn = self.changing.lock().await;
        let was = {
            let rows = self.rows.lock().expect("behaviours lock");
            match project {
                Some(project) => rows.own.get(&(project.to_string(), name.to_string())).cloned(),
                None => rows.current.get(name).cloned(),
            }
        };
        let Some(was) = was else {
            return Err(Error::not_found(match project {
                Some(project) => format!("`{project}` has no behaviour of its own called `{name}`"),
                None => format!("the factory keeps no behaviour called `{name}` that is current"),
            }));
        };
        let after = match project {
            Some(_) => self.find(name, None).ok().map(|found| found.meta().version.clone()),
            None => None,
        };
        let after = after.or_else(|| self.shipped(name));
        let by_actor = by.actor();
        let said = json!({ "name": name, "version": was, "project": project, "by": by_actor, "now": after });
        let (name2, source, project2) =
            (name.to_string(), Source::actor(by_actor), project.map(str::to_string));
        self.journal
            .write(move |writing| {
                match &project2 {
                    Some(project) => writing.forget(OWN, &own_key(project, &name2))?,
                    None => writing.forget(CURRENT, &name2)?,
                }
                writing.say("behaviour.removed", source, said).map(|_| ())
            })
            .await?;
        let mut rows = self.rows.lock().expect("behaviours lock");
        match project {
            Some(project) => rows.own.remove(&(project.to_string(), name.to_string())),
            None => rows.current.remove(name),
        };
        Ok(was)
    }

    /// Every behaviour the factory keeps current, by name: its current
    /// version and how many it has.
    pub fn list(&self) -> Vec<Value> {
        let rows = self.rows.lock().expect("behaviours lock");
        let mut names: Vec<&String> = rows.current.keys().collect();
        names.sort();
        names
            .into_iter()
            .filter_map(|name| {
                let current = &rows.current[name];
                let row = rows.versions.get(&key(name, current))?;
                Some(self.listed(&rows, row, None))
            })
            .collect()
    }

    /// What `project` runs of its own, by name: the version, and what of
    /// the factory's or what ships it is used in place of.
    pub fn list_own(&self, project: &str) -> Vec<Value> {
        let rows = self.rows.lock().expect("behaviours lock");
        let mut own: Vec<(&String, &String)> = rows
            .own
            .iter()
            .filter(|((of, _), _)| of == project)
            .map(|((_, name), version)| (name, version))
            .collect();
        own.sort();
        own.into_iter()
            .filter_map(|(name, version)| {
                let row = rows.versions.get(&key(name, version))?;
                Some(self.listed(&rows, row, Some(project)))
            })
            .collect()
    }

    fn listed(&self, rows: &Rows, row: &Version, project: Option<&str>) -> Value {
        let versions = rows.versions.values().filter(|one| one.name == row.name).count();
        let factory = rows.current.get(&row.name).filter(|_| project.is_some());
        json!({
            "name": row.name, "current": row.version, "kind": kind_word(row.kind), "versions": versions,
            "meta": row.meta, "project": project, "replaces": self.shipped(&row.name), "factory": factory,
        })
    }

    /// The version `project` runs of its own under `name`, where it has one.
    pub fn own_of(&self, project: &str, name: &str) -> Option<String> {
        let rows = self.rows.lock().expect("behaviours lock");
        rows.own.get(&(project.to_string(), name.to_string())).cloned()
    }

    /// Whether the factory or a project keeps `version` of `name`.
    pub fn keeps(&self, name: &str, version: &str) -> bool {
        self.rows.lock().expect("behaviours lock").versions.contains_key(&key(name, version))
    }

    /// Every version of `name`, the first loaded first.
    pub fn versions(&self, name: &str) -> Result<Vec<Value>> {
        let rows = self.rows.lock().expect("behaviours lock");
        let mut versions: Vec<&Version> = rows.versions.values().filter(|one| one.name == name).collect();
        if versions.is_empty() {
            return Err(Error::not_found(unkept(&rows.versions, name, None)));
        }
        versions.sort_by_key(|one| one.nth);
        let current = rows.current.get(name);
        Ok(versions
            .into_iter()
            .map(|one| {
                let mut projects: Vec<String> = rows
                    .own
                    .iter()
                    .filter(|((_, of), version)| of == name && **version == one.version)
                    .map(|((project, _), _)| project.clone())
                    .collect();
                projects.sort();
                one.shown(current == Some(&one.version), projects)
            })
            .collect())
    }

    /// The text of `version` of `name` (its current one, for none).
    pub fn source(&self, name: &str, version: Option<&str>) -> Result<String> {
        let rows = self.rows.lock().expect("behaviours lock");
        let version = version.map(str::to_string).or_else(|| rows.current.get(name).cloned());
        version
            .and_then(|version| rows.versions.get(&key(name, &version)))
            .map(|row| row.source.clone())
            .ok_or_else(|| Error::not_found(unkept(&rows.versions, name, None)))
    }

    /// Asks `version` of `name` (its current one, for none) once with
    /// `view`, and reads its answer: nothing is done of it.
    pub async fn ask(&self, name: &str, version: Option<&str>, view: &Value) -> Result<Value> {
        let behaviour = self.find(name, version).map_err(Error::not_found)?;
        asked(behaviour, view).await
    }

    fn compiled_of(&self, row: Version) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let at = key(&row.name, &row.version);
        if let Some(found) = self.compiled.lock().expect("behaviours lock").get(&at) {
            return Ok(found.clone());
        }
        let loaded = self.loads.load(row.kind, &row.source)?;
        self.compiled.lock().expect("behaviours lock").insert(at, loaded.clone());
        Ok(loaded)
    }
}

/// Asks `behaviour` once with `view`, and reads its answer: what it
/// answered, and why it is refused where it is, or why its asking failed.
/// Nothing is done of it.
pub async fn asked(behaviour: Arc<dyn Behaviour>, view: &Value) -> Result<Value> {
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

fn unkept(rows: &HashMap<String, Version>, name: &str, version: Option<&str>) -> String {
    let has: Vec<&str> =
        rows.values().filter(|one| one.name == name).map(|one| one.version.as_str()).collect();
    match (version, has.is_empty()) {
        (_, true) => {
            format!("no behaviour called `{name}` is kept here: load one with `mw behaviour load <file>`")
        }
        (Some(version), false) => {
            format!("`{name}` has no version {version} kept; it has {}", has.join(", "))
        }
        // Kept for a project alone, or taken away: nothing is current for
        // the factory, which is as though nothing were kept of it here.
        (None, false) => format!("no behaviour called `{name}` is current for the factory here"),
    }
}

impl Behaviours for Kept {
    fn find(&self, name: &str, version: Option<&str>) -> std::result::Result<Arc<dyn Behaviour>, String> {
        self.find_for(None, name, version)
    }

    fn find_for(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let row = {
            let rows = self.rows.lock().expect("behaviours lock");
            let own = || rows.own.get(&(project?.to_string(), name.to_string())).cloned();
            let asked = version.map(str::to_string).or_else(own).or_else(|| rows.current.get(name).cloned());
            match asked.and_then(|asked| rows.versions.get(&key(name, &asked)).cloned()) {
                Some(row) => row,
                None => return Err(unkept(&rows.versions, name, version)),
            }
        };
        self.compiled_of(row)
    }

    fn loaded(&self, name: &str, version: &str) -> bool {
        self.keeps(name, version)
    }
}
