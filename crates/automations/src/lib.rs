//! Automations of a project's tables: when a row is added, changed or
//! comes to match, and meets conditions, what is done (somebody told in
//! their inbox, as a told line or as a notice, something said in a channel, a field of
//! the row set, an agent asked).
//!
//! An automation is a row of its project's `automations`, read through
//! the model `automation` (`typed::automations`, which says when one
//! acts). The table is declared by `std/automations`, which is applied for
//! the project as its first automation is made there, as whoever makes it,
//! and which hears that one is due (`automation.due`, said by the write of
//! the row that set it off, `studio::automated`) and decides what is done.
//!
//! **As whom.** What one does is done by the factory's bot, and within
//! what whoever wrote it may do: everybody who wrote a cell it goes by
//! (its table, when, if and then) is asked what they hold, as it is saved
//! here and again each time it acts ([`Automations::wrong`]). One whose
//! writer may no longer do it does nothing, and says so.
//!
//! **Once.** The write that says one is due keeps a ticket (`windowed::acts`)
//! that what is done is done by, and each thing done is the same done
//! twice: somebody is told under the ticket's name, a message keeps which
//! step said it, a field set to what it is set to already is no change.
//!
//! **Nothing private goes out.** A table kept from some who may read the
//! project has no automations, and nobody is told of a row they may not read:
//! of a page, only those who open its place are ([`Automations::opening`]).

pub mod actions;
pub mod doing;
pub mod events;
pub mod pressed;

use std::collections::BTreeMap;

use kernel::{Error, ErrorKind, Principal, Result, Source};
use runner::{Apply, Engine, RunStatus};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::{Board, Collection, Record, Store, Studio};
use typed::BOARD;
use typed::automations::{self as plain, Automation, Step};
use typed::changed::known_by;
use windowed::acts;

/// The blueprint that declares the table and does what is due.
pub const BLUEPRINT: &str = "std/automations";

/// How many of a table's newest rows an automation is offered to be tried on.
const OFFERED: usize = 20;

/// How many rows are read at once to find those, of a table whose rows are
/// each held to a place whoever asks may not open.
const WINDOW: usize = 100;

/// What this crate says, and the steps it adds.
pub fn register(registry: &mut runner::Registry, studio: &Studio) {
    registry.emits(events::events());
    actions::register(registry, studio);
}

/// The keeper of automations.
#[derive(Clone)]
pub struct Automations {
    studio: Studio,
}

/// Those who wrote an automation, the writer of what it does first.
pub(crate) type Makers = Vec<Principal>;

/// The scope reading, and changing, a row of `table` takes.
fn scope(table: &Collection, verb: &str) -> String {
    format!("{}:{verb}", if table.name == BOARD { "board" } else { "records" })
}

/// What a table is called for people.
fn called(table: &Collection) -> String {
    let title = table.shown.title_chosen.clone().or_else(|| table.shown.title.clone());
    title.unwrap_or_else(|| kernel::added::reads(&table.name))
}

impl Automations {
    pub fn new(studio: Studio) -> Automations {
        Automations { studio }
    }

    /// The table `name` of `project`, for somebody to make or look at
    /// automations of: read by them, and one that can have any.
    async fn table(&self, project: &str, name: &str, by: &Principal) -> Result<Collection> {
        let table = self.studio.collections.get(project, &kernel::text::slug(name)).await?;
        by.require(&scope(&table, "read"))?;
        table.may_read(by)?;
        Ok(table)
    }

    /// Why a table has no automations, where it can have none.
    fn none_of(table: &Collection) -> Option<String> {
        let what = &table.name;
        if table.store != Store::Local {
            return Some(format!(
                "the rows of `{what}` are kept outside the factory's database (files, a service, documents), where a \
                 row's change and what it sets off cannot be one write: it has no automations"
            ));
        }
        if table.reads.is_some() {
            return Some(format!(
                "`{what}` is kept from some who may read the project, and its rows are said nowhere else: it has no \
                 automations"
            ));
        }
        (table.name == plain::TABLE || table.model.as_deref() == Some(plain::MODEL))
            .then(|| "an automation acts on the rows of another table, not on automations".to_string())
    }

