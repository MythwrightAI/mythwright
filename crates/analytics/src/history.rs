//! Everything's history in one place (Activity's History): every line of
//! every record's history whoever asks may read, of every project and of
//! the factory's own pages, newest first, a window at a time.
//!
//! **Nothing is kept for it.** It is read where each history is kept
//! (`record_history`, in the journal that keeps a project's records) by
//! the indexes a table's Analytics reads by ([`crate::feed`]): for each
//! table the reader may read, its newest lines after where the window
//! begins, by the table's own index ([`feed::BY_TABLE`], or
//! [`feed::BY_WHO`] held to one actor), at most a window's and one more
//! each; then the newest of all of them. So a window costs what the
//! number of tables asks, however long each history is, and is never a
//! walk of every line of every journal. What may not be read is never
//! read: a table kept private is asked of no journal for whoever does not
//! hold what it is kept under, rather than read and left out.
//!
//! **Its order** is when, then the event's number, then the record:
//! numbers are the factory's, one giver for every journal, so two lines
//! of different journals are never one place, and a window that began at
//! a line goes on from it whatever has been written since.
//!
//! **Words** are looked for in what each line says and who it says did
//! it, a check of each line beside the walk, as a table's search is
//! (`windowed::window::found`): so each table is walked at most
//! [`STRETCH`] lines a window, and where one was cut there, the window
//! ends at the newest place a table was cut at and says where to go on.
//! A window may then be short, or empty, and still say where to go on.

use std::collections::HashMap;

use kernel::{Error, Principal, Result};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde::Serialize;
use serde_json::{Value, json};

use crate::feed::{BY_TABLE, BY_WHO, CREDITED, KEPT};

/// Every kind of thing whose history is read, in the order offered, with
/// how each is said.
pub const THINGS: &[(&str, &str)] = &[
    ("cards", "Cards"),
    ("rows", "Rows"),
    ("documents", "Documents"),
    ("pages", "Pages"),
    ("settings", "Settings"),
    ("agents", "Agents"),
    ("environments", "Environments"),
];

/// The settings file whose table says who is in a project's fleet: its
/// rows are its agents. And the one whose table says a project's feature
/// flags, whose rows' histories keep what each said in each environment.
const AGENTS_FILE: &str = "team";
const FLAGS_FILE: &str = "hosting";

/// The most lines a window holds, and how many where nothing is said.
pub const MOST: usize = 200;
pub const USUAL: usize = 50;
/// The most lines of one table a window looks through for words.
pub const STRETCH: usize = 400;

/// The kind of thing the records of a table are: a page of the factory's
/// own (a forum's topic, a wiki's page), a document or a mockup of a
/// library, a card, an agent of a fleet, a feature flag (said in a
/// project's environments), another row of settings, or a row of any other
/// table. `settings` is each table a project's settings files say, with
/// the kind of file that says it (`settings::file::KINDS`).
pub fn thing_of(project: &str, name: &str, documents: bool, settings: &[(&str, &str)]) -> &'static str {
    if kernel::place::is_factory(project) {
        return "pages";
    }
    if documents {
        return "documents";
    }
    if name == studio::board::BOARD {
        return "cards";
    }
    match settings.iter().find(|(table, _)| *table == name).map(|(_, file)| *file) {
        Some(AGENTS_FILE) => "agents",
        Some(FLAGS_FILE) => "environments",
        Some(_) => "settings",
        None => "rows",
    }
}

/// Why `thing` is not a kind of thing, where it is not.
pub fn known(thing: &str) -> std::result::Result<(), String> {
    match THINGS.iter().any(|(one, _)| *one == thing) {
        true => Ok(()),
        false => {
            let all: Vec<&str> = THINGS.iter().map(|(one, _)| *one).collect();
            Err(format!("`{thing}` is no kind of thing with a history; the kinds are {}", all.join(", ")))
        }
    }
}

/// A place in everything's history: a line, by when, its event's number
/// and its record. A later place is greater.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    pub ts: i64,
    pub seq: i64,
    pub record: String,
}

