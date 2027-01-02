//! The packages that are installed: adding one, replacing one, taking one
//! away, and knowing which are not what came with this installation.
//!
//! A package is installed as a copy of its one file. What comes with the
//! product goes on changing, and the copy says what the package said when
//! it was installed. Nothing is replaced unasked: the copy may be one its
//! owner changed. Every install is a step of one or more packages, checked
//! as a set and put in place whole on disk (`extensions::staged`).

use std::collections::BTreeMap;
use std::sync::Arc;

use kernel::{Error, Principal, Result, Source};
use serde_json::json;

use crate::Agents;
use crate::came::Differs;
use crate::extension::{self, Extension, MANIFEST, REPLACED};
use extensions::origin::{Given, Origin};
use extensions::staged;

use slotted::installed::differing;
pub use slotted::installed::{Over, Taken};

impl Agents {
    /// Hands in what the factory keeps of its own of the manifests of the
    /// packages that came with it: what came is read through it from then.
    pub fn came_with(&self, over: Over) {
        let _ = self.inner.came_over.set(over);
    }

    /// Every package that came with this installation, as the factory has
    /// it: read from disk each time.
    pub fn came_all(&self) -> BTreeMap<String, Arc<Extension>> {
        let Some(dir) = &self.inner.config.offered else { return BTreeMap::new() };
        match self.inner.came_over.get() {
            Some(over) => extension::load_all_with(dir, &|folder| over(folder)).0,
            None => extension::load_all(dir).0,
        }
    }

    /// The packages that came with the product and are not installed. They
    /// are read from disk each time: it is a rare question, and the folder
    /// may have changed.
    pub fn offered(&self) -> Vec<Arc<Extension>> {
        let found = self.came_all();
        let installed = self.inner.extensions.lock().expect("agents lock");
        found.into_values().filter(|extension| !installed.contains_key(&extension.name)).collect()
    }

    /// The names of the packages that came with the product, installed or
    /// not: what tells one installed from a file of somebody's own from
    /// one that came. Read from disk each time, as [`Agents::offered`] is.
    pub fn came_names(&self) -> std::collections::BTreeSet<String> {
        self.came_all().into_keys().collect()
    }

    /// The installed packages that are not the ones of their names that
    /// came with this installation. A package is installed as a copy, and
    /// what comes with the product goes on changing: a newer one says more
    /// of its program (what it needs behind a wall, how it is asked what
    /// it offers), and the copy says what it said when it was installed.
    /// Which of the two is wanted is the owner's to say, since the copy
    /// may be one they changed: this only says that they differ.
    pub fn behind_what_came(&self) -> Vec<String> {
        self.behind_by().into_keys().collect()
    }

    /// Those packages, each with where the one that came differs from
    /// the copy installed. Nothing here says which of the two is the
    /// earlier: a copy its owner changed reads as one an earlier program
    /// shipped does ([`crate::came`]).
    pub fn behind_by(&self) -> BTreeMap<String, Differs> {
        self.behind_among(&self.came_all())
    }

    /// Compare against the same snapshot used to describe the proposed access.
    pub fn behind_among(&self, came: &BTreeMap<String, Arc<Extension>>) -> BTreeMap<String, Differs> {
        let installed = self.inner.extensions.lock().expect("agents lock");
        installed
            .values()
            .filter_map(|extension| {
                let came = came.get(&extension.name)?;
                Some((extension.name.clone(), differing(extension, came)?))
            })
            .collect()
    }

    /// The packages that came with the product, read as they are now, or
    /// why there is none called `name`.
    fn came(&self, name: &str) -> Result<Arc<Extension>> {
        let found = self.came_all();
        if let Some(extension) = found.get(name) {
            return Ok(extension.clone());
        }
        let known: Vec<&str> = found.keys().map(String::as_str).collect();
        Err(Error::not_found(if known.is_empty() {
            format!(
                "no package called `{name}` came with this installation; install it from its folder or file"
            )
        } else {
            format!("no package called `{name}` came with this installation; there are: {}", known.join(", "))
        }))
    }

