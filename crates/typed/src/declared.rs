//! What a behaviour says a collection is, and what changing one takes.
//!
//! A collection's records are changed by whoever may change records
//! (`records:write`; a board's cards, `board:write`). Some tables are more
//! than what they hold: a fleet's `agents` and `stages` are read by a
//! behaviour that brings agents up, tells them what they are for and says
//! how much each may do, with the authority of whoever applied it. Whoever
//! could change a row of those could do all of that. So a collection may
//! say what changing its records takes besides (`takes`), and it is held to
//! wherever a record of it is added, changed, spoken on or taken away, and
//! wherever it is declared again. And one whose records say what is done
//! with what another's give (a fleet's `stages`, of its `agents`) may say
//! that it steers that one (`steers`): a record of it is then written by
//! whoever could write those.

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value};

use crate::fields::Field;
use crate::{BOARD, Collection, Store, View};
use kernel::worded::Rule;

impl Collection {
    /// Refuses unless `by` holds what changing a record of this takes.
    pub fn may_change(&self, by: &Principal) -> Result<()> {
        by.require(if self.name == BOARD { "board:write" } else { "records:write" })?;
        // What may not be read is not changed blind either.
        self.open_to(by)?;
        match &self.takes {
            Some(scope) => by.require(scope),
            None => Ok(()),
        }
    }

    /// Refuses unless `by` may arrange its records, reordering them and moving one under another, without changing
    /// what any says (card 905, B1b): `records:arrange`, which `records:write` stands in for here and nowhere else, as
    /// `board:write` does where a view is saved; then what changing one takes beside that.
    pub fn may_arrange(&self, by: &Principal) -> Result<()> {
        if !by.can("records:write") {
            by.require("records:arrange")?;
        }
        self.open_to(by)?;
        match &self.takes {
            Some(scope) => by.require(scope),
            None => Ok(()),
        }
    }

    /// Refuses unless `by` holds what reading a record of this takes.
    pub fn may_read(&self, by: &Principal) -> Result<()> {
        by.require(if self.name == BOARD { "board:read" } else { "records:read" })?;
        self.open_to(by)
    }

    /// What a page's row is held to beside its view (decision 0012, D5): of the pages at the factory's own place, only those
    /// of a project, or of a workspace, whoever reads opens. A row says one or the other and nothing of the other, so each
    /// column holds one of what is opened, or nothing.
    pub fn placed(
        &self,
        columns: &[windowed::window::Column],
        reader: &Principal,
    ) -> Result<Vec<windowed::window::Held>> {
        let kernel::Opens::Only { projects, workspaces } = &reader.opens else { return Ok(Vec::new()) };
        if !self.held_by_place(reader) {
            return Ok(Vec::new());
        }
        // An ask of an agent is held to the agent's project too (card 1245): nothing there is an agent of none.
        let agent =
            (self.name == kernel::place::AGENT_REQUESTS).then_some((kernel::place::AGENT_PROJECT, projects));
        [("project", projects), ("workspace", workspaces)]
            .into_iter()
            .chain(agent)
            .map(|(name, opened)| {
                let column = columns.iter().find(|column| column.name == name).cloned().ok_or_else(|| {
                    Error::internal(format!(
                        "`{}` has no `{name}`, by which a row is held to its place",
                        self.name
                    ))
                })?;
                let test = windowed::window::filter::Test::Any {
                    any: opened.iter().cloned().collect(),
                    nothing: true,
                };
                Ok(windowed::window::Held::one(column, test))
            })
            .collect()
    }

    /// Whether this table's rows are each held to their place for `by`: the pages', and the asks of agents (card 1245),
    /// to whoever opens less than everything (decision 0012, D5).
    pub fn held_by_place(&self, by: &Principal) -> bool {
        let held = [kernel::topics::TOPICS, kernel::place::AGENT_REQUESTS].contains(&self.name.as_str());
        self.project == kernel::place::FACTORY && held && !by.opens.every()
    }

