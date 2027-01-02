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
//! - in the **text**: the steps it writes out (`modules::begins`) and what
//!   it says of itself that it begins, what it attaches (`uses`), and its
//!   settings' defaults;
//! - in a **process** of one: the same, but only what it attaches that is
//!   not there under it, and what it was applied with;
//! - in a **row** that is handed to one: a cell of a table that a
//!   blueprint that ships takes and the project runs its own of, of a
//!   table such a text reads itself, or what a row hands on to a loaded
//!   text it names.
//!
//! **Which texts are looked through:** those that are current, and each
//! version named by its number in a project by any of those, which is what
//! is begun there whatever is current since ([`Looking::follow`]). What one
//! of them names is followed in turn. One nobody names never runs, and is
//! not on the list.
//!
//! A row that what ships takes goes on, and is not listed; nor is a name
//! that a text puts together as it runs, which nothing here can find: the
//! list says so (`NOTE`). One that is written out in a text that begins
//! something it is told as it runs is listed as one it **may** begin.
//!
//! What was under way goes on: a child that runs already is found by the
//! step that began it, and is not listed for that run.
//!
//! **What could not be read** is never taken for nothing. A table that was
//! not has the look of a start fail, and the next start looks again. A text
//! that is not (a WebAssembly module) has the owner told all the same where
//! something is hidden from a project it runs in, and nobody where nothing is.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use behaviour::{Kind, Meta, Setting};
use conducting::owners::Left;
use conducting::stopped::{LIST, Line, NOTE, Stopped, Unread, not_looked, says, takes};
use conducting::unplaced as outside;
use kernel::{Error, Fields, Principal, Result};
use modules::Kept;
use modules::begins::{Begins, Elsewhere, Worth, Written};
use people::callers;
use runner::{Engine, InstanceStatus, ProcessFilter, ProcessInfo, Refused};
use serde_json::{Map, Value};
use typed::Collection;

use crate::state::App;

/// How many processes are looked through.
const MOST: usize = 100_000;

