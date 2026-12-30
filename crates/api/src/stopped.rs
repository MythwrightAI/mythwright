//! What an update left for the owner to look at, looked for: the first of
//! those lists, what names another project's version of a blueprint and
//! stops for it (`conducting::stopped` says what is on it), and where a
//! start has each told of once ([`left_by_update`], by
//! `conducting::owners`).
//!
//! **What is refused is the runner's to say.** Each name found is asked by
//! [`runner::Engine::refused_to`], which asks as the step itself is asked.
//! What is here is where the names are:
//!
//! - in the **text**: the steps it writes out (`modules::begins`), what it
//!   attaches (`uses`), and its settings' defaults;
//! - in a **process** of one: the same, and what it was applied with;
//! - in a **row** that is handed to one: a cell of a table that a
//!   blueprint that ships takes and the project runs its own of, of a
//!   table such a text reads itself, or what a row hands on to a loaded
//!   text it names.
//!
//! A row that what ships takes goes on, and is not listed; nor is a name
//! that a text puts together as it runs, which nothing here can find: the
//! list says so (`NOTE`). One that is written out in a text that begins
//! something it is told as it runs is listed as one it **may** begin.
//!
//! What was under way goes on: a child that runs already is found by the
//! step that began it, and is not listed for that run.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use behaviour::{Kind, Meta};
use conducting::owners::Left;
use conducting::stopped::{LIST, Line, NOTE, Stopped, Unread, says, takes};
use kernel::{Error, Fields, Result};
use modules::Kept;
use modules::begins::{Begins, Elsewhere, Worth, Written};
use runner::{Engine, InstanceStatus, ProcessFilter, ProcessInfo, Refused};
use serde_json::{Map, Value};
use typed::Collection;

use crate::state::App;

/// How many processes are looked through.
const MOST: usize = 100_000;

/// Tells the owner once of each list this update leaves them, one after
/// another, as the factory runs. One that cannot be looked through now is
/// measured as failed and looked through at the next start, and keeps none
/// after it from being told. Another list is one more [`Left`] here.
pub async fn left_by_update(app: App) {
    let stopped = Left { list: LIST, lines: async { Ok(stopped(&app).await?.lines.len()) }, says };
    let _ = app.conducting.told_once(stopped).await;
}

/// The rows of a table: the id and the cells of each.
type Rows = Vec<(String, Map<String, Value>)>;

/// What is looked through of one project.
struct Place {
    id: String,
    name: String,
    /// Each table with a cell that may name a blueprint, with its rows.
    tables: Vec<(Collection, Rows)>,
}

/// What will stop, as it is now.
pub async fn stopped(app: &App) -> Result<Stopped> {
    if !app.behaviours.any() {
        return Ok(Stopped { note: NOTE, ..Stopped::default() });
    }
    let (mut places, mut unread) = (Vec::new(), Vec::new());
    let collections = &app.studio.collections;
    for project in app.studio.projects.list().await? {
        let mut tables = Vec::new();
        for table in collections.list(Some(&project.id)).await? {
            if table.project != project.id || !typed::begins::names_some(&table) {
                continue;
            }
            match collections.records(&table).await {
                Ok(rows) => tables.push((table, rows.into_iter().map(|row| (row.id, row.data)).collect())),
                Err(why) => {
                    let (project, id) = (Some(project.id.clone()), table.name.clone());
                    unread.push(Unread { project, id, why: why.message });
                }
            }
        }
        places.push(Place { id: project.id, name: project.name, tables });
    }
    let live = ProcessFilter { live_only: true, limit: MOST, ..ProcessFilter::default() };
    let processes = app.engine.processes(live).await?;
    let (engine, kept) = (app.engine.clone(), app.behaviours.clone());
    // Texts are read, and some compiled: off the tasks that serve.
    let looked = tokio::task::spawn_blocking(move || {
        let (texts, lines) = (HashMap::new(), BTreeSet::new());
        let mut looking = Looking { engine, kept, places, texts, lines, unread };
        looking.texts();
        looking.processes(&processes);
        looking.rows(&processes);
        looking.said()
    });
    looked.await.map_err(|_| Error::internal("looking for what will stop was cut off before it was done"))
}

/// A text somebody loaded, as it is read.
struct Text {
    name: String,
    version: String,
    meta: Meta,
    written: Written,
}

/// A version a text is refused, and how it is named.
#[derive(Clone)]
struct Hit {
    refused: Refused,
    /// The setting it was handed in, where it is one the text was handed itself.
    given: Option<String>,
    may: bool,
}

impl Hit {
    fn sure(refused: Refused) -> Hit {
        Hit { refused, given: None, may: false }
    }
}

