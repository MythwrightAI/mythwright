//! A factory's own parts: what the program runs that a person may change,
//! held as files of a project of the factory's (the application project),
//! read from there first, and carried across an upgrade without anything
//! the person changed being replaced unasked.
//!
//! **What a factory is given.** A new factory is given a workspace named
//! after the product, holding two projects: the application project,
//! whose folder holds each part as a file ([`catalog`]: the blueprints
//! that ship as JavaScript, the words agents are told, the packages'
//! manifests, the client's themes, and what the behaviours that ship in
//! Rust are applied with, the start screen a window shows with no tab
//! open, the tabs every channel's Tools panel comes with ([`tooled`]), and the agent templates, [`templates`]), and an internal project, a library and a board
//! for the person's own notes ([`given`]). A factory from before is offered
//! the same once, and given it only where somebody says yes ([`offered`]).
//!
//! **What its own is.** Each part as the program shipped it when it was
//! last written there is kept beside the project, in the factory's place
//! for the project's own (`<data>/blueprints/projects/<project>/shipped/`):
//! a part whose file says other than that is the factory's own from then
//! on, and is what is read in place of what ships ([`Shaped::own`]),
//! wherever the program reads a part: the words an agent is asked in
//! (`runner::words`), a blueprint (loaded as the factory's own as its
//! file is saved, [`followed`]), what the packages that came with this
//! installation say (`agents::Agents::came_with`), the themes offered to
//! everybody, and what a behaviour is applied with unless told
//! (`runner::words::Defaults`). A file that still holds a place both
//! sides changed, as a merge marks one, is not read.
//!
//! **An upgrade** ([`upgraded`]): as the daemon starts, each part whose
//! file is as it was written is written again as this program ships it,
//! quietly; each the factory changed whose shipped version changed too is
//! left as it is, and a card on the application project's board says what
//! the new version changes against what was changed here, with the two put
//! together ([`merged`]), for the person to take, to keep theirs, to keep
//! theirs and be offered no more of that part, or to hand to an agent
//! ([`settled`]).

pub mod booted;
pub mod catalog;
pub mod cleaned;
pub mod events;
pub mod given;
pub mod insights;
pub mod merged;
pub mod offered;
pub mod packaged;
pub mod settled;
pub mod sheet;
pub mod started;
pub mod styled;
pub mod telemetry;
pub mod templated;
pub mod templates;
pub mod themes;
pub mod tooled;
pub mod upgraded;
pub mod words;

mod committed;
mod followed;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::{Principal, Result, Source};
use runner::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use studio::Studio;

pub use catalog::{Kind, Part};

/// Where what is kept of the parts is, in the factory's journal.
pub const NAMESPACE: &str = "parts";
const STATE: &str = "state";

/// The folder of the factory's place for the application project's own
/// that keeps each part as it was last written from what ships.
pub const SHIPPED: &str = "shipped";

/// How far a factory has come with its workspace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    /// Neither given nor offered.
    #[default]
    None,
    /// Offered, and not answered.
    Offered,
    /// Offered, and turned down.
    Declined,
    /// Being given: a start that finds it so gives the rest.
    Giving,
    /// Given.
    Given,
}

/// A part the factory changed whose shipped version changed too, waiting
/// on somebody's word.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    /// The card that says so, where there is one.
    pub card: Option<String>,
    /// The hash of the shipped version it waits on.
    pub shipped: String,
    /// How many places both changed differently.
    pub conflicts: usize,
}

/// What is kept of the parts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub workspace: Standing,
    /// The workspace given, by its id.
    #[serde(default)]
    pub space: Option<String>,
    /// The application project, by its id.
    #[serde(default)]
    pub application: Option<String>,
    /// The internal project, by its id.
    #[serde(default)]
    pub internal: Option<String>,
    /// The account it was given or offered to: whom it tells, and as whom
    /// a part heard saved is loaded.
    #[serde(default)]
    pub by: Option<String>,
    /// The parts whose new versions are offered no more.
    #[serde(default)]
    pub left: BTreeSet<String>,
    /// The parts waiting on somebody's word, by path.
    #[serde(default)]
    pub waiting: BTreeMap<String, Waiting>,
    /// What of the blueprints' files was loaded as the factory's own, by
    /// the blueprint's name: the hash of the file and the version it made.
    #[serde(default)]
    pub loaded: BTreeMap<String, (String, String)>,
    /// The parts said once not to be read, by path, with the hash of what
    /// was said of.
    #[serde(default)]
    pub refused: BTreeMap<String, String>,
    /// The version of the factory's own stylesheet last said (`styled`),
    /// nothing where there was none.
    #[serde(default)]
    pub style: Option<String>,
    /// Whether that stylesheet is switched off for everybody.
    #[serde(default)]
    pub style_off: bool,
    /// The hash of the start screen's file last said (`started`), nothing
    /// where there was none.
    #[serde(default)]
    pub start: Option<String>,
    /// The hash of the file of the tabs every channel comes with last said
    /// (`tooled`), nothing where there was none.
    #[serde(default)]
    pub tools: Option<String>,
    /// Who vouched for what each agent template of the factory's own says,
    /// by its path ([`templated`]).
    #[serde(default)]
    pub vouched: BTreeMap<String, templated::Vouched>,
}