    /// Those who wrote `automation`, as they are now; why not, where one
    /// is nobody any more.
    pub(crate) async fn makers(
        &self,
        automation: &Automation,
    ) -> Result<std::result::Result<Makers, String>> {
        let mut makers = Vec::new();
        for writer in &automation.writers {
            match self.studio.identity.holder(writer).await? {
                Some(maker) => makers.push(maker),
                None => {
                    return Ok(Err(format!(
                        "whoever wrote it ({writer}) is nobody here any more, and it does only what they may: \
                         somebody else saves it, and it acts as theirs"
                    )));
                }
            }
        }
        Ok(Ok(makers))
    }

    /// What is wrong with `automation` of `table` as `makers` may do
    /// things now, in a sentence: nothing where it may act.
    pub async fn wrong(
        &self,
        automation: &Automation,
        table: &Collection,
        makers: &[Principal],
    ) -> Result<Option<String>> {
        if let Some(why) = Self::none_of(table).or_else(|| automation.conditions_wrong(table)) {
            return Ok(Some(why));
        }
        for maker in makers {
            if let Err(err) = maker.require(&scope(table, "read")).and_then(|()| table.may_read(maker)) {
                return Ok(Some(err.message));
            }
        }
        let Some(maker) = makers.first() else { return Ok(Some("nobody wrote it".into())) };
        for step in &automation.steps {
            if let Some(words) = step.says()
                && let Some(word) =
                    plain::words(words).into_iter().find(|word| plain::named(table, word).is_none())
            {
                let fields: Vec<String> = table
                    .fields
                    .iter()
                    .map(|field| format!("{{{}}}", typed::chosen::heading(field)))
                    .collect();
                return Ok(Some(format!(
                    "`{{{word}}}` names no field of `{}`; it has: {}",
                    table.name,
                    fields.join(", ")
                )));
            }
            // Set when, or on the cards, that an agent wrote, how often a card was sent back is set by the agent too.
            if let Step::Set { field, .. } = step
                && table.name == BOARD
                && let Some(why) = makers.iter().skip(1).find_map(|other| Board::may_set(other, field).err())
            {
                return Ok(Some(why.message));
            }
            if let Err(err) = self.may(step, table, maker).await {
                match err.kind {
                    ErrorKind::Internal | ErrorKind::Unavailable => return Err(err),
                    _ => return Ok(Some(err.message)),
                }
            }
        }
        Ok(None)
    }

    /// Whether `maker` may do `step` to a row of `table`.
    async fn may(&self, step: &Step, table: &Collection, maker: &Principal) -> Result<()> {
        match step {
            Step::Tell { to, .. } | Step::Ring { to, .. } => {
                maker.require(talk::inbox::WRITE)?;
                let named = self.studio.channels.whom(maker, to).await?;
                if let (Some(one), true) = (named.passed.first(), named.told.is_empty()) {
                    return Err(Error::invalid(format!(
                        "`{one}` has no inbox: an agent the factory starts is asked to do something instead"
                    )));
                }
                for one in &named.told {
                    let reads = self.studio.identity.holder(one).await?;
                    if !reads
                        .is_some_and(|who| who.can(&scope(table, "read")) && table.may_read(&who).is_ok())
                    {
                        return Err(Error::denied(format!(
                            "`{one}` may not read `{}`, and nobody is told of a row they may not read",
                            table.name
                        )));
                    }
                }
                Ok(())
            }
            Step::Say { channel, .. } => self.studio.channels.may_write(channel, maker).await.map(|_| ()),
            Step::Set { field, .. } => {
                maker.require(&scope(table, "write"))?;
                table.may_change(maker)?;
                if !table.shown.written_by_hand() {
                    return Err(Error::conflict(format!(
                        "the rows of `{}` are written by what keeps it, and an automation sets nothing of them",
                        table.name
                    )));
                }
                if table.field(field).is_none() {
                    return Err(Error::invalid(format!("`{}` has no field called `{field}`", table.name)));
                }
                if table.name == BOARD && field == studio::board::COLUMN {
                    return Err(Error::invalid(
                        "a card is moved by its column's rules, and an automation does not move one: set another field",
                    ));
                }
                if table.name == BOARD {
                    Board::may_set(maker, field)?;
                }
                Ok(())
            }
            Step::Ask { agent, .. } => {
                maker.require("agents:write")?;
                self.asks(agent.trim(), maker).await
            }
        }
    }