impl Place {
    /// As it is handed out: `<ts>.<seq>.<record>`.
    pub fn said(&self) -> String {
        format!("{}.{}.{}", self.ts, self.seq, self.record)
    }

    /// Read back from [`Place::said`].
    pub fn read(said: &str) -> std::result::Result<Place, String> {
        let wrong = || {
            format!("`{said}` is no place in the history: give back the `next` a window was answered with")
        };
        let mut parts = said.splitn(3, '.');
        let (Some(ts), Some(seq), Some(record)) = (parts.next(), parts.next(), parts.next()) else {
            return Err(wrong());
        };
        if record.is_empty() {
            return Err(wrong());
        }
        Ok(Place {
            ts: ts.parse().map_err(|_| wrong())?,
            seq: seq.parse().map_err(|_| wrong())?,
            record: record.into(),
        })
    }
}

/// Where a factory's own pages are, where the history is narrowed: in a
/// workspace, or in one of some projects. And where the asks of agents
/// are, whose agent is of one of some projects too, or of none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub workspaces: Vec<String>,
    pub projects: Vec<String>,
    /// Of the asks of agents: the projects the agent asked may be of.
    pub agents: Option<Vec<String>>,
}

impl Placed {
    /// Where the rows of `table` are that `by` opens, where each of them is
    /// held to a place of its own (`Collection::held_by_place`); nothing
    /// where whoever may read the table opens every row of it.
    pub fn of(table: &studio::Collection, by: &Principal) -> Option<Placed> {
        let kernel::Opens::Only { projects, workspaces } = &by.opens else { return None };
        if !table.held_by_place(by) {
            return None;
        }
        let mut projects: Vec<String> = projects.iter().cloned().collect();
        let mut agents = None;
        if table.name == kernel::place::AGENT_REQUESTS {
            agents = Some(projects.clone());
            // Asked at the factory's own place, which everybody opens.
            projects.push(kernel::place::FACTORY.into());
        }
        Some(Placed { workspaces: workspaces.iter().cloned().collect(), projects, agents })
    }

    /// That the row whose id is in `column` is at one of these places now,
    /// as a condition of a statement, with what it is bound with: one place
    /// and no other, as `Opens::row_opened` reads it. Of a row taken away
    /// nobody can say where it was, and it is at none.
    pub fn condition(&self, column: &str) -> (String, Vec<Sql>) {
        let listed = |of: &[String]| Sql::Text(json!(of).to_string());
        let cell = |name: &str| format!("coalesce(json_extract(placed.data, '$.{name}'), '')");
        let (workspace, project) = (cell("workspace"), cell("project"));
        let mut sql = format!(
            "EXISTS (SELECT 1 FROM records placed WHERE placed.id = {column} AND json_valid(placed.data) \
             AND (({project} = '' AND {workspace} IN (SELECT value FROM json_each(?))) \
             OR ({workspace} = '' AND {project} IN (SELECT value FROM json_each(?))))"
        );
        let mut bound = vec![listed(&self.workspaces), listed(&self.projects)];
        if let Some(agents) = &self.agents {
            let agent = cell(kernel::place::AGENT_PROJECT);
            sql.push_str(&format!(" AND ({agent} = '' OR {agent} IN (SELECT value FROM json_each(?)))"));
            bound.push(listed(agents));
        }
        sql.push(')');
        (sql, bound)
    }
}

/// One walk of lines: the beginning of its records' ids as [`KEPT`] says
/// it; for the factory's pages where the history is narrowed, where they
/// are to be; and the tables whose records' ids begin so, each one the
/// reader may read. A line is read only where one of those owns its
/// record. Where none is said, every line of the walk is read.
///
/// A project's table and another project's board may be known by the
/// same ids (`shop`'s `x` and `shop-x`'s board both have `shop-x-1`), and
/// one of them be kept from whoever asks. Where both are kept in one
/// journal (`apart`), a line is told apart by the project its event
/// named, as every event about a project names it.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub kept: String,
    pub placed: Option<Placed>,
    pub owners: Vec<studio::Collection>,
    pub apart: bool,
}