    /// Installs one of the packages that came with the product.
    pub async fn add_offered(&self, name: &str, by: &Principal) -> Result<Arc<Extension>> {
        by.require("admin")?;
        let extension = self.came(name)?;
        self.add_package_from(&extension.source.clone(), &extension.files.clone(), &Given::program(), by)
            .await
    }

    /// Where the installed package `name` came from, as it was kept when it was installed; none for one
    /// installed before that was kept, or not installed.
    pub fn origin(&self, name: &str) -> Option<Origin> {
        Origin::read(&self.inner.config.extensions.join(name))
    }

    /// Takes the package that came with this installation in place of the
    /// installed copy of its name, because somebody asked: nothing else
    /// ever does. It is installing the one that came over the copy, by
    /// the door that does (so what that asks, keeps beside and settles is
    /// what this does), and besides says where the two differed. One that
    /// is already the one that came is left as it is, with nothing
    /// written and nothing said.
    pub async fn take_what_came(&self, name: &str, by: &Principal) -> Result<Taken> {
        by.require("admin")?;
        let came = self.came(name)?;
        let installed = self.inner.extensions.lock().expect("agents lock").get(name).cloned();
        let Some(installed) = installed else {
            return Err(Error::not_found(format!(
                "`{name}` came with this installation and is not installed, so there is nothing to update; \
                 `{} package add {name}` installs it",
                brand::CLI
            )));
        };
        let Some(differs) = differing(&installed, &came) else {
            return Ok(Taken { extension: installed, differs: None });
        };
        let extension =
            self.add_package_from(&came.source.clone(), &came.files.clone(), &Given::program(), by).await?;
        Ok(Taken { extension, differs: Some(differs) })
    }

    /// Takes the packages that came with this installation in place of the
    /// installed copies of `names` as one step ([`Agents::add_packages_from`]),
    /// or of every installed package that is not the one that came, where
    /// none is named: so two that each need the other's new version are
    /// taken together. Those already the ones that came are left as they
    /// are; each is given back in the order named.
    pub async fn take_all_that_came(
        &self,
        names: &[String],
        by: &Principal,
        stop: Option<staged::Stop>,
    ) -> Result<Vec<Taken>> {
        by.require("admin")?;
        let names = if names.is_empty() { self.behind_what_came() } else { names.to_vec() };
        let mut found = Vec::new();
        for name in &names {
            let came = self.came(name)?;
            let installed = self.inner.extensions.lock().expect("agents lock").get(name).cloned();
            let Some(installed) = installed else {
                return Err(Error::not_found(format!(
                    "`{name}` came with this installation and is not installed, so there is nothing to update; \
                     `{} package add {name}` installs it",
                    brand::CLI
                )));
            };
            let differs = differing(&installed, &came);
            found.push((name.clone(), came, installed, differs));
        }
        let asked: Vec<Asked> = found
            .iter()
            .filter(|(.., differs)| differs.is_some())
            .map(|(_, came, ..)| Asked {
                source: came.source.clone(),
                beside: came.files.clone(),
                given: Given::program(),
            })
            .collect();
        let added =
            if asked.is_empty() { Vec::new() } else { self.add_packages_from(&asked, by, stop).await? };
        Ok(found
            .into_iter()
            .map(|(name, _, installed, differs)| {
                let extension = added.iter().find(|one| one.name == name).cloned().unwrap_or(installed);
                Taken { extension, differs }
            })
            .collect())
    }

    /// The package that came with this installation called `name`, as a step of several asks it.
    pub fn asked_of_what_came(&self, name: &str) -> Result<Asked> {
        let came = self.came(name)?;
        Ok(Asked { source: came.source.clone(), beside: came.files.clone(), given: Given::program() })
    }

    /// Installs a package from its manifest, or replaces the one of that name.
    pub async fn add_extension(&self, source: &str, by: &Principal) -> Result<Arc<Extension>> {
        self.add_package(source, &BTreeMap::new(), by).await
    }