    /// Refuses `agent` as a name nobody has, where there is none of that name or `by` is not shown it.
    pub(crate) async fn asks(&self, agent: &str, by: &Principal) -> Result<()> {
        let there = self.studio.identity.holder(&format!("agent:{agent}")).await?.is_some();
        if !there || self.studio.channels.hides_agent(agent, by).await? {
            return Err(Error::not_found(format!("there is no agent called `{agent}`")));
        }
        Ok(())
    }

    /// The automation `fields` say, as `by` is saving it, checked: the
    /// cells it goes by are theirs from then on.
    async fn checked(
        &self,
        project: &str,
        fields: &Map<String, Value>,
        by: &Principal,
    ) -> Result<Automation> {
        let mut data = fields.clone();
        for (writer, _) in plain::WRITERS {
            data.remove(writer);
        }
        let name = data.get(plain::ON_TABLE).and_then(Value::as_str).unwrap_or_default().to_string();
        let table = self.table(project, &name, by).await?;
        let me = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
        let automation = Automation::read("", &data, &me).map_err(Error::invalid)?;
        match self.wrong(&automation, &table, std::slice::from_ref(by)).await? {
            Some(why) => Err(Error::invalid(why)),
            None => Ok(automation),
        }
    }

    /// Makes an automation in `project`, making the table of them where
    /// it has none.
    pub async fn make(
        &self,
        engine: &Engine,
        project: &str,
        mut fields: Map<String, Value>,
        by: &Principal,
    ) -> Result<Record> {
        by.require("records:write")?;
        self.studio.projects.get(project).await?;
        fields.entry(plain::ON).or_insert(json!(true));
        let automation = self.checked(project, &fields, by).await?;
        fields.insert(plain::ON_TABLE.into(), json!(kernel::text::slug(&automation.table)));
        if automation.title.is_empty() {
            fields.insert("title".into(), json!(format!("Automation of {}", automation.table)));
        }
        self.ready(engine, project, by).await?;
        self.studio.records.add(project, plain::TABLE, fields, by, None).await
    }

    /// Changes what the automation `id` says, checked as one made is
    /// where what it goes by changes; switching it and renaming it are not.
    pub async fn change(
        &self,
        engine: &Engine,
        id: &str,
        fields: Map<String, Value>,
        by: &Principal,
    ) -> Result<Record> {
        by.require("records:write")?;
        let was = self.studio.records.get(id, by).await?;
        let whole = fields.keys().any(|name| plain::WRITERS.iter().any(|(_, cell)| cell == name));
        if whole {
            let mut data = was.data.clone();
            data.extend(fields.iter().map(|(name, value)| (name.clone(), value.clone())));
            self.checked(&was.project, &data, by).await?;
        }
        self.ready(engine, &was.project, by).await?;
        let record = self.studio.records.update(id, fields, by, None).await?;
        if whole { self.taken(id, by).await } else { Ok(record) }
    }

    /// The automation `id` is `by`'s from here on, every cell it goes by:
    /// they saved it whole, and all of it was asked of them.
    async fn taken(&self, id: &str, by: &Principal) -> Result<Record> {
        let _turn = self.studio.collections.changing(id).await;
        let (own, mut record) = self.studio.collections.record(id).await?;
        let me = json!(by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}")));
        let changed: Vec<&str> = plain::WRITERS
            .iter()
            .map(|(writer, _)| *writer)
            .filter(|writer| record.data.get(*writer) != Some(&me))
            .collect();
        if changed.is_empty() {
            return Ok(record);
        }
        for writer in &changed {
            record.data.insert(writer.to_string(), me.clone());
        }
        let data = json!({ "id": id, "project": record.project, "collection": record.collection, "changed": changed });
        let said = Say::new("record.updated", (Source::actor(by.actor()).taking(own.reads.as_deref()), data));
        self.studio.collections.put_saying(&own, record, |_| vec![said]).await
    }

