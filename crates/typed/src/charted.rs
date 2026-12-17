//! What a view laid out as a chart draws (`chart`), as Notion's chart
//! views keep it with the view: the kind of chart, the column along the x
//! axis (where that is a day, the column of text that says the time of
//! day on it), the columns of numbers drawn up the y axis, the column
//! whose values colour its points, whether its rows are counted by the x
//! axis, a log scale, and the range each axis is held to where somebody
//! set one (card 879: `y_from: 75, y_to: 150`, so that it opens zoomed).
//! The client draws it (the classic client's `src/chartviews.ts`); the daemon keeps it, and
//! says what is wrong with it as it is saved.
//!
//! What it names is checked against the table's columns as it is
//! declared or saved (`fits`), never as it is kept: a column changed
//! since is the client's to draw round, and a table's views are not taken
//! away for what a chart of one says. A column taken away is taken out of
//! it (`forget`).

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fields::Field;

/// The kinds of chart there are: bars side by side, lines, points, bars stacked.
pub const KINDS: &[&str] = &["bars", "lines", "scatter", "stacked"];

/// How many columns a chart draws up its y axis at most, each its own colour.
pub const MOST_Y: usize = 8;

/// The kinds of column a chart's points can be coloured by: one that says one of a few things.
const COLOURS: &[&str] = &["choice", "text", "actor", "flag"];

/// What a view laid out as a chart draws.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    /// One of [`KINDS`]; the client's first guess where none is said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The column along the x axis: a field, or `created` or `edited`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<String>,
    /// Where the x axis is a date: the text column that says the time of
    /// day on it (`6:05 PM`, `18:05:12`), the two read as one time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// The columns drawn up the y axis: numbers, or text written as numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<Vec<String>>,
    /// The column whose values colour its points, a series and a line of
    /// its legend for each.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// Its rows counted by the value of the x axis, a bar for each value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub count: bool,
    /// Its y axis by powers of ten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub log: bool,
    /// Where its y axis starts, held there whatever its rows say: a number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_from: Option<Value>,
    /// Where its y axis ends, held there: a number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_to: Option<Value>,
    /// Where its x axis starts, held there: a number, or where the x axis
    /// is a time, a day written `2026-11-22` with the time of day after it
    /// or not (`2026-11-22T09:00`), read on the clock the axis is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_from: Option<Value>,
    /// Where its x axis ends, held there: as `x_from`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_to: Option<Value>,
    /// The order of a chart of bars along words (card 1060): `axis`, as the x axis has its places, or `value`, the
    /// highest first; nothing is `axis`. A chart is not sorted as a view is: what a view's sort says stays with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
}

/// The orders a chart of bars along words is drawn in.
pub const ORDERS: &[&str] = &["axis", "value"];

/// An end of an axis's range as it is said: a number, or a day with the time of day or not.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    Number(f64),
    Time,
}

/// An end of a range as it is said, or nothing where it is not one: a number, or a day (`2026-11-22`), with the time of
/// day after a `T` or a space (`2026-11-22T09:00`, `2026-11-22 09:00:30`).
fn end_of(said: &Value) -> Option<End> {
    if let Some(number) = said.as_f64() {
        return number.is_finite().then_some(End::Number(number));
    }
    let text = said.as_str()?.trim();
    let digits =
        |part: &str, many: usize| part.len() == many && part.bytes().all(|byte| byte.is_ascii_digit());
    let (day, clock) = match text.split_once(['T', ' ']) {
        Some((day, clock)) => (day, Some(clock)),
        None => (text, None),
    };
    let mut parts = day.split('-');
    let dated = matches!((parts.next(), parts.next(), parts.next(), parts.next()), (Some(y), Some(m), Some(d), None) if digits(y, 4) && digits(m, 2) && digits(d, 2));
    // `09:30` or `09:30:15`: two figures, and a colon before each two after.
    let timed = clock.is_none_or(|clock| {
        let bytes = clock.as_bytes();
        (bytes.len() == 5 || bytes.len() == 8)
            && bytes
                .iter()
                .enumerate()
                .all(|(at, byte)| if at % 3 == 2 { *byte == b':' } else { byte.is_ascii_digit() })
    });
    (dated && timed).then_some(End::Time)
}

