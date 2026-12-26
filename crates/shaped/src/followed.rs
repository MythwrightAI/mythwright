//! The application project's files followed for as long as the daemon
//! runs, and looked at as it starts: each blueprint the factory changed
//! loaded as the factory's own as it is saved (one put back as it ships,
//! or holding a mark, taken away again, so that what ships is found), and
//! each part that cannot be used as it is said once, where the parts are
//! told, with why; what ran before runs still.
//!
//! A blueprint is loaded as `blueprint load <name> <file>` with no project
//! loads it: kept as a version and made the factory's current, as whom the
//! parts were given to, holding no more than a file heard saved is ever
//! applied with (`settings::followed_scopes`): a blueprint that may run a
//! command or use a secret is loaded by hand.

use std::path::{Path, PathBuf};

use behaviour::{Behaviours, Kind as Loaded};
use kernel::{Error, Principal};
use serde_json::json;

use crate::Shaped;
use crate::catalog::{self, Kind};

/// How deep a blueprint's file may be under `blueprints/`.
const DEEPEST: usize = 3;

impl Shaped {
    /// Follows the application project's files until the daemon stops.
    pub async fn follow(self, watch: hosting::Watch) {
        let mut heard = self
            .journal()
            .follow_every(self.journal().now(), "project.file.changed,project.moved,part.given");
        let mut changes = watch.within(&[]).or_looking_slowly();
        let mut due = true;
        loop {
            let folders = self.folders();
            let named: Vec<&Path> = folders.iter().map(PathBuf::as_path).collect();
            if !watch.within_now(&mut changes, &named).is_empty() {
                due = true;
            }
            if due {
                self.look().await;
            }
            tokio::select! {
                () = changes.next(), if !named.is_empty() => due = true,
                event = heard.next() => {
                    let Ok(event) = event else { return };
                    let ours = self.application();
                    due = event.topic == "part.given" || event.data["project"].as_str() == ours.as_deref();
                }
            }
        }
    }