    /// The project's table of automations, and what does what is due
    /// running: `std/automations` applied as `by`, where it is not so already.
    async fn ready(&self, engine: &Engine, project: &str, by: &Principal) -> Result<()> {
        let table = self.studio.collections.find(project, plain::TABLE).await?;
        if let Some(table) = &table
            && table.model.as_deref() != Some(plain::MODEL)
        {
            return Err(Error::conflict(format!(
                "`{project}` has a table called `{}` that something else made, and automations are kept in a table \
                 of that name: call that one something else first",
                plain::TABLE
            )));
        }
        if self.running(engine, table.as_ref()).await {
            return Ok(());
        }
        if !by.can("projects:write") {
            return Err(Error::denied(format!(
                "`{project}` has no automations yet, and the first one made starts what does them, which takes \
                 `projects:write`"
            )));
        }
        let mut asked = Apply::new(BLUEPRINT, by.clone());
        asked.project = Some(project.to_string());
        asked.key = Some(plain::TABLE.to_string());
        // The project's tables, whatever it deploys to.
        asked.environment = Some(String::new());
        let applied = engine.apply(asked).await?;
        if let Some(run) = &applied.run {
            let finished = engine.wait_run(run).await?;
            if finished.status != RunStatus::Ok {
                let why = format!("applying `{BLUEPRINT}` did not finish well");
                return Err(Error::internal(finished.error.unwrap_or(why)));
            }
        }
        Ok(())
    }

    /// Whether what does what is due is at work for a project whose table
    /// of automations is `table`.
    async fn running(&self, engine: &Engine, table: Option<&Collection>) -> bool {
        let Some(owner) = table.and_then(|table| table.owner.as_deref()) else { return false };
        use runner::InstanceStatus::{Failed, Stopped};
        engine.process(owner).await.is_ok_and(|instance| !matches!(instance.status, Failed | Stopped))
    }
}

/// What is read of them.
impl Automations {
    /// The automations of `project`'s tables that `by` may read, or of the
    /// one table `of`: each as its row says, with what is wrong with it
    /// now, when it last acted and on what, and whether it was held back.
    /// Nothing of those on a table they may not read, nor how many.
    pub async fn list(
        &self,
        engine: &Engine,
        project: &str,
        of: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:read")?;
        let own = match self.studio.collections.find(project, plain::TABLE).await? {
            Some(own) if own.model.as_deref() == Some(plain::MODEL) && own.may_read(by).is_ok() => own,
            _ => return Ok(json!({ "automations": [], "running": false })),
        };
        let (place, now) = (project.to_string(), engine.journal().now_ms());
        let journal = self.studio.collections.journal_of(project);
        let last = journal.db().call(move |connection| acts::last(connection, &place, now)).await?;
        let mut tables: BTreeMap<String, Option<Collection>> = BTreeMap::new();
        let mut listed = Vec::new();
        for row in self.studio.collections.records(&own).await? {
            let name = row.data.get(plain::ON_TABLE).and_then(Value::as_str).unwrap_or_default().to_string();
            if of.is_some_and(|of| of != name) {
                continue;
            }
            if !tables.contains_key(&name) {
                tables.insert(name.clone(), self.table(project, &name, by).await.ok());
            }
            let Some(Some(table)) = tables.get(&name) else { continue };
            listed.push(self.shown(&row, table, &last, by).await?);
        }
        Ok(json!({ "automations": listed, "running": self.running(engine, Some(&own)).await }))
    }

    /// Every project's automations, as `by` may read them.
    pub async fn everywhere(&self, engine: &Engine, by: &Principal) -> Result<Value> {
        let mut all = Vec::new();
        for project in self.studio.projects.list().await? {
            let found = self.list(engine, &project.id, None, by).await?;
            for one in found["automations"].as_array().into_iter().flatten() {
                let mut one = one.clone();
                one["project_called"] = json!(project.name);
                all.push(one);
            }
        }
        Ok(json!({ "automations": all }))
    }