impl Table {
    /// The table a line of `record` is of, where it is one the walk reads:
    /// of `project`, the one its event named, where the walk tells them apart.
    pub fn owner(&self, record: &str, project: Option<&str>) -> Option<&studio::Collection> {
        self.owners
            .iter()
            .find(|table| table.owns(record) && (!self.apart || project == Some(table.project.as_str())))
    }

    fn reads(&self, record: &str, project: Option<&str>) -> bool {
        self.owners.is_empty() || self.owner(record, project).is_some()
    }
}

/// What a window is held to beside the tables it reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    /// Only what this actor is credited with (`user:…`, `agent:…`, `system`).
    pub by: Option<String>,
    /// Only lines whose words, or whom they say did it, hold these.
    pub words: Option<String>,
    /// Only what happened at or after this time.
    pub since: Option<i64>,
    /// Only what happened at or before this time.
    pub until: Option<i64>,
}

/// `words` as a pattern `LIKE` reads, matching them anywhere: `%` and `_`
/// and the escape itself stand for themselves.
fn pattern(words: &str) -> String {
    let mut said = String::from("%");
    for letter in words.chars() {
        if matches!(letter, '%' | '_' | '\\') {
            said.push('\\');
        }
        said.push(letter);
    }
    said.push('%');
    said
}

/// The statement that walks the lines of `table`, newest first, after
/// `after`, as `held` says, at most `take` lines; each with whether its
/// words fit. Read by the table's own index, never a row value.
pub fn statement(table: &Table, held: &Held, after: Option<&Place>, take: usize) -> (String, Vec<Sql>) {
    let index = if held.by.is_some() { BY_WHO } else { BY_TABLE };
    let mut bound: Vec<Sql> = Vec::new();
    let fits = match &held.words {
        Some(words) => {
            let like = pattern(words);
            bound.extend([Sql::Text(like.clone()), Sql::Text(like)]);
            "(said LIKE ? ESCAPE '\\' OR who LIKE ? ESCAPE '\\')"
        }
        None => "1",
    };
    let whose = match table.apart {
        true => "CASE WHEN json_valid(data) THEN json_extract(data, '$.project') END",
        false => "NULL",
    };
    let mut sql = format!(
        "SELECT ts, seq, record, {fits}, {whose} FROM record_history INDEXED BY {index} WHERE {KEPT} = ?"
    );
    bound.push(Sql::Text(table.kept.clone()));
    if let Some(by) = &held.by {
        sql.push_str(&format!(" AND {CREDITED} = ?"));
        bound.push(Sql::Text(by.clone()));
    }
    let until = match (held.until, after) {
        (Some(until), Some(after)) => Some(until.min(after.ts)),
        (until, after) => until.or(after.map(|after| after.ts)),
    };
    if let Some(until) = until {
        sql.push_str(" AND ts <= ?");
        bound.push(Sql::Integer(until));
    }
    if let Some(since) = held.since {
        sql.push_str(" AND ts >= ?");
        bound.push(Sql::Integer(since));
    }
    if let Some(after) = after {
        sql.push_str(" AND NOT (ts = ? AND (seq > ? OR (seq = ? AND record >= ?)))");
        bound.extend([
            Sql::Integer(after.ts),
            Sql::Integer(after.seq),
            Sql::Integer(after.seq),
            Sql::Text(after.record.clone()),
        ]);
    }
    if let Some(placed) = &table.placed {
        let (condition, places) = placed.condition("record_history.record");
        sql.push_str(&format!(" AND {condition}"));
        bound.extend(places);
    }
    sql.push_str(" ORDER BY ts DESC, seq DESC, record DESC LIMIT ?");
    bound.push(Sql::Integer(take as i64));
    (sql, bound)
}

/// What the tables of one journal hold for a window: the place of each
/// line found with the table it is of (by its place among those asked),
/// and the newest place any table was cut at, looking for words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub lines: Vec<(Place, usize)>,
    pub cut: Option<Place>,
}