    /// The application project's folder and every folder of parts in it.
    fn folders(&self) -> Vec<PathBuf> {
        let Some(top) = self.folder() else { return Vec::new() };
        let mut folders = vec![top.clone()];
        let mut under: Vec<(PathBuf, usize)> = [
            catalog::BLUEPRINTS,
            catalog::PROMPTS,
            catalog::PACKAGES,
            catalog::THEMES,
            catalog::SETTINGS,
            crate::styled::FOLDER,
            crate::started::FOLDER,
            crate::tooled::FOLDER,
            crate::templates::FOLDER,
        ]
        .iter()
        .map(|folder| (top.join(folder), 0))
        .collect();
        while let Some((folder, depth)) = under.pop() {
            if !folder.is_dir() || depth > DEEPEST {
                continue;
            }
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                if entry.path().is_dir() {
                    under.push((entry.path(), depth + 1));
                }
            }
            folders.push(folder);
        }
        folders
    }

    /// An older daemon could make a file current with permission to
    /// change agents. Withdraw that selection before the runner resumes,
    /// even if the file has since disappeared or its hash is unchanged.
    pub(crate) async fn recheck_loaded(&self) -> kernel::Result<()> {
        let by = Principal::system().within(&settings::followed_scopes());
        let vouch = vouch_as(self.engine(), &by);
        for (name, (_, version)) in self.state().loaded {
            if let Ok(found) = self.kept().find(&name, None)
                && found.meta().version == version
                && vouch(found.meta()).is_err()
            {
                self.kept().remove(None, &name, &by).await?;
                self.keep(move |state| drop(state.loaded.remove(&name)), None).await?;
            }
        }
        Ok(())
    }

    /// Looks at every part, and does what each as it is now asks.
    pub async fn look(&self) {
        self.restyled().await;
        self.restarted().await;
        self.retooled().await;
        let Some(top) = self.folder() else { return };
        let Some((_, owner)) = self.owner().await else { return };
        let by = owner.within(&settings::followed_scopes());
        for (name, path) in blueprints(&top.join(catalog::BLUEPRINTS)) {
            self.load(&name, &path, &by).await;
        }
        // Each other part that is the factory's own, read as it is read when it is used.
        let mut others: Vec<String> = Vec::new();
        for part in self.shipped() {
            if part.kind != Kind::Blueprint {
                others.push(part.path);
            }
        }
        for folder in [catalog::THEMES, crate::templates::FOLDER] {
            for entry in std::fs::read_dir(top.join(folder)).into_iter().flatten().flatten() {
                others.push(format!("{folder}/{}", entry.file_name().to_string_lossy()));
            }
        }
        others.sort();
        others.dedup();
        for path in others {
            let Some(text) = self.file(&path) else { continue };
            let why = match catalog::kind_of(&path) {
                _ if crate::merged::has_conflicts(&text) => Some(format!(
                    "it still marks a place both it and the new version changed (`{}`): it is read as it ships until \
                     that is put right",
                    crate::merged::MINE
                )),
                _ if self.own(&path).is_none() => None,
                Some(Kind::Setting) => {
                    catalog::setting_of(&path).and_then(|name| crate::words::fitted(&name, &text).err())
                }
                Some(Kind::Theme) => {
                    catalog::theme_of(&path).and_then(|id| crate::themes::read(id, &text).err())
                }
                // The loading screen's lines are any text: what cannot be said is left out, and said by `part booting`.
                Some(Kind::Start) if path == crate::booted::LINES => None,
                Some(Kind::Start) => crate::started::read(&text).err(),
                Some(Kind::Tools) => crate::tooled::read(&text).err(),
                Some(Kind::Template) => crate::templates::name_of(&path)
                    .and_then(|name| crate::templates::read(name, &text).err()),
                Some(Kind::Package) => package_said(&text),
                Some(Kind::Insight) => crate::insights::wrong(&text),
                Some(Kind::Prompt) => prompt_said(&path, &text),
                _ => None,
            };
            match why {
                Some(why) => self.refused(&path, &text, &why).await,
                None => self.forget_refused(&path).await,
            }
        }
    }

    /// Loads the blueprint `name` from its file at `path` as the factory's
    /// own where it is the factory's own and was not loaded from that
    /// text, and takes away what was loaded of it where it is not.
    async fn load(&self, name: &str, path: &str, by: &Principal) {
        let state = self.state();
        let had = state.loaded.get(name).cloned();
        let Some(text) = self.own(path) else {
            // Put back as it ships: what ships is found again, where nothing else was made current since.
            if let Some((_, version)) = had {
                let current = self
                    .kept()
                    .list()
                    .into_iter()
                    .any(|one| one["name"] == name && one["current"] == version);
                if current {
                    let _ = self.kept().remove(None, name, by).await;
                }
                let name = name.to_string();
                let _ = self.keep(move |state| drop(state.loaded.remove(&name)), None).await;
            }
            return;
        };
        let hash = modules::hash(text.as_bytes());
        if had.as_ref().is_some_and(|(was, _)| *was == hash) || state.refused.get(path) == Some(&hash) {
            return;
        }
        let vouch = vouch_as(self.engine(), by);
        let words = Default::default();
        let loading = modules::Loading {
            kind: Loaded::Script,
            source: &text,
            by,
            project: None,
            name: Some(name),
            vouch: &vouch,
            words: &words,
        };
        match self.kept().load_in(loading).await {
            Ok(loaded) => {
                let (name, path) = (name.to_string(), path.to_string());
                let _ = self
                    .keep(
                        move |state| {
                            state.loaded.insert(name, (hash, loaded.version));
                            state.refused.remove(&path);
                        },
                        None,
                    )
                    .await;
            }
            Err(error) => self.refused(path, &text, &error.message).await,
        }
    }

    /// Says once, for this text of it, that the part at `path` could not be
    /// used, and why: in the inbox of whom the parts are told.
    async fn refused(&self, path: &str, text: &str, why: &str) {
        let hash = modules::hash(text.as_bytes());
        if self.state().refused.get(path) == Some(&hash) {
            return;
        }
        let owned = path.to_string();
        let said = json!({ "path": path, "why": why });
        if self
            .keep(move |state| drop(state.refused.insert(owned, hash)), Some(("part.refused", said)))
            .await
            .is_err()
        {
            return;
        }
        let Some((account, _)) = self.owner().await else { return };
        let telling = talk::telling::Telling {
            to: vec![format!("user:{account}")],
            says: format!(
                "`{path}` of the factory's own parts is not used as it is: {why}. What ran before runs still."
            ),
            why: "refused".to_string(),
            about: self.application().unwrap_or_default(),
            place: String::new(),
            said_by: format!("once part {path} {}", modules::hash(text.as_bytes())),
            parts: Vec::new(),
            agent: String::new(),
            notice: None,
            kind: "parts.refused".into(),
        };
        let _ = self.studio().channels.tell(&Principal::system(), telling).await;
    }

    async fn forget_refused(&self, path: &str) {
        if self.state().refused.contains_key(path) {
            let owned = path.to_string();
            let _ = self.keep(move |state| drop(state.refused.remove(&owned)), None).await;
        }
    }
}

