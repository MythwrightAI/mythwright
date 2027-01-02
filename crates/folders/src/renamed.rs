//! A project's id changed, carried as the daemon starts: what was asked
//! and written down (`projects::newid`, `PATCH /api/projects/{id}` with an
//! `id`, `mw project rename <project> <name> --id <new>`) done to the
//! files of the data folder before any of them is opened, as a `repack`
//! cut off is cleared, since what a running daemon holds in memory is
//! held by the id ([`carry`]); then, once the journals are open, the old
//! id made an alias of the new and that said in the project's channel
//! ([`take_up`]).
//!
//! **What is carried.** In each database that keeps anything of the
//! project (the factory's own, the project's own journal where it has one,
//! and what is searched): every column called `project` of every table, so
//! a table that comes later is carried with the rest without a word here;
//! the project's row and its row in the Trash; the factory's small durable
//! state kept by it, only of the kinds that are written down as a project's
//! ([`kept::KEYED`], each with how its keys say the project; a new kind is
//! not carried until it is there, and this crate's suite fails until
//! somebody says whether it is one), the blueprints it runs of its own and
//! what was last made of their files among them; what that state says of
//! the project under other keys: the versions it loaded or ran, the places
//! agents of outside have in it, their plans, its comparisons, its place
//! and the links to it in a workspace's tree, the topics of callers and the
//! project each was given to, the scopes of devices that name it, and that it is the project of the
//! factory's own parts; the channel named after it, where no channel has the new
//! name; the scopes of keys, people and slots that name it (`emit:` scopes
//! whose topic has it as a word, as a project's telemetry's do); what its
//! instances were applied with and hold (a `project` that says it, and a
//! `channel` that says its channel), and so what a step under way was
//! handed; and what follows, an inbox line or a message is about, where
//! that is the project or an address within it. Beside the databases: the
//! factory's place for its own files (`projects::own`), the values its
//! environments' secrets have and its telemetry's key (sealed under names
//! that say the project, so sealed again), and its settings files, which
//! are named after it (`settings::file`).
//!
//! **What is not.** What was said (events) is kept as it was said, under
//! the old id. The ids of its cards and rows begin with the old id and keep
//! it, with the branches and worktrees named after them: each is found by
//! it for good (`projects::aliases`). Its agents keep their names, pools
//! and instances theirs, and its journal its name and file, which are the
//! program's own and never shown: whose that journal is, is what its row
//! says (`journal::Journal::project_named`), never its name. A key's
//! secret is kept hashed, but its scopes are not, so a key is the same
//! key after and needs no making again. Its folder is moved only where
//! whoever asked said so (`move_folder`), by the move a project's folder
//! is always moved by.
//!
//! **A stop anywhere.** Each file is carried in one write that finds it
//! was done where it is done again (nothing is left that says the old id),
//! the factory's own last, in the write that says the note was carried; a
//! daemon stopped anywhere carries the rest as it next starts. Making the
//! alias, taking the note away and saying it is one write after that.

pub mod kept;

use std::path::{Path, PathBuf};

use kernel::{Error, Principal, Result};
use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::Serialize;
use serde_json::{Value, json};

use crate::DATABASE_FILE;
use crate::project_folder::{Movers, at_work, move_folder};
use crate::snapshot::{JOURNALS, SECRETS};

/// Where a carry is stopped, by a test that plays a daemon cut off there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// With the project's own journal carried, and nothing else.
    Journal,
    /// With every file but the factory's own database carried.
    Files,
}

/// What a change of id that was asked came to, as it was asked.
#[derive(Clone, Debug, Serialize)]
pub struct Asked {
    pub project: String,
    pub to: String,
    /// Where its folder went, where it was moved with it.
    pub moved: Option<projects::Moved>,
    /// Why its folder was not moved, where that was asked and not done.
    pub folder: Option<String>,
}