    /// Of `records` of this, the ids `by` does not open by where each is.
    pub fn unopened(
        &self,
        records: Vec<windowed::Record>,
        by: &Principal,
    ) -> std::collections::BTreeSet<String> {
        let shut = |one: &windowed::Record| !by.opens.row_opened(&self.project, &self.name, &one.data);
        records.into_iter().filter(shut).map(|one| one.id).collect()
    }

    /// Refuses unless `by` may read the row `id` of this, which holds `data`: as any of its rows, and a page by its
    /// place (decision 0012, D5), one not opened answered as a row that is not there.
    pub fn may_read_row(&self, id: &str, data: &Map<String, Value>, by: &Principal) -> Result<()> {
        self.may_read(by)?;
        if !by.opens.row_opened(&self.project, &self.name, data) {
            return Err(Error::not_found(format!("there is no record `{id}`")));
        }
        Ok(())
    }

    /// Whether `by` opens the row of this that holds `data`: what [`Collection::may_read_row`] asks of where it is and of
    /// what this is kept private under, without the scope reading takes, for whoever may change a row and not read it.
    pub fn opens_row(&self, data: &Map<String, Value>, by: &Principal) -> bool {
        self.open_to(by).is_ok() && by.opens.row_opened(&self.project, &self.name, data)
    }

    /// Refuses where it is kept private and `by` does not hold what it is
    /// kept under.
    /// What reading a record of this takes, every scope of it.
    pub fn reading(&self) -> Vec<String> {
        let read = if self.name == BOARD { "board:read" } else { "records:read" };
        std::iter::once(read.to_string()).chain(self.reads.clone()).collect()
    }

    pub fn open_to(&self, by: &Principal) -> Result<()> {
        // A table of a project not opened is not there for whoever asks (decision 0012, D2): said as one that is not.
        if !by.opens(&self.project) {
            return Err(Error::not_found(format!(
                "the project `{}` has no collection called `{}`",
                self.project, self.name
            )));
        }
        match self.reads.as_deref().filter(|scope| !by.can(scope)) {
            Some(scope) => Err(Error::denied(format!(
                "`{}` in `{}` is kept private: its records take `{scope}`, which {} does not hold",
                self.name, self.project, by.name
            ))),
            None => Ok(()),
        }
    }
}

/// Refuses a scope that no credential can hold: a table or a field that
/// took one could be changed by nobody.
pub fn held_by_somebody(scope: &str) -> Result<()> {
    let area = |scope: &str| scope.split(':').next().unwrap_or(scope).to_string();
    if kernel::principal::SCOPES.iter().any(|(one, _)| area(one) == area(scope)) {
        return Ok(());
    }
    let all: Vec<&str> = kernel::principal::SCOPES.iter().map(|(one, _)| *one).collect();
    Err(Error::invalid(format!(
        "`{scope}` is not something a credential can hold, so nobody could change the records; there are: {}",
        all.join(", ")
    )))
}

/// What a behaviour says a collection is.
#[derive(Clone, Debug)]
pub struct Spec {
    pub fields: Vec<Field>,
    pub views: Vec<View>,
    /// Which events are the history of its records (`history::rules`).
    pub history: Vec<Rule>,
    pub store: Store,
    /// For a store service: its address. One declared again without it
    /// stays where it was.
    pub at: Option<String>,
    /// The model it says it is (`model`, as a behaviour writes it).
    pub model: Option<String>,
    /// The scope changing its records takes beside what changing any
    /// record does (`takes`, as a behaviour writes it).
    pub takes: Option<String>,
    /// The scope reading its records takes beside what reading any record
    /// does (`reads`, as a behaviour writes it).
    pub reads: Option<String>,
    /// The collection whose records its own steer (`steers`, as a
    /// behaviour writes it).
    pub steers: Option<String>,
    /// For a library: where its documents' own fields are kept
    /// (`fields_kept`, as a behaviour writes it).
    pub fields_kept: crate::FieldsKept,
    /// How it is shown: the table it sits beside, and its columns in
    /// groups (`beside`, `about` and `groups`, as a behaviour writes them).
    pub shown: crate::shown::Shown,
    /// The behaviour whose step declares it, where one does: what it
    /// does to the records as it is declared is said to be done through
    /// that (`studio::reworded`).
    pub through: Option<String>,
    /// Whether it is only to be made anew (`anew`, as a behaviour writes
    /// it): a table the project has that something else declared is not
    /// declared over.
    pub anew: bool,
    /// The type it is declared of, and at which version: set by
    /// [`Spec::typed`] alone, which nothing a behaviour writes reaches, so
    /// no blueprint stamps a table with a type.
    of_type: Option<(String, i64)>,
}

