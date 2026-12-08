//! What somebody chose of the columns of a declared table, worked out
//! of the table's plain values with no database: what a column is headed
//! by, the fields a declaration comes to beside the columns somebody
//! added, what a declared choice offers once somebody put it in order or
//! added to it, what a choice offers as it is kept, and what a view keeps
//! of a column that is gone. The studio keeps the rows and asks this of
//! them (`studio::added`, which says what each choice is).

use kernel::added as plain;
use kernel::{Error, Result};

use crate::Collection;
use crate::fields::Field;

/// What a column is headed by: what somebody called it, else its name as it reads.
pub fn heading(field: &Field) -> String {
    field.label_chosen.clone().unwrap_or_else(|| plain::reads(&field.name))
}

/// The relations shown on a row of `table` (card 851): of each table of
/// `tables`, a project's, each column that names rows of `table` and is
/// turned on to show there (`shown_on`), in the order the tables and their
/// columns are in.
pub fn shown_on<'a>(tables: &'a [Collection], table: &str) -> Vec<(&'a Collection, &'a Field)> {
    let shown = |field: &&Field| field.shown_on && field.points_at() == Some(table);
    tables.iter().flat_map(|one| one.fields.iter().filter(shown).map(move |field| (one, field))).collect()
}

/// The fields a table is declared with, beside what somebody added to
/// the table there already is: what is declared is nobody's addition,
/// and each added column whose name the declaration does not take
/// stands after the declared ones.
pub fn beside(declared: Vec<Field>, existing: Option<&Collection>) -> Vec<Field> {
    let mut fields: Vec<Field> = declared.into_iter().filter(|field| !field.added).collect();
    let kept: Vec<&Field> =
        existing.iter().flat_map(|table| table.fields.iter().filter(|field| field.added)).collect();
    let stand = {
        let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
        let added: Vec<&str> = kept.iter().map(|field| field.name.as_str()).collect();
        plain::standing(&names, &added).into_iter().map(str::to_string).collect::<Vec<_>>()
    };
    fields.extend(kept.into_iter().filter(|field| stand.contains(&field.name)).cloned());
    // What a declared choice offers is held to what its records choose
    // before it is written: with what somebody added to it, which a
    // declaration does not take away. It is worked out again in the
    // write (`studio::added::carry`), from the row as it is then.
    for field in fields.iter_mut().filter(|field| !field.added && field.of_chosen.is_empty()) {
        let was = existing.and_then(|table| table.field(&field.name));
        given_back(field, was);
        field.of_chosen.clear();
    }
    fields
}

/// What a declared choice offers that its declaration says: all it
/// offers, less what somebody added to it.
fn declared_of(field: &Field) -> Vec<String> {
    let theirs = field.of_added.as_deref().unwrap_or_default();
    field.of.iter().filter(|option| !theirs.contains(option)).cloned().collect()
}

/// What somebody added to a declared choice once it is arranged as
/// `chosen` over `was`, the field as its table keeps it: not known
/// where it was not known (put in order before it was kept).
pub fn added_to(was: &Field, chosen: &[String]) -> Option<Vec<String>> {
    match (was.of_chosen.is_empty(), &was.of_added) {
        (true, _) => Some(plain::added(chosen, &was.of, &[])),
        (false, Some(theirs)) => Some(plain::added(chosen, &declared_of(was), theirs)),
        (false, None) => None,
    }
}

/// A declared field given back what somebody chose of it (its icon,
/// label, colours, descriptions, whether its words name a file, what moving a blocked
/// card does) and of what it offers,
/// from `was`, the field as its table keeps it. Where the declaration
/// says an order itself (a board's columns arranged, which the board
/// declares), that stands and is held to what it offers. Otherwise what
/// was chosen is kept in its order, with what somebody added to it
/// standing beside the declaration's own (`of`, less what [`beside`]
/// has given it back already), and what they added is kept with it, so
/// that the next declaration tells the two apart.
pub fn given_back(field: &mut Field, was: Option<&Field>) {
    // How somebody chose it be drawn and called is theirs, whatever the declaration says.
    field.icon_chosen = was.and_then(|was| was.icon_chosen.clone());
    field.label_chosen = was.and_then(|was| was.label_chosen.clone());
    field.shown_on = was.is_some_and(|was| was.shown_on) && field.points_at().is_some();
    field.shown_chart = was.and_then(|was| was.shown_chart.clone()).filter(|_| field.points_at().is_some());
    field.file_chosen = was.and_then(|was| was.file_chosen);
    field.blocked_start = was.and_then(|was| was.blocked_start.clone()).filter(|_| field.depends);
    field.freed = was.and_then(|was| was.freed.clone()).filter(|_| field.depends);
    field.colours_chosen = was.map(|was| was.colours_chosen.clone()).unwrap_or_default();
    crate::described::given_back(field, was);
    if field.kind != "choice" {
        field.of_chosen.clear();
        field.of_added = None;
        return;
    }
    if !field.of_chosen.is_empty() {
        field.of = plain::ordered(&field.of, &field.of_chosen);
        field.of_chosen.retain(|option| field.of.contains(option));
        if let Some(theirs) = &mut field.of_added {
            theirs.retain(|option| field.of.contains(option));
        }
        return;
    }
    let declared = declared_of(field);
    match was.filter(|was| was.kind == "choice" && !was.of_chosen.is_empty()) {
        Some(was) => {
            field.of = plain::offered(&declared, was.of_added.as_deref(), &was.of_chosen);
            field.of_chosen =
                was.of_chosen.iter().filter(|option| field.of.contains(option)).cloned().collect();
            let theirs = was.of_added.as_deref().unwrap_or_default();
            field.of_added = Some(plain::added(&field.of_chosen, &declared, theirs));
        }
        None => (field.of, field.of_added) = (declared, None),
    }
}