/// The factory's keeper of its own parts.
#[derive(Clone)]
pub struct Shaped {
    inner: Arc<Inner>,
}

struct Inner {
    journal: Journal,
    studio: Studio,
    engine: Engine,
    agents: agents::Agents,
    kept: Arc<modules::Kept>,
    /// The packages that came with this installation.
    packages: Option<PathBuf>,
    /// Whether a new factory is given its workspace, and one from before offered it.
    gives: bool,
    state: Mutex<State>,
    /// Held from reading what is kept to writing it again, so that two
    /// changes at once are both kept.
    changing: tokio::sync::Mutex<()>,
}

/// The keeper as what it holds holds it: weakly, so that nothing it holds
/// keeps it, and the node, from being given back.
#[derive(Clone)]
pub struct Reading(std::sync::Weak<Inner>);

impl Reading {
    /// The keeper, while it is there.
    pub fn get(&self) -> Option<Shaped> {
        self.0.upgrade().map(|inner| Shaped { inner })
    }
}

/// What the keeper is handed.
pub struct Handed {
    pub journal: Journal,
    pub studio: Studio,
    pub engine: Engine,
    pub agents: agents::Agents,
    pub kept: Arc<modules::Kept>,
    pub packages: Option<PathBuf>,
    pub gives: bool,
}

impl Shaped {
    /// The keeper, with what was kept read.
    pub async fn open(handed: Handed) -> Result<Shaped> {
        let Handed { journal, studio, engine, agents, kept, packages, gives } = handed;
        let state = journal
            .kv_get(NAMESPACE, STATE)
            .await?
            .and_then(|kept| serde_json::from_value::<State>(kept).ok())
            .unwrap_or_default();
        // Its files are the factory's own parts, which `files:write` alone never writes (card 1379).
        studio.projects.parts_in(state.application.clone());
        let shaped = Shaped {
            inner: Arc::new(Inner {
                journal,
                studio,
                engine,
                agents,
                kept,
                packages,
                gives,
                state: Mutex::new(state),
                changing: tokio::sync::Mutex::default(),
            }),
        };
        // What came with this installation is read through what the factory keeps of its own of it.
        // Held weakly by what the keeper holds itself: a node held by its own
        // engine and agents through this would never be given back.
        let reading = shaped.reading();
        shaped.inner.agents.came_with(Arc::new(move |folder| reading.get()?.manifest(folder)));
        shaped.inner.engine.set_defaults(Arc::new(words::Defaulted(shaped.reading())));
        shaped.recheck_loaded().await?;
        Ok(shaped)
    }

    /// The keeper, held weakly: for what the keeper itself holds.
    pub fn reading(&self) -> Reading {
        Reading(Arc::downgrade(&self.inner))
    }

    /// What is kept, as it stands.
    pub fn state(&self) -> State {
        self.inner.state.lock().expect("parts lock").clone()
    }

    /// Changes what is kept, saying `topic` with `data` in the same write.
    pub(crate) async fn keep(
        &self,
        change: impl FnOnce(&mut State),
        said: Option<(&str, Value)>,
    ) -> Result<State> {
        let _turn = self.inner.changing.lock().await;
        let mut state = self.state();
        change(&mut state);
        let (value, said) =
            (serde_json::to_value(&state)?, said.map(|(topic, data)| (topic.to_string(), data)));
        self.inner
            .journal
            .write(move |writing| {
                writing.keep(NAMESPACE, STATE, &value)?;
                if let Some((topic, data)) = said {
                    writing.say(&topic, Source::actor("system"), data)?;
                }
                Ok(())
            })
            .await?;
        *self.inner.state.lock().expect("parts lock") = state.clone();
        self.inner.studio.projects.parts_in(state.application.clone());
        Ok(state)
    }

    pub(crate) fn studio(&self) -> &Studio {
        &self.inner.studio
    }

    pub(crate) fn engine(&self) -> &Engine {
        &self.inner.engine
    }

    /// How walls are held here, for the git that commits what is written.
    pub(crate) fn walls(&self) -> hosting::Walls {
        self.inner.agents.worked_in().walls()
    }

    pub(crate) fn kept(&self) -> &modules::Kept {
        &self.inner.kept
    }

    pub(crate) fn journal(&self) -> &Journal {
        &self.inner.journal
    }