impl Spec {
    /// A table of `fields` and `views`, kept in `store`, saying nothing else.
    pub fn of(fields: Vec<Field>, views: Vec<View>, store: Store) -> Spec {
        Spec {
            fields,
            views,
            history: Vec::new(),
            store,
            at: None,
            model: None,
            takes: None,
            reads: None,
            steers: None,
            fields_kept: Default::default(),
            shown: Default::default(),
            through: None,
            anew: false,
            of_type: None,
        }
    }

    /// The same, declared of the type `name` at `version`: what the door
    /// that uses a person's type says, and nothing else.
    pub fn typed(mut self, name: &str, version: i64) -> Spec {
        self.of_type = Some((name.to_string(), version));
        self
    }

    /// The type it is declared of, and at which version, where it is.
    pub fn of_type(&self) -> Option<(&str, i64)> {
        self.of_type.as_ref().map(|(name, version)| (name.as_str(), *version))
    }

    /// The same, made only where the project has no table of its name
    /// that something else declared: `anew`, as a behaviour writes it.
    pub fn anew(mut self, anew: bool) -> Spec {
        self.anew = anew;
        self
    }

    /// The same, its fields in the order `order` names them: `order`, as
    /// a behaviour writes it, a list of its fields' names. Read as a map,
    /// `fields` keeps no order of its own and comes by name: what the
    /// list names stands first, as it names it, and the rest by name
    /// after. A blueprint in JavaScript says it without writing it
    /// (`modules`, which says the order its `fields` are written in).
    /// Nothing said leaves them by name, as a table was before.
    pub fn ordered(mut self, order: &Value) -> Result<Spec> {
        let names = match order {
            Value::Null => return Ok(self),
            Value::Array(names) => names,
            _ => {
                return Err(Error::invalid(
                    "`order` is the list of its fields' names in the order they stand in, as in `order: [title, rating, notes]`",
                ));
            }
        };
        let mut first = Vec::with_capacity(names.len());
        for name in names {
            let Some(name) = name.as_str() else {
                return Err(Error::invalid(format!("`order` says {name}, which is not the name of a field")));
            };
            let Some(at) = self.fields.iter().position(|field| field.name == name) else {
                let said = first.iter().any(|field: &Field| field.name == name);
                return Err(Error::invalid(match said {
                    true => format!("`order` names `{name}` twice: each field stands in one place"),
                    false => format!("`order` names `{name}`, which is none of the fields it declares"),
                }));
            };
            first.push(self.fields.remove(at));
        }
        first.append(&mut self.fields);
        self.fields = first;
        Ok(self)
    }

    /// The same, declared by a step of the behaviour `behaviour`.
    pub fn declared_by(mut self, behaviour: &str) -> Spec {
        self.through = Some(behaviour.to_string()).filter(|behaviour| !behaviour.is_empty());
        self
    }

    /// The same, kept by the store service at this address: `at`, as a
    /// behaviour writes it. Nothing written is no address.
    pub fn kept_at(mut self, at: Option<&str>) -> Spec {
        self.at = at.map(str::trim).filter(|at| !at.is_empty()).map(str::to_string);
        self
    }

    /// The same, said to be a model's: `model`, as a behaviour writes it.
    /// Nothing written says nothing.
    pub fn modelled(mut self, model: Option<&str>) -> Spec {
        self.model = model.map(str::trim).filter(|model| !model.is_empty()).map(str::to_string);
        self
    }

