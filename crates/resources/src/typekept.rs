//! The kept types (`studio::typedrule::KEPT`, by name): read by whoever may read projects, written by an `admin` or
//! whoever holds `projects:write` (a scope of the whole factory), each change one write with what is said of it
//! (`type.saved`, `type.removed`). Where the factory has an application project each is its file there too
//! ([`crate::typefile`]): written as the type is, and followed for as long as the daemon runs, so that a file written
//! by hand or by an agent is taken where it reads and refused, once, with its line where it does not
//! (`type.refused`). A file taken out leaves its type: a type is taken away by `type remove`, and its file is
//! written again.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use kernel::{Error, Principal, Result, Source};
use serde_json::json;
use studio::typedrule::KEPT;

use crate::Handles;
use crate::events::{TYPE_REFUSED, TYPE_REMOVED, TYPE_SAVED};
use crate::typefile::{self, FOLDER};
use crate::types::Type;

/// Refuses writing a type to whoever may not.
pub(crate) fn may_write(by: &Principal) -> Result<()> {
    if by.can("admin") || by.can("projects:write") {
        return Ok(());
    }
    Err(Error::denied(format!(
        "writing a resource type takes `projects:write` or `admin`, which {} does not hold",
        by.name
    )))
}

impl Handles {
    /// Every kept type, by name.
    pub async fn types(&self, by: &Principal) -> Result<Vec<Type>> {
        by.require("projects:read")?;
        let kept = self.journal.kv_list(KEPT).await?;
        Ok(kept.into_iter().filter_map(|(_, value)| Type::read(&value).ok()).collect())
    }

    /// The kept type `name`.
    pub async fn type_named(&self, name: &str, by: &Principal) -> Result<Type> {
        by.require("projects:read")?;
        self.kept_type(name).await?.ok_or_else(|| missing(name))
    }

    pub(crate) async fn kept_type(&self, name: &str) -> Result<Option<Type>> {
        Ok(self.journal.kv_get(KEPT, name).await?.and_then(|value| Type::read(&value).ok()))
    }

    /// Keeps `one`, where it is new, the same as kept (no write), or a new version of what is kept; and its file.
    /// Answers whether it changed anything.
    pub async fn save_type(&self, one: Type, by: &Principal) -> Result<bool> {
        may_write(by)?;
        one.checked()?;
        let (name, version, actor, value) = (one.name.clone(), one.version, by.actor(), one.to_value());
        let (came, _) = self
            .journal
            .write(move |writing| {
                if let Some(kept) = writing.kept(KEPT, &name)?.and_then(|kept| Type::read(&kept).ok()) {
                    if kept.to_value() == value {
                        return Ok(Ok(false));
                    }
                    if version <= kept.version {
                        let was = kept.version;
                        return Ok(Err(if version == was {
                            format!(
                                "the type `{name}` is at version {was} already, and this changes it: a change of a \
                                 type is a new version (`version = {}`)",
                                was + 1
                            )
                        } else {
                            format!(
                                "the type `{name}` is at version {was}, and this says {version}: a type's versions \
                                 only grow (`version = {}`)",
                                was + 1
                            )
                        }));
                    }
                }
                writing.keep(KEPT, &name, &value)?;
                let said = json!({ "name": name, "version": version, "by": actor });
                writing.say(TYPE_SAVED, Source::actor(actor.clone()), said)?;
                Ok(Ok(true))
            })
            .await?;
        let changed = came.map_err(Error::conflict)?;
        self.write_type_file(&one);
        Ok(changed)
    }

    /// Takes the type `name` away, and its file. Its tables stay, owned by it: saved again, Update takes them up.
    pub async fn remove_type(&self, name: &str, by: &Principal) -> Result<()> {
        may_write(by)?;
        let (named, actor) = (name.to_string(), by.actor());
        let (was, _) = self
            .journal
            .write(move |writing| {
                if writing.kept(KEPT, &named)?.is_none() {
                    return Ok(false);
                }
                writing.forget(KEPT, &named)?;
                writing.say(
                    TYPE_REMOVED,
                    Source::actor(actor.clone()),
                    json!({ "name": named, "by": actor }),
                )?;
                Ok(true)
            })
            .await?;
        if !was {
            return Err(missing(name));
        }
        if let Some(file) = self.type_file(name) {
            let _ = std::fs::remove_file(file);
        }
        Ok(())
    }

