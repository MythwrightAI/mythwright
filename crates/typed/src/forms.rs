//! A form: a view of a table, laid out as `form`, that others fill in
//! (card 926, `docs/design/forms.md`; decisions 0001 and 0002). What it asks
//! is fields of its table, each a question; sending it adds one row to the
//! table, as whoever sends it. Who may send it (`senders`), which form it is
//! (`id`) and who let them (`granted_by`) are the daemon's alone: never read
//! from what a person or a declaration says of a view, carried over from the
//! view that was there as its owner is (`whose::put`), and left out of what
//! a table type writes of its views (`written::views`).
//!
//! What a form may be is checked as it is saved and again at every send
//! ([`Form::check`]), since a table's fields change after: here, of the
//! form and its table alone, and never as part of what a view must be
//! (`View::check`), so a form a field taken away breaks is kept, and refused
//! where it is sent, not deleted with its senders.

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};

use crate::views::{View, Visibility};
use crate::{BOARD, Collection, Store};

/// What a view is laid out as to be a form.
pub const FORM: &str = "form";

/// The kinds of field a form may ask: what a person fills in, and nothing that names other rows or people.
pub const ASKABLE: &[&str] = &["text", "choice", "list", "number", "flag", "date"];

/// A form: what it asks, and what the daemon keeps of who may send it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Form {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lead: String,
    #[serde(default)]
    pub questions: Vec<Question>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub thanks: String,
    /// How often it may be sent: off where nothing is said (C9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    /// Which form it is, made by the daemon as it is first shared (C2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Who may send it besides whoever may change the table: `members`, `user:<id>`, `group:<id>` (S2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub senders: Vec<String>,
    /// Who last said who may send it, as an actor: the grant lapses with them (S6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<String>,
}

/// One question: the field it fills, what it asks, a line of help, and whether it must be answered.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub field: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ask: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub help: String,
    #[serde(default)]
    pub required: bool,
}

/// How often a form may be sent: `count` times over `per` (`hour`, `day`, `week`, `ever`), by each person or by
/// everybody together.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
    pub count: u32,
    pub per: String,
    #[serde(default)]
    pub each: bool,
}

/// The spans a limit counts over.
pub const SPANS: &[&str] = &["hour", "day", "week", "ever"];

impl Limit {
    /// How far back the limit counts, in milliseconds: rolling, so no time zone is read (the last 24 hours, not the
    /// calendar's day). `Some(None)` for `ever`; nothing for a span that is none of [`SPANS`].
    pub fn span_ms(&self) -> Option<Option<i64>> {
        const HOUR: i64 = 3_600_000;
        match self.per.as_str() {
            "hour" => Some(Some(HOUR)),
            "day" => Some(Some(24 * HOUR)),
            "week" => Some(Some(7 * 24 * HOUR)),
            "ever" => Some(None),
            _ => None,
        }
    }
}

impl Form {
    /// A form as a page sends it with its view; nothing where none is said. Which form it is and who may send it are
    /// never read from it: they are the daemon's ([`Form::carry`]).
    pub fn read(view: &str, said: Option<&serde_json::Value>) -> Result<Option<Form>> {
        let Some(said) = said.filter(|said| !said.is_null()) else { return Ok(None) };
        let mut form: Form = serde_json::from_value(said.clone()).map_err(|err| {
            Error::invalid(format!(
                "the view `{view}` says `form`, which is its title, lead, questions (each a `field`, what it `ask`s, \
                 `help` and whether it is `required`), thanks and limit: {err}"
            ))
        })?;
        form.carry(None);
        Ok(Some(form))
    }