    /// The same, with what changing its records takes: `takes`, as a
    /// behaviour writes it, which is a scope there is. A fleet's tables
    /// say `agents:write`: whoever changes a row changes the agents.
    pub fn taking(mut self, takes: Option<&str>) -> Result<Spec> {
        self.takes = takes.map(str::trim).filter(|scope| !scope.is_empty()).map(str::to_string);
        match &self.takes {
            Some(scope) => held_by_somebody(scope).map(|()| self),
            None => Ok(self),
        }
    }

    /// The same, said to steer the records of another collection of its
    /// project: `steers`, as a behaviour writes it, which is that
    /// collection's name. What those records do, and for whom, then goes
    /// by what a record of this one says, so one of this is added or
    /// changed by whoever could write each of those as it stands
    /// (`Collections::steered`). A fleet's `stages` say `agents`: a stage
    /// gives the fleet's agents their work.
    pub fn steering(mut self, steers: Option<&str>) -> Spec {
        self.steers = steers.map(kernel::text::slug).filter(|name| !name.is_empty());
        self
    }

    /// The same, kept private: `reads`, as a behaviour writes it, the
    /// scope its records take to be read, and with that to be changed,
    /// spoken on or heard of. A person's notes say `private:notes`, and
    /// whoever is to read them is given that.
    pub fn read_by(mut self, reads: Option<&str>) -> Result<Spec> {
        self.reads = reads.map(str::trim).filter(|scope| !scope.is_empty()).map(str::to_string);
        match &self.reads {
            Some(scope) => held_by_somebody(scope).map(|()| self),
            None => Ok(self),
        }
    }

    /// The same, with where a library keeps its documents' own fields:
    /// `fields_kept`, as a behaviour writes it, `file` (in a block of
    /// settings at the head of each, which is what saying nothing means)
    /// or `beside` (in the factory's own data, and nothing written into
    /// a file for them). Said of a library alone.
    pub fn keeping_fields(mut self, said: Option<&str>) -> Result<Spec> {
        let Some(said) = said.map(str::trim).filter(|said| !said.is_empty()) else { return Ok(self) };
        self.fields_kept = crate::FieldsKept::parse(said).ok_or_else(|| {
            Error::invalid(format!(
                "`fields_kept: {said}` is not where a library keeps its documents' fields; there are `file` (a block of settings at the head of each file, the usual) and `beside` (the factory's own data, with nothing written into the files)"
            ))
        })?;
        if !self.fields_kept.in_file() && self.store != Store::Documents {
            return Err(Error::invalid(
                "`fields_kept` is said of a library (`store: documents`), whose records are files someone else may read: any other table keeps its fields where it keeps its records",
            ));
        }
        Ok(self)
    }

    /// The same, with what its behaviour says is the history of its
    /// records: `history`, as a behaviour writes it.
    pub fn with_history(mut self, written: &Value) -> Result<Spec> {
        self.history = kernel::worded::rules(written)?;
        Ok(self)
    }