    async fn shown(
        &self,
        row: &Record,
        table: &Collection,
        last: &[acts::Act],
        by: &Principal,
    ) -> Result<Value> {
        let cell = |name: &str| row.data.get(name).cloned().unwrap_or(Value::Null);
        let mut said = json!({
            "id": row.id, "project": row.project, "title": cell("title"), "table": table.name,
            "table_called": called(table), "when": cell(plain::WHEN), "on": cell(plain::ON) == json!(true),
            "limit": cell(plain::LIMIT), "created": row.created,
        });
        let read = Automation::read(&row.id, &row.data, &row.created_by);
        match &read {
            Ok(one) => {
                said["if"] = json!(one.conditions);
                said["then"] = json!(one.steps);
                // The columns it names, for a page that has not read the table to say it.
                let names = |field: &&studio::collections::Field| {
                    one.conditions.iter().any(|condition| condition.field == field.name)
                        || one
                            .steps
                            .iter()
                            .any(|step| matches!(step, Step::Set { field: set, .. } if *set == field.name))
                };
                said["fields"] = json!(table.fields.iter().filter(names).collect::<Vec<_>>());
                said["by"] = json!(one.writers.first());
                said["by_called"] =
                    json!(self.named(one.writers.first().map(String::as_str).unwrap_or_default()).await);
                said["wrong"] = match self.makers(one).await? {
                    Ok(makers) => json!(self.wrong(one, table, &makers).await?),
                    Err(why) => json!(why),
                };
            }
            Err(why) => said["wrong"] = json!(why),
        }
        for act in last.iter().filter(|act| act.automation == row.id) {
            let which = if act.held > 0 { "held" } else { "last" };
            said[which] = json!({
                "at": act.ts, "record": act.record, "title": self.record_called(&act.record, by).await,
                "came": act.came, "count": act.held,
            });
        }
        Ok(said)
    }

    /// What an actor is called.
    pub(crate) async fn named(&self, actor: &str) -> String {
        match self.studio.identity.holder(actor).await {
            Ok(Some(who)) => who.name,
            _ => actor.to_string(),
        }
    }

    /// What a record is called where `by` may read it, and its id otherwise.
    async fn record_called(&self, id: &str, by: &Principal) -> String {
        match self.studio.collections.record(id).await {
            Ok((table, record)) if table.may_read_row(id, &record.data, by).is_ok() => {
                known_by(&table, &record)
            }
            _ => id.to_string(),
        }
    }

    /// What the automation `fields` say would do for a row of its table,
    /// the newest where `record` names none: whether it matches, what
    /// would be said, and the newest rows to choose among. Nothing is done.
    /// A row `by` does not open is none of them (`Collection::opens_row`),
    /// and what a card waits on of a board they may not read is not said
    /// (`Collections::withheld`).
    pub async fn tried(
        &self,
        project: &str,
        fields: &Map<String, Value>,
        record: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let automation = self.checked(project, fields, by).await?;
        let table = self.table(project, &automation.table, by).await?;
        let mut newest = self.newest(&table, by).await?;
        self.studio.collections.withheld(&table, &mut newest, by).await?;
        let row = match record.filter(|id| !id.is_empty()) {
            Some(id) => newest.iter().find(|row| row.id == id).cloned().ok_or_else(|| {
                Error::not_found(format!("`{id}` is none of the newest rows of `{}`", table.name))
            })?,
            None => match newest.first() {
                Some(row) => row.clone(),
                None => return Ok(json!({ "row": null, "rows": [], "matches": false, "says": [] })),
            },
        };
        let me = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
        let now = self.studio.collections.journal_of(project).now_ms();
        let reader = windowed::window::filter::Reader::new(now, None, &me);
        let mut says = Vec::new();
        for step in &automation.steps {
            let words = self.filled(step.says().unwrap_or_default(), &table, &row, by).await;
            says.push(json!({ "do": step, "says": words }));
        }
        let rows: Vec<Value> =
            newest.iter().map(|row| json!({ "id": row.id, "title": known_by(&table, row) })).collect();
        Ok(json!({
            "row": { "id": row.id, "title": known_by(&table, &row) }, "rows": rows,
            "matches": automation.meets(&table, &row, &reader), "says": says,
        }))
    }