    /// Reads a package from its manifest and the files of its folder beside
    /// it (by where each is in it), refusing it in a sentence where it does
    /// not check, and installing nothing.
    pub fn read_package(source: &str, beside: &BTreeMap<String, String>) -> Result<Extension> {
        Extension::load_package(source, beside).map_err(|problems| {
            Error::invalid(format!("the package does not check: {}", problems.join("; ")))
        })
    }

    /// Installs a package from its manifest and the files of its folder
    /// beside it, or replaces the one of that name. What the manifest names
    /// of those files is kept beside it; the rest are not.
    pub async fn add_package(
        &self,
        source: &str,
        beside: &BTreeMap<String, String>,
        by: &Principal,
    ) -> Result<Arc<Extension>> {
        self.add_package_from(source, beside, &Given::text(), by).await
    }

    /// The same, keeping beside it where it came from ([`Origin`]). One whose
    /// `requires` the program or the packages installed do not meet is
    /// refused, each need a sentence, and nothing is installed; and so is
    /// one at a version another installed package's `requires` does not
    /// take, whether it is new or put in place of the one of its name.
    pub async fn add_package_from(
        &self,
        source: &str,
        beside: &BTreeMap<String, String>,
        given: &Given,
        by: &Principal,
    ) -> Result<Arc<Extension>> {
        let asked = Asked { source: source.to_string(), beside: beside.clone(), given: given.clone() };
        let mut added = self.add_packages_from(&[asked], by, None).await?;
        Ok(added.remove(0))
    }

    /// Installs several packages as one step, each in place of the one of
    /// its name where there is one: all of them, or none. Their `requires`
    /// are asked of each other as if all were already in place, and of the
    /// packages left as they are, and every need not met is said in one
    /// refusal. On disk the step is whole however the daemon stops
    /// ([`staged`]): the old copies stay, or every new one is in place.
    /// `stop` is for a test that plays a daemon cut off part-way.
    pub async fn add_packages_from(
        &self,
        asked: &[Asked],
        by: &Principal,
        stop: Option<staged::Stop>,
    ) -> Result<Vec<Arc<Extension>>> {
        // A package says what program this daemon runs: the owner's call.
        by.require("admin")?;
        let mut read: Vec<Extension> = Vec::new();
        for one in asked {
            let extension = Extension::load_package(&one.source, &one.beside).map_err(|problems| {
                Error::invalid(format!("the package does not check: {}", problems.join("; ")))
            })?;
            if read.iter().any(|before| before.name == extension.name) {
                return Err(Error::invalid(format!(
                    "`{}` is given twice in one step: give each package once. Nothing was installed.",
                    extension.name
                )));
            }
            self.may_be_called(&extension)?;
            read.push(extension);
        }
        // One step at a time: what is checked is what is there when it is put in place.
        let _held = self.inner.installing.lock().await;
        let unmet = {
            let installed = self.inner.extensions.lock().expect("agents lock");
            let together: Vec<(&str, &extensions::versioned::Versioned)> =
                read.iter().map(|one| (one.name.as_str(), &one.versioned)).collect();
            let left: Vec<(&str, &extensions::versioned::Versioned)> =
                installed.values().map(|one| (one.name.as_str(), &one.versioned)).collect();
            extensions::versioned::unmet_together(&together, brand::VERSION, &left)
        };
        if !unmet.is_empty() {
            return Err(Error::conflict(format!("{}. Nothing was installed.", unmet.join("; "))));
        }
        let dir = self.inner.config.extensions.clone();
        let origins: Vec<Origin> = asked
            .iter()
            .zip(&read)
            .map(|(one, extension)| {
                let version = extension.versioned.version.as_deref();
                one.given.origin(&one.source, &one.beside, version, brand::VERSION)
            })
            .collect();
        let names: Vec<String> = read.iter().map(|one| one.name.clone()).collect();
        {
            let (dir, names, by) = (dir.clone(), names.clone(), by.actor());
            let copies: Vec<(String, String, Origin, BTreeMap<String, String>)> = asked
                .iter()
                .zip(&read)
                .zip(&origins)
                .map(|((one, extension), origin)| {
                    (extension.name.clone(), one.source.clone(), origin.clone(), extension.files.clone())
                })
                .collect();
            let decided = staged::Decided { packages: names, by };
            let stopped = tokio::task::spawn_blocking(move || -> std::io::Result<Option<staged::Stop>> {
                staged::begin(&dir)?;
                for (name, source, origin, files) in &copies {
                    write_copy(&dir, name, source, origin, files)?;
                }
                staged::put_in_place(&dir, &decided, stop)
            })
            .await
            .map_err(|err| Error::internal(format!("installing packages crashed: {err}")))??;
            if let Some(at) = stopped {
                return Err(Error::internal(format!("installing was stopped at {at:?}, where a test said")));
            }
        }
        let mut added = Vec::new();
        for (extension, origin) in read.into_iter().zip(&origins) {
            let extension = Arc::new(extension);
            self.take_in(&extension);
            let data = added_said(&extension, origin, &names);
            let _ = self.inner.journal.emit("package.added", Source::actor(by.actor()), data).await;
            self.say_retired(&extension, Source::actor(by.actor())).await;
            added.push(extension);
        }
        // One that says less of its program's sign-in than the one it
        // replaces: its agents may be in no kept channel any more.
        self.settle_kept().await;
        Ok(added)
    }

