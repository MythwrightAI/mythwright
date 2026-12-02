//! A view: one way of looking at a collection.
//!
//! How its records are laid out, what that goes by, and which of its
//! fields it leaves out. A behaviour declares some with the collection
//! (`collection.ensure`), and whoever looks at it saves the rest beside
//! them; either is kept with the collection.

use std::collections::BTreeMap;

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fields::Field;
use crate::{LAYOUTS, STAMPS};

/// The kinds of field a view's records can be gathered by, and held to:
/// one that names something, alone or among several. A record that
/// holds several things (a `list`, `records`) is in the band of each.
const NAMES: &[&str] = &["record", "records", "choice", "actor", "text", "list"];
/// Those kinds, as a sentence ends with them.
const NAMING: &str = "a `record`, `records`, `choice`, `actor`, `text` or `list`";
/// The kinds of field a view's records can be held to: those, and a day
/// (a card's `due`), held to the days a record is to say one of.
const HELD: &[&str] = &["record", "records", "choice", "actor", "text", "list", "date"];
/// Those kinds, as a sentence ends with them.
const HOLDING: &str = "a `record`, `records`, `choice`, `actor`, `text`, `list` or `date`";

/// A way of looking at a collection.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub name: String,
    /// One of `LAYOUTS`.
    pub kind: String,
    /// For a board: the choice field whose values are its columns. For a
    /// calendar: the date its records are put on the days of, a field or
    /// one of `STAMPS`; when it was made, where none is said. For an
    /// order: the field in which a record says which others come before
    /// it, by their ids. For a study: the text that answers what a record
    /// asks; `answer` where none is said.
    #[serde(default)]
    pub by: Option<String>,
    /// The field its records are gathered by, each thing it names a band
    /// of its own (`group`): for a board, an order, a table and a list,
    /// where said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// For an order: the choice field whose last value says a record is
    /// done, and holds up nothing that comes after it (`done`). The first
    /// choice the collection has, where none is said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<String>,
    /// What it is held to (`only`): for each field named, the things a
    /// record has to hold one of to be shown, or the values it has to
    /// say one of. A view that says nothing shows every record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<BTreeMap<String, Vec<String>>>,
    /// Somebody looking at the collection saved it, and it is theirs to
    /// change and take away. One that is not was declared by the behaviour,
    /// and is the behaviour's.
    #[serde(default)]
    pub saved: bool,
    /// The fields it leaves out, by name, where it says which (`hides`).
    /// One that says nothing leaves out what the collection's fields say
    /// is left out to begin with (`hidden`), if it is the behaviour's, and
    /// nothing if somebody saved it: a view saved before a view could say
    /// this showed every field, and goes on showing them. A name that is
    /// no field of the collection leaves nothing out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hides: Option<Vec<String>>,
    /// What it says of its columns: their order, which it is frozen up to, the figure at the foot of each.
    #[serde(flatten)]
    pub shown: kernel::columns::Columns,
    /// For a board: what each of its columns shows of its cards, by the
    /// column's name (`lanes`): the cards held to some, and their order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lanes: Option<BTreeMap<String, Lane>>,
    /// The order its records are shown in where nothing else orders them
    /// (`sort`, one of [`SORTS`]): for a board, every column whose own
    /// lane says no order of its own. Nothing said is as they were placed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Which of what every row has and nobody writes it shows
    /// (`kernel::stamped`: when a row was made and last edited, and by
    /// whom), by name: as columns of a table, as lines on a board's cards.
    /// One that says nothing was made before a view could say, shows none
    /// of them, and is offered them where it is laid out; one that says
    /// none was offered them and said no, and is not offered them again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamps: Option<Vec<String>>,
    /// Who sees it (`visibility`): everybody who may read the table, or
    /// whoever made it alone (`crate::whose`). A behaviour's is shared; one
    /// somebody makes is theirs alone until they share it.
    #[serde(default)]
    pub visibility: Visibility,
    /// Who made it, as an actor, where somebody did: whose a private one is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// Who sees a view of a table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    /// Everybody who may read the table: every view from before a view
    /// could be anything else, and every view a behaviour declares.
    #[default]
    Shared,
    /// Its owner alone: not the factory's other people, nor any agent.
    Private,
}

