//! Resource types people make (card 865, G4; design §7): a table with a shape, kept by name in the factory's small
//! durable state (`studio::typedrule::KEPT`), used in a project through one door ([`crate::used`]), and mirrored
//! as `types/<name>.toml` in the application project where the factory has one ([`crate::typefile`]).
//!
//! A type holds what `collection.ensure` takes of a table (its fields, views and buttons, and what changing and
//! reading its records take), what it is called and says, a version, and optionally a blueprint pinned as
//! `name@version`. Its permissions come with it (card 907, K1): a private table saved as a type is used private, and
//! the door's one check, `Collections::ensure`, makes whoever uses or updates it hold every scope it names or drops.
//! What its records steer it keeps only with a blueprint, the one thing that reads both tables. A change of meaning is a new version: a
//! changed type that keeps its version is refused. It may not take a name the factory itself uses for a table or a
//! thing ([`RESERVED`]).

use std::sync::LazyLock;

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// A resource type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Type {
    pub name: String,
    pub version: i64,
    /// What it is for, in a sentence.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub says: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The blueprint that keeps a table of it, as `name@version`, applied under `type.<name>` in each group it is
    /// used in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<String>,
    /// The scope changing its table's records takes, beside what changing any record does, as a collection's
    /// `takes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takes: Option<String>,
    /// The scope reading them takes: what its table is kept private under, as a collection's `reads`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<String>,
    /// The table of the same group its records steer, as a collection's `steers`: only with a blueprint, the one
    /// thing that reads both ([`Type::checked`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steers: Option<String>,
    /// Its fields, each by its name, as `collection.ensure` takes them.
    pub fields: Map<String, Value>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub views: Map<String, Value>,
    /// Its buttons (`typed::button`), which are fields of the kind `button`, declared with the rest.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub actions: Map<String, Value>,
    /// The order its fields and buttons stand in, by name, as a collection's `order`: a map keeps none, so a type
    /// that says none has them by name. Save as type says the table's where it is other than by name (card 1057).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
}

/// The words of the things that ship (design §2), which no type takes.
pub const SHIPPED: &[&str] =
    &["page", "table", "record", "channel", "repository", "library", "agent", "process", "project", "type"];

/// What the shipped scripts (`behaviours::SCRIPTS`) declare under names of their own, by script; a script that
/// declares only the name it is given (`std/table`, `std/fill`, `std/council`, `std/connect`) is in
/// [`SCRIPTS_GIVEN`]. The suite holds both to the scripts.
pub const SCRIPTED: &[(&str, &[&str])] = &[
    ("std/ab", &["contests", "entries"]),
    ("std/automations", &["automations"]),
    ("std/chain", &["chain"]),
    ("std/design", &["designs"]),
    ("std/docs", &["docs"]),
    ("std/fills", &["fills"]),
    ("std/flags", &["flags"]),
    ("std/handbacks", &["handbacks"]),
    ("std/mockups", &["mockups"]),
    ("std/pipeline", &["triggers"]),
    ("std/requests", &["requests", "responses"]),
    ("std/told", &["tells"]),
    ("std/topics", &["categories", "topics"]),
];

/// The shipped scripts that declare only a table named by whoever applies them.
pub const SCRIPTS_GIVEN: &[&str] = &["std/table", "std/fill", "std/council", "std/guided", "std/simulate"];

/// Each table the program declares itself, outside a behaviour (`Collections::ensure` called from Rust with a name
/// of its own). The suite reads every call and holds it to this list.
pub const DECLARED_IN_RUST: &[&str] = &[
    kernel::fenced::TABLE,
    kernel::topics::visual::TABLE,
    typed::runs_kept::TABLE,
    typed::run_mode::TABLE,
    topics::designs::PINS,
    typed::BOARD,
    behaviours::board::KINDS,
    behaviours::board::RELEASES,
    requested::TABLE,
];

/// Every name a type may not take: the shipped things' words, the outline's keys, each table a shipped behaviour
/// declares, each model's home, and each table the program declares itself. A type of such a name, used in a group,
/// would be read as what the program means by it.
pub static RESERVED: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut all: Vec<String> =
        SHIPPED.iter().chain(kernel::outline::KEYS).map(|one| one.to_string()).collect();
    all.extend(behaviours::tables::declared().into_iter().map(|one| one.name.to_string()));
    all.extend(SCRIPTED.iter().flat_map(|(_, tables)| tables.iter().map(|one| one.to_string())));
    all.extend(typed::models::MODELS.iter().filter_map(|model| model.home).map(str::to_string));
    all.extend(DECLARED_IN_RUST.iter().map(|one| one.to_string()));
    all.sort();
    all.dedup();
    all
});

/// The key the process that keeps a type's table is applied under in a group: a `.` is in no slug, so no key this
/// program makes for a table, a type or a setup row meets it.
pub fn key_of(name: &str) -> String {
    format!("type.{name}")
}

/// What a table owned by a type has for its owner.
pub fn owner_of(name: &str) -> String {
    format!("{}{name}", studio::typedrule::OWNED)
}