    /// Reads `fields` and `views` as a behaviour writes them: each a map
    /// from a name to what it is.
    pub fn read(fields: &Value, views: &Value, store: Option<&str>) -> Result<Spec> {
        let store = match store {
            None => Store::Local,
            Some(named) => Store::parse(named).ok_or_else(|| {
                Error::invalid(format!(
                    "`{named}` is not somewhere a collection can be kept; there are `local` (this installation's database), `files` (files in the project), `service` (a store service, at the address given as `at`), `documents` (the Markdown files of a folder of the project, as they are) and `mockups` (the folders of a folder of the project that each hold a page)"
                ))
            })?,
        };
        let named = |value: &Value, what: &str| -> Result<Vec<(String, Map<String, Value>)>> {
            let map = value.as_object().ok_or_else(|| {
                Error::invalid(format!("`{what}` must be a map from each one's name to what it is"))
            })?;
            Ok(map
                .iter()
                .map(|(name, about)| (name.clone(), about.as_object().cloned().unwrap_or_default()))
                .collect())
        };
        let read = crate::fields::read(named(fields, "fields")?)?;
        let mut looked = Vec::new();
        for (name, about) in if views.is_null() { Vec::new() } else { named(views, "views")? } {
            let kind = about.get("kind").and_then(Value::as_str).unwrap_or("table").to_string();
            // A form lets people in to write a table, which only somebody who may change it says (`forms`).
            if kind == crate::forms::FORM {
                return Err(Error::invalid(format!(
                    "the view `{name}` is a form, which is made by somebody who may change the table and is never declared"
                )));
            }
            let by = about.get("by").and_then(Value::as_str).map(str::to_string);
            let hides = match about.get("hides") {
                None | Some(Value::Null) => None,
                Some(Value::Array(names)) => Some(names.iter().map(kernel::text::display).collect()),
                Some(_) => {
                    return Err(Error::invalid(format!(
                        "the view `{name}` says `hides`, which is a list of the fields it leaves out, as in `hides: [notes]`"
                    )));
                }
            };
            let said = |key: &str| about.get(key).and_then(Value::as_str).map(str::to_string);
            let only = View::held_to(&name, about.get("only"))?;
            let (group, done, shown) =
                (said("group"), said("done"), kernel::columns::Columns::read(&name, &about)?);
            let stamps = View::stamps_read(&name, about.get("stamps"))?;
            let view_name = name.clone();
            let view = View {
                name,
                kind,
                by,
                saved: false,
                hides,
                group,
                done,
                only,
                filter: View::filter_read(&view_name, about.get("filter"))?,
                sorts: View::sorts_read(&view_name, about.get("sorts"))?,
                shown,
                lanes: None,
                sort: None,
                stamps,
                pages: View::pages_read(&view_name, about.get("pages"))?,
                chart: crate::charted::Chart::read(&view_name, about.get("chart"))?,
                colours: crate::coloured::Colouring::read(&view_name, about.get("colours"))?,
                ..View::default()
            };
            // Whether it goes by a field there is, is asked when the
            // collection is declared: by then the fields a model gives it
            // are among them, and a field that is not what its model
            // says has been said to be that, and not a view's trouble.
            view.laid_out()?;
            looked.push(view);
        }
        Ok(Spec::of(read, looked, store))
    }
}

/// What answers whether a record is the row the agent named is brought
/// up by: handed the agent and the record's id. Which agents a row
/// brings up is not the studio's to know, so whoever keeps the agents
/// says it.
pub type OwnRow = std::sync::Arc<
    dyn Fn(String, String) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send>> + Send + Sync,
>;

/// A table as `collection.ensure` is asked to declare it, by `behaviour`.
pub fn declared(args: &kernel::Fields, behaviour: &str) -> Result<Spec> {
    let fields = args.get("fields").cloned().unwrap_or(Value::Null);
    let views = args.get("views").cloned().unwrap_or(Value::Null);
    Ok(Spec::read(&fields, &views, text(args, "store").as_deref())?
        .ordered(args.get("order").unwrap_or(&Value::Null))?
        .kept_at(text(args, "at").as_deref())
        .modelled(text(args, "model").as_deref())
        .taking(text(args, "takes").as_deref())?
        .read_by(text(args, "reads").as_deref())?
        .steering(text(args, "steers").as_deref())
        .keeping_fields(text(args, "fields_kept").as_deref())?
        .sitting(text(args, "beside").as_deref(), text(args, "about").as_deref())?
        .grouped(args.get("groups").unwrap_or(&Value::Null))?
        .by_hand(args.get("by_hand").unwrap_or(&Value::Null))?
        .titled(text(args, "title").as_deref())?
        .described(text(args, "description").as_deref())?
        .with_history(args.get("history").unwrap_or(&Value::Null))?
        .anew(args.get("anew").and_then(Value::as_bool).unwrap_or(false))
        .declared_by(behaviour))
}

fn text(args: &kernel::Fields, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string).filter(|text| !text.is_empty())
}