    /// The file of the type `name` in the application project, where there is one.
    fn type_file(&self, name: &str) -> Option<PathBuf> {
        Some(self.shaped.folder()?.join(typefile::path_of(name)))
    }

    /// Writes `one`'s file, where it says other than it.
    fn write_type_file(&self, one: &Type) {
        let Some(file) = self.type_file(&one.name) else { return };
        let text = typefile::render(one);
        if std::fs::read_to_string(&file).ok().as_deref() == Some(text.as_str()) {
            return;
        }
        if let Some(folder) = file.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = std::fs::write(file, text);
    }

    /// Follows the types' files until the daemon stops.
    pub async fn follow_types(self, watch: hosting::Watch) {
        let mut heard =
            self.journal.follow_every(self.journal.now(), "project.file.changed,project.moved,part.given");
        let mut changes = watch.within(&[]).or_looking_slowly();
        let mut said = HashSet::new();
        let mut due = true;
        loop {
            // The types' folder where it is there, else the application project's, which the system says of a
            // folder made in: one not there is followed by looking at it once a second, which woke the daemon at
            // rest in every factory that had no type yet (card 956).
            let folders: Vec<PathBuf> = self
                .shaped
                .folder()
                .map(|top| if top.join(FOLDER).is_dir() { top.join(FOLDER) } else { top })
                .into_iter()
                .collect();
            let named: Vec<&Path> = folders.iter().map(PathBuf::as_path).collect();
            if !watch.within_now(&mut changes, &named).is_empty() {
                due = true;
            }
            if due {
                self.look_at_types(&mut said).await;
            }
            tokio::select! {
                () = changes.next(), if !named.is_empty() => due = true,
                event = heard.next() => {
                    let Ok(event) = event else { return };
                    let ours = self.shaped.application();
                    due = event.topic != "project.file.changed"
                        || (event.data["project"].as_str() == ours.as_deref()
                            && event.data["path"].as_str().is_some_and(|path| typefile::name_of(path).is_some()));
                }
            }
        }
    }

    /// Looks at every type's file once: one that says what is kept is left, one that reads is taken (or written
    /// again where it says an older version), one that does not is said once (`said`, by what it said), and a
    /// kept type with no file is given one.
    pub async fn look_at_types(&self, said: &mut HashSet<String>) {
        let Some(top) = self.shaped.folder() else { return };
        let Ok(kept) = self.types(&Principal::system()).await else { return };
        let mut filed: HashSet<String> = HashSet::new();
        let mut files: Vec<(String, String)> = Vec::new();
        for entry in std::fs::read_dir(top.join(FOLDER)).into_iter().flatten().flatten() {
            let path = format!("{FOLDER}/{}", entry.file_name().to_string_lossy());
            let Some(name) = typefile::name_of(&path).map(str::to_string) else { continue };
            filed.insert(name.clone());
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                files.push((name, text));
            }
        }
        for (name, text) in files {
            let was = kept.iter().find(|one| one.name == name);
            if was.is_some_and(|was| typefile::render(was) == text) {
                continue;
            }
            let refused = match typefile::read(&text) {
                Ok(one) if one.name != name => Some(format!(
                    "line 1: the file is called `{name}.toml` and names the type `{}`: a type's file is called \
                     after it",
                    one.name
                )),
                Ok(one) if was.is_some_and(|was| was.version > one.version) => {
                    // An older version than is kept: the kept type is the truth, and its file says it again.
                    self.write_type_file(was.expect("kept"));
                    None
                }
                Ok(one) => self
                    .save_type(one, &Principal::system())
                    .await
                    .err()
                    .map(|err| format!("line 1: {}", err.message)),
                Err(why) => Some(why),
            };
            if let Some(why) = refused
                && said.insert(format!("{name}\n{text}"))
            {
                let path = typefile::path_of(&name);
                let data = json!({ "name": name, "path": path, "why": why });
                let _ = self.journal.emit(TYPE_REFUSED, Source::actor("system"), data).await;
            }
        }
        for one in kept.iter().filter(|one| !filed.contains(&one.name)) {
            self.write_type_file(one);
        }
    }
}

fn missing(name: &str) -> Error {
    Error::not_found(format!("there is no type `{name}`: `{} type list` lists those there are", brand::CLI))
}
