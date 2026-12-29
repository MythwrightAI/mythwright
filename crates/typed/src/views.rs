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

use crate::charted::Chart;
use crate::coloured::Colouring;
use crate::fields::Field;
use crate::{LAYOUTS, STAMPS};
pub use windowed::window::filter::{Clause, Condition, Group};
use windowed::window::grouped;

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

/// How many rows a view's page shows at most: what one window of rows is read as at most (`windowed::window::MOST`).
pub const PAGES_MOST: u32 = 200;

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
    /// Its filter (`filter`): the conditions a record is to meet to be
    /// shown, all of them, each a condition or a group of them joined by
    /// "and" or by "or" (`windowed::window::grouped`). What it was held to
    /// before a filter could say more (`only`) is read as conditions beside
    /// them ([`View::filtered_by`]); a view saved now says its filter here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<Vec<Clause>>,
    /// What its records are sorted by (`sorts`), one column after another:
    /// rows alike in the first by the second, and so on. Nothing said is
    /// as they were added, or for a board as its `sort` says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sorts: Option<Vec<Sorted>>,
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
    /// How many of its rows a page shows at a time (`pages`), as Notion's
    /// load limit: a table's rows and each column of a board read from the
    /// daemon a page at a time, with the way to the next and the one
    /// before. Nought is Off, said: read a window at a time as it is
    /// scrolled, never the whole table at once (a board's columns by Show
    /// more). Nothing said, a table is read as its reader's own setting
    /// says (`people::appearance`, `rows`) and a board as Off has it. At
    /// most [`PAGES_MOST`], what one reading answers. A program from
    /// before Off was said reads nought as nothing: as it is scrolled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
    /// What it draws laid out as a chart (`chart`): its kind, its axes, what
    /// colours its points (`crate::charted`). Kept however it is laid out,
    /// as a table's `by` is, so that a chart laid out as a table and back
    /// is the chart it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<Chart>,
    /// What colours its rows and cells (`colours`), in order: the first
    /// rule a row meets colours it, and of those that colour a cell, the
    /// first it meets colours that cell (`crate::coloured`). Kept however
    /// it is laid out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colours: Option<Vec<Colouring>>,
    /// Who sees it (`visibility`): everybody who may read the table, or
    /// whoever made it alone (`crate::whose`). A behaviour's is shared; one
    /// somebody makes is theirs alone until they share it.
    #[serde(default)]
    pub visibility: Visibility,
    /// Who made it, as an actor, where somebody did: whose a private one is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Laid out as a form: what it asks, and who may send it (`crate::forms`). Kept however it is laid out, as a
    /// chart is; sent only where it is laid out as one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<crate::forms::Form>,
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

