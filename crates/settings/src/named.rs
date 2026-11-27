//! Cells of a file that name what does the work: each is to name a
//! behaviour or a blueprint there is, or the file is refused with the
//! line that says it, as a write of such a row would be found wanting
//! only once the work came to it.

use conductor::Engine;
use serde_json::Value;

use crate::file::Said;

/// Which cell of which table names something, and what ships to name.
const NAMING: &[(&str, &str, &str)] = &[
    ("stages", "merges", "`std/merge-each` or `std/merge-train`"),
    ("stages", "routes", "`std/next-column`"),
];

/// A sentence for each cell of `said` that names nothing `engine` has for
/// `project`: no blueprint by that name, and no behaviour.
pub(crate) fn unnamed(engine: &Engine, project: &str, said: &Said) -> Vec<String> {
    let mut wrong = Vec::new();
    for table in &said.rows.tables {
        for row in &table.rows {
            for (of, cell, ships) in NAMING.iter().filter(|(of, ..)| *of == table.name) {
                let Some(Value::String(named)) = row.cells.get(*cell) else { continue };
                let named = named.trim();
                let there = named.is_empty()
                    || engine.library().load(named, Some(project)).is_some()
                    || engine.behaviour_params(named).is_some();
                if !there {
                    let line = row.lines.get(*cell).copied().unwrap_or(row.line);
                    let title = row.cells.get("title").and_then(Value::as_str).unwrap_or_default();
                    let said_as = crate::file::said_as(of);
                    wrong.push(format!(
                        "line {line}: the row `{title}` of `{said_as}` says `{cell} = \"{named}\"`, and nothing here is \
                         called that: name a behaviour, such as {ships}, one the factory keeps, or a blueprint of the \
                         project's own"
                    ));
                }
            }
        }
    }
    wrong
}