    /// The newest rows of a table that `by` opens, the newest first. One
    /// whose rows are each held to their place is read a window at a time
    /// until there are enough, so that newer ones they do not open neither
    /// show nor count, and the older ones are not read for nothing.
    async fn newest(&self, table: &Collection, by: &Principal) -> Result<Vec<Record>> {
        let window = if table.held_by_place(by) { WINDOW } else { OFFERED };
        let journal = self.studio.collections.journal_of(&table.project);
        let mut newest: Vec<Record> = Vec::new();
        let mut before = None;
        loop {
            let (project, name) = (table.project.clone(), table.name.clone());
            let read = journal
                .db()
                .call(move |connection| windowed::newest(connection, &project, &name, before, window))
                .await?;
            let last = read.len() < window;
            before = read.last().map(|row| row.number);
            newest.extend(read.into_iter().filter(|row| table.opens_row(&row.data, by)));
            if last || newest.len() >= OFFERED {
                newest.truncate(OFFERED);
                return Ok(newest);
            }
        }
    }

    /// Of those `to` names who have an inbox, the ones who open the place
    /// `row` of `table` is held to: nobody is told of a row they do not
    /// open. Whether they may read the table was asked before (`may`).
    pub(crate) async fn opening(
        &self,
        table: &Collection,
        row: &Record,
        to: &[String],
        by: &Principal,
    ) -> Result<Vec<String>> {
        let mut opening = Vec::new();
        for one in self.studio.channels.whom(by, to).await?.told {
            let holder = self.studio.identity.holder(&one).await?;
            if holder.is_some_and(|who| table.opens_row(&row.data, &who)) {
                opening.push(one);
            }
        }
        Ok(opening)
    }

    /// `says` with each field of `row` it names between braces put in
    /// words, as `by` may read what they name.
    pub(crate) async fn filled(
        &self,
        says: &str,
        table: &Collection,
        row: &Record,
        by: &Principal,
    ) -> String {
        let mut said: BTreeMap<String, String> = BTreeMap::new();
        let data = typed::held::stamped(table, row);
        for word in plain::words(says) {
            let Some(name) = plain::named(table, word) else { continue };
            let field = table.field(&name);
            let kind = field
                .map(|field| field.kind.as_str())
                .unwrap_or_else(|| kernel::stamped::of(&name).map_or("text", |stamp| stamp.kind));
            // What is kept for itself is said nowhere.
            let value = match field.is_some_and(|field| field.quiet) {
                true => Value::Null,
                false => data.get(&name).cloned().unwrap_or(Value::Null),
            };
            said.insert(word.to_string(), self.worded(kind, &value, by).await);
        }
        plain::filled(says, |word| said.get(word).cloned())
    }

    /// One value as a person reads it: nothing for no value. A record is
    /// called by its name where it is kept private from nobody and `by` may
    /// read it, and by its id otherwise.
    async fn worded(&self, kind: &str, value: &Value, by: &Principal) -> String {
        let of = match value {
            Value::Null => return String::new(),
            Value::Array(all) => all.clone(),
            one => vec![one.clone()],
        };
        let mut words = Vec::new();
        for one in &of {
            words.push(match (kind, one.as_str()) {
                ("actor", Some(actor)) => self.named(actor).await,
                ("record" | "records", Some(id)) => match self.studio.collections.record(id).await {
                    Ok((table, record))
                        if table.reads.is_none() && table.may_read_row(id, &record.data, by).is_ok() =>
                    {
                        known_by(&table, &record)
                    }
                    _ => id.to_string(),
                },
                ("time", _) => one.as_i64().map(kernel::clock::rfc3339).unwrap_or_default(),
                (kind, _) => kernel::became::word(kind, one, None),
            });
        }
        words.join(", ")
    }
}
