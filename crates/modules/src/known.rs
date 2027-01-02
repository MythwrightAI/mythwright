//! Which of the versions kept are there for whoever asks (decision 0012).
//! A version is one text for the whole factory, found by its name and
//! version wherever it was loaded, so whose it is has to be asked of each:
//! one is there for whoever opens a project that runs it, ran it or first
//! loaded it, and for everybody where the factory keeps it or ever ran it.
//! To anybody else it is a version nobody has: left out of the lists, of
//! how many there are and of what a refusal says there is, and the
//! projects they do not open are left out of what is said of the rest.
//!
//! What a project runs of its own is asked by the project, and whoever
//! hands it out asks first that it is opened (`api`'s `routes::behaved`).
//! What the factory finds for itself, for a run or as it starts, asks
//! nothing of this (`None`). Where somebody names a version to begin it,
//! or writes it down to be begun, the runner asks it of them
//! (`Engine::hides`, by [`Behaviours::hidden_from`]).

use std::sync::Arc;

use behaviour::{Among, Behaviour, Behaviours};
use kernel::place::FACTORY;
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};

use crate::kept::{Kept, Rows, Version, key};

impl Rows {
    /// Whether `row` is there for `who` (none: the factory itself).
    pub(crate) fn known(&self, row: &Version, who: Option<&Principal>) -> bool {
        let Some(who) = who.filter(|who| !who.opens.every()) else { return true };
        let opened = |place: &str| place == FACTORY || who.opens(place);
        opened(row.project.as_deref().unwrap_or(FACTORY))
            || row.ran.iter().any(|place| opened(place))
            || self.current.get(&row.name) == Some(&row.version)
            || self.running(row).any(opened)
    }

    /// The projects that run `row` of their own.
    fn running<'a>(&'a self, row: &'a Version) -> impl Iterator<Item = &'a str> {
        self.own
            .iter()
            .filter(|((_, name), version)| *name == row.name && **version == row.version)
            .map(|((project, _), _)| project.as_str())
    }

    /// The versions of `name` that are there for `who`, the first loaded first.
    pub(crate) fn of(&self, name: &str, who: Option<&Principal>) -> Vec<&Version> {
        let mut versions: Vec<&Version> =
            self.versions.values().filter(|one| one.name == name && self.known(one, who)).collect();
        versions.sort_by_key(|one| one.nth);
        versions
    }

    /// `version` of `name`, where it is there for `who`.
    pub(crate) fn there(&self, name: &str, version: &str, who: Option<&Principal>) -> Option<&Version> {
        self.versions.get(&key(name, version)).filter(|row| self.known(row, who))
    }

    /// Whether `version` of `name` is kept, and not there for `who`.
    pub(crate) fn hides(&self, name: &str, version: &str, who: &Principal) -> bool {
        self.versions.get(&key(name, version)).is_some_and(|row| !self.known(row, Some(who)))
    }

    /// Why `name` (at `version`, or its current one) is not found, as `who`
    /// is told it.
    pub(crate) fn unkept(&self, name: &str, version: Option<&str>, who: Option<&Principal>) -> String {
        let has: Vec<&str> = self.of(name, who).into_iter().map(|one| one.version.as_str()).collect();
        match (version, has.is_empty()) {
            (_, true) => {
                format!("no blueprint called `{name}` is kept here: load one with `mw blueprint load <file>`")
            }
            (Some(version), false) => {
                format!("`{name}` has no version {version} kept; it has {}", has.join(", "))
            }
            // Kept for a project alone, or taken away: nothing is current for
            // the factory, which is as though nothing were kept of it here.
            (None, false) => format!("no blueprint called `{name}` is current for the factory here"),
        }
    }

    /// The row of the version `project` (none: the factory) runs under
    /// `name` until now, with that it ran it written in it: what is kept as
    /// another takes its place, so that it is there still for whoever had
    /// it. Nothing, where its row says so already.
    pub(crate) fn leaving(&self, project: Option<&str>, name: &str, was: Option<&str>) -> Option<Version> {
        let mut row = self.versions.get(&key(name, was?))?.clone();
        let place = project.unwrap_or(FACTORY);
        if row.project.as_deref().unwrap_or(FACTORY) == place {
            return None;
        }
        row.ran.insert(place.to_string()).then_some(row)
    }
}