    /// Refuses a package a name it cannot have here.
    fn may_be_called(&self, extension: &Extension) -> Result<()> {
        let taken = self.inner.adapters.lock().expect("agents lock").contains_key(&extension.name)
            && !self.inner.extensions.lock().expect("agents lock").contains_key(&extension.name);
        if taken {
            return Err(Error::conflict(format!(
                "`{}` is already the name of something that runs agents here, which a package cannot replace",
                extension.name
            )));
        }
        // `board.add` is the application's. A package called `board` that
        // brought an action `add` would be saying the same name.
        if !extension.actions.is_empty() && self.is_taken(&extension.name) {
            return Err(Error::conflict(format!(
                "`{}` is already what actions of this device's own are called under (`{}.<name>`), so a \
                 package that brings actions cannot have that name; call the package something else",
                extension.name, extension.name
            )));
        }
        Ok(())
    }

    /// Has a package whose copy is in place be the one found by its name, and what runs agents of it.
    fn take_in(&self, extension: &Arc<Extension>) {
        let name = extension.name.clone();
        self.inner.extensions.lock().expect("agents lock").insert(name.clone(), extension.clone());
        self.inner.models.lock().expect("agents lock").remove(&name);
        if extension.agent {
            self.add_adapter(&name, Arc::new(extension::Packaged(extension.clone())));
        } else {
            // It may be replacing one of its name that did bring an agent.
            self.inner.adapters.lock().expect("agents lock").remove(&name);
        }
    }

    /// Says that the packages a step that was cut off decided were put in
    /// place as the daemon started (`staged::finish`): each as it is said
    /// when installed, and that it was finished.
    pub(crate) async fn said_finished(&self, decided: &staged::Decided) {
        let source = Source::actor(decided.by.clone());
        for name in &decided.packages {
            let Some(extension) = self.extension(name) else { continue };
            let Some(origin) = self.origin(name) else { continue };
            let mut data = added_said(&extension, &origin, &decided.packages);
            data["finished"] = json!(true);
            let _ = self.inner.journal.emit("package.added", source.clone(), data).await;
        }
    }

    /// Says once what a package's manifest still says that is no longer
    /// run (its behaviours, and the files they linked): as the daemon
    /// starts with it installed, or as it is installed. Said again only
    /// when what it says of them changes; one that says none forgets it.
    pub(crate) async fn say_retired(&self, extension: &Extension, source: Source) {
        let journal = &self.inner.journal;
        let said = journal.kv_get(crate::RETIRED_SAID, &extension.name).await.ok().flatten();
        let now = json!(extension.retired);
        if extension.retired.is_empty() {
            if said.is_some() {
                let _ = journal.kv_set(crate::RETIRED_SAID, &extension.name, &serde_json::Value::Null).await;
            }
            return;
        }
        if said.as_ref() == Some(&now) {
            return;
        }
        let data = json!({ "package": extension.name, "retired": now });
        let _ = journal.emit("package.retired", source, data).await;
        let _ = journal.kv_set(crate::RETIRED_SAID, &extension.name, &now).await;
    }