/// Why words the daemon tells agents itself, changed here, will not do,
/// where they will not: a blank they are not handed, or one whose words
/// are read back from what the agent answers left out. They are passed
/// over for what ships as they are told (`blocks::told`); this says so.
fn prompt_said(path: &str, text: &str) -> Option<String> {
    let mut told = agents::prompts::every().chain(deciding::prompts::PROMPTS);
    let prompt = told.find(|prompt| catalog::of_words(prompt.name).as_deref() == Some(path))?;
    prompt.unfit(text)
}

/// Why a package's manifest changed here cannot be read, where it cannot.
fn package_said(text: &str) -> Option<String> {
    agents::Agents::read_package(text, &Default::default()).err().map(|why| why.message)
}

/// Each blueprint's file under `top`, by the name it is found by and its
/// path in the application project.
fn blueprints(top: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut under = vec![(top.to_path_buf(), String::new(), 0)];
    while let Some((folder, within, depth)) = under.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            if file.starts_with('.') {
                continue;
            }
            if entry.path().is_dir() && depth < DEEPEST {
                under.push((entry.path(), format!("{within}{file}/"), depth + 1));
            } else if let Some(stem) = file.strip_suffix(".js").filter(|stem| !stem.is_empty()) {
                found.push((format!("{within}{stem}"), format!("{}/{within}{file}", catalog::BLUEPRINTS)));
            }
        }
    }
    found.sort();
    found
}

/// What is asked of what a blueprint says of itself before it is kept:
/// that whoever loads it holds what running it takes, since it runs as
/// whoever starts what it is used in.
pub fn vouch_as(
    engine: &runner::Engine,
    who: &Principal,
) -> impl Fn(&behaviour::Meta) -> kernel::Result<()> + Sync + use<> {
    let (engine, vouching) = (engine.clone(), who.clone());
    move |meta: &behaviour::Meta| -> kernel::Result<()> {
        let needs =
            engine.needs_of(meta).map_err(|why| Error::invalid(format!("it cannot run here: {why}")))?;
        let part = |need: &str| vouching.scopes.iter().any(|held| held.starts_with(&format!("{need}:")));
        match needs.iter().find(|need| !vouching.can(need) && (need.as_str() == "agents" || !part(need))) {
            Some(need) => Err(Error::denied(format!(
                "{} may not load it from a file heard saved: it may use `{need}`, which is never held for that, and \
                 it runs as whoever starts what it is used in; load it by hand with `{} blueprint load`",
                vouching.name,
                brand::CLI
            ))),
            None => Ok(()),
        }
    }
}