impl Type {
    /// Reads a type as the API and the kept state hold it.
    pub fn read(value: &Value) -> Result<Type> {
        serde_json::from_value(value.clone())
            .map_err(|err| Error::invalid(format!("that is not a type: {err}")))
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// The blueprint it names, as its name and version.
    pub fn pinned(&self) -> Option<(&str, &str)> {
        self.blueprint.as_deref().and_then(|pinned| pinned.rsplit_once('@'))
    }

    /// Its fields and buttons as one declaration: what its table is declared with.
    pub fn declared_fields(&self) -> Result<Map<String, Value>> {
        let mut fields = self.fields.clone();
        for (name, about) in &self.actions {
            if fields.contains_key(name) {
                return Err(Error::invalid(format!(
                    "`{name}` is both a field and an action of the type `{}`: an action is a button, a field of its \
                     own, and is called something else",
                    self.name
                )));
            }
            let mut about = about.as_object().cloned().unwrap_or_default();
            about.insert("type".into(), json!(typed::button::KIND));
            fields.insert(name.clone(), Value::Object(about));
        }
        Ok(fields)
    }

    /// The table it declares, as `collection.ensure` would be asked: of its fields and views, with what changing,
    /// reading and steering its records take, keeping the history every table people write keeps, written by hand,
    /// and only made anew. It names no type: the door alone does ([`studio::collections::Spec::typed`]).
    pub fn spec(&self, fields: Map<String, Value>) -> Result<studio::collections::Spec> {
        let args = json!({
            "fields": fields, "views": self.views, "history": typed::through::history(),
            "by_hand": true, "anew": true,
            "takes": self.takes, "reads": self.reads, "steers": self.steers,
            "order": (!self.order.is_empty()).then_some(&self.order),
        });
        let args: kernel::Fields = args.as_object().cloned().unwrap_or_default();
        studio::declared(&args, "")
    }

    /// Says what is wrong with it, if anything, as a table of it would be refused being declared.
    pub fn checked(&self) -> Result<()> {
        let name = &self.name;
        if name.is_empty() || kernel::text::slug(name) != *name {
            return Err(Error::invalid(format!(
                "`{name}` cannot name a type: a type's name is lowercase words joined by dashes, as its table's is, \
                 as in `experiment` or `field-trial`"
            )));
        }
        if RESERVED.iter().any(|one| one == name) {
            return Err(Error::invalid(format!(
                "`{name}` is a name the factory itself uses for a table or a thing, and no type takes it: call the \
                 type something else"
            )));
        }
        if self.version < 1 {
            return Err(Error::invalid(format!(
                "the type `{name}` says version {}, and a type's versions are counted from 1",
                self.version
            )));
        }
        if let Some(pinned) = &self.blueprint {
            let fits = self.pinned().is_some_and(|(blueprint, version)| {
                !blueprint.is_empty() && !version.is_empty() && !version.contains(char::is_whitespace)
            });
            if !fits {
                return Err(Error::invalid(format!(
                    "the type `{name}` says `blueprint = \"{pinned}\"`, and a type's blueprint is pinned as \
                     `name@version`, as in `std/notes@1`: a new version of it is a new version of the type"
                )));
            }
        }
        // What a table steers means something only to the blueprint that reads both tables: a type with none says
        // none, and a file that says one is refused as written rather than trimmed.
        if let (Some(steers), None) = (&self.steers, &self.blueprint) {
            return Err(Error::invalid(format!(
                "`steers` says `{steers}` in the type `{name}`, which has no blueprint: what a table's records steer \
                 means something only to a blueprint that reads both tables, so a type with no blueprint says no \
                 `steers`"
            )));
        }
        if let Some(icon) = &self.icon {
            typed::icons::name(icon).map_err(|err| {
                Error::invalid(format!("the type `{name}` says `icon`, and {}", err.message))
            })?;
        }
        let spec = self.spec(self.declared_fields()?)?;
        typed::depends::check(name, &spec.fields)?;
        spec.shown.fits(name, &spec.fields, spec.store)?;
        for view in &spec.views {
            view.check(&spec.fields)?;
            view.shows(&spec.fields)?;
            view.leaves_out_fields(&spec.fields)?;
        }
        Ok(())
    }

    /// A type of `table` as it is declared now, called `name`, at `version`: its fields (buttons as actions), the
    /// views everybody sees, and what changing, reading and steering its records take, as Save as type writes it.
    /// What it steers is kept here, and dropped by Save as type where the type is to have no blueprint.
    pub fn of_table(name: &str, version: i64, says: &str, table: &typed::Collection) -> Type {
        let (buttons, fields): (Vec<_>, Vec<_>) =
            table.fields.iter().cloned().partition(|field| field.kind == typed::button::KIND);
        // The order the table's columns stand in, said where it is other than by name.
        let mut order: Vec<String> = table.fields.iter().map(|field| field.name.clone()).collect();
        if order.is_sorted() {
            order.clear();
        }
        let mut actions = typed::written::fields(&buttons);
        for about in actions.values_mut() {
            if let Some(about) = about.as_object_mut() {
                about.remove("type");
            }
        }
        Type {
            name: name.to_string(),
            version,
            says: says.to_string(),
            icon: None,
            blueprint: None,
            takes: table.takes.clone(),
            reads: table.reads.clone(),
            steers: table.steers.clone(),
            fields: typed::written::fields(&fields),
            views: typed::written::views(&table.views),
            actions,
            order,
        }
    }
}
