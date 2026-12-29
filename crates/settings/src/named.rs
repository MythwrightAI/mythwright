//! Cells of a file that name what does the work: each is to name a
//! behaviour or a behaviour there is, or the file is refused with the
//! line that says it, as a write of such a row would be found wanting
//! only once the work came to it.

use kernel::Principal;
use runner::Engine;
use serde_json::Value;

use crate::file::{Rows, Said};

/// Which cell of which table names something, and what ships to name.
const NAMING: &[(&str, &str, &str)] = &[
    ("stages", "merges", "`std/merge-each` or `std/merge-train`"),
    ("stages", "routes", "`std/next-column`"),
];

/// A sentence for each cell of `said` that names nothing `engine` has for
/// `by`, who applies the file: no behaviour by that name, or a version kept
/// for projects they do not open ([`Engine::hides`]), but for one a row of
/// the table names there already (`now`).
pub(crate) fn unnamed(engine: &Engine, said: &Said, now: &Rows, by: &Principal) -> Vec<String> {
    let mut wrong = Vec::new();
    for table in &said.rows.tables {
        let rows = now.tables.iter().filter(|one| one.name == table.name).flat_map(|one| &one.rows);
        for row in &table.rows {
            for (of, cell, ships) in NAMING.iter().filter(|(of, ..)| *of == table.name) {
                let Some(Value::String(named)) = row.cells.get(*cell) else { continue };
                let named = named.trim();
                let says = |row: &crate::file::Row| {
                    row.cells.get(*cell).and_then(Value::as_str).map(str::trim) == Some(named)
                };
                let hidden = engine.hides(named, by) && !rows.clone().any(says);
                let there = named.is_empty() || (!hidden && engine.behaviour_params(named).is_some());
                if !there {
                    let line = row.lines.get(*cell).copied().unwrap_or(row.line);
                    let title = row.cells.get("title").and_then(Value::as_str).unwrap_or_default();
                    let said_as = crate::file::said_as(of);
                    wrong.push(format!(
                        "line {line}: the row `{title}` of `{said_as}` says `{cell} = \"{named}\"`, and nothing here is \
                         called that: name a blueprint, such as {ships}, or one the factory keeps"
                    ));
                }
            }
        }
    }
    wrong
}
