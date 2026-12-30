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
//! behaviour, whoever asks. Which versions are there for somebody who asks
//! through a door is `known`'s.
//!
//! What is kept is compiled again as it is first asked for after a
//! start (a few milliseconds, once the engine is), and held compiled for
//! the program after that.

use std::collections::{BTreeMap, BTreeSet, HashMap};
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
/// and the name (`shop std/lane-round`). A project given another id has
/// its rows here, and its id in the versions' own, carried by
/// `folders::renamed`, which names both kinds by their words.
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
    /// Where else it was run and is no more: each project's id, and the
    /// factory's own place (`kernel::place::FACTORY`) for the factory.
    pub ran: BTreeSet<String>,
    /// The words files it reads (its meta's `words`), each by its name with
    /// its text, handed with it as it was loaded and held to this version,
    /// as a text's linked files were held to it.
    pub words: BTreeMap<String, String>,
}

impl Version {
    fn kept(&self) -> Value {
        json!({
            "name": self.name, "version": self.version, "kind": kind_word(self.kind), "source": self.source,
            "meta": self.meta, "by": self.by, "at": self.at, "nth": self.nth, "project": self.project,
            "ran": self.ran, "words": self.words,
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
            ran: serde_json::from_value(kept["ran"].clone()).unwrap_or_default(),
            words: serde_json::from_value(kept["words"].clone()).unwrap_or_default(),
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

// Earlier factory selections did not check the authority of the person
// choosing the watcher. Keep the text, but require a fresh selection.
fn selected(name: &str, version: &str) -> Value {
    if name == "std/keep-moving" {
        json!({"version":version, "directed":true})
    } else {
        json!({"version":version})
    }
}

pub(crate) fn key(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

/// What came of a load.
#[derive(Clone, Debug, PartialEq)]
pub struct Loaded {
    pub name: String,
    pub version: String,
    pub kind: Kind,
    /// Whether it is a version that was not kept before, as far as whoever
    /// loads it may know (`known`).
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
    /// The words files handed beside it, each by its name: those its meta
    /// names (`words`) are kept with the version, and the rest passed over.
    /// One its meta names that is not handed refuses the load. Where its
    /// meta says no version, its version is the hash of its text and of
    /// those words, so that other words are another version.
    pub words: &'a BTreeMap<String, String>,
}

/// The rows the keeper holds in memory, as the journal has them.
#[derive(Default)]
pub(crate) struct Rows {
    /// Every version kept, by `name@version`.
    pub(crate) versions: HashMap<String, Version>,
    /// Which is current for the factory, by name.
    pub(crate) current: HashMap<String, String>,
    /// Which a project runs under a name, by the project and the name.
    pub(crate) own: HashMap<(String, String), String>,
}

/// The factory's keeper of behaviours.
pub struct Kept {
    pub(crate) journal: Journal,
    loads: Arc<dyn Loads>,
    /// What ships, by name: a name with a `/` is kept only as one of them
    /// is called, and never at a version one of them has.
    pub(crate) ships: OnceLock<Arc<dyn Behaviours>>,
    /// What is kept, as it is: changed by a write once it is kept and
    /// before whoever follows hears of it ([`journal::Writing::once_kept`]),
    /// so that whoever is told a version is current finds it current.
    pub(crate) rows: Arc<Mutex<Rows>>,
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
        let current: HashMap<String, String> = current
            .into_iter()
            .filter(|(name, kept)| name != "std/keep-moving" || kept["directed"] == true)
            .filter_map(|(name, kept)| Some((name, version_of(&kept)?)))
            .collect();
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
                let loaded = current_rows.iter().map(|row| {
                    let loaded = loads.load(row.kind, &row.source).map(|one| versioned(one, &row.version));
                    (key(&row.name, &row.version), loaded)
                });
                loaded.filter_map(|(at, loaded)| Some((at, loaded.ok()?))).collect::<HashMap<_, _>>()
            })
            .await
            .unwrap_or_default()
        };
        Ok(Kept {
            journal,
            loads,
            ships: OnceLock::new(),
            rows: Arc::new(Mutex::new(Rows { versions, current, own })),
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
        let words = BTreeMap::new();
        self.load_in(Loading {
            kind,
            source,
            by,
            project: None,
            name: None,
            vouch: &|_| Ok(()),
            words: &words,
        })
        .await
    }

    /// The same, made current for `project` alone where one is said (what
    /// begins there under its name from now on), refused where `name` is
    /// said and the text calls itself otherwise, and refused by `vouch`,
    /// shown what it says of itself, before anything is kept.
    pub async fn load_in(&self, loading: Loading<'_>) -> Result<Loaded> {
        let Loading { kind, source, by, project, name, vouch, words: handed } = loading;
        let loads = self.loads.clone();
        let text = source.to_string();
        let behaviour = tokio::task::spawn_blocking(move || loads.load(kind, &text))
            .await
            .map_err(|_| Error::internal("loading the blueprint stopped before it was done"))?
            .map_err(|why| Error::invalid(format!("the blueprint was not loaded: {why}")))?;
        let mut meta = behaviour.meta().clone();
        let words = read_words(&meta, handed)?;
        // A version its meta did not say is the hash of what it is: its
        // text, and the words it reads.
        if !words.is_empty() && meta.version == crate::hash(source.as_bytes())[..16] {
            let mut whole = source.to_string();
            for (name, text) in &words {
                whole.push_str(&format!("\n\u{0}{name}\u{0}{text}"));
            }
            meta.version = crate::hash(whole.as_bytes())[..16].to_string();
        }
        if let Some(asked) = name.filter(|asked| *asked != meta.name) {
            return Err(Error::invalid(format!(
                "the text calls itself `{}`, and it was to be loaded as `{asked}`: say `name: \"{asked}\"` in its \
                 meta",
                meta.name
            )));
        }
        if meta.name == "std/keep-moving" {
            kernel::principal::may_direct_watcher(by)?;
        }
        vouch(&meta)?;
        let replaces = self.shipped(&meta.name);
        if meta.name.contains('/') && replaces.is_none() {
            return Err(Error::invalid(format!(
                "`{}` is no blueprint that ships here: a blueprint of the factory's own or a project's own is \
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
        let (had, was, nth, left, unknown) = {
            let rows = self.rows.lock().expect("behaviours lock");
            let nth = rows.versions.values().filter(|one| one.name == meta.name).count() as u64 + 1;
            let was = match project {
                Some(project) => rows.own.get(&(project.to_string(), meta.name.clone())).cloned(),
                None => rows.current.get(&meta.name).cloned(),
            };
            let had = rows.versions.get(&at).cloned();
            let stays = was.as_deref() == Some(&meta.version);
            let left = if stays { None } else { rows.leaving(project, &meta.name, was.as_deref()) };
            let unknown = had.as_ref().is_none_or(|had| !rows.known(had, Some(by)));
            (had, was, nth, left, unknown)
        };
        if let Some(had) = &had
            && (had.source != source || had.kind != kind || had.words != words)
        {
            return Err(Error::conflict(format!(
                "`{}` is kept at version {} with another text, or other words: a version is one text. Say \
                 another version in its meta, or none, and its text's hash is its version",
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
            ran: BTreeSet::new(),
            words,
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
            let rows = self.rows.clone();
            self.journal
                .write(move |writing| {
                    if let Some(left) = left {
                        writing.keep(VERSIONS, &key(&left.name, &left.version), &left.kept())?;
                        writing.once_kept(held(&rows, left));
                    }
                    let (at, owner, named, to) =
                        (at2.clone(), project.clone(), name.clone(), version.clone());
                    writing.once_kept(move || {
                        let mut rows = rows.lock().expect("behaviours lock");
                        rows.versions.entry(at).or_insert(row);
                        if current {
                            point(&mut rows, owner.as_deref(), &named, Some(to));
                        }
                    });
                    if new {
                        writing.keep(VERSIONS, &at2, &kept)?;
                        writing.say("blueprint.loaded", source.clone(), loaded)?;
                    }
                    if current {
                        let pointer = json!({ "version": version, "project": project, "name": name });
                        match &project {
                            Some(project) => writing.keep(OWN, &own_key(project, &name), &pointer)?,
                            None => writing.keep(CURRENT, &name, &selected(&name, &version))?,
                        }
                        writing.say("blueprint.current", source, said)?;
                    }
                    Ok(())
                })
                .await?;
        }
        let behaviour = versioned(behaviour, &meta.version);
        self.compiled.lock().expect("behaviours lock").insert(at, behaviour);
        Ok(Loaded {
            name: meta.name.clone(),
            version: meta.version.clone(),
            kind,
            new: unknown,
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
    /// under `name` from now on. A version that is not there for `by`
    /// (`known`) is refused as one nobody has.
    pub async fn make_current_in(
        &self,
        project: Option<&str>,
        name: &str,
        version: &str,
        by: &Principal,
    ) -> Result<()> {
        if name == "std/keep-moving" {
            kernel::principal::may_direct_watcher(by)?;
        }
        let _turn = self.changing.lock().await;
        let (was, left) = {
            let rows = self.rows.lock().expect("behaviours lock");
            if rows.there(name, version, Some(by)).is_none() {
                return Err(Error::not_found(rows.unkept(name, Some(version), Some(by))));
            }
            let was = match project {
                Some(project) => rows.own.get(&(project.to_string(), name.to_string())).cloned(),
                None => rows.current.get(name).cloned(),
            };
            if was.as_deref() == Some(version) {
                return Ok(());
            }
            let left = rows.leaving(project, name, was.as_deref());
            (was, left)
        };
        let by_actor = by.actor();
        let said =
            json!({ "name": name, "version": version, "was": was, "by": by_actor, "project": project });
        let (name2, version2, source) = (name.to_string(), version.to_string(), Source::actor(by_actor));
        let project2 = project.map(str::to_string);
        let rows = self.rows.clone();
        self.journal
            .write(move |writing| {
                if let Some(left) = left {
                    writing.keep(VERSIONS, &key(&left.name, &left.version), &left.kept())?;
                    writing.once_kept(held(&rows, left));
                }
                let (owner, named, to) = (project2.clone(), name2.clone(), version2.clone());
                writing.once_kept(move || {
                    point(&mut rows.lock().expect("behaviours lock"), owner.as_deref(), &named, Some(to));
                });
                let pointer = json!({ "version": version2, "project": project2, "name": name2 });
                match &project2 {
                    Some(project) => writing.keep(OWN, &own_key(project, &name2), &pointer)?,
                    None => writing.keep(CURRENT, &name2, &selected(&name2, &version2))?,
                }
                writing.say("blueprint.current", source, said).map(|_| ())
            })
            .await?;
        Ok(())
    }

    /// Takes away what `project` (none: the factory) runs under `name`, and
    /// says so, in one write: what begins there from now on finds the
    /// factory's, or what ships. The versions stay kept, for what runs
    /// them. What was current is handed back.
    pub async fn remove(&self, project: Option<&str>, name: &str, by: &Principal) -> Result<String> {
        if name == "std/keep-moving" {
            kernel::principal::may_direct_watcher(by)?;
        }
        let _turn = self.changing.lock().await;
        let (was, left) = {
            let rows = self.rows.lock().expect("behaviours lock");
            let was = match project {
                Some(project) => rows.own.get(&(project.to_string(), name.to_string())).cloned(),
                None => rows.current.get(name).cloned(),
            };
            let left = rows.leaving(project, name, was.as_deref());
            (was, left)
        };
        let Some(was) = was else {
            return Err(Error::not_found(match project {
                Some(project) => format!("`{project}` has no blueprint of its own called `{name}`"),
                None => format!("the factory keeps no blueprint called `{name}` that is current"),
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
        let rows = self.rows.clone();
        self.journal
            .write(move |writing| {
                if let Some(left) = left {
                    writing.keep(VERSIONS, &key(&left.name, &left.version), &left.kept())?;
                    writing.once_kept(held(&rows, left));
                }
                let (owner, named) = (project2.clone(), name2.clone());
                writing.once_kept(move || {
                    point(&mut rows.lock().expect("behaviours lock"), owner.as_deref(), &named, None);
                });
                match &project2 {
                    Some(project) => writing.forget(OWN, &own_key(project, &name2))?,
                    None => writing.forget(CURRENT, &name2)?,
                }
                writing.say("blueprint.removed", source, said).map(|_| ())
            })
            .await?;
        Ok(was)
    }

    /// Every behaviour the factory keeps current, by name: its current
    /// version and how many it has.
    pub fn list(&self) -> Vec<Value> {
        self.list_for(&Principal::system())
    }

    /// The same as `who` is shown it: how many there are for them.
    pub fn list_for(&self, who: &Principal) -> Vec<Value> {
        let rows = self.rows.lock().expect("behaviours lock");
        let mut names: Vec<&String> = rows.current.keys().collect();
        names.sort();
        names
            .into_iter()
            .filter_map(|name| {
                let current = &rows.current[name];
                let row = rows.versions.get(&key(name, current))?;
                Some(self.listed(&rows, row, None, who))
            })
            .collect()
    }

    /// What `project` runs of its own, by name: the version, and what of
    /// the factory's or what ships it is used in place of.
    pub fn list_own(&self, project: &str) -> Vec<Value> {
        self.list_own_for(project, &Principal::system())
    }

    /// The same as `who`, who opens the project, is shown it.
    pub fn list_own_for(&self, project: &str, who: &Principal) -> Vec<Value> {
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
                Some(self.listed(&rows, row, Some(project), who))
            })
            .collect()
    }

    fn listed(&self, rows: &Rows, row: &Version, project: Option<&str>, who: &Principal) -> Value {
        let versions = rows.of(&row.name, Some(who)).len();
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
        self.versions_for(name, &Principal::system())
    }

    /// The text of `version` of `name` (its current one, for none).
    pub fn source(&self, name: &str, version: Option<&str>) -> Result<String> {
        self.source_for(name, version, &Principal::system())
    }

    /// The same, where it is there for `who`.
    pub fn source_for(&self, name: &str, version: Option<&str>, who: &Principal) -> Result<String> {
        let rows = self.rows.lock().expect("behaviours lock");
        let version = version.map(str::to_string).or_else(|| rows.current.get(name).cloned());
        version
            .and_then(|version| rows.there(name, &version, Some(who)))
            .map(|row| row.source.clone())
            .ok_or_else(|| Error::not_found(rows.unkept(name, None, Some(who))))
    }

    /// Asks `version` of `name` (its current one, for none) once with
    /// `view`, and reads its answer: nothing is done of it.
    pub async fn ask(&self, name: &str, version: Option<&str>, view: &Value) -> Result<Value> {
        let behaviour = self.find(name, version).map_err(Error::not_found)?;
        asked(behaviour, view).await
    }

    /// The words file `file` that `version` of `name` was loaded with,
    /// where it was.
    pub fn words(&self, name: &str, version: &str, file: &str) -> Option<String> {
        let rows = self.rows.lock().expect("behaviours lock");
        rows.versions.get(&key(name, version))?.words.get(file).cloned()
    }

    /// The behaviour `name` finds in `project`, or at `version`, where that
    /// is there for `who` (none: the factory itself, which finds them all).
    pub(crate) fn found(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
        who: Option<&Principal>,
    ) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let row = {
            let rows = self.rows.lock().expect("behaviours lock");
            let own = || rows.own.get(&(project?.to_string(), name.to_string())).cloned();
            let asked = version.map(str::to_string).or_else(own).or_else(|| rows.current.get(name).cloned());
            match asked.and_then(|asked| rows.there(name, &asked, who).cloned()) {
                Some(row) => row,
                None => return Err(rows.unkept(name, version, who)),
            }
        };
        self.compiled_of(row)
    }

    fn compiled_of(&self, row: Version) -> std::result::Result<Arc<dyn Behaviour>, String> {
        let at = key(&row.name, &row.version);
        if let Some(found) = self.compiled.lock().expect("behaviours lock").get(&at) {
            return Ok(found.clone());
        }
        let loaded = versioned(self.loads.load(row.kind, &row.source)?, &row.version);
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
    .map_err(|_| Error::internal("asking the blueprint stopped before it was done"))?;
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

/// `behaviour` as the version it is kept under says it is: one whose
/// version is the hash of its text and of its words says the version the
/// words made, which its text alone does not know.
fn versioned(behaviour: Arc<dyn Behaviour>, version: &str) -> Arc<dyn Behaviour> {
    if behaviour.meta().version == version {
        return behaviour;
    }
    let mut meta = behaviour.meta().clone();
    meta.version = version.to_string();
    Arc::new(Versioned { meta, inner: behaviour })
}

/// A behaviour under the version its words made ([`versioned`]).
struct Versioned {
    meta: behaviour::Meta,
    inner: Arc<dyn Behaviour>,
}

impl Behaviour for Versioned {
    fn meta(&self) -> &behaviour::Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> std::result::Result<Value, behaviour::Failed> {
        self.inner.next(view)
    }

    fn next_spending(&self, view: &Value) -> (std::result::Result<Value, behaviour::Failed>, Option<u64>) {
        self.inner.next_spending(view)
    }
}

/// The most a words file handed with a behaviour may be, in bytes.
pub const MOST_WORDS: usize = 256 * 1024;

/// Of the words files `handed`, those `meta` says it reads; or the
/// sentence that refuses one it names that was not handed, or is too long.
fn read_words(meta: &behaviour::Meta, handed: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
    let mut words = BTreeMap::new();
    for name in &meta.words {
        let Some(text) = handed.get(name) else {
            return Err(Error::invalid(format!(
                "`{}` reads the words file `{name}`, which was not handed with it: put it in `prompts/` beside the \
                 blueprint's file, where `blueprint load` finds it",
                meta.name
            )));
        };
        if text.len() > MOST_WORDS {
            return Err(Error::invalid(format!(
                "the words file `{name}` is {} bytes, and one handed with a blueprint is at most {MOST_WORDS}",
                text.len()
            )));
        }
        words.insert(name.clone(), text.clone());
    }
    Ok(words)
}

/// Holds the row of a version another took the place of ([`Rows::leaving`])
/// as it was kept, once it is.
fn held(rows: &Arc<Mutex<Rows>>, left: Version) -> impl FnOnce() + 'static {
    let rows = rows.clone();
    move || {
        let at = key(&left.name, &left.version);
        rows.lock().expect("behaviours lock").versions.insert(at, left);
    }
}

/// Has `project` (none: the factory) run `version` of `name` from now, or
/// nothing of its own (`None`).
fn point(rows: &mut Rows, project: Option<&str>, name: &str, version: Option<String>) {
    match (project, version) {
        (Some(project), Some(version)) => rows.own.insert((project.to_string(), name.to_string()), version),
        (Some(project), None) => rows.own.remove(&(project.to_string(), name.to_string())),
        (None, Some(version)) => rows.current.insert(name.to_string(), version),
        (None, None) => rows.current.remove(name),
    };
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
        self.found(project, name, version, None)
    }

    fn loaded(&self, name: &str, version: &str) -> bool {
        self.keeps(name, version)
    }

    fn hidden_from(&self, name: &str, version: &str, who: &Principal) -> bool {
        self.rows.lock().expect("behaviours lock").hides(name, version, who)
    }
}