/// What one column of a board shows of its cards: those holding one of
/// what `only` says in each field it names and whose title or body has
/// `text` in it, in the order `sort` says. Nothing said is every card, as
/// placed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lane {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// One of [`SORTS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}

/// The orders a column of a board may show its cards in, the first the
/// usual: as they were placed, the newest first, the highest priority
/// first, the soonest wanted first.
pub const SORTS: &[&str] = &["placed", "newest", "priority", "due"];

impl View {
    /// A view as a page or a command sends it, under `name`.
    pub fn sent(body: &Value, name: &str) -> Result<View> {
        let text = |key: &str| body.get(key).and_then(Value::as_str);
        Ok(View {
            name: name.to_string(),
            kind: text("kind").unwrap_or("table").to_string(),
            by: text("by").map(str::to_string),
            saved: true,
            // The fields it leaves out; said or not, a view somebody saves is kept with which.
            hides: body
                .get("hides")
                .and_then(Value::as_array)
                .map(|names| names.iter().filter_map(Value::as_str).map(str::to_string).collect()),
            group: text("group").filter(|field| !field.is_empty()).map(str::to_string),
            done: text("done").filter(|field| !field.is_empty()).map(str::to_string),
            only: View::held_to(name, body.get("only"))?,
            // The order of its columns, which it is frozen up to and the figures at their feet, as a behaviour says them.
            shown: match body.as_object() {
                Some(said) => kernel::columns::Columns::read(name, said)?,
                None => Default::default(),
            },
            lanes: View::lanes_of(name, body.get("lanes"))?,
            // The order its records are shown in where nothing else orders them; as placed is nothing said.
            sort: text("sort").filter(|sort| !sort.is_empty() && *sort != "placed").map(str::to_string),
            // What every row has that it shows: not said, it was never offered them; said empty, it said no.
            stamps: View::stamps_read(name, body.get("stamps"))?,
            // Whose it is and who sees it are the table's to say (`whose::put`), never what is sent.
            ..View::default()
        })
    }

    /// Says that this is one of the ways a collection is laid out.
    pub fn laid_out(&self) -> Result<()> {
        let (name, kind) = (&self.name, &self.kind);
        if !LAYOUTS.contains(&kind.as_str()) {
            return Err(Error::invalid(format!(
                "the view `{name}` is a `{kind}`, which is not a way a collection is laid out; there are: {}",
                LAYOUTS.join(", ")
            )));
        }
        Ok(())
    }

    /// Says that what a behaviour's view leaves out are fields of the
    /// collection. Asked of a view as it is declared, where a name that is
    /// no field is a slip of whoever wrote it; never of one somebody
    /// saved, which may outlast a field it left out.
    pub fn leaves_out_fields(&self, fields: &[Field]) -> Result<()> {
        let unknown =
            self.hides.iter().flatten().find(|name| !fields.iter().any(|field| &field.name == *name));
        match unknown {
            None => Ok(()),
            Some(unknown) => Err(Error::invalid(format!(
                "the view `{}` hides `{unknown}`, which is not a field of the collection; it has: {}",
                self.name,
                fields.iter().map(|field| field.name.as_str()).collect::<Vec<_>>().join(", ")
            ))),
        }
    }

    /// Says what is wrong with what it says of its columns (`kernel::columns`), asked as it is declared or
    /// saved and never of one that is kept, which may outlast a column.
    pub fn shows(&self, fields: &[Field]) -> Result<()> {
        let mut kinds: Vec<_> =
            fields.iter().map(|field| (field.name.as_str(), field.kind.as_str())).collect();
        kinds.extend(stamps_of(fields).map(|stamp| (stamp.name, stamp.kind)));
        self.shown.check(&self.name, &self.kind, &kinds)?;
        for named in self.stamps.iter().flatten() {
            if !stamps_of(fields).any(|stamp| stamp.name == named) {
                return Err(Error::invalid(format!(
                    "the view `{}` says it shows `{named}` of every row, which is none of what every row has: {}",
                    self.name,
                    stamps_of(fields).map(|stamp| stamp.name).collect::<Vec<_>>().join(", ")
                )));
            }
        }
        Ok(())
    }