/// The lines of `tables` that a window after `after` may hold, read from
/// one journal's database: of each, at most `limit` and one more.
pub fn found(
    connection: &Connection,
    tables: &[Table],
    held: &Held,
    after: Option<&Place>,
    limit: usize,
) -> rusqlite::Result<Found> {
    let mut found = Found::default();
    let take = if held.words.is_some() { STRETCH } else { limit + 1 };
    for (at, table) in tables.iter().enumerate() {
        let (sql, bound) = statement(table, held, after, take);
        let mut statement = connection.prepare_cached(&sql)?;
        let mut rows = statement.query(params_from_iter(bound))?;
        let (mut looked, mut kept, mut last) = (0, 0, None);
        while let Some(row) = rows.next()? {
            let place = Place { ts: row.get(0)?, seq: row.get(1)?, record: row.get(2)? };
            looked += 1;
            let whose: Option<String> = row.get(4)?;
            if row.get::<_, bool>(3)? && table.reads(&place.record, whose.as_deref()) {
                found.lines.push((place.clone(), at));
                kept += 1;
                if kept > limit {
                    break;
                }
            }
            last = Some(place);
        }
        // Looked as far as a window looks and not found enough: nothing older than there was looked at.
        if looked == take
            && kept <= limit
            && let Some(last) = last
            && found.cut.as_ref().is_none_or(|cut| last > *cut)
        {
            found.cut = Some(last);
        }
    }
    Ok(found)
}

/// The window of what every journal found (`lines`, each with whatever
/// says where it is; `cut`, the newest place a table was cut at): at most
/// `limit` lines, newest first, none older than where a table was cut,
/// and where the next begins, nothing where it is the last.
pub fn window<T>(
    mut lines: Vec<(Place, T)>,
    cut: Option<Place>,
    limit: usize,
) -> (Vec<(Place, T)>, Option<Place>) {
    lines.sort_by(|one, other| other.0.cmp(&one.0));
    if let Some(cut) = &cut {
        lines.retain(|(place, _)| place >= cut);
    }
    if lines.len() > limit {
        lines.truncate(limit);
        let next = lines.last().map(|(place, _)| place.clone());
        return (lines, next);
    }
    (lines, cut)
}

/// A line as it is kept, read by its place.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Kept {
    pub topic: String,
    /// Whom it is credited to, as an actor ([`CREDITED`]).
    pub actor: String,
    pub who: String,
    pub said: String,
    /// What its record is called now, where it still is and has a title.
    pub title: Option<String>,
    #[serde(skip)]
    pub data: Value,
}

/// The lines at `places`, read from one journal's database by the
/// history's key, in the order asked; a line not there is left out.
pub fn kept(connection: &Connection, places: &[Place]) -> rusqlite::Result<Vec<(Place, Kept)>> {
    let mut statement = connection.prepare_cached(&format!(
        "SELECT topic, {CREDITED}, who, said, data, \
         (SELECT coalesce(json_extract(named.data, '$.title'), json_extract(named.data, '$.name')) \
          FROM records named WHERE named.id = record_history.record) \
         FROM record_history WHERE record = ?1 AND seq = ?2"
    ))?;
    let mut read = Vec::new();
    for place in places {
        let mut rows = statement.query((&place.record, place.seq))?;
        if let Some(row) = rows.next()? {
            let data = serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or(Value::Null);
            let line = Kept {
                topic: row.get(0)?,
                actor: row.get(1)?,
                who: row.get(2)?,
                said: row.get(3)?,
                title: row.get(5)?,
                data,
            };
            read.push((place.clone(), line));
        }
    }
    Ok(read)
}

/// How many windows a request looks through for words before it answers
/// with what it found, which may be nothing, and where to go on.
const LOOKS: usize = 8;

/// The walks of one journal a window reads.
struct Journaled {
    journal: journal::Journal,
    tables: Vec<Table>,
}

/// What a query says `name` is, where it says something.
fn said<'a>(asked: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    asked.get(name).map(|said| said.trim()).filter(|said| !said.is_empty())
}