    /// Removes a package. Slots that ran on it keep their settings and say,
    /// when next asked to work, that there is nothing to run them. The
    /// behaviours it brought are no longer found by name; an instance of
    /// one keeps the version it was given and runs on.
    pub async fn remove_extension(&self, name: &str, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let _turn = self.inner.installing.lock().await;
        // One another installed package needs stays until that one goes.
        let needing: Vec<String> = {
            let installed = self.inner.extensions.lock().expect("agents lock");
            installed
                .values()
                .filter(|one| one.versioned.packages.contains_key(name))
                .map(|one| format!("`{}`", one.name))
                .collect()
        };
        if !needing.is_empty() {
            return Err(Error::conflict(format!(
                "`{name}` is needed by {}, which say so in their `requires`: remove {} first",
                needing.join(", "),
                if needing.len() == 1 { "that" } else { "those" }
            )));
        }
        if self.inner.extensions.lock().expect("agents lock").remove(name).is_none() {
            return Err(Error::not_found(format!("there is no extension called `{name}`")));
        }
        self.inner.adapters.lock().expect("agents lock").remove(name);
        self.inner.models.lock().expect("agents lock").remove(name);
        let _ = std::fs::remove_dir_all(self.inner.config.extensions.join(name));
        let data = json!({ "package": name });
        let _ = self.inner.journal.emit("package.removed", Source::actor(by.actor()), data).await;
        Ok(())
    }
}

/// A package as it is asked to be installed in a step of several: its
/// manifest, the files of its folder beside it, and where it came from.
#[derive(Clone, Debug)]
pub struct Asked {
    pub source: String,
    pub beside: BTreeMap<String, String>,
    pub given: Given,
}

/// Writes the new copy of a package whole, staged beside the one in place:
/// its manifest, where it came from, and the files it names, and nothing an
/// earlier one of its name left. The copy it replaces is kept in it: it may
/// be one its owner changed, and what is installed over it does not know.
fn write_copy(
    dir: &std::path::Path,
    name: &str,
    source: &str,
    origin: &Origin,
    files: &BTreeMap<String, String>,
) -> std::io::Result<()> {
    let copy = staged::new_copy(dir, name);
    std::fs::create_dir_all(&copy)?;
    let here = dir.join(name);
    match std::fs::read_to_string(here.join(MANIFEST)) {
        Ok(was) if was != source => std::fs::write(copy.join(REPLACED), was)?,
        // The same manifest again: what it once replaced is still what it replaced.
        Ok(_) => {
            if let Ok(was) = std::fs::read_to_string(here.join(REPLACED)) {
                std::fs::write(copy.join(REPLACED), was)?;
            }
        }
        Err(_) => {}
    }
    std::fs::write(copy.join(MANIFEST), source)?;
    origin.write(&copy)?;
    for (file, text) in files {
        let path = copy.join(file);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, text)?;
    }
    Ok(())
}

/// What `package.added` says of a package installed, with those installed in the same step where there were more.
fn added_said(extension: &Extension, origin: &Origin, together: &[String]) -> serde_json::Value {
    let behaviours: Vec<&String> = extension.behaviours.keys().collect();
    let actions: Vec<&String> = extension.actions.values().map(|action| &action.spec.name).collect();
    let mut data = json!({
        "package": extension.name, "program": extension.program, "actions": actions,
        "blueprints": behaviours, "version": origin.version, "from": origin.from,
        "sha256": origin.sha256,
    });
    if together.len() > 1 {
        data["together"] = json!(together);
    }
    data
}