impl Kept {
    /// Every version of `name` that is there for `who`, the first loaded
    /// first and counted so, each naming only the projects they open. One
    /// first loaded for a project they do not open does not say who by.
    pub fn versions_for(&self, name: &str, who: &Principal) -> Result<Vec<Value>> {
        let rows = self.rows.lock().expect("behaviours lock");
        let versions = rows.of(name, Some(who));
        if versions.is_empty() {
            return Err(Error::not_found(rows.unkept(name, None, Some(who))));
        }
        let current = rows.current.get(name);
        let shown = versions.into_iter().enumerate().map(|(at, one)| {
            let mut projects: Vec<String> =
                rows.running(one).filter(|project| who.opens(project)).map(str::to_string).collect();
            projects.sort();
            let mut shown = one.shown(current == Some(&one.version), projects);
            shown["nth"] = json!(at + 1);
            if one.project.as_deref().is_some_and(|project| !who.opens(project)) {
                shown["project"] = Value::Null;
                shown["by"] = Value::Null;
            }
            shown
        });
        Ok(shown.collect())
    }

    /// Each version that is run now, by the project that runs it of its own,
    /// or by the factory (none), in order: for the factory itself, which
    /// looks through them for what will stop.
    pub fn in_use(&self) -> Vec<(Option<String>, Version)> {
        let rows = self.rows.lock().expect("behaviours lock");
        let own = rows.own.iter().map(|((project, name), version)| (Some(project.clone()), name, version));
        let factorys = rows.current.iter().map(|(name, version)| (None, name, version));
        let mut found: Vec<(Option<String>, Version)> = own
            .chain(factorys)
            .filter_map(|(project, name, version)| {
                Some((project, rows.versions.get(&key(name, version))?.clone()))
            })
            .collect();
        found.sort_by(|(a, one), (b, other)| (a, &one.name).cmp(&(b, &other.name)));
        found
    }

    /// Whether somebody loaded anything at all.
    pub fn any(&self) -> bool {
        !self.rows.lock().expect("behaviours lock").versions.is_empty()
    }

    /// Whether any version is kept that is not there for `who`.
    pub fn hides_any(&self, who: &Principal) -> bool {
        let rows = self.rows.lock().expect("behaviours lock");
        rows.versions.values().any(|row| !rows.known(row, Some(who)))
    }

    /// The version that is current for the factory under `name`, where it keeps one.
    pub fn current_of(&self, name: &str) -> Option<String> {
        self.rows.lock().expect("behaviours lock").current.get(name).cloned()
    }

    /// `version` of `name` as it is kept, for the factory itself.
    pub fn row(&self, name: &str, version: &str) -> Option<Version> {
        self.rows.lock().expect("behaviours lock").versions.get(&key(name, version)).cloned()
    }

    /// The projects `version` of `name` is there for, for the factory
    /// itself: the one it was first loaded for, then those that run it or ran it.
    pub fn whose(&self, name: &str, version: &str) -> Vec<String> {
        let rows = self.rows.lock().expect("behaviours lock");
        let Some(row) = rows.versions.get(&key(name, version)) else { return Vec::new() };
        let mut others: Vec<&str> = rows.running(row).chain(row.ran.iter().map(String::as_str)).collect();
        others.sort();
        let mut whose: Vec<String> = row.project.iter().cloned().collect();
        for one in others {
            if one != FACTORY && !whose.iter().any(|had| had == one) {
                whose.push(one.to_string());
            }
        }
        whose
    }

    /// What is kept and what ships, found as a run finds it, but for the
    /// versions that are not there for `who`.
    pub fn found_by(self: &Arc<Self>, who: &Principal) -> Among {
        let known = Known { kept: self.clone(), who: who.clone() };
        let mut among: Vec<Arc<dyn Behaviours>> = vec![Arc::new(known)];
        among.extend(self.ships.get().cloned());
        Among(among)
    }
}

/// The keeper, as `who` is shown it ([`Kept::found_by`]).
struct Known {
    kept: Arc<Kept>,
    who: Principal,
}

impl Behaviours for Known {
    fn find(&self, name: &str, version: Option<&str>) -> std::result::Result<Arc<dyn Behaviour>, String> {
        self.find_for(None, name, version)
    }

    fn find_for(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> std::result::Result<Arc<dyn Behaviour>, String> {
        self.kept.found(project, name, version, Some(&self.who))
    }

    fn loaded(&self, name: &str, version: &str) -> bool {
        self.kept.rows.lock().expect("behaviours lock").there(name, version, Some(&self.who)).is_some()
    }
}