impl crate::Analytics {
    /// A window of everything's history that `by` may read, newest first:
    /// `before` (the `next` of the window before), `limit`, and held to
    /// `project` (one or several, by commas), `workspace` (its projects,
    /// and the factory's pages that are in it or in one of them), `by`
    /// (an actor, a person's name, an agent's or `me`), `kind` (one of
    /// [`THINGS`]), `q` (words), `since` and `until`. `settings` is each
    /// table a project's settings files say, with the kind of file.
    pub async fn history(
        &self,
        asked: &HashMap<String, String>,
        settings: &[(&str, &str)],
        by: &Principal,
    ) -> Result<Value> {
        let took = std::time::Instant::now();
        let now = self.now();
        let thing = said(asked, "kind").map(str::to_string);
        if let Some(thing) = &thing {
            known(thing).map_err(Error::invalid)?;
        }
        let limit = match said(asked, "limit") {
            Some(said) => said
                .parse::<usize>()
                .map_err(|_| Error::invalid("`limit` is how many lines, a whole number"))?
                .clamp(1, MOST),
            None => USUAL,
        };
        let mut after = said(asked, "before").map(Place::read).transpose().map_err(Error::invalid)?;
        let mut held = Held {
            by: None,
            words: said(asked, "q").map(str::to_string),
            since: crate::time_of(asked.get("since"), now, "since")?,
            until: crate::time_of(asked.get("until"), now, "until")?,
        };
        if let Some(who) = said(asked, "by") {
            held.by = Some(self.actor_of(who, by).await);
        }
        let placed = self.placed(asked, by).await?;
        let groups = self.journaled(by, thing.as_deref(), placed.as_ref(), settings).await?;
        let mut looks = 0;
        let (chosen, next) = loop {
            looks += 1;
            let mut lines: Vec<(Place, (usize, usize))> = Vec::new();
            let mut cut: Option<Place> = None;
            for (group, journaled) in groups.iter().enumerate() {
                let (tables, held, from) = (journaled.tables.clone(), held.clone(), after.clone());
                let read = journaled
                    .journal
                    .db()
                    .call(move |connection| found(connection, &tables, &held, from.as_ref(), limit))
                    .await?;
                lines.extend(read.lines.into_iter().map(|(place, at)| (place, (group, at))));
                cut = cut.max(read.cut);
            }
            let (chosen, next) = window(lines, cut, limit);
            match (chosen.is_empty(), next) {
                (true, Some(next)) if looks < LOOKS => after = Some(next),
                (_, next) => break (chosen, next),
            }
        };
        let mut said: Vec<(Place, (usize, usize), Kept)> = Vec::new();
        for (group, journaled) in groups.iter().enumerate() {
            let places: Vec<Place> =
                chosen.iter().filter(|(_, (of, _))| *of == group).map(|(place, _)| place.clone()).collect();
            if places.is_empty() {
                continue;
            }
            let read = journaled.journal.db().call(move |connection| kept(connection, &places)).await?;
            for (place, line) in read {
                if let Some((_, at)) = chosen.iter().find(|(one, _)| *one == place) {
                    said.push((place, *at, line));
                }
            }
        }
        said.sort_by(|one, other| other.0.cmp(&one.0));
        let bot = self.studio.channels.speaker.name();
        let lines: Vec<Value> = said
            .into_iter()
            .filter_map(|(place, (group, at), line)| {
                let whose = line.data.get("project").and_then(Value::as_str);
                let table = groups[group].tables[at].owner(&place.record, whose)?;
                let (who, words) = kernel::worded::as_called(&line.who, &line.said, &line.data, &bot);
                let documents = matches!(table.store, studio::Store::Documents | studio::Store::Mockups);
                Some(json!({
                    "seq": place.seq, "ts": place.ts, "record": place.record, "title": line.title,
                    "project": table.project, "table": table.name,
                    "table_title": table.shown.title_chosen.clone().or_else(|| table.shown.title.clone()),
                    "thing": thing_of(&table.project, &table.name, documents, settings),
                    "change": crate::kinds::kind_of(&line.topic, &line.data, None),
                    "path": (table.store == studio::Store::Documents)
                        .then(|| studio::documents::path_of(table, &place.record)).flatten(),
                    "topic": line.topic, "actor": line.actor, "who": who, "said": words,
                }))
            })
            .collect();
        let ms = took.elapsed().as_secs_f64() * 1000.0;
        self.journal.measure("history.read", &[], ms, true);
        Ok(json!({ "lines": lines, "next": next.map(|next| next.said()), "things": THINGS }))
    }

