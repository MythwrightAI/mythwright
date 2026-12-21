//! What colours a view's rows and cells (`colours`), as Notion's
//! conditional colour keeps it with the view: rules in order, each a
//! condition of the view filter's own kind (a column, what it is to be and
//! what it is given: `windowed::window::filter`), a colour of the theme's
//! own set, and the column whose cell it colours, where it colours one
//! cell and not the row. The first rule a row meets colours it; of those
//! that colour a cell, the first it meets colours that cell. The client
//! draws them (the classic client's `src/tinting.ts`); the daemon keeps them, and says what
//! is wrong with them as they are declared or saved.
//!
//! What they name is checked as the view is declared or saved (`fits`),
//! never as it is kept: a column changed since is the client's to draw
//! round, and a table's views are not taken away for what a rule of one
//! says. A column taken away takes its rules with it (`forget`).

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use windowed::window::filter::Condition;

/// The colours a rule may colour with: the theme's quiet tints, each read
/// in light and dark, by name (the classic client's `src/tinting.ts` draws each). The
/// accent is none of them: it says what the page asks of the reader.
pub const TINTS: &[&str] = &["grey", "amber", "green", "blue", "red", "purple", "rose", "olive"];

/// How many rules a view keeps at most.
pub const MOST: usize = 20;

/// One rule: where a row meets its condition, the row (or the cell of
/// `cell`) is drawn in `colour`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colouring {
    /// The column the condition is of.
    pub field: String,
    /// What it is to be, as the filter offers for its kind.
    pub is: String,
    /// What it is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// One of [`TINTS`].
    pub colour: String,
    /// The column whose cell it colours; nothing, the whole row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell: Option<String>,
}

impl Colouring {
    /// Its condition, as a view's filter keeps one.
    pub fn condition(&self) -> Condition {
        Condition { field: self.field.clone(), is: self.is.clone(), value: self.value.clone() }
    }

    /// Rules as a behaviour writes them and a page sends them (`colours:
    /// [{ field: result, is: any, value: [failed], colour: red }]`):
    /// nothing where nothing is said or the list is empty.
    pub fn read(view: &str, said: Option<&Value>) -> Result<Option<Vec<Colouring>>> {
        let rules: Vec<Colouring> = match said {
            None | Some(Value::Null) => return Ok(None),
            Some(said) => serde_json::from_value(said.clone()).map_err(|_| {
                Error::invalid(format!(
                    "the view `{view}` says `colours`, which is a list of rules, each a condition (`field`, `is`, `value`, as a filter has), a `colour` ({}) and, to colour one cell and not the row, the column of that cell (`cell`), as in `colours: [{{ field: result, is: any, value: [failed], colour: red }}, {{ field: seconds, is: gt, value: 300, colour: amber, cell: seconds }}]`",
                    TINTS.join(", ")
                ))
            })?,
        };
        let rules: Vec<Colouring> = rules
            .into_iter()
            .map(|rule| Colouring {
                cell: rule.cell.map(|cell| cell.trim().to_string()).filter(|cell| !cell.is_empty()),
                ..rule
            })
            .collect();
        Ok((!rules.is_empty()).then_some(rules))
    }

    /// Says what is wrong with `rules`, for a table whose every column
    /// (what every row has among them) has the kind `kinds` says, as they
    /// are declared or saved.
    pub fn fits(view: &str, rules: &[Colouring], kinds: &[(&str, &str)]) -> Result<()> {
        if rules.len() > MOST {
            return Err(Error::invalid(format!(
                "the view `{view}` has {} colour rules, and a view keeps at most {MOST}: the first a row meets colours it",
                rules.len()
            )));
        }
        let kind_of = |name: &str| kinds.iter().find(|(one, _)| *one == name).map(|(_, kind)| *kind);
        let columns = || kinds.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        for rule in rules {
            let Some(kind) = kind_of(&rule.field) else {
                return Err(Error::invalid(format!(
                    "the view `{view}` colours by `{}`, which is no column of the collection; it has: {}",
                    rule.field,
                    columns()
                )));
            };
            windowed::window::filter::check(&rule.condition(), kind).map_err(|why| {
                Error::invalid(format!("the view `{view}` has a colour rule that cannot be: {why}"))
            })?;
            if !TINTS.contains(&rule.colour.as_str()) {
                return Err(Error::invalid(format!(
                    "the view `{view}` colours by `{}` in `{}`, which is no colour of the theme's own; there are: {}",
                    rule.field,
                    rule.colour,
                    TINTS.join(", ")
                )));
            }
            if let Some(cell) = rule.cell.as_deref()
                && kind_of(cell).is_none()
            {
                return Err(Error::invalid(format!(
                    "the view `{view}` colours the cell of `{cell}`, which is no column of the collection; leave `cell` out to colour the whole row"
                )));
            }
        }
        Ok(())
    }

    /// Takes the rules of the column `name` out of `rules`: those whose
    /// condition is of it, and those that colour its cell. The column is gone.
    pub fn forget(rules: &mut Option<Vec<Colouring>>, name: &str) {
        if let Some(all) = rules {
            all.retain(|rule| rule.field != name && rule.cell.as_deref() != Some(name));
        }
        rules.take_if(|all| all.is_empty());
    }
}