/// Asks for `id` to be known as `to` from the daemon's next start, as
/// `by`, its folder moved first where `move_folder` says so and the folder
/// is named after its id. Refused where `to` cannot be its id, or while
/// anything works in it (its services, its turns, what holds its folder),
/// saying what, before anything is done.
pub async fn change_id(
    movers: &Movers<'_>,
    id: &str,
    to: &str,
    move_folder_too: bool,
    by: &Principal,
) -> Result<Asked> {
    let projects = &movers.studio.projects;
    by.require("admin")?;
    let project = projects.get(id).await?;
    if let Some(why) = projects.new_id_refused(id, to) {
        return Err(Error::invalid(why));
    }
    let busy = at_work(movers, id).await;
    if !busy.is_empty() {
        // Refused by what writes the note, in the words it says everything in the way with.
        let refused = projects.note_new_id(id, to, by, busy).await.err();
        return Err(refused.unwrap_or_else(|| Error::conflict(format!("`{id}` is at work"))));
    }
    let (mut moved, mut folder) = (None, None);
    if move_folder_too {
        let dir = PathBuf::from(&project.path);
        match (dir.file_name().and_then(|name| name.to_str()), dir.parent()) {
            (Some(name), Some(above)) if name == id => {
                moved = Some(move_folder(movers, id, &above.join(to), by, None).await?);
            }
            _ => {
                folder = Some(format!(
                    "its folder ({}) is not named after its id, so it stays where it is: move it with `{} project \
                     move {to} <dir>` once its id has changed",
                    dir.display(),
                    brand::CLI
                ))
            }
        }
    }
    let noted = projects.note_new_id(id, to, by, Vec::new()).await?;
    Ok(Asked { project: noted.project, to: noted.to, moved, folder })
}

/// What a start does once the journals are open: each change of id whose
/// files were carried made an alias, and what is owed said in each
/// project's channel, as the factory's bot.
pub async fn take_up(studio: &studio::Studio) -> Vec<projects::Changed> {
    let changed = studio.projects.finish_new_ids().await;
    for (project, said) in studio.projects.new_ids_owed().await {
        let channels = &studio.channels;
        let system = Principal::system();
        // In its channel by its new name where that is the project's, else the one called by the id it had, which
        // kept that name (card 1441): never in a channel of another's that is called by the new id.
        let was = changed.iter().find(|one| one.project == project).map(|one| one.was.clone());
        let named = std::iter::once((project.clone(), false)).chain(was.map(|was| (was, true)));
        for (name, kept_its_name) in named {
            let Ok(found) = channels.found(&name, &system).await else { continue };
            // The project's own; or, called by the id it had, one that is nobody's project's.
            let ours = match found.project.as_deref() {
                Some(its) => its == project,
                None => kept_its_name,
            };
            if !ours {
                continue;
            }
            if let Ok(reader) = channels.may_find(&name, &system).await {
                let _ = channels.post_speaker(&reader, &name, &said, studio::Place::default()).await;
            }
            break;
        }
        studio.projects.new_id_said(&project).await;
    }
    changed
}

/// Carries every change of id that was asked and not yet carried, in the
/// data folder `data`, which nothing has opened: what a start does before
/// it opens the factory's database. Each as far as `stop` says, for a
/// test. Which were carried, from and to.
pub fn carry(data: &Path, stop: Option<Stop>) -> Result<Vec<(String, String)>> {
    let file = data.join(DATABASE_FILE);
    if !file.is_file() {
        return Ok(Vec::new());
    }
    let factory = journal::moved::open(&file)?;
    let noted = noted(&factory).map_err(wrong)?;
    let mut carried = Vec::new();
    for (from, to, note) in noted {
        carry_one(data, &factory, &from, &to, note, stop)?;
        carried.push((from, to));
    }
    Ok(carried)
}