/// One column a view's records are sorted by, and which way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sorted {
    pub field: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub down: bool,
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
    /// A view as a page or a command sends it, under `name`: one that says
    /// a name a view does not have is refused (`crate::sent`).
    pub fn sent(body: &Value, name: &str) -> Result<View> {
        crate::sent::known(name, body)?;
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
            filter: View::filter_read(name, body.get("filter"))?,
            sorts: View::sorts_read(name, body.get("sorts"))?,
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
            pages: View::pages_read(name, body.get("pages"))?,
            chart: Chart::read(name, body.get("chart"))?,
            colours: Colouring::read(name, body.get("colours"))?,
            form: crate::forms::Form::read(name, body.get("form"))?,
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
        if let Some(chart) = &self.chart {
            chart.fits(&format!("the view `{}`", self.name), fields, &kinds)?;
        }
        Colouring::fits(&self.name, self.colours.as_deref().unwrap_or_default(), &kinds)?;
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

    /// How many rows a page of it shows, as a behaviour writes it and a
    /// page sends it (`pages: 50`): nothing where nothing is said, and
    /// where it is a whole number from one to [`PAGES_MOST`], or nought,
    /// which is Off.
    pub fn pages_read(name: &str, said: Option<&Value>) -> Result<Option<u32>> {
        match said {
            None | Some(Value::Null) => Ok(None),
            Some(number) => match number.as_u64().and_then(|n| u32::try_from(n).ok()) {
                Some(n) if n <= PAGES_MOST => Ok(Some(n)),
                _ => Err(Error::invalid(format!(
                    "the view `{name}` says `pages`, which is how many rows a page of it shows: a whole number from 1 to {PAGES_MOST}, as in `pages: 50`, or 0 to have no pages and read it as it is scrolled; nothing said, each reader's own setting says"
                ))),
            },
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
        if let Some(filter) = &self.filter {
            grouped::shape(filter)
                .map_err(|why| Error::invalid(format!("the view `{name}` is filtered so that {why}")))?;
        }
        for condition in self.filter.iter().flat_map(|filter| grouped::leaves(filter)) {
            let Some(kind) = kind_of(fields, &condition.field) else {
                return Err(Error::invalid(format!(
                    "the view `{name}` is filtered by `{}`, which is no column of the collection",
                    condition.field
                )));
            };
            windowed::window::filter::check(condition, kind)
                .map_err(|why| Error::invalid(format!("the view `{name}` is filtered so that {why}")))?;
        }
        for sorted in self.sorts.iter().flatten() {
            if kind_of(fields, &sorted.field).is_none() {
                return Err(Error::invalid(format!(
                    "the view `{name}` is sorted by `{}`, which is no column of the collection",
                    sorted.field
                )));
            }
        }
        Ok(())
    }

    /// What it is filtered by: its filter, and what it was held to before
    /// a filter could say more, as conditions beside it. A condition of a
    /// column the collection no longer has holds nothing back.
    pub fn filtered_by(&self, fields: &[Field]) -> Vec<Clause> {
        let mut all = self.filter.clone().unwrap_or_default();
        if let Some(only) = &self.only {
            all.extend(
                windowed::window::filter::from_only(only, |name| kind_of(fields, name).map(str::to_string))
                    .into_iter()
                    .map(Clause::from),
            );
        }
        all
    }

    /// A filter as a page sends it (`filter: [{ field, is, value }]`, a
    /// group of conditions as `{ any: [...] }` or `{ all: [...] }`):
    /// nothing where nothing is said or the list is empty.
    pub fn filter_read(name: &str, said: Option<&Value>) -> Result<Option<Vec<Clause>>> {
        let filter: Vec<Clause> = match said {
            None | Some(Value::Null) => return Ok(None),
            Some(said) => serde_json::from_value(said.clone()).map_err(|_| {
                Error::invalid(format!(
                    "the view `{name}` says `filter`, which is a list of conditions, each a column, what it is to be and what it is given, as in `filter: [{{ field: due, is: on_or_before, value: today }}]`, or groups of them any one of which holds (`{{ any: [...] }}`) or all of them (`{{ all: [...] }}`)"
                ))
            })?,
        };
        Ok((!filter.is_empty()).then_some(filter))
    }

    /// What a view is sorted by as a page sends it (`sorts: [{ field, down }]`):
    /// nothing where nothing is said or the list is empty; a column once.
    pub fn sorts_read(name: &str, said: Option<&Value>) -> Result<Option<Vec<Sorted>>> {
        let sorts: Vec<Sorted> = match said {
            None | Some(Value::Null) => return Ok(None),
            Some(said) => serde_json::from_value(said.clone()).map_err(|_| {
                Error::invalid(format!(
                    "the view `{name}` says `sorts`, which is a list of columns each with which way, as in `sorts: [{{ field: due }}, {{ field: points, down: true }}]`"
                ))
            })?,
        };
        let mut once: Vec<Sorted> = Vec::new();
        for one in sorts {
            if !once.iter().any(|was| was.field == one.field) {
                once.push(one);
            }
        }
        Ok((!once.is_empty()).then_some(once))
    }

    /// Takes everything it says of the column `name` out of it, as laid
    /// out (hidden, in order, frozen to, a figure, a width, grouped or
    /// done by) and as filtered and sorted: the column is gone.
    pub fn forget_whole(&mut self, name: &str) {
        for names in self.hides.iter_mut().chain(self.shown.order.iter_mut()) {
            names.retain(|one| one != name);
        }
        if self.shown.freezes.as_deref() == Some(name) {
            self.shown.freezes = None;
        }
        if let Some(figures) = &mut self.shown.figures {
            figures.remove(name);
        }
        if let Some(widths) = &mut self.shown.widths {
            widths.remove(name);
        }
        self.shown.widths.take_if(|widths| widths.is_empty());
        if let Some(unheaded) = &mut self.shown.unheaded {
            unheaded.retain(|one| one != name);
        }
        self.shown.unheaded.take_if(|unheaded| unheaded.is_empty());
        self.forget_column(name);
        self.group.take_if(|group| group == name);
        self.done.take_if(|done| done == name);
        if let Some(chart) = &mut self.chart {
            chart.forget(name);
        }
        Colouring::forget(&mut self.colours, name);
    }

    /// Takes what it says of the column `name` out of what it is filtered
    /// and sorted by: the column is gone.
    pub fn forget_column(&mut self, name: &str) {
        if let Some(only) = &mut self.only {
            only.remove(name);
        }
        self.only.take_if(|only| only.is_empty());
        if let Some(filter) = &mut self.filter {
            grouped::retain(filter, &|condition: &Condition| condition.field != name);
        }
        self.filter.take_if(|filter| filter.is_empty());
        if let Some(sorts) = &mut self.sorts {
            sorts.retain(|sorted| sorted.field != name);
        }
        self.sorts.take_if(|sorts| sorts.is_empty());
    }

    /// Takes the options of `field` that are `gone` out of what it is held
    /// and filtered to, and what its colour rules go by; whether it said any.
    pub fn options_gone(&mut self, field: &str, gone: &[String]) -> bool {
        self.options_changed(field, |option| (!gone.contains(option)).then(|| option.clone()))
    }

    /// Says `to` wherever it held, filtered or coloured by `field` as `from`; whether it did.
    pub fn option_renamed(&mut self, field: &str, from: &str, to: &str) -> bool {
        self.options_changed(field, |option| {
            Some(if option == from { to.to_string() } else { option.clone() })
        })
    }

    /// Each option it holds, filters or colours `field` by, as `change`
    /// says it is now (nothing, where it is gone); whether anything changed.
    fn options_changed(&mut self, field: &str, change: impl Fn(&String) -> Option<String>) -> bool {
        let mut changed = false;
        let mut each = |all: &mut Vec<String>| {
            let now: Vec<String> = all.iter().filter_map(&change).collect();
            changed |= now != *all;
            *all = now;
        };
        if let Some(only) = &mut self.only {
            only.get_mut(field).into_iter().for_each(&mut each);
            only.retain(|_, held| !held.is_empty());
        }
        let mut things_of = |named: &str, value: &mut Option<Value>| {
            if named == field
                && let Some(Value::Array(things)) = value
            {
                let mut all: Vec<String> =
                    things.iter().filter_map(Value::as_str).map(str::to_string).collect();
                each(&mut all);
                *things = all.into_iter().map(Value::String).collect();
            }
        };
        if let Some(filter) = &mut self.filter {
            grouped::each_mut(filter, &mut |condition| things_of(&condition.field, &mut condition.value));
        }
        for rule in self.colours.iter_mut().flatten() {
            things_of(&rule.field, &mut rule.value);
        }
        changed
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

/// The kind of the column `name` of a table with these fields: a field's,
/// or of what every row has, a time or somebody.
fn kind_of<'a>(fields: &'a [Field], name: &str) -> Option<&'a str> {
    match fields.iter().find(|field| field.name == name) {
        Some(field) => Some(field.kind.as_str()),
        None => stamps_of(fields).find(|stamp| stamp.name == name).map(|stamp| stamp.kind),
    }
}

/// What every row has and nobody writes that a table with these fields
/// has under its own name: all of it, but what a field is called.
pub fn stamps_of(fields: &[Field]) -> impl Iterator<Item = &'static kernel::stamped::Stamp> + '_ {
    kernel::stamped::STAMPED.iter().filter(|stamp| !fields.iter().any(|field| field.name == stamp.name))
}

/// Every name of a field a view says, in what it says of it, called `to` where it said `from`: its grouping, its
/// board's and its done, its sorting, what it hides, its stamps, its filters' and sorts' fields, and the keys of
/// what it keeps by field.
pub fn renamed_in(value: &mut Value, from: &str, to: &str) {
    const NAMING: &[&str] = &["by", "group", "done", "sort", "field", "column"];
    const LISTING: &[&str] = &["hides", "stamps", "order", "columns"];
    const KEYED: &[&str] = &["only", "lanes", "widths"];
    match value {
        Value::Object(map) => {
            for (key, one) in map.iter_mut() {
                match one {
                    Value::String(said) if NAMING.contains(&key.as_str()) && said == from => {
                        *said = to.to_string()
                    }
                    Value::Array(list) if LISTING.contains(&key.as_str()) => {
                        for item in list.iter_mut() {
                            match item {
                                Value::String(said) if said == from => *said = to.to_string(),
                                other => renamed_in(other, from, to),
                            }
                        }
                    }
                    Value::Object(keyed) if KEYED.contains(&key.as_str()) && keyed.contains_key(from) => {
                        if let Some(moved) = keyed.remove(from) {
                            keyed.insert(to.to_string(), moved);
                        }
                    }
                    other => renamed_in(other, from, to),
                }
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|one| renamed_in(one, from, to)),
        _ => {}
    }
}