/// What a choice offers, as it is kept: each a lowercase word joined by
/// dashes, once, in the order given.
pub fn options(field: &str, written: &[String]) -> Result<Vec<String>> {
    let mut of: Vec<String> = Vec::new();
    for option in written.iter().map(|option| kernel::text::slug(option)).filter(|option| !option.is_empty())
    {
        if !of.contains(&option) {
            of.push(option);
        }
    }
    if of.is_empty() {
        return Err(Error::invalid(format!(
            "`{field}` is a choice and needs what can be chosen: at least one thing, each a word or a few"
        )));
    }
    if of.len() > plain::MOST {
        return Err(Error::invalid(format!(
            "a choice offers {} things at most, and `{field}` was given {}",
            plain::MOST,
            of.len()
        )));
    }
    Ok(of)
}

/// What is said where a table has no field called `field`.
pub fn no_field(table: &Collection, field: &str) -> Error {
    Error::not_found(format!("`{}` in `{}` has no field called `{field}`", table.name, table.project))
}

/// What is said where the column is no longer as it was when the change was asked.
pub fn moved_on(table: &Collection) -> Error {
    Error::conflict(format!(
        "the columns of `{}` were changed by somebody else as this was asked: look at them as they are now, and ask again",
        table.name
    ))
}

/// Refuses a label that another column of the table is already headed by.
pub fn alike(table: &Collection, label: &str, but: Option<&str>) -> Result<()> {
    let other = table.fields.iter().filter(|field| Some(field.name.as_str()) != but);
    match other.into_iter().find(|field| heading(field).eq_ignore_ascii_case(label)) {
        None => Ok(()),
        Some(field) => Err(Error::conflict(format!(
            "`{}` has a column called {} already (`{}`); call this one something else",
            table.name,
            heading(field),
            field.name
        ))),
    }
}

/// A column somebody adds.
#[derive(Clone, Debug, Default)]
pub struct New {
    /// What it is called. Its name is made from this, once.
    pub label: String,
    /// One of `kernel::added::KINDS`.
    pub kind: String,
    /// For a choice, what can be chosen; for a record or records, the table they are of.
    pub of: Vec<String>,
    /// The column it is a copy of, by name: the same kind and options,
    /// whatever `kind` and `of` say, and none of what its rows hold.
    pub like: Option<String>,
    /// Where it stands in a view, said in the same write.
    pub place: Option<Place>,
    /// Of a button, what a press does (`typed::button::read`).
    pub button: Option<serde_json::Value>,
}

/// Where an added column stands in one view of its table.
#[derive(Clone, Debug, Default)]
pub struct Place {
    pub view: String,
    /// How that view is laid out, for a table that has no view yet: the
    /// one it is shown by until somebody saves one is then kept as this.
    pub kind: String,
    /// The view's columns as they stand for whoever asked, by name.
    pub order: Vec<String>,
    /// The column it stands before; after the last, where none is said.
    pub before: Option<String>,
}

/// A change to a column there is.
#[derive(Clone, Debug)]
pub enum Change {
    /// What it is called, or with nothing its name again.
    Label(Option<String>),
    /// What kind of thing it holds, with what that kind needs said (`of`).
    Kind { kind: String, of: Vec<String> },
    /// What a choice offers, in order: the same things in another order,
    /// or other things.
    Options(Vec<String>),
    /// One thing a choice offers, called something else; rows that chose
    /// it say the new word.
    Renamed { from: String, to: String },
    /// Whether its words name a file of this machine (`file_chosen`), or
    /// with nothing what its declaration says again: of a text, any column.
    File(Option<bool>),
    /// What moving a card it says is blocked to where cards are begun does
    /// (`blocked_start`, `typed::depends::Start`): of a table's dependency.
    BlockedStart(String),
    /// What becomes of a card in Backlog once the last card it waits on is
    /// done (`freed`, `typed::depends::Freed`), chosen by whoever says it:
    /// of a table's dependency.
    Freed(String),
    /// What a press of a button somebody added does (`typed::button::read`).
    Button(serde_json::Value),
    /// Whether the rows a relation names show the rows that name them
    /// (`shown_on`, card 851): of a `record` or `records` column, any one.
    ShownOn(bool),
    /// The chart the rows that name a row are drawn as there, rather than
    /// listed (`shown_chart`, card 886), of the table's own columns, or
    /// nothing to list them; a chart said shows them too.
    ShownChart(serde_json::Value),
    /// The colour each option of a choice is drawn in (`typed::hues::read`).
    Colours(serde_json::Value),
    /// What the column and each option of a choice say of themselves
    /// beside their words (`typed::described::read`).
    Described(serde_json::Value),
    /// Where it stands among the table's columns (`crate::placed`, card 1138).
    Placed(crate::placed::Placed),
}

/// The field called `field`, where somebody added it: what is declared
/// is changed where the table is declared.
pub fn theirs<'a>(table: &'a Collection, field: &str, what: &str) -> Result<&'a Field> {
    let one = table.field(field).ok_or_else(|| no_field(table, field))?;
    if one.added {
        return Ok(one);
    }
    let whose = match &table.model {
        Some(model)
            if crate::models::of(&table.name, Some(model))
                .ok()
                .flatten()
                .is_some_and(|model| model.has(field)) =>
        {
            format!("a `{model}` has it, and this program reads it")
        }
        _ => "what declared the table reads it".to_string(),
    };
    Err(Error::conflict(format!(
        "`{field}` of `{}` is declared with the table: {whose}. {what} is said where the table is declared, and here \
         only of a column somebody added",
        table.name
    )))
}
