//! The blueprints that what a setting is handed names to be begun: by the
//! setting itself (`offers`), or by cells of the row, or of each row of the
//! list, it is handed whole (`offers_in`), each with what the row says it
//! is handed there (`with`). Whoever hands it over is asked for each
//! version it names, before anything is begun.

use serde_json::{Map, Value};

use crate::{Setting, names_in};

/// The cell of a row that says what the blueprint the row names is handed.
pub const WITH: &str = "with";

/// One blueprint named to be begun.
#[derive(Clone, Debug, PartialEq)]
pub struct Begins {
    /// Its name, with its version where one is said.
    pub name: String,
    /// What it is handed, as far as what names it says.
    pub with: Map<String, Value>,
}

impl Setting {
    /// Whether it names blueprints to be begun.
    pub fn names_blueprints(&self) -> bool {
        self.offers.as_deref() == Some(crate::BLUEPRINTS)
    }

    /// Each blueprint `value`, handed to this setting, names to be begun.
    pub fn begins(&self, value: &Value) -> Vec<Begins> {
        let mut found: Vec<Begins> = match self.names_blueprints() {
            true => self.names(&self.name, value).map(|name| Begins { name, with: Map::new() }).collect(),
            false => Vec::new(),
        };
        let rows = match value {
            Value::Array(rows) => rows.as_slice(),
            row => std::slice::from_ref(row),
        };
        for row in rows.iter().filter_map(Value::as_object) {
            let with = handed(row.get(WITH).unwrap_or(&Value::Null));
            for cell in &self.offers_in {
                let names = self.names(cell, row.get(cell).unwrap_or(&Value::Null));
                found.extend(names.map(|name| Begins { name, with: with.clone() }));
            }
        }
        found
    }

    /// The names `value` says in `of`, this setting or a cell of a row, but the words that are none there (`words`).
    fn names<'a>(&'a self, of: &str, value: &Value) -> impl Iterator<Item = String> + use<'a> {
        let words = self.words.get(of).map(Vec::as_slice).unwrap_or_default();
        names_in(value).into_iter().filter(move |name| !words.contains(name))
    }
}

/// What a `with` hands: a mapping as it is, or lines of `name=value` as a
/// table's row has them, each value as it is written.
pub fn handed(with: &Value) -> Map<String, Value> {
    let said = |line: &Value| {
        let line = kernel::text::display(line);
        let (name, value) = line.split_once('=')?;
        Some((name.trim().to_string(), Value::from(value.trim())))
    };
    match with {
        Value::Object(with) => with.clone(),
        Value::Array(lines) => lines.iter().filter_map(said).collect(),
        _ => Map::new(),
    }
}
