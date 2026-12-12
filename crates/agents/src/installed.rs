//! The packages that are installed: adding one, replacing one, taking one
//! away, and knowing which are not what came with this installation.
//!
//! A package is installed as a copy of its one file. What comes with the
//! product goes on changing, and the copy says what the package said when
//! it was installed. Nothing is replaced unasked: the copy may be one its
//! owner changed.

use std::collections::BTreeMap;
use std::sync::Arc;

use kernel::{Error, Principal, Result, Source};
use serde_json::json;

use crate::Agents;
use crate::came::Differs;
use crate::extension::{self, Extension, MANIFEST, REPLACED};
use extensions::origin::{Given, Origin};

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
    pub(crate) fn came_all(&self) -> BTreeMap<String, Arc<Extension>> {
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
        let came = self.came_all();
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
        // A package says what program this daemon runs: the owner's call.
        by.require("admin")?;
        let extension = Extension::load_package(source, beside).map_err(|problems| {
            Error::invalid(format!("the package does not check: {}", problems.join("; ")))
        })?;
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
        let unmet = {
            let installed = self.inner.extensions.lock().expect("agents lock");
            let at = |name: &str| installed.get(name).map(|one| one.versioned.version.clone());
            let mut unmet = extension.versioned.unmet(&extension.name, brand::VERSION, &at);
            // Put in place of one another installed package needs, it must still be what that one needs.
            let version = extension.versioned.version.as_deref();
            unmet.extend(
                installed
                    .values()
                    .filter(|one| one.name != extension.name)
                    .filter_map(|one| one.versioned.broken_by(&one.name, &extension.name, version)),
            );
            unmet
        };
        if !unmet.is_empty() {
            return Err(Error::conflict(format!("{}. Nothing was installed.", unmet.join("; "))));
        }
        let dir = self.inner.config.extensions.join(&extension.name);
        std::fs::create_dir_all(&dir)?;
        // The one it replaces is kept beside it: it may be one its owner
        // changed, and what is installed over it does not know.
        if let Ok(was) = std::fs::read_to_string(dir.join(MANIFEST))
            && was != source
        {
            std::fs::write(dir.join(REPLACED), was)?;
        }
        std::fs::write(dir.join(MANIFEST), source)?;
        let origin = given.origin(source, beside, extension.versioned.version.as_deref(), brand::VERSION);
        origin.write(&dir)?;
        // What is beside it is what this package names, and nothing an
        // earlier one of its name left.
        let _ = std::fs::remove_dir_all(dir.join(extensions::brought::BLUEPRINTS));
        let _ = std::fs::remove_dir_all(dir.join(extensions::brought::BEHAVIOURS));
        for (file, text) in &extension.files {
            let path = dir.join(file);
            if let Some(folder) = path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(path, text)?;
        }
        let extension = Arc::new(extension);
        let name = extension.name.clone();
        self.inner.extensions.lock().expect("agents lock").insert(name.clone(), extension.clone());
        self.inner.models.lock().expect("agents lock").remove(&name);
        if extension.agent {
            self.add_adapter(&name, Arc::new(extension::Packaged(extension.clone())));
        } else {
            // It may be replacing one of its name that did bring an agent.
            self.inner.adapters.lock().expect("agents lock").remove(&name);
        }
        let behaviours: Vec<&String> = extension.behaviours.keys().collect();
        let actions: Vec<&String> = extension.actions.values().map(|action| &action.spec.name).collect();
        let data = json!({
            "package": name, "program": extension.program, "actions": actions,
            "blueprints": behaviours, "version": origin.version, "from": origin.from,
            "sha256": origin.sha256,
        });
        let _ = self.inner.journal.emit("package.added", Source::actor(by.actor()), data).await;
        self.say_retired(&extension, Source::actor(by.actor())).await;
        // One that says less of its program's sign-in than the one it
        // replaces: its agents may be in no kept channel any more.
        self.settle_kept().await;
        Ok(extension)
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