struct Looking {
    engine: Engine,
    kept: Arc<Kept>,
    places: Vec<Place>,
    /// Each loaded text read so far; none for one that cannot be.
    texts: HashMap<String, Option<Arc<Text>>>,
    lines: BTreeSet<Line>,
    unread: Vec<Unread>,
}

/// A name as it is written: its name, and its version where one is said.
fn parted(name: &str) -> (&str, Option<&str>) {
    behaviour::split(name).map_or((name, None), |(name, version)| (name, Some(version)))
}

impl Looking {
    /// The loaded text `version` of `name`, run in `project`, where it can be read.
    fn text(&mut self, project: Option<&str>, name: &str, version: &str) -> Option<Arc<Text>> {
        let id = behaviour::named(name, version);
        if let Some(read) = self.texts.get(&id) {
            return read.clone();
        }
        let text = match self.read(name, version) {
            Ok(text) => Some(Arc::new(text)),
            Err(why) => {
                self.unread.push(Unread { project: project.map(str::to_string), id: id.clone(), why });
                None
            }
        };
        self.texts.insert(id, text.clone());
        text
    }

    fn read(&self, name: &str, version: &str) -> std::result::Result<Text, String> {
        let row = self.kept.row(name, version).ok_or("it is kept no more")?;
        if row.kind != Kind::Script {
            return Err("it is a WebAssembly module, whose names are not written out".into());
        }
        let meta = self.engine.behaviour_found(None, name, Some(version))?.meta().clone();
        let acts = |word: &str| self.engine.registry().get(word).is_some();
        let written = modules::begins::written(&row.source, &acts)?;
        Ok(Text { name: name.into(), version: version.into(), meta, written })
    }

    /// Whether what `begins` begins in `own` has a setting that names blueprints, handed something known only as it runs.
    fn hands_on(&self, own: Option<&str>, begins: &Begins) -> bool {
        let Worth::Said(Value::String(name)) = &begins.name else { return false };
        let (name, version) = parted(name);
        let Ok(found) = self.engine.behaviour_found(own, name, version) else { return false };
        found.meta().takes.iter().any(|setting| {
            (setting.names_blueprints() || !setting.offers_in.is_empty())
                && begins.with.cell(&setting.name).is_some_and(|worth| worth.is_open())
        })
    }

    /// Whether `text`, run in `own`, begins something it is told as it runs, or hands on what names one.
    fn passes(&self, text: &Text, own: Option<&str>) -> bool {
        text.written.open() || text.written.begins.iter().any(|begins| self.hands_on(own, begins))
    }

    /// The project a step begins what it names in: another, where the step says one that there is.
    fn project_of(&self, own: Option<&str>, begins: &Begins) -> Option<String> {
        let elsewhere = begins.elsewhere.as_ref().and_then(|elsewhere| {
            let (said, called) = match elsewhere {
                Elsewhere::Project(said) => (said.value(), false),
                Elsewhere::Called(said) => (said.value(), true),
            };
            let said = said.as_str()?;
            self.places.iter().find(|place| place.id == said || (called && place.name == said))
        });
        elsewhere.map(|place| place.id.clone()).or_else(|| own.map(str::to_string))
    }

    /// What `text` writes out that a step of it in `own` is refused.
    fn written(&self, text: &Text, own: Option<&str>) -> Vec<Hit> {
        let mut hits = Vec::new();
        for begins in &text.written.begins {
            let (project, with) = (self.project_of(own, begins), begins.with.fields());
            let (names, open) = match &begins.name {
                Worth::Said(Value::String(name)) => (vec![name.clone()], false),
                Worth::Open(words) => (words.clone(), true),
                _ => (Vec::new(), false),
            };
            for name in &names {
                let to = (name.as_str(), project.as_deref());
                let refused = match begins.asked {
                    true => self.engine.refused_to(own, to, &with),
                    false => self.engine.refused_in(own, to, &with),
                };
                for refused in refused {
                    let setting = refused.setting.as_ref().and_then(|setting| begins.with.cell(setting));
                    let may = open || setting.is_some_and(|worth| worth.is_open());
                    hits.push(Hit { refused, given: None, may });
                }
            }
            // Handed to something known only as it runs: which of it names one is not known.
            if open {
                hits.extend(self.versions_in(&Value::Object(with), own));
            }
        }
        if self.passes(text, own) {
            let loose = text.written.loose.iter();
            hits.extend(loose.flat_map(|word| self.versions_in(&Value::from(word.as_str()), own)));
        }
        hits
    }

    /// Each word of `value` that is a version `own` is refused, as one that may be begun.
    fn versions_in(&self, value: &Value, own: Option<&str>) -> Vec<Hit> {
        match value {
            Value::String(word) if behaviour::split(word).is_some() => {
                let refused = self.engine.refused_to(own, (word, own), &Fields::new());
                refused.into_iter().map(|refused| Hit { may: true, ..Hit::sure(refused) }).collect()
            }
            Value::Array(all) => all.iter().flat_map(|one| self.versions_in(one, own)).collect(),
            Value::Object(all) => all.values().flat_map(|one| self.versions_in(one, own)).collect(),
            _ => Vec::new(),
        }
    }