/// The notes not yet carried: by the id as it was, the id it is to be.
fn noted(factory: &Connection) -> rusqlite::Result<Vec<(String, String, Value)>> {
    let has_kv: bool = factory
        .query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'kv'", [], |_| Ok(true))
        .optional()?
        .unwrap_or(false);
    if !has_kv {
        return Ok(Vec::new());
    }
    let mut statement = factory.prepare("SELECT key, value FROM kv WHERE namespace = ?1 ORDER BY key")?;
    let rows = statement.query_map([projects::newid::RENAMING], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut noted = Vec::new();
    for row in rows {
        let (from, value) = row?;
        let Ok(note) = serde_json::from_str::<Value>(&value) else { continue };
        let Some(to) = note["to"].as_str().map(str::to_string) else { continue };
        if note.get("carried").is_none() {
            noted.push((from, to, note));
        }
    }
    Ok(noted)
}

fn carry_one(
    data: &Path,
    factory: &Connection,
    from: &str,
    to: &str,
    mut note: Value,
    stop: Option<Stop>,
) -> Result<()> {
    let mut counted = json!({ "rows": 0, "keys": 0, "files": 0, "secrets": 0, "channel": false });
    // Whether its channel is renamed is known before anything is carried, so that what names the channel in every
    // file says the name it will have.
    let channel: bool = factory
        .query_row(
            "SELECT 1 FROM channels WHERE name = ?1 AND project IN (?1, ?2) \
             AND NOT EXISTS (SELECT 1 FROM channels WHERE name = ?2)",
            [from, to],
            |_| Ok(true),
        )
        .optional()
        .unwrap_or(None)
        .unwrap_or(false);
    // Where a channel is called by the old id and keeps that name, why: said in the project's channel, so that
    // nobody looks for it under the new (card 1441).
    if !channel {
        let named: Option<Option<String>> = factory
            .query_row("SELECT project FROM channels WHERE name = ?1", [from], |row| row.get(0))
            .optional()
            .unwrap_or(None);
        if let Some(its) = named {
            let taken = factory
                .query_row("SELECT 1 FROM channels WHERE name = ?1", [to], |_| Ok(()))
                .optional()
                .unwrap_or(None)
                .is_some();
            counted["channel_kept"] = json!(match (taken, its) {
                (true, _) => "taken",
                (false, Some(_)) => "another's",
                (false, None) => "nobody's",
            });
        }
    }
    // The project's own journal, which its row in `journals` names whatever it says now.
    let own: Option<String> = factory
        .query_row(
            "SELECT file FROM journals WHERE project IN (?1, ?2) ORDER BY project = ?1 DESC",
            [from, to],
            |row| row.get(0),
        )
        .optional()
        .unwrap_or(None);
    if let Some(own) = own.filter(|own| data.join(JOURNALS).join(own).is_file()) {
        let rewritten = written(&data.join(JOURNALS).join(own), |write| rewrite(write, from, to, channel))?;
        add(&mut counted, &rewritten);
    }
    if stop == Some(Stop::Journal) {
        return Err(stopped(Stop::Journal));
    }
    let searched = data.join("search.db");
    if searched.is_file() {
        written(&searched, |write| rewrite(write, from, to, false))?;
    }
    counted["files"] = json!(carry_files(data, factory, from, to)?);
    counted["secrets"] = json!(carry_secrets(data, from, to)?);
    if stop == Some(Stop::Files) {
        return Err(stopped(Stop::Files));
    }
    // The factory's own last, with the note saying it was carried: one write.
    written(&data.join(DATABASE_FILE), |transaction| {
        if channel {
            transaction.execute("UPDATE channels SET name = ?2 WHERE name = ?1", [from, to])?;
        }
        let rewritten = rewrite(transaction, from, to, channel)?;
        add(&mut counted, &rewritten);
        counted["channel"] = json!(channel);
        note["carried"] = counted.clone();
        transaction.execute(
            "UPDATE kv SET value = ?3 WHERE namespace = ?1 AND key = ?2",
            [projects::newid::RENAMING, from, &note.to_string()],
        )?;
        Ok(())
    })
}

/// Does `work` to the database `file` in one write of a connection of its own, kept only where it all is.
fn written<T>(file: &Path, work: impl FnOnce(&Transaction) -> rusqlite::Result<T>) -> Result<T> {
    let mut connection = journal::moved::open(file)?;
    let transaction = connection.transaction().map_err(wrong)?;
    let done = work(&transaction).map_err(wrong)?;
    transaction.commit().map_err(wrong)?;
    Ok(done)
}

/// What one database's rewrite came to.
#[derive(Default)]
struct Rewritten {
    rows: usize,
    keys: usize,
}

fn add(counted: &mut Value, rewritten: &Rewritten) {
    let sum = |was: &Value, more: usize| json!(was.as_u64().unwrap_or(0) + more as u64);
    counted["rows"] = sum(&counted["rows"], rewritten.rows);
    counted["keys"] = sum(&counted["keys"], rewritten.keys);
}

/// Every table of a database and its columns, but what was said (`events`),
/// which is kept as it was said, and the tables a virtual table keeps its
/// own in, which follow it.
fn tables(transaction: &Transaction) -> rusqlite::Result<Vec<(String, Vec<String>)>> {
    let mut statement = transaction.prepare(
        "SELECT name, coalesce(sql, '') FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )?;
    let named: Vec<(String, String)> =
        statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    let virtuals: Vec<&str> = named
        .iter()
        .filter(|(_, sql)| sql.to_ascii_uppercase().starts_with("CREATE VIRTUAL TABLE"))
        .map(|(name, _)| name.as_str())
        .collect();
    let mut found = Vec::new();
    for (name, _) in &named {
        let shadow = virtuals.iter().any(|of| name.starts_with(&format!("{of}_")));
        if shadow || name == "events" {
            continue;
        }
        let mut columns =
            transaction.prepare(&format!("PRAGMA table_info(\"{}\")", name.replace('"', "\"\"")))?;
        let columns: Vec<String> =
            columns.query_map([], |row| row.get(1))?.collect::<rusqlite::Result<_>>()?;
        found.push((name.clone(), columns));
    }
    Ok(found)
}

/// The columns whose values are lists of scopes.
const SCOPES: &[(&str, &str)] =
    &[("credentials", "scopes"), ("accounts", "given"), ("grants", "given"), ("slots", "scopes")];
/// The columns that hold what an instance was applied with and holds, a
/// step was handed or a run came to, read as what says the project.
const APPLIED: &[(&str, &str, &str)] = &[
    ("instances", "params", ""),
    ("instances", "state", ""),
    ("instances", "previous", ""),
    ("instances", "principal", ""),
    ("instance_versions", "params", ""),
    ("instance_versions", "principal", ""),
    ("runs", "event", "finished IS NULL"),
    ("steps", "decided", "finished IS NULL"),
    ("steps", "saved", "finished IS NULL"),
    ("runs", "outputs", "finished IS NULL"),
];
/// The columns that name who did something or is somewhere: the project's conductor among them.
const ACTORS: &[(&str, &str)] = &[
    ("instance_versions", "actor"),
    ("channel_members", "member"),
    ("project_members", "member"),
    ("workspace_members", "member"),
];
/// The columns that say what something is about: the project, or an address within it.
const ABOUT: &[(&str, &str)] =
    &[("messages", "about"), ("inbox", "about"), ("follows", "thing"), ("follow_changes", "thing")];

fn rewrite(transaction: &Transaction, from: &str, to: &str, channel: bool) -> rusqlite::Result<Rewritten> {
    // What keeps a row's project from ever being another (`runs::schema`: an instance's, a run's, a place's, what
    // is alive and under way) is what this alone may do, with no daemon there: let go of for the write, and made
    // again, word for word, before it is kept.
    let mut guards = transaction.prepare(
        "SELECT name, sql FROM sqlite_master WHERE type = 'trigger' AND sql LIKE '%BEFORE UPDATE%' \
         AND sql LIKE '%RAISE(ABORT%' ORDER BY name",
    )?;
    let guards: Vec<(String, String)> =
        guards.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    for (name, _) in &guards {
        transaction.execute(&format!("DROP TRIGGER \"{}\"", name.replace('"', "\"\"")), [])?;
    }
    let rewritten = rewrite_rows(transaction, from, to, channel)?;
    for (_, sql) in &guards {
        transaction.execute(sql, [])?;
    }
    Ok(rewritten)
}

fn rewrite_rows(
    transaction: &Transaction,
    from: &str,
    to: &str,
    channel: bool,
) -> rusqlite::Result<Rewritten> {
    let mut rewritten = Rewritten::default();
    let tables = tables(transaction)?;
    let has = |table: &str, column: &str| {
        tables.iter().any(|(name, columns)| name == table && columns.iter().any(|one| one == column))
    };
    let quoted = |name: &str| format!("\"{}\"", name.replace('"', "\"\""));
    // What is read as saying the project comes first, while its rows still say which are its.
    for (table, column, only) in APPLIED.iter().filter(|(table, column, _)| has(table, column)) {
        let filter = if only.is_empty() { String::new() } else { format!(" AND {only}") };
        rewritten.rows += each(transaction, table, column, &filter, from, |value| {
            let mut read: Value = serde_json::from_str(value).ok()?;
            carried(&mut read, from, to, channel).then(|| read.to_string())
        })?;
    }
    for (table, column) in SCOPES.iter().filter(|(table, column)| has(table, column)) {
        let changed = each(transaction, table, column, "", from, |value| {
            let scopes: Vec<String> = serde_json::from_str(value).ok()?;
            let now: Vec<String> = scopes.iter().map(|scope| scope_carried(scope, from, to)).collect();
            (now != scopes).then(|| json!(now).to_string())
        })?;
        if *table == "credentials" {
            rewritten.keys += changed;
        }
    }
    for (table, column) in ABOUT.iter().filter(|(table, column)| has(table, column)) {
        rewritten.rows +=
            each(transaction, table, column, "", from, |value| address_carried(value, from, to))?;
    }
    // A pipeline's contract, kept as a row of its project's `fills`, whose topic names the project.
    if has("records", "collection") && has("records", "data") {
        rewritten.rows += each(transaction, "records", "data", " AND collection = 'fills'", from, |value| {
            let mut read: Value = serde_json::from_str(value).ok()?;
            let contract = read.get("contract")?.as_str()?;
            let now = contract_carried(contract, from, to);
            (now != contract).then(|| {
                read["contract"] = json!(now);
                read.to_string()
            })
        })?;
    }
    // The keys the factory made for the project, which it finds by their names (its telemetry's, its measuring).
    if has("credentials", "name") {
        for kind in ["otel", "measure"] {
            rewritten.keys += transaction.execute(
                "UPDATE credentials SET name = ?2 WHERE name = ?1",
                [format!("{kind}-{from}"), format!("{kind}-{to}")],
            )?;
        }
    }
    let (conductor, conducts) = (format!("conductor:{from}"), format!("conductor:{to}"));
    for (table, column) in ACTORS.iter().filter(|(table, column)| has(table, column)) {
        rewritten.rows += transaction.execute(
            &format!(
                "UPDATE OR REPLACE {} SET {} = ?2 WHERE {} = ?1",
                quoted(table),
                quoted(column),
                quoted(column)
            ),
            [&conductor, &conducts],
        )?;
    }
    for (table, columns) in &tables {
        if columns.iter().any(|column| column == "project") {
            rewritten.rows += transaction.execute(
                &format!("UPDATE OR REPLACE {} SET project = ?2 WHERE project = ?1", quoted(table)),
                [from, to],
            )?;
        }
    }
    if has("projects", "id") {
        rewritten.rows += transaction.execute("UPDATE projects SET id = ?2 WHERE id = ?1", [from, to])?;
    }
    if has("trash", "thing") {
        rewritten.rows += transaction
            .execute("UPDATE trash SET thing = ?2 WHERE kind = 'project' AND thing = ?1", [from, to])?;
    }
    if has("kv", "key") {
        rewritten.rows += kept::keys(transaction, from, to)? + kept::values(transaction, from, to)?;
    }
    Ok(rewritten)
}

/// Rewrites `column` of each row of `table` whose value mentions `from`
/// as `change` says, where it says anything: how many it changed.
fn each(
    transaction: &Transaction,
    table: &str,
    column: &str,
    filter: &str,
    from: &str,
    change: impl Fn(&str) -> Option<String>,
) -> rusqlite::Result<usize> {
    let read =
        format!("SELECT rowid, \"{column}\" FROM \"{table}\" WHERE instr(\"{column}\", ?1) > 0{filter}");
    let rows: Vec<(i64, String)> = match transaction.prepare(&read) {
        Ok(mut statement) => statement
            .query_map([from], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?,
        // A table with no rowid of its own is read by its whole value.
        Err(_) => return each_by_value(transaction, table, column, filter, from, change),
    };
    let mut changed = 0;
    for (row, value) in rows {
        if let Some(now) = change(&value) {
            transaction.execute(
                &format!("UPDATE \"{table}\" SET \"{column}\" = ?2 WHERE rowid = ?1"),
                rusqlite::params![row, now],
            )?;
            changed += 1;
        }
    }
    Ok(changed)
}

fn each_by_value(
    transaction: &Transaction,
    table: &str,
    column: &str,
    filter: &str,
    from: &str,
    change: impl Fn(&str) -> Option<String>,
) -> rusqlite::Result<usize> {
    let read =
        format!("SELECT DISTINCT \"{column}\" FROM \"{table}\" WHERE instr(\"{column}\", ?1) > 0{filter}");
    let mut statement = transaction.prepare(&read)?;
    let values: Vec<String> =
        statement.query_map([from], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut changed = 0;
    for value in values {
        if let Some(now) = change(&value) {
            changed += transaction.execute(
                &format!(
                    "UPDATE OR REPLACE \"{table}\" SET \"{column}\" = ?2 WHERE \"{column}\" = ?1{filter}"
                ),
                [&value, &now],
            )?;
        }
    }
    Ok(changed)
}

/// Says `to` where `value` says the project `from`: a `project` that is
/// it, a list of `projects` it is in (what a principal opens), its
/// conductor (`conductor:<id>`, who an instance it applied runs as), a
/// `topic` with it as a word (what a pipeline hears), and where its
/// channel was renamed, a `channel` that is it. Whether anything was.
pub fn carried(value: &mut Value, from: &str, to: &str, channel: bool) -> bool {
    let conductor = format!("conductor:{from}");
    match value {
        Value::Object(map) => {
            let mut changed = false;
            for (key, one) in map.iter_mut() {
                match one {
                    Value::String(said)
                        if said == from && (key == "project" || (channel && key == "channel")) =>
                    {
                        *said = to.to_string();
                        changed = true;
                    }
                    Value::String(said) if *said == conductor => {
                        *said = format!("conductor:{to}");
                        changed = true;
                    }
                    // What a pipeline hears, as its contract says (`std/fill`'s `topic`), carried as its contract is.
                    Value::String(said) if key == "topic" && topic_carried(said, from, to) != *said => {
                        *said = topic_carried(said, from, to);
                        changed = true;
                    }
                    Value::Array(items) if key == "projects" => {
                        for item in items.iter_mut().filter(|item| item.as_str() == Some(from)) {
                            *item = json!(to);
                            changed = true;
                        }
                    }
                    _ => changed |= carried(one, from, to, channel),
                }
            }
            changed
        }
        Value::Array(items) => {
            items.iter_mut().fold(false, |changed, one| carried(one, from, to, channel) | changed)
        }
        _ => false,
    }
}

/// A scope that names the project `from` as naming `to`: an `emit:` scope
/// whose topic has it as a word (`emit:otel.spans.shop`,
/// `emit:shop.build`, `emit:otel.spans.shop/checkout`). Any other is as it was.
pub fn scope_carried(scope: &str, from: &str, to: &str) -> String {
    match scope.strip_prefix("emit:") {
        Some(topic) => format!("emit:{}", topic_carried(topic, from, to)),
        None => scope.to_string(),
    }
}

/// A topic whose words (between its dots, and a `/` after a service's
/// name) that are `from` say `to`: what a project's telemetry and its
/// measuring are said on (`otel.spans.shop`, `build.ran.shop`), and a
/// topic somebody named after it (`shop.build`).
pub fn topic_carried(topic: &str, from: &str, to: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for letter in topic.chars().chain(std::iter::once('\0')) {
        if letter == '.' || letter == '/' || letter == '\0' {
            out.push_str(if word == from { to } else { &word });
            word.clear();
            if letter != '\0' {
                out.push(letter);
            }
        } else {
            word.push(letter);
        }
    }
    out
}

/// A pipeline's contract whose `topic` says `from` as a word, saying
/// `to`: the same topic the scopes of its keys were carried to, which a
/// script still saying the old one is answered as (`api`'s `aliased`).
pub fn contract_carried(contract: &str, from: &str, to: &str) -> String {
    let lines: Vec<String> = contract
        .split('\n')
        .map(|line| {
            let Some((key, value)) = line.split_once('=') else { return line.to_string() };
            let quoted = value.trim();
            match (key.trim(), quoted.strip_prefix('"').and_then(|rest| rest.strip_suffix('"'))) {
                ("topic", Some(topic)) => format!("{key}= \"{}\"", topic_carried(topic, from, to)),
                _ => line.to_string(),
            }
        })
        .collect();
    lines.join("\n")
}

/// What something is about, as `to`'s where it was `from`'s: the project
/// itself, or an address of a thing within it (`table:shop/notes`).
pub fn address_carried(value: &str, from: &str, to: &str) -> Option<String> {
    if value == from {
        return Some(to.to_string());
    }
    let (kind, rest) = value.split_once(':')?;
    if rest == from {
        return Some(format!("{kind}:{to}"));
    }
    rest.strip_prefix(from)
        .and_then(|after| after.strip_prefix('/'))
        .map(|after| format!("{kind}:{to}/{after}"))
}

/// The factory's place for the project's own files, and its settings
/// files, named after it: how many were carried.
fn carry_files(data: &Path, factory: &Connection, from: &str, to: &str) -> Result<usize> {
    let mut carried = 0;
    let (was, now) = (projects::own::kept_at(data, from), projects::own::kept_at(data, to));
    if was.is_dir() && !now.exists() {
        std::fs::rename(&was, &now)?;
        carried += 1;
    }
    // Its measuring key, kept for its agents beside their own folders (`agents::measure_key_in`).
    let slots = data.join(crate::snapshot::SLOTS);
    let (was, now) = (agents::measure_key_in(&slots, from), agents::measure_key_in(&slots, to));
    if was.is_file() && !now.exists() {
        std::fs::rename(&was, &now)?;
        carried += 1;
    }
    let path: Option<String> = factory
        .query_row("SELECT path FROM projects WHERE id IN (?1, ?2)", [from, to], |row| row.get(0))
        .optional()
        .map_err(wrong)?;
    let Some(path) = path else { return Ok(carried) };
    let settings = Path::new(&path).join(brand::ID);
    for kind in std::fs::read_dir(&settings).into_iter().flatten().flatten() {
        let (was, now) = (kind.path().join(format!("{from}.toml")), kind.path().join(format!("{to}.toml")));
        if was.is_file() && !now.exists() {
            std::fs::rename(&was, &now)?;
            carried += 1;
        }
    }
    Ok(carried)
}

/// The values its environments' secrets have, and its telemetry's key,
/// sealed again under its new id: how many.
fn carry_secrets(data: &Path, from: &str, to: &str) -> Result<usize> {
    let dir = data.join(SECRETS);
    let any = dir.join("@projects").join(from).exists() || dir.join("@telemetry").join(from).exists();
    if !any {
        return Ok(0);
    }
    let own = gateway::own::Own::kept(data).map_err(|err| Error::internal(err.to_string()))?;
    hosting::secrets::Secrets::at(dir, own.at_rest()).carry_project(from, to)
}

fn stopped(at: Stop) -> Error {
    Error::internal(format!("the change of id was stopped at {at:?}, where a test said"))
}

fn wrong(err: rusqlite::Error) -> Error {
    Error::internal(format!("a project's id could not be carried: {err}"))
}