    /// Where the factory's pages are to be where a query narrows the
    /// history to some projects or a workspace; nothing where it does not.
    async fn placed(&self, asked: &HashMap<String, String>, by: &Principal) -> Result<Option<Placed>> {
        let mut placed: Option<Placed> = None;
        if let Some(listed) = said(asked, "project") {
            let mut projects = Vec::new();
            for project in listed.split(',').map(str::trim).filter(|one| !one.is_empty()) {
                if !by.opens(project) {
                    return Err(Error::not_found(format!("there is no project `{project}`")));
                }
                projects.push(self.studio.projects.get(project).await?.id);
            }
            placed = Some(Placed { projects, ..Placed::default() });
        }
        if let Some(space) = said(asked, "workspace") {
            let space = self.studio.workspaces.asked(space, by).await?;
            let placed = placed.get_or_insert_with(Placed::default);
            placed.projects.extend(space.projects);
            if by.opens.workspace_opened(&space.id) {
                placed.workspaces.push(space.id);
            }
        }
        Ok(placed)
    }

    /// The tables `by` may read whose lines a window reads, by the journal
    /// that keeps them: of the kind of thing asked for, where one is, and
    /// of the projects and the factory's pages a narrowing comes to.
    async fn journaled(
        &self,
        by: &Principal,
        thing: Option<&str>,
        placed: Option<&Placed>,
        settings: &[(&str, &str)],
    ) -> Result<Vec<Journaled>> {
        let tables = self.studio.collections.list(None).await?;
        // Every table's beginning, in its journal, with its project: whether
        // or not it is read, a walk of its beginning reads its lines too.
        let mut begun: Vec<(String, String, String)> = Vec::new();
        for table in &tables {
            let documents = matches!(table.store, studio::Store::Documents | studio::Store::Mockups);
            let journal = self.studio.collections.journal_of(&table.project).name().to_string();
            begun.push((
                journal,
                crate::feed::kept_as(&table.project, &table.name, documents),
                table.project.clone(),
            ));
        }
        let mut groups: Vec<Journaled> = Vec::new();
        for (table, (journal_name, kept, project)) in tables.into_iter().zip(&begun) {
            if table.may_read(by).is_err() {
                continue;
            }
            let documents = matches!(table.store, studio::Store::Documents | studio::Store::Mockups);
            if thing.is_some_and(|thing| thing != thing_of(&table.project, &table.name, documents, settings))
            {
                continue;
            }
            let pages = kernel::place::is_factory(&table.project);
            let placed = match placed {
                // The pages and the asks of agents, each held to its place: any other table is read whole.
                None => Placed::of(&table, by),
                Some(placed) if pages && table.name == kernel::topics::TOPICS => Some(placed.clone()),
                Some(placed) if !pages && placed.projects.contains(&table.project) => None,
                Some(_) => continue,
            };
            let apart = begun
                .iter()
                .any(|(journal, one, other)| journal == journal_name && one == kept && other != project);
            let at = match groups.iter().position(|group| group.journal.name() == journal_name) {
                Some(at) => at,
                None => {
                    let journal = self.studio.collections.journal_of(&table.project);
                    groups.push(Journaled { journal, tables: Vec::new() });
                    groups.len() - 1
                }
            };
            // Two tables whose records' ids begin the same are one walk, each line read as the one that owns it.
            match groups[at].tables.iter_mut().find(|one| one.kept == *kept && one.placed == placed) {
                Some(one) => one.owners.push(table),
                None => {
                    groups[at].tables.push(Table { kept: kept.clone(), placed, owners: vec![table], apart })
                }
            }
        }
        Ok(groups)
    }
}