impl Chart {
    /// A chart as a behaviour writes it and a page sends it (`chart: { kind:
    /// scatter, x: date, time: began, y: [seconds], colour: kind }`): nothing
    /// where nothing is said.
    pub fn read(view: &str, said: Option<&Value>) -> Result<Option<Chart>> {
        match said {
            None | Some(Value::Null) => Ok(None),
            Some(said) => {
                let chart: Chart = serde_json::from_value(said.clone()).map_err(|_| {
                    Error::invalid(format!(
                        "the view `{view}` says `chart`, which is what it draws as a chart: any of `kind` ({}), `x` (a column), `time` (where `x` is a date, the text column of the time of day), `y` (a list of columns of numbers), `colour` (a column), `count` and `log` (true or false), `y_from`, `y_to`, `x_from` and `x_to` (where an axis is held), and `order` (`axis` or `value`, of bars along words), as in `chart: {{ kind: scatter, x: date, time: began, y: [seconds], colour: kind, y_from: 75, y_to: 150 }}`",
                        KINDS.join(", ")
                    ))
                })?;
                Ok(Some(chart.tidied()))
            }
        }
    }

    /// The small chart a relation's column is shown as on the rows it names
    /// (`shown_chart`, card 886), as a page sends it: nothing where it
    /// says nothing (`null`), and the rows listed again.
    pub fn shown(field: &str, said: &Value) -> Result<Option<Chart>> {
        if said.is_null() {
            return Ok(None);
        }
        let chart: Chart = serde_json::from_value(said.clone()).map_err(|_| {
            Error::invalid(format!(
                "`shown_chart` of `{field}` is the chart the rows that name a row are drawn as there: any of `kind` ({}), `x` (a column), `y` (a list of columns of numbers), `colour`, `log`, and `y_from`, `y_to`, `x_from` and `x_to`, as in `{{ \"kind\": \"lines\", \"x\": \"at\", \"y\": [\"cpu\", \"memory\"] }}`, or null to list them",
                KINDS.join(", ")
            ))
        })?;
        Ok(Some(chart.tidied()))
    }

    /// The chart with nothing said where it says an empty word, and each column of `y` once.
    fn tidied(self) -> Chart {
        let word =
            |said: Option<String>| said.map(|one| one.trim().to_string()).filter(|one| !one.is_empty());
        let mut y: Vec<String> = Vec::new();
        for one in self.y.iter().flatten().map(|one| one.trim()).filter(|one| !one.is_empty()) {
            if !y.iter().any(|kept| kept == one) {
                y.push(one.to_string());
            }
        }
        Chart {
            kind: word(self.kind),
            x: word(self.x),
            time: word(self.time),
            y: (!y.is_empty()).then_some(y),
            colour: word(self.colour),
            order: word(self.order),
            y_from: self.y_from.filter(|said| !said.is_null()),
            y_to: self.y_to.filter(|said| !said.is_null()),
            x_from: self.x_from.filter(|said| !said.is_null()),
            x_to: self.x_to.filter(|said| !said.is_null()),
            ..self
        }
    }

    /// Says what is wrong with the range an axis is held to: `x` is whether the x axis is a time (`Some(true)`), numbers
    /// (`Some(false)`) or words, which are held to no range (`None`).
    fn held(&self, view: &str, x: Option<bool>) -> Result<()> {
        let number = |said: &Option<Value>, name: &str| -> Result<Option<f64>> {
            match said.as_ref().map(end_of) {
                None => Ok(None),
                Some(Some(End::Number(number))) => Ok(Some(number)),
                Some(_) => Err(Error::invalid(format!(
                    "{view} holds its y axis {name} `{}`, which is no number; it is held as `y_from: 75, y_to: 150`",
                    said.as_ref().map(Value::to_string).unwrap_or_default()
                ))),
            }
        };
        let (from, to) = (number(&self.y_from, "from")?, number(&self.y_to, "to")?);
        if let (Some(from), Some(to)) = (from, to)
            && from >= to
        {
            return Err(Error::invalid(format!(
                "{view} holds its y axis from {from} to {to}, and where it starts is under where it ends"
            )));
        }
        if self.log && from.or(to).is_some_and(|end| end <= 0.0) {
            return Err(Error::invalid(format!(
                "{view} holds its y axis at nothing or less on a log scale, which places only what is above nothing"
            )));
        }
        let (start, end) = (&self.x_from, &self.x_to);
        if start.is_none() && end.is_none() {
            return Ok(());
        }
        let Some(time) = x else {
            return Err(Error::invalid(format!(
                "{view} holds its x axis to a range, and an x axis of words is held to none: only numbers and times are"
            )));
        };
        let ends = [start, end].map(|said| said.as_ref().map(end_of));
        for said in ends {
            match (said, time) {
                (None, _) | (Some(Some(End::Time)), true) | (Some(Some(End::Number(_))), false) => {}
                (_, true) => {
                    return Err(Error::invalid(format!(
                        "{view} holds its x axis, which is a time, to what is no day: say one as `2026-11-22`, or with the time of day as `2026-11-22T09:00`"
                    )));
                }
                (_, false) => {
                    return Err(Error::invalid(format!(
                        "{view} holds its x axis, which is numbers, to what is no number"
                    )));
                }
            }
        }
        // Days and times written alike are in order as text.
        let ordered = match (ends, start, end) {
            ([Some(Some(End::Number(a))), Some(Some(End::Number(b)))], _, _) => a < b,
            (_, Some(a), Some(b)) if time => {
                a.as_str().unwrap_or_default().replace(' ', "T")
                    < b.as_str().unwrap_or_default().replace(' ', "T")
            }
            _ => true,
        };
        if !ordered {
            return Err(Error::invalid(format!(
                "{view} holds its x axis from {} to {}, and where it starts is under where it ends",
                start.as_ref().map(Value::to_string).unwrap_or_default(),
                end.as_ref().map(Value::to_string).unwrap_or_default()
            )));
        }
        Ok(())
    }