    /// Whether this form may be sent into `table` as it is now (C1, C3 to C6, C9), or why not. Said to whoever saves
    /// it; at a send, any refusal is the one sentence a sender is told (`forms::not_here`).
    pub fn check(&self, table: &Collection) -> Result<()> {
        let refused = |why: String| Err(Error::invalid(format!("a form of `{}` {why}", table.name)));
        // C1: a table written by hand into this factory's own database, which nothing steers or guards as a whole.
        if table.store != Store::Local {
            return refused("is not made: its rows are not kept in this factory's own database".into());
        }
        if table.name == BOARD || table.model.is_some() {
            return refused(
                "is not made: its rows are this program's own, written as the program says and not by whoever sends"
                    .into(),
            );
        }
        if !table.shown.written_by_hand() || table.takes.is_some() || table.steers.is_some() {
            return refused(
                "is not made: its rows are written by what keeps it, or writing them takes more than writing a row"
                    .into(),
            );
        }
        // C3: no field of the table is guarded, since every field of a row sent is asked of whoever sends.
        if let Some(field) = table.fields.iter().find(|field| {
            !field.takes.is_empty()
                || !field.takes_of.is_empty()
                || field.takes_each
                || field.takes_named.is_some()
                || field.stands
                || field.eases.is_some()
        }) {
            return refused(format!(
                "is not made: writing its field `{}` takes more than writing a row, and a form's sender holds only that",
                field.name
            ));
        }
        // C6 and C5: each question a field of the table, once, of a kind a person fills in.
        let mut asked: Vec<&str> = Vec::new();
        for question in &self.questions {
            let Some(field) = table.fields.iter().find(|field| field.name == question.field) else {
                return refused(format!("asks `{}`, which is no field of the table", question.field));
            };
            if asked.contains(&question.field.as_str()) {
                return refused(format!("asks `{}` twice", question.field));
            }
            asked.push(&question.field);
            if !ASKABLE.contains(&field.kind.as_str()) || field.writer_of.is_some() || field.quiet {
                return refused(format!(
                    "asks `{}`, which a person does not fill in (a form asks fields of kind {}, written by hand)",
                    field.name,
                    ASKABLE.join(", ")
                ));
            }
        }
        if asked.is_empty() {
            return refused("asks nothing: give it a question, a field of the table each".into());
        }
        // C4: every field the table needs is asked, and asked as needed.
        for field in table.fields.iter().filter(|field| field.required) {
            let question = self.questions.iter().find(|question| question.field == field.name);
            if !question.is_some_and(|question| question.required) {
                return refused(format!(
                    "does not ask `{}` as needed, and the table needs it: ask it, marked as needed",
                    field.name
                ));
            }
        }
        // C9: a limit is so many times over one of the spans, counted at every send (F4).
        if let Some(limit) = &self.limit
            && (limit.count == 0 || limit.span_ms().is_none())
        {
            return refused(format!(
                "says a limit of {} a {}: a limit is how many times over one of {}",
                limit.count,
                limit.per,
                SPANS.join(", ")
            ));
        }
        Ok(())
    }

    /// The question that fills `field`, where the form asks it.
    pub fn asks(&self, field: &str) -> Option<&Question> {
        self.questions.iter().find(|question| question.field == field)
    }

    /// What is the daemon's own of the form that was there (`was`), carried over to this one as it is saved; none of
    /// what was sent as this one says it is ever kept.
    pub fn carry(&mut self, was: Option<&Form>) {
        (self.id, self.senders, self.granted_by) = match was {
            Some(was) => (was.id.clone(), was.senders.clone(), was.granted_by.clone()),
            None => (None, Vec::new(), None),
        };
    }
}

/// Checks the form of the view called `name` among `table`'s views as it is saved, and makes its id as it is first
/// shared (C2): unique among the forms of the table and of its project (`elsewhere` says which ids those have),
/// made and never chosen, so it can clash with no other view's and a page may name the form by it alone.
pub fn settled(
    table: &mut Collection,
    name: &str,
    now: i64,
    elsewhere: &dyn Fn(&str) -> bool,
) -> Result<View> {
    let Some(at) = table.views.iter().position(|view| view.name == name) else {
        return Err(Error::not_found(format!("`{}` has no view called `{name}`", table.name)));
    };
    let view = table.views[at].clone();
    if view.kind != FORM {
        return Ok(view);
    }
    let Some(form) = &view.form else {
        return Err(Error::invalid(format!(
            "the view `{name}` is a form and says nothing of what it asks: give it `form` with its questions"
        )));
    };
    form.check(table)?;
    if view.visibility == Visibility::Shared && form.id.is_none() {
        let taken = |id: &str| {
            elsewhere(id)
                || table
                    .views
                    .iter()
                    .any(|one| one.form.as_ref().and_then(|form| form.id.as_deref()) == Some(id))
        };
        let mut id = kernel::id::new("form", now);
        while taken(&id) {
            id = kernel::id::new("form", now);
        }
        if let Some(form) = table.views[at].form.as_mut() {
            form.id = Some(id);
        }
    }
    Ok(table.views[at].clone())
}

/// The form a table shares as `id`: the view laid out as a form, everybody's, whose form is that.
pub fn shared<'a>(table: &'a Collection, id: &str) -> Option<(&'a View, &'a Form)> {
    table.views.iter().find_map(|view| {
        let form = view.form.as_ref().filter(|form| form.id.as_deref() == Some(id))?;
        (view.kind == FORM && view.visibility == Visibility::Shared).then_some((view, form))
    })
}