    /// Whether this factory gives its workspace and offers it.
    pub fn gives(&self) -> bool {
        self.inner.gives
    }

    /// Every part this program ships.
    pub fn shipped(&self) -> Vec<Part> {
        catalog::shipped(self.inner.packages.as_deref())
    }

    /// The part at `path` as this program ships it.
    pub fn shipped_at(&self, path: &str) -> Option<Part> {
        catalog::shipped_at(self.inner.packages.as_deref(), path)
    }

    /// The application project, where there is one still.
    pub fn application(&self) -> Option<String> {
        let id = self.state().application?;
        self.inner.studio.projects.dir_of(&id).map(|_| id)
    }

    /// The application project's folder.
    pub fn folder(&self) -> Option<PathBuf> {
        self.inner.studio.projects.dir_of(&self.application()?)
    }

    /// Where each part is kept as it was last written from what ships.
    pub fn beside(&self) -> Option<PathBuf> {
        Some(self.inner.studio.projects.place_of(&self.application()?).join(SHIPPED))
    }

    /// The application project's file at `path`, as it is now.
    pub fn file(&self, path: &str) -> Option<String> {
        if !projects::own::is_safe_name(path) {
            return None;
        }
        std::fs::read_to_string(self.folder()?.join(path)).ok()
    }

    /// The part at `path` as it was last written from what ships.
    pub fn base(&self, path: &str) -> Option<String> {
        if !projects::own::is_safe_name(path) {
            return None;
        }
        std::fs::read_to_string(self.beside()?.join(path)).ok()
    }

    /// The part at `path` as the factory has made it its own: its file,
    /// where that says other than what it was last written as from what
    /// ships (or there was nothing of it that shipped) and holds no place
    /// both sides changed still to be put right.
    pub fn own(&self, path: &str) -> Option<String> {
        let file = self.file(path)?;
        if self.base(path).as_deref() == Some(file.as_str()) || merged::has_conflicts(&file) {
            return None;
        }
        Some(file)
    }

    /// The manifest the factory says for the package of `folder` that came
    /// with this installation, where it changed it.
    pub fn manifest(&self, folder: &str) -> Option<String> {
        self.own(&format!("{}/{folder}/extension.yaml", catalog::PACKAGES))
    }

    /// The themes the factory offers everybody of its parts: each of its
    /// `themes/` it changed or added, as the client is handed a theme.
    pub fn themes(&self) -> Vec<Value> {
        let Some(folder) = self.folder() else { return Vec::new() };
        let mut found = Vec::new();
        for entry in std::fs::read_dir(folder.join(catalog::THEMES)).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".json").filter(|id| !id.starts_with('.')) else { continue };
            let path = format!("{}/{name}", catalog::THEMES);
            if let Some(text) = self.own(&path)
                && let Ok(theme) = themes::read(id, &text)
            {
                found.push(theme);
            }
        }
        found.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        found
    }

    /// Whom it tells, and as whom a part heard saved is loaded: the account
    /// it was given or offered to, holding no more than a file heard saved
    /// is ever applied with (`settings::followed_scopes`).
    pub(crate) async fn owner(&self) -> Option<(String, Principal)> {
        let account = match self.state().by {
            Some(account) => self.inner.studio.identity.account(&account).await.ok()?,
            None => {
                let all = self.inner.studio.identity.accounts().await.ok()?;
                all.into_iter().find(|account| account.role == "owner")?
            }
        };
        let holds = self.inner.studio.identity.principal_of(&account);
        Some((account.id, holds))
    }

    /// Writes `text` as the part at `path` of the application project, and
    /// the same as what it was last written as from what ships where
    /// `beside`: the file first, so that one stopped between the two reads
    /// as changed here to what ships, and is put right then.
    pub(crate) fn write(&self, path: &str, text: &str, beside: bool) -> Result<()> {
        let (Some(folder), Some(kept)) = (self.folder(), self.beside()) else { return Ok(()) };
        write_at(&folder, path, text)?;
        if beside {
            write_at(&kept, path, text)?;
        }
        Ok(())
    }

    /// Writes `text` as what the part at `path` was last written as from what ships.
    pub(crate) fn write_beside(&self, path: &str, text: &str) -> Result<()> {
        let Some(kept) = self.beside() else { return Ok(()) };
        write_at(&kept, path, text)
    }

    /// The settings the factory gives the behaviour `name` unless told:
    /// those of its settings part that it changed, each a setting the
    /// behaviour takes, of a kind it takes.
    pub fn defaults(&self, name: &str) -> Option<Map<String, Value>> {
        let text = self.own(&catalog::of_setting(name))?;
        words::fitted(name, &text).ok()
    }
}

fn write_at(top: &Path, path: &str, text: &str) -> Result<()> {
    let at = top.join(path);
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(at, text)?;
    Ok(())
}