    /// What `text`, run in `own` and handed `params`, is refused of what they name, where it begins what it is handed.
    fn given(&self, text: &Text, own: Option<&str>, params: &Fields) -> Vec<Hit> {
        if !self.passes(text, own) {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for setting in &text.meta.takes {
            let Some(value) = params.get(&setting.name) else { continue };
            let mut found = Vec::new();
            if setting.names_blueprints() || !setting.offers_in.is_empty() {
                for begins in setting.begins(value) {
                    let refused = self.engine.refused_to(own, (&begins.name, own), &begins.with);
                    found.extend(refused.into_iter().map(Hit::sure));
                }
            } else if text.written.open() {
                // Nothing says that this one names a blueprint: only what begins a name it is told may begin it.
                found = self.versions_in(value, own);
            }
            hits.extend(found.into_iter().map(|hit| Hit { given: Some(setting.name.clone()), ..hit }));
        }
        hits
    }

    /// What is begun with `text` as it is attached (`uses`), and its settings' defaults, that are refused in `own`.
    fn at_start(&self, text: &Text, own: Option<&str>) -> Vec<Hit> {
        let mut hits = Vec::new();
        for attached in &text.meta.uses {
            let refused = self.engine.refused_to(own, (&attached.behaviour, own), &attached.with);
            hits.extend(refused.into_iter().map(Hit::sure));
        }
        let mut defaults = Fields::new();
        for setting in &text.meta.takes {
            if let Some(default) = &setting.default {
                defaults.insert(setting.name.clone(), default.clone());
            }
        }
        hits.extend(self.given(text, own, &defaults));
        hits
    }

    /// The line of `hit`, found in `project` (none: in what the factory keeps for all).
    fn line(&self, project: Option<&str>, (what, id, at): (&'static str, &str, String), hit: &Hit) -> Line {
        let (cli, version) = (brand::CLI, hit.refused.version.as_str());
        let (name, number) = parted(version);
        let whose = self.kept.whose(name, number.unwrap_or_default());
        let has = whose.iter().find(|one| self.kept.own_of(one, name).as_deref() == number);
        let text = has.map(|one| format!("{cli} blueprint show {name} --source --project {one}"));
        let mut load = format!("{cli} blueprint load {name} <file>");
        if let Some(project) = project {
            load.push_str(&format!(" --project {project}"));
        }
        Line {
            project: project.map(str::to_string),
            what,
            id: id.to_string(),
            at,
            names: hit.refused.named.clone(),
            version: version.to_string(),
            whose,
            stops_in: Vec::new(),
            may: hit.may,
            load,
            text,
        }
    }

    /// Puts `line` on the list, once: as what is begun, where one place says that it is and another that it may be.
    fn put(&mut self, line: Line) {
        let other = Line { may: !line.may, ..line.clone() };
        if line.may && self.lines.contains(&other) {
            return;
        }
        self.lines.remove(&other);
        self.lines.insert(line);
    }

    /// Each text a project runs of its own, and each of the factory's in every project that has none of its name.
    fn texts(&mut self) {
        for (owner, row) in self.kept.in_use() {
            if owner.as_ref().is_some_and(|owner| !self.places.iter().any(|place| place.id == *owner)) {
                continue;
            }
            let Some(text) = self.text(owner.as_deref(), &row.name, &row.version) else { continue };
            let id = behaviour::named(&row.name, &row.version);
            let runs_in: Vec<String> = match &owner {
                Some(owner) => vec![owner.clone()],
                None => {
                    let ids = self.places.iter().map(|place| place.id.clone());
                    ids.filter(|place| self.kept.own_of(place, &row.name).is_none()).collect()
                }
            };
            let mut stops: BTreeMap<(String, String), (Hit, BTreeSet<String>)> = BTreeMap::new();
            for own in runs_in {
                let mut hits = self.written(&text, Some(&own));
                hits.extend(self.at_start(&text, Some(&own)));
                for hit in hits {
                    let key = (hit.refused.version.clone(), hit.given.clone().unwrap_or_default());
                    let (had, stops_in) = stops.entry(key).or_insert_with(|| (hit.clone(), BTreeSet::new()));
                    had.may &= hit.may;
                    stops_in.insert(own.clone());
                }
            }
            for ((_, at), (hit, stops_in)) in stops {
                let line = self.line(owner.as_deref(), ("text", &id, at), &hit);
                // A text of a project's own stops in that one, which its line says already.
                let stops_in = if owner.is_none() { stops_in.into_iter().collect() } else { Vec::new() };
                self.put(Line { stops_in, ..line });
            }
        }
    }

    /// Each process on a loaded text.
    fn processes(&mut self, processes: &[ProcessInfo]) {
        for process in processes {
            let Some(text) = self.running(process) else { continue };
            let own = process.project.as_deref();
            let mut hits = self.written(&text, own);
            hits.extend(self.given(&text, own, &process.params));
            for hit in hits {
                // Begun by the run that is under way: that run finds it.
                let source = format!("{}{}", behaviour::SOURCE, hit.refused.version);
                let there =
                    |one: &ProcessInfo| one.parent.as_ref() == Some(&process.id) && one.source == source;
                if process.status == InstanceStatus::Starting && processes.iter().any(there) {
                    continue;
                }
                let (what, at) = match &hit.given {
                    Some(setting) => ("setting", setting.clone()),
                    None => ("process", behaviour::named(&text.name, &text.version)),
                };
                let line = self.line(own, (what, &process.id, at), &hit);
                self.put(line);
            }
        }
    }

    /// The loaded text `process` runs, where it runs one that can be read.
    fn running(&mut self, process: &ProcessInfo) -> Option<Arc<Text>> {
        let (name, version) = behaviour::of_source(&process.source)?;
        if !self.engine.loaded_source(&process.source) {
            return None;
        }
        self.text(process.project.as_deref(), name, version)
    }

    /// The loaded texts that run in `own` and begin what they are handed.
    fn copies(&mut self, own: &str, processes: &[ProcessInfo]) -> Vec<Arc<Text>> {
        let mut copies = Vec::new();
        for (owner, row) in self.kept.in_use() {
            let runs = match &owner {
                Some(owner) => owner == own,
                None => self.kept.own_of(own, &row.name).is_none(),
            };
            if runs {
                copies.extend(self.text(Some(own), &row.name, &row.version));
            }
        }
        for process in processes.iter().filter(|one| one.project.as_deref() == Some(own)) {
            copies.extend(self.running(process));
        }
        copies.retain(|text| self.passes(text, Some(own)));
        copies
    }

    /// Each row that is handed to a loaded text.
    fn rows(&mut self, processes: &[ProcessInfo]) {
        for nth in 0..self.places.len() {
            let own = self.places[nth].id.clone();
            let copies = self.copies(&own, processes);
            let tables = std::mem::take(&mut self.places[nth].tables);
            let staged = tables.iter().filter(|(table, _)| table.name == "stages");
            let stages: Vec<&Map<String, Value>> =
                staged.flat_map(|(_, rows)| rows.iter().map(|(_, row)| row)).collect();
            for (table, rows) in &tables {
                let of = (table.name.as_str(), table.model.as_deref());
                for (id, row) in rows {
                    let taken = |cell: &str| {
                        copies.iter().any(|text| {
                            text.written.reads.contains(&table.name)
                                || takes(&text.name, of, cell, row, &stages)
                        })
                    };
                    for (cell, name) in typed::begins::versions(table, row, None) {
                        if taken(&cell) {
                            self.row(&own, (table, id, &cell), &name);
                        }
                    }
                    self.handed(&own, (table, id, row));
                }
            }
        }
    }

    /// The version `name` in the `cell` of the row `id`, which a loaded text of `own` is handed.
    fn row(&mut self, own: &str, (table, id, cell): (&Collection, &str, &str), name: &str) {
        for refused in self.engine.refused_to(Some(own), (name, Some(own)), &Fields::new()) {
            let at = format!("{}.{cell}", table.name);
            let line = self.line(Some(own), ("row", id, at), &Hit::sure(refused));
            self.put(line);
        }
    }

    /// What the row `id` hands (`with`) to each loaded text it names itself.
    fn handed(&mut self, own: &str, (table, id, row): (&Collection, &str, &Map<String, Value>)) {
        if row.get("paused") == Some(&Value::Bool(true)) {
            return;
        }
        for handed in typed::begins::handed(table, row, None) {
            let (name, version) = parted(&handed.name);
            let Ok(found) = self.engine.behaviour_found(Some(own), name, version) else { continue };
            let (name, version) = (found.meta().name.clone(), found.meta().version.clone());
            if !self.kept.keeps(&name, &version) {
                continue;
            }
            let Some(text) = self.text(Some(own), &name, &version) else { continue };
            for hit in self.given(&text, Some(own), &handed.with) {
                let at = format!("{}.{}", table.name, behaviour::naming::WITH);
                let line = self.line(Some(own), ("row", id, at), &hit);
                self.put(line);
            }
        }
    }

    fn said(mut self) -> Stopped {
        self.unread.sort();
        self.unread.dedup();
        Stopped { lines: self.lines.into_iter().collect(), unread: self.unread, note: NOTE }
    }
}