    /// Which of what every row has and nobody writes it shows, as a
    /// behaviour writes it and a page sends it (`stamps: [created,
    /// edited]`): nothing where nothing is said, and a list said empty
    /// where it is.
    pub fn stamps_read(name: &str, said: Option<&Value>) -> Result<Option<Vec<String>>> {
        match said {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Array(names)) if names.iter().all(Value::is_string) => {
                let mut stamps: Vec<String> = Vec::new();
                for one in names.iter().filter_map(Value::as_str).map(str::trim) {
                    if !one.is_empty() && !stamps.iter().any(|kept| kept == one) {
                        stamps.push(one.to_string());
                    }
                }
                Ok(Some(stamps))
            }
            Some(_) => Err(Error::invalid(format!(
                "the view `{name}` says `stamps`, which is a list of what every row has that it shows, as in `stamps: [created, edited]`"
            ))),
        }
    }

    /// Says what is wrong with this view of a collection with these
    /// fields, if anything is.
    pub fn check(&self, fields: &[Field]) -> Result<()> {
        self.laid_out()?;
        let (name, kind) = (&self.name, &self.kind);
        let by = self.by.as_deref().and_then(|by| fields.iter().find(|field| field.name == by));
        if kind == "board" && !by.is_some_and(|field| field.kind == "choice") {
            return Err(Error::invalid(format!(
                "the view `{name}` is a board and needs `by`: the choice field whose values are its columns"
            )));
        }
        if kind == "calendar"
            && let Some(named) = self.by.as_deref()
            && !STAMPS.contains(&named)
            && !by.is_some_and(|field| field.kind == "date")
        {
            return Err(Error::invalid(format!(
                "the view `{name}` is a calendar by `{named}`, which is not a date of its records; it goes by a date field, or by `created` or `updated`"
            )));
        }
        if kind == "study"
            && let Some(named) = self.by.as_deref()
            && !by.is_some_and(|field| field.kind == "text" || field.kind == "document")
        {
            return Err(Error::invalid(format!(
                "the view `{name}` is a study answered by `{named}`, which is not a text of its records; it goes by a text or a document field, or by none to be answered by `answer`"
            )));
        }
        if kind == "order" && !by.is_some_and(|field| field.kind == "list" || field.kind == "records") {
            return Err(Error::invalid(format!(
                "the view `{name}` is an order and needs `by`: the field in which a record says which others come before it, a `list` of their ids or a `records` of its own collection"
            )));
        }
        let field = |named: &str| fields.iter().find(|field| field.name == named);
        if let Some(named) = self.done.as_deref()
            && !(kind == "order" && field(named).is_some_and(|field| field.kind == "choice"))
        {
            return Err(Error::invalid(format!(
                "the view `{name}` says `done: {named}`, which is for an order and names the choice field whose last value says a record is done"
            )));
        }
        if let Some(named) = self.group.as_deref()
            && !((kind == "board" || kind == "order" || kind == "table" || kind == "list")
                && field(named).is_some_and(|field| NAMES.contains(&field.kind.as_str())))
        {
            return Err(Error::invalid(format!(
                "the view `{name}` says `group: {named}`, which is for a board, an order, a table or a list and names the field its records are gathered by: {NAMING}"
            )));
        }
        if let Some(sort) = self.sort.as_deref().filter(|sort| !SORTS.contains(sort)) {
            return Err(Error::invalid(format!(
                "the view `{name}` sorts its records by `{sort}`, which is no order they are shown in; there are: {}",
                SORTS.join(", ")
            )));
        }
        for (column, lane) in self.lanes.iter().flatten() {
            if kind != "board" {
                return Err(Error::invalid(format!(
                    "the view `{name}` says what its column `{column}` shows (`lanes`), which only a board says"
                )));
            }
            if let Some(sort) = lane.sort.as_deref().filter(|sort| !SORTS.contains(sort)) {
                return Err(Error::invalid(format!(
                    "the view `{name}` sorts its column `{column}` by `{sort}`, which is no order a column is shown in; there are: {}",
                    SORTS.join(", ")
                )));
            }
            for (named, any) in lane.only.iter().flatten() {
                if !field(named).is_some_and(|field| NAMES.contains(&field.kind.as_str())) || any.is_empty() {
                    return Err(Error::invalid(format!(
                        "the view `{name}` holds its column `{column}` to what `{named}` says, which is not a field its records can be held to with something to hold: {NAMING}"
                    )));
                }
            }
        }
        for (named, any) in self.only.iter().flatten() {
            if let Some(stamp) = stamps_of(fields).find(|stamp| stamp.name == named) {
                let reaches = |one: &String| kernel::stamped::SINCE.iter().any(|(word, _)| word == one);
                if stamp.kind == "time" && !any.iter().all(reaches) {
                    let words: Vec<&str> = kernel::stamped::SINCE.iter().map(|(word, _)| *word).collect();
                    return Err(Error::invalid(format!(
                        "the view `{name}` says `only` by `{named}`, which is held to how far back it is, as one of: {}",
                        words.join(", ")
                    )));
                }
                if !any.is_empty() && !any.iter().any(|one| one.trim().is_empty()) {
                    continue;
                }
            }
            if !field(named).is_some_and(|field| HELD.contains(&field.kind.as_str())) {
                return Err(Error::invalid(format!(
                    "the view `{name}` says `only` by `{named}`, which is not a field its records can be held to: {HOLDING}"
                )));
            }
            if any.is_empty() || any.iter().any(|one| one.trim().is_empty()) {
                return Err(Error::invalid(format!(
                    "the view `{name}` says `only` by `{named}` and nothing a record is to hold there; say at least one thing, as in `only: {{ {named}: [urgent] }}`, or leave `{named}` out"
                )));
            }
        }
        Ok(())
    }

    /// What a view is held to, as a behaviour writes `only` and as a
    /// page sends it: a map from each field to the things a record is to
    /// hold one of there, a list or one alone. Nothing, where nothing is
    /// said or the map is empty.
    pub fn held_to(name: &str, said: Option<&Value>) -> Result<Option<BTreeMap<String, Vec<String>>>> {
        let wrong = || {
            Error::invalid(format!(
                "the view `{name}` says `only`, which is a map from a field to what a record is to hold there, as in `only: {{ labels: [urgent, soon] }}`"
            ))
        };
        let map = match said {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::Object(map)) => map,
            Some(_) => return Err(wrong()),
        };
        let mut only = BTreeMap::new();
        for (field, any) in map {
            let any: Vec<String> = match any {
                Value::Array(all) if all.iter().all(|one| !one.is_object() && !one.is_array()) => {
                    all.iter().map(kernel::text::display).collect()
                }
                Value::Array(_) | Value::Object(_) | Value::Null => return Err(wrong()),
                one => vec![kernel::text::display(one)],
            };
            only.insert(field.clone(), any);
        }
        Ok((!only.is_empty()).then_some(only))
    }

    /// What a board's view says each of its columns shows, as a page sends
    /// it (`lanes`): a map from a column to what it is held to and its
    /// order. Nothing, where nothing is said or the map is empty.
    pub fn lanes_of(name: &str, said: Option<&Value>) -> Result<Option<BTreeMap<String, Lane>>> {
        let lanes: BTreeMap<String, Lane> = match said {
            None | Some(Value::Null) => return Ok(None),
            Some(said) => serde_json::from_value(said.clone()).map_err(|_| {
                Error::invalid(format!(
                    "the view `{name}` says `lanes`, which is a map from a column to what it shows, as in `lanes: {{ ready: {{ only: {{ labels: [ui] }}, sort: newest }} }}`"
                ))
            })?,
        };
        Ok((!lanes.is_empty()).then_some(lanes))
    }

    /// This view as somebody's own: its name without the space round it,
    /// and what it leaves out said once each. A view of somebody's always
    /// says what it leaves out: one that said nothing would be read as one
    /// from before a view could, which shows every field.
    pub fn into_saved(self) -> View {
        let mut hides: Vec<String> = Vec::new();
        for name in self.hides.iter().flatten().map(|name| name.trim()).filter(|name| !name.is_empty()) {
            if !hides.iter().any(|kept| kept == name) {
                hides.push(name.to_string());
            }
        }
        View { name: self.name.trim().to_string(), saved: true, hides: Some(hides), ..self }
    }
}

/// What every row has and nobody writes that a table with these fields
/// has under its own name: all of it, but what a field is called.
pub fn stamps_of(fields: &[Field]) -> impl Iterator<Item = &'static kernel::stamped::Stamp> + '_ {
    kernel::stamped::STAMPED.iter().filter(|stamp| !fields.iter().any(|field| field.name == stamp.name))
}