/// Tells the owner once of each list this update leaves them, one after
/// another, as the factory runs. One that cannot be looked through whole now
/// is measured as failed and looked through at the next start, and keeps none
/// after it from being told. Another list is one more [`Left`] here.
pub async fn left_by_update(app: App) {
    let any = async {
        let looked = look(&app).await?;
        match looked.whole {
            true => Ok(looked.blind || !looked.found.lines.is_empty()),
            false => Err(Error::internal("a table could not be read")),
        }
    };
    if app.conducting.told_once(Left { list: LIST, any, says }).await.is_err() {
        // Not why: that would name a project where others may read it.
        eprintln!("{}", not_looked());
    }
    // The services outside that are of no project, as each is kept: one that cannot be read is asked too.
    let any = async {
        let kept = app.journal.kv_list(callers::KEPT_AS).await?;
        Ok(kept.iter().any(|(_, caller)| callers::unplaced(caller)))
    };
    if app.conducting.told_once(Left { list: outside::LIST, any, says: outside::says }).await.is_err() {
        eprintln!("{}", outside::not_looked());
    }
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

/// What came of a look.
struct Look {
    found: Stopped,
    /// Whether every table was read.
    whole: bool,
    /// Whether a text that could not be read runs where something is hidden from it: it may stop, and no line says so.
    blind: bool,
}

/// What will stop, as it is now.
pub async fn stopped(app: &App) -> Result<Stopped> {
    Ok(look(app).await?.found)
}

async fn look(app: &App) -> Result<Look> {
    if !app.behaviours.any() {
        let found = Stopped { note: NOTE, ..Stopped::default() };
        return Ok(Look { found, whole: true, blind: false });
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
    let whole = unread.is_empty();
    let live = ProcessFilter { live_only: true, limit: MOST, ..ProcessFilter::default() };
    let processes = app.engine.processes(live).await?;
    let (engine, kept) = (app.engine.clone(), app.behaviours.clone());
    // Texts are read, and some compiled: off the tasks that serve.
    let looked = tokio::task::spawn_blocking(move || {
        let (texts, lines, named) = (HashMap::new(), BTreeSet::new(), BTreeSet::new());
        let mut looking = Looking { engine, kept, places, texts, lines, unread, named, blind: false };
        looking.texts();
        looking.processes(&processes);
        looking.rows(&processes);
        looking.followed();
        (looking.blind, looking.said())
    });
    let (blind, found) = looked
        .await
        .map_err(|_| Error::internal("looking for what will stop was cut off before it was done"))?;
    Ok(Look { found, whole, blind })
}

/// A text somebody loaded, as it is read.
struct Text {
    name: String,
    version: String,
    meta: Meta,
    /// What it writes out, with what it says of itself that it begins.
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

/// What is named to be begun: the project it is begun in, and its name.
type Named = (Option<String>, String);

struct Looking {
    engine: Engine,
    kept: Arc<Kept>,
    places: Vec<Place>,
    /// Each loaded text read so far; none for one that cannot be.
    texts: HashMap<String, Option<Arc<Text>>>,
    lines: BTreeSet<Line>,
    unread: Vec<Unread>,
    /// The versions named by their number that are still to be looked through: the project, the name and the version.
    named: BTreeSet<(String, String, String)>,
    /// [`Look::blind`].
    blind: bool,
}

/// A name as it is written: its name, and its version where one is said.
fn parted(name: &str) -> (&str, Option<&str>) {
    behaviour::split(name).map_or((name, None), |(name, version)| (name, Some(version)))
}

/// Each word in `value` that says a version.
fn versions(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(word) if behaviour::split(word).is_some() => found.push(word.clone()),
        Value::Array(all) => all.iter().for_each(|one| versions(one, found)),
        Value::Object(all) => all.values().for_each(|one| versions(one, found)),
        _ => {}
    }
}

/// The names `begins` may begin, and whether which it is, is known only as it runs.
fn names_of(begins: &Begins) -> (Vec<String>, bool) {
    match &begins.name {
        Worth::Said(Value::String(name)) => (vec![name.clone()], false),
        Worth::Open(words) => (words.clone(), true),
        _ => (Vec::new(), false),
    }
}

/// What `text` is handed where nobody says anything.
fn defaults(text: &Text) -> Fields {
    let said = text.meta.takes.iter().filter_map(|one| Some((one.name.clone(), one.default.clone()?)));
    said.collect()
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
        let mut written = modules::begins::written(&row.source, &acts)?;
        written.begins.extend(modules::begins::of_itself(&meta));
        Ok(Text { name: name.into(), version: version.into(), meta, written })
    }

    /// The same, of one that runs in `own`: where it cannot be read, and something is hidden from it there, the owner
    /// is told that there is something to look at.
    fn run_in(&mut self, own: Option<&str>, name: &str, version: &str) -> Option<Arc<Text>> {
        let text = self.text(own, name, version);
        if text.is_none() {
            self.unseen(own);
        }
        text
    }

    fn unseen(&mut self, own: Option<&str>) {
        self.blind |= self.kept.hides_any(&Principal::system().opening_alone(own));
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
            let (names, open) = names_of(begins);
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
        let mut words = Vec::new();
        versions(value, &mut words);
        let refused = words.iter().flat_map(|word| self.engine.refused_to(own, (word, own), &Fields::new()));
        refused.map(|refused| Hit { may: true, ..Hit::sure(refused) }).collect()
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
        hits.extend(self.given(text, own, &defaults(text)));
        hits
    }

    /// What the steps `text` writes out name, run in `own`, for [`Looking::follow`].
    fn names_written(&self, text: &Text, own: Option<&str>) -> Vec<Named> {
        let mut named = Vec::new();
        for begins in &text.written.begins {
            let (project, with) = (self.project_of(own, begins), begins.with.fields());
            let ((names, open), mut found) = (names_of(begins), Vec::new());
            for name in &names {
                self.names_handed(project.as_deref(), name, &with, &mut found);
            }
            if open {
                versions(&Value::Object(with), &mut found);
            }
            if begins.asked {
                found.extend(names);
            }
            named.extend(found.into_iter().map(|name| (project.clone(), name)));
        }
        if self.passes(text, own) {
            named.extend(text.written.loose.iter().map(|word| (own.map(str::to_string), word.clone())));
        }
        named
    }

    /// The same of what is begun as `text` itself is.
    fn names_at_start(&self, text: &Text, own: Option<&str>) -> Vec<Named> {
        let mut found = self.names_told(text, own, &defaults(text));
        for attached in &text.meta.uses {
            self.names_handed(own, &attached.behaviour, &attached.with, &mut found);
            found.push(attached.behaviour.clone());
        }
        found.into_iter().map(|name| (own.map(str::to_string), name)).collect()
    }

    /// What `params` name, handed to `text`.
    fn names_told(&self, text: &Text, own: Option<&str>, params: &Fields) -> Vec<String> {
        let mut found = Vec::new();
        self.names_set(own, &text.meta.takes, params, &mut found);
        if text.written.open() {
            params.values().for_each(|value| versions(value, &mut found));
        }
        found
    }

    /// What `with` names, handed to the blueprint `name` in `project`.
    fn names_handed(&self, project: Option<&str>, name: &str, with: &Fields, found: &mut Vec<String>) {
        let (name, version) = parted(name);
        if let Ok(it) = self.engine.behaviour_found(project, name, version) {
            self.names_set(project, &it.meta().takes, with, found);
        }
    }

    /// What `params` name in the settings `takes` that name blueprints, and what those are handed there in turn.
    fn names_set(&self, project: Option<&str>, takes: &[Setting], params: &Fields, found: &mut Vec<String>) {
        for setting in takes {
            for begins in params.get(&setting.name).map(|value| setting.begins(value)).unwrap_or_default() {
                self.names_handed(project, &begins.name, &begins.with, found);
                found.push(begins.name);
            }
        }
    }

    /// Keeps each version `named` says by its number to be looked through as it runs where it is begun. One that is
    /// hidden from what names it, in `own`, is not begun, but where what ships names it, which is refused none.
    fn follow(&mut self, own: Option<&str>, named: Vec<Named>, ships: bool) {
        for (project, name) in named {
            let (Some(project), Some((of, version))) = (project, behaviour::split(&name)) else { continue };
            let refused = || !self.engine.refused_to(own, (&name, Some(&project)), &Fields::new()).is_empty();
            if self.kept.keeps(of, version) && (ships || !refused()) {
                self.named.insert((project.clone(), of.to_string(), version.to_string()));
            }
        }
    }

    /// The commands after which `version` of `name` is found in `project` (none: by what is in no project, and so by
    /// everybody), and the name alone finds what it finds now. A version another takes the place of stays there for
    /// whoever had it (`modules`' `Rows::leaving`).
    fn commands(&self, project: Option<&str>, name: &str, version: &str) -> Vec<String> {
        let cli = brand::CLI;
        let place = project.map(|project| format!(" --project {project}")).unwrap_or_default();
        let mut commands = vec![format!("{cli} blueprint current {name} {version}{place}")];
        let had = match project {
            Some(project) => self.kept.own_of(project, name),
            None => self.kept.current_of(name),
        };
        match had {
            Some(had) => commands.push(format!("{cli} blueprint current {name} {had}{place}")),
            None if self.engine.behaviour_found(project, name, None).is_ok() => {
                commands.push(format!("{cli} blueprint remove {name}{place}"));
            }
            None => {}
        }
        commands
    }

    /// The line of `hit`, found in `project` (none: in what the factory keeps for all, which stops in `stops_in`, or in
    /// what is in no project).
    fn line(
        &self,
        project: Option<&str>,
        (what, id, at): (&'static str, &str, String),
        hit: &Hit,
        stops_in: Vec<String>,
    ) -> Line {
        let version = hit.refused.version.as_str();
        let (name, number) = parted(version);
        let number = number.unwrap_or_default();
        let commands = match stops_in.is_empty() {
            true => self.commands(project, name, number),
            false => stops_in.iter().flat_map(|one| self.commands(Some(one), name, number)).collect(),
        };
        Line {
            project: project.map(str::to_string),
            what,
            id: id.to_string(),
            at,
            names: hit.refused.named.clone(),
            version: version.to_string(),
            whose: self.kept.whose(name, number),
            stops_in,
            may: hit.may,
            commands,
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
            let runs_in: Vec<String> = match &owner {
                Some(owner) => vec![owner.clone()],
                None => {
                    let ids = self.places.iter().map(|place| place.id.clone());
                    ids.filter(|place| self.kept.own_of(place, &row.name).is_none()).collect()
                }
            };
            match self.text(owner.as_deref(), &row.name, &row.version) {
                Some(text) => self.stops(owner.as_deref(), &text, &runs_in),
                None => runs_in.iter().for_each(|own| self.unseen(Some(own))),
            }
        }
    }

    /// Puts on the list what `text` is refused where it runs (`runs_in`), as lines of `project` (none: the factory's),
    /// and has what it names there followed.
    fn stops(&mut self, project: Option<&str>, text: &Text, runs_in: &[String]) {
        let id = behaviour::named(&text.name, &text.version);
        let mut stops: BTreeMap<(String, String), (Hit, BTreeSet<String>)> = BTreeMap::new();
        for own in runs_in {
            let mut hits = self.written(text, Some(own));
            hits.extend(self.at_start(text, Some(own)));
            for hit in hits {
                let key = (hit.refused.version.clone(), hit.given.clone().unwrap_or_default());
                let (had, stops_in) = stops.entry(key).or_insert_with(|| (hit.clone(), BTreeSet::new()));
                had.may &= hit.may;
                stops_in.insert(own.clone());
            }
            let mut named = self.names_written(text, Some(own));
            named.extend(self.names_at_start(text, Some(own)));
            self.follow(Some(own), named, false);
        }
        for ((_, at), (hit, stops_in)) in stops {
            // A text of a project's own stops in that one, which its line says already.
            let stops_in = if project.is_none() { stops_in.into_iter().collect() } else { Vec::new() };
            let line = self.line(project, ("text", &id, at), &hit, stops_in);
            self.put(line);
        }
    }

    /// Each version named by its number that is not current where it is named, and what those name in turn, each once.
    fn followed(&mut self) {
        let mut seen = BTreeSet::new();
        while let Some(next) = self.named.pop_first() {
            if !seen.insert(next.clone()) {
                continue;
            }
            let (own, name, version) = next;
            // One that is current there was looked through as that.
            let current = self.kept.own_of(&own, &name).or_else(|| self.kept.current_of(&name));
            if current.as_ref() == Some(&version) {
                continue;
            }
            if let Some(text) = self.run_in(Some(&own), &name, &version) {
                self.stops(Some(&own), &text, std::slice::from_ref(&own));
            }
        }
    }

    /// Each process on a loaded text; and what each process, whatever it runs, was handed that names a version.
    fn processes(&mut self, processes: &[ProcessInfo]) {
        for process in processes {
            let own = process.project.as_deref();
            let there = |found: &dyn Fn(&ProcessInfo) -> bool| {
                processes.iter().any(|one| one.parent.as_ref() == Some(&process.id) && found(one))
            };
            let here = |names: Vec<String>| -> Vec<Named> {
                names.into_iter().map(|name| (own.map(str::to_string), name)).collect()
            };
            if !self.engine.loaded_source(&process.source) {
                let mut names = Vec::new();
                if let Some((name, version)) = behaviour::of_source(&process.source) {
                    self.names_handed(own, &behaviour::named(name, version), &process.params, &mut names);
                }
                self.follow(own, here(names), true);
                continue;
            }
            let Some(text) = self.running(process) else { continue };
            let mut hits = self.written(&text, own);
            hits.extend(self.given(&text, own, &process.params));
            let mut named = self.names_written(&text, own);
            named.extend(here(self.names_told(&text, own, &process.params)));
            // What it attaches is begun only where it is not there under it (`Engine::start_missing_attachments`).
            for attached in &text.meta.uses {
                if !there(&|one| one.key == attached.key) {
                    let refused = self.engine.refused_to(own, (&attached.behaviour, own), &attached.with);
                    hits.extend(refused.into_iter().map(Hit::sure));
                    let mut names = vec![attached.behaviour.clone()];
                    self.names_handed(own, &attached.behaviour, &attached.with, &mut names);
                    named.extend(here(names));
                }
            }
            self.follow(own, named, false);
            for hit in hits {
                // Begun by the run that is under way: that run finds it.
                let source = format!("{}{}", behaviour::SOURCE, hit.refused.version);
                if process.status == InstanceStatus::Starting && there(&|one| one.source == source) {
                    continue;
                }
                let (what, at) = match &hit.given {
                    Some(setting) => ("setting", setting.clone()),
                    None => ("process", behaviour::named(&text.name, &text.version)),
                };
                let line = self.line(own, (what, &process.id, at), &hit, Vec::new());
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
        self.run_in(process.project.as_deref(), name, version)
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

    /// Each row that is handed to a loaded text; and what each row names by its number.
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
                        let taken = taken(&cell);
                        if taken {
                            self.row(&own, (table, id, &cell), &name);
                        }
                        self.follow(Some(&own), vec![(Some(own.clone()), name)], !taken);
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
            let line = self.line(Some(own), ("row", id, at), &Hit::sure(refused), Vec::new());
            self.put(line);
        }
    }

    /// What the row `id` hands (`with`) to each blueprint it names itself: refused where that is a loaded text.
    fn handed(&mut self, own: &str, (table, id, row): (&Collection, &str, &Map<String, Value>)) {
        if row.get("paused") == Some(&Value::Bool(true)) {
            return;
        }
        let here = |names: Vec<String>| names.into_iter().map(|name| (Some(own.to_string()), name)).collect();
        for handed in typed::begins::handed(table, row, None) {
            let (name, version) = parted(&handed.name);
            let Ok(found) = self.engine.behaviour_found(Some(own), name, version) else { continue };
            let (name, version) = (found.meta().name.clone(), found.meta().version.clone());
            if !self.kept.keeps(&name, &version) {
                let mut names = Vec::new();
                self.names_set(Some(own), &found.meta().takes, &handed.with, &mut names);
                self.follow(Some(own), here(names), true);
                continue;
            }
            let Some(text) = self.run_in(Some(own), &name, &version) else { continue };
            for hit in self.given(&text, Some(own), &handed.with) {
                let at = format!("{}.{}", table.name, behaviour::naming::WITH);
                let line = self.line(Some(own), ("row", id, at), &hit, Vec::new());
                self.put(line);
            }
            let names = self.names_told(&text, Some(own), &handed.with);
            self.follow(Some(own), here(names), false);
        }
    }

    fn said(mut self) -> Stopped {
        self.unread.sort();
        self.unread.dedup();
        Stopped { lines: self.lines.into_iter().collect(), unread: self.unread, note: NOTE }
    }
}
