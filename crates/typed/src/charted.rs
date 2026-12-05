//! What a view laid out as a chart draws (`chart`), as Notion's chart
//! views keep it with the view: the kind of chart, the column along the x
//! axis (where that is a day, the column of text that says the time of
//! day on it), the columns of numbers drawn up the y axis, the column
//! whose values colour its points, whether its rows are counted by the x
//! axis, and a log scale. The client draws it (`ui/src/chartviews.ts`);
//! the daemon keeps it, and says what is wrong with it as it is saved.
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
                        "the view `{view}` says `chart`, which is what it draws as a chart: any of `kind` ({}), `x` (a column), `time` (where `x` is a date, the text column of the time of day), `y` (a list of columns of numbers), `colour` (a column), `count` and `log` (true or false), as in `chart: {{ kind: scatter, x: date, time: began, y: [seconds], colour: kind }}`",
                        KINDS.join(", ")
                    ))
                })?;
                Ok(Some(chart.tidied()))
            }
        }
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
            ..self
        }
    }

    /// Says what is wrong with what it names, for a table with these
    /// fields, as it is declared or saved: `kinds` is every column the
    /// table has with its kind, what every row has among them.
    pub fn fits(&self, view: &str, fields: &[Field], kinds: &[(&str, &str)]) -> Result<()> {
        if let Some(kind) = self.kind.as_deref().filter(|kind| !KINDS.contains(kind)) {
            return Err(Error::invalid(format!(
                "the view `{view}` is drawn as a `{kind}` chart, which is no kind of chart; there are: {}",
                KINDS.join(", ")
            )));
        }
        let kind_of = |name: &str| kinds.iter().find(|(one, _)| *one == name).map(|(_, kind)| *kind);
        let field = |name: &str| fields.iter().find(|field| field.name == name);
        let columns = || kinds.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        if let Some(x) = self.x.as_deref()
            && kind_of(x).is_none_or(|kind| kind == "record" || kind == "records")
        {
            return Err(Error::invalid(format!(
                "the view `{view}` draws its chart along `{x}`, which is no column a chart can be drawn along; it has: {}",
                columns()
            )));
        }
        if let Some(time) = self.time.as_deref() {
            let dated = self.x.as_deref().and_then(field).is_some_and(|field| field.kind == "date");
            if !dated || field(time).is_none_or(|field| field.kind != "text") {
                return Err(Error::invalid(format!(
                    "the view `{view}` reads the time of day on its x axis from `{time}`, which is for an x axis that is a date and names a text column that says the time, as in `x: date, time: began`"
                )));
            }
        }
        let y = self.y.as_deref().unwrap_or_default();
        if y.len() > MOST_Y {
            return Err(Error::invalid(format!(
                "the view `{view}` draws {} columns up its y axis, and a chart draws at most {MOST_Y}, each its own colour",
                y.len()
            )));
        }
        for one in y {
            if !field(one).is_some_and(|field| field.kind == "number" || field.kind == "text") {
                return Err(Error::invalid(format!(
                    "the view `{view}` draws `{one}` up its y axis, which is no column of numbers; it draws a `number` field, or a `text` one written as numbers"
                )));
            }
        }
        if let Some(colour) = self.colour.as_deref()
            && !field(colour).is_some_and(|field| COLOURS.contains(&field.kind.as_str()))
        {
            return Err(Error::invalid(format!(
                "the view `{view}` colours its points by `{colour}`, which is no column that says one of a few things: a `choice`, `text`, `actor` or `flag`"
            )));
        }
        Ok(())
    }

    /// Takes what it says of the column `name` out of it: the column is gone.
    pub fn forget(&mut self, name: &str) {
        if self.x.as_deref() == Some(name) {
            self.x = None;
            self.time = None;
            self.count = false;
        }
        self.time.take_if(|time| time == name);
        self.colour.take_if(|colour| colour == name);
        if let Some(y) = &mut self.y {
            y.retain(|one| one != name);
        }
        self.y.take_if(|y| y.is_empty());
    }
}