    /// Says what is wrong with what it names, for a table with these
    /// fields, as it is declared or saved, `view` being what it is said
    /// of (the view `timed`, say): `kinds` is every column the
    /// table has with its kind, what every row has among them.
    pub fn fits(&self, view: &str, fields: &[Field], kinds: &[(&str, &str)]) -> Result<()> {
        if let Some(kind) = self.kind.as_deref().filter(|kind| !KINDS.contains(kind)) {
            return Err(Error::invalid(format!(
                "{view} is drawn as a `{kind}` chart, which is no kind of chart; there are: {}",
                KINDS.join(", ")
            )));
        }
        if let Some(order) = self.order.as_deref().filter(|order| !ORDERS.contains(order)) {
            return Err(Error::invalid(format!(
                "{view} draws its bars in the order `{order}`, which is none: say `axis` (as the x axis has them) or `value` (the highest first)"
            )));
        }
        let kind_of = |name: &str| kinds.iter().find(|(one, _)| *one == name).map(|(_, kind)| *kind);
        let field = |name: &str| fields.iter().find(|field| field.name == name);
        let columns = || kinds.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        if let Some(x) = self.x.as_deref()
            && kind_of(x).is_none_or(|kind| kind == "record" || kind == "records")
        {
            return Err(Error::invalid(format!(
                "{view} draws its chart along `{x}`, which is no column a chart can be drawn along; it has: {}",
                columns()
            )));
        }
        if let Some(time) = self.time.as_deref() {
            let dated = self.x.as_deref().and_then(field).is_some_and(|field| field.kind == "date");
            if !dated || field(time).is_none_or(|field| field.kind != "text") {
                return Err(Error::invalid(format!(
                    "{view} reads the time of day on its x axis from `{time}`, which is for an x axis that is a date and names a text column that says the time, as in `x: date, time: began`"
                )));
            }
        }
        let y = self.y.as_deref().unwrap_or_default();
        if y.len() > MOST_Y {
            return Err(Error::invalid(format!(
                "{view} draws {} columns up its y axis, and a chart draws at most {MOST_Y}, each its own colour",
                y.len()
            )));
        }
        for one in y {
            if !field(one).is_some_and(|field| field.kind == "number" || field.kind == "text") {
                return Err(Error::invalid(format!(
                    "{view} draws `{one}` up its y axis, which is no column of numbers; it draws a `number` field, or a `text` one written as numbers"
                )));
            }
        }
        if let Some(colour) = self.colour.as_deref()
            && !field(colour).is_some_and(|field| COLOURS.contains(&field.kind.as_str()))
        {
            return Err(Error::invalid(format!(
                "{view} colours its points by `{colour}`, which is no column that says one of a few things: a `choice`, `text`, `actor` or `flag`"
            )));
        }
        // Along a day or when a row was made, a time; along numbers, or text written as numbers, a number.
        let x = self.x.as_deref().and_then(kind_of).and_then(|kind| match kind {
            "date" | "time" => Some(true),
            "number" | "text" => Some(false),
            _ => None,
        });
        self.held(view, x)
    }

    /// Takes what it says of the column `name` out of it: the column is gone.
    pub fn forget(&mut self, name: &str) {
        if self.x.as_deref() == Some(name) {
            self.x = None;
            self.time = None;
            self.count = false;
            self.x_from = None;
            self.x_to = None;
        }
        self.time.take_if(|time| time == name);
        self.colour.take_if(|colour| colour == name);
        if let Some(y) = &mut self.y {
            y.retain(|one| one != name);
        }
        self.y.take_if(|y| y.is_empty());
    }
}
