//! The rules the factory's watcher goes by (`std/keep-moving`, decision
//! 0058): rows of the application project's table `reminders`, which only
//! somebody who holds everything a rule could set going may write.
//!
//! A table from before it was guarded so is declared again, and what was
//! written meanwhile is not taken at its word: its switch is off, and each
//! row that is not one that ships is held back until somebody who may
//! direct the watcher saves it ([`Settings::rules`]). Whoever wrote a row
//! is kept with it (`studio::Record::written_by`) and asked about each time
//! the rules are read, so that a rule goes no further than its writer.

use std::collections::BTreeMap;

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};
use studio::Collection;

use crate::{Settings, file};

/// The table the rules are rows of.
pub const TABLE: &str = "reminders";
/// The rules that ship, as their settings file says them.
pub const SHIPPED: &str = include_str!("../../../behaviours/std/keep-moving.toml");
/// What is kept of the watcher beside its rows, by its project's id and a
/// word: `<project>/guarded`, when a table from before was guarded, and
/// `<project>/prompt`, whose words it asks agents in.
pub const WATCHER: &str = "watcher";
/// Who the rules that ship are said by.
const FACTORY: &str = "system";
/// How often a rule has a card put back before a person is told.
const RETURNS: &str = "returns";
/// The blueprint that declares the table.
const OWNER: &str = "std/keep-moving";

/// The rules as they may be used now.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    /// Each rule in use, as its row says it, in the table's order.
    pub rows: Vec<Map<String, Value>>,
    /// Who wrote each of them, as an actor.
    pub by: Vec<String>,
    /// The id and the title of each rule held back.
    pub held: Vec<(String, String)>,
    /// The one row in use that is the watcher's switch, where there is one,
    /// and when it was last saved.
    pub switch: Option<(usize, i64)>,
}

impl Rules {
    /// Whether the watcher is on: exactly one row in use is its switch, and says so.
    pub fn on(&self) -> bool {
        self.switch.is_some_and(|(at, _)| self.rows[at].get("on") == Some(&Value::Bool(true)))
    }
}

/// Whether `row` is the watcher's switch.
fn switches(row: &Map<String, Value>) -> bool {
    row.get("find").and_then(Value::as_str) == Some("watcher")
}

impl Settings {
    /// A table declared by another blueprint, or with a guard removed,
    /// cannot supply instructions to the supervised instance.
    pub fn guarded_reminders(table: &Collection) -> bool {
        let scopes = kernel::principal::watcher_scopes();
        studio::watcher_rules(table)
            && ["title", "find", "ask", "work", "minutes", "every", "asks", "returns", "tell", "on"]
                .iter()
                .all(|name| table.field(name).is_some_and(|field| scopes.iter().all(|s| field.takes.has(s))))
    }

    /// The application and a project importing its rules use the same table.
    /// Only the application project runs the watcher.
    pub async fn ensure_reminders(&self, project: &str, by: &Principal) -> Result<()> {
        by.require("projects:write")?;
        let tables = &self.studio().collections;
        let application = self.studio().projects.is_application(project);
        let existing = tables.find(project, TABLE).await?;
        if existing.is_some() && (!application || existing.as_ref().is_some_and(Self::guarded_reminders)) {
            return Ok(());
        }
        let mut table = json!({
            "fields": {
                "title":{"type":"text"}, "find":{"type":"text"}, "ask":{"type":"text"},
                "work":{"type":"text"}, "minutes":{"type":"number"}, "every":{"type":"number"},
                "asks":{"type":"number"}, "returns":{"type":"number"}, "tell":{"type":"text"},
                "on":{"type":"flag"}
            },
            "anew":true, "by_hand":true, "views":{"all":{"kind":"table"}}
        });
        if application {
            kernel::principal::may_direct_watcher(by)?;
            table["takes"] = json!("admin");
            for field in table["fields"].as_object_mut().into_iter().flat_map(Map::values_mut) {
                field["takes"] = json!(kernel::principal::watcher_scopes());
            }
            // Never carry an opt-in from the formerly unguarded table. Do this
            // before declaring it protected so a restart retries it: stopped
            // here, the table is unguarded still, and all of it is done again.
            if let Some(old) = existing.filter(|table| table.owner.as_deref() == Some(OWNER)) {
                let journal = tables.journal_of(project);
                journal.kv_set(WATCHER, &format!("{project}/guarded"), &json!(journal.now_ms())).await?;
                for row in tables.records(&old).await?.iter().filter(|row| switches(&row.data)) {
                    let off = Map::from_iter([("on".into(), json!(false))]);
                    self.studio().records.update(&row.id, off, by, None).await?;
                }
            }
        }
        let declared =
            table.as_object().ok_or_else(|| Error::internal("the watcher's table is no object"))?;
        let spec = studio::declared(declared, "")?;
        tables.ensure(project, TABLE, spec, Some(OWNER), &Principal::system()).await?;
        Ok(())
    }

    /// The rules `project`'s watcher may go by now. A row is used where it
    /// is one that ships, unchanged, or where whoever wrote it last may
    /// direct the watcher still; any other is held back. A row written
    /// while the table was not guarded has no writer, so it is held.
    pub async fn rules(&self, project: &str) -> Result<Rules> {
        let tables = &self.studio().collections;
        let table = tables.get(project, TABLE).await?;
        if !Self::guarded_reminders(&table) {
            return Err(Error::denied("The watcher's rules are not protected."));
        }
        let mut shipped = shipped(&table)?;
        let mut may: BTreeMap<String, bool> = BTreeMap::new();
        let (mut rules, mut found) = (Rules::default(), Vec::new());
        for row in tables.records(&table).await? {
            let said = cells(&table, &row);
            // Each that ships stands for itself once: a second row like it is somebody's. One from version 1, which
            // had no `returns`, says nothing of it and is read as it ships.
            let ships = |one: &Map<String, Value>| {
                let unsaid = one.iter().filter(|(name, _)| *name != RETURNS || said.contains_key(RETURNS));
                unsaid.map(|(name, value)| (name.clone(), value.clone())).collect::<Map<_, _>>() == said
            };
            let by = match shipped.iter().position(ships) {
                Some(at) => {
                    shipped.remove(at);
                    FACTORY.to_string()
                }
                None => row.written_by.clone().unwrap_or_default(),
            };
            if !may.contains_key(&by) {
                may.insert(by.clone(), self.studio().records.directs_watcher(&by).await?);
            }
            if !may[&by] {
                // A switch held back is no switch, and nothing to look over: the watcher is turned on by saving one.
                if !switches(&row.data) {
                    let title = row.data.get("title").and_then(Value::as_str).unwrap_or_default();
                    rules.held.push((row.id.clone(), title.to_string()));
                }
                continue;
            }
            if switches(&row.data) {
                found.push((rules.rows.len(), row.edited));
            }
            rules.rows.push(row.data);
            rules.by.push(by);
        }
        // Two switches leave it off: nobody can say which of them is meant.
        if let [one] = found.as_slice() {
            rules.switch = Some(*one);
        }
        Ok(rules)
    }
}

/// What `row` says, as its settings file would.
fn cells(table: &Collection, row: &studio::Record) -> Map<String, Value> {
    let mut said = file::table_of(table, std::slice::from_ref(row));
    said.rows.pop().map(|row| row.cells).unwrap_or_default()
}

/// Each rule that ships, as its row says it.
fn shipped(table: &Collection) -> Result<Vec<Map<String, Value>>> {
    let kind =
        file::kind("keep-moving").ok_or_else(|| Error::internal("the watcher has no settings file"))?;
    let said = file::read(kind, SHIPPED, std::slice::from_ref(table)).map_err(|wrong| {
        Error::internal(format!("the rules that ship cannot be read: {}", wrong.join("; ")))
    })?;
    Ok(said.rows.tables.into_iter().flat_map(|table| table.rows).map(|row| row.cells).collect())
}
