//! What a project's commands are shown behind their wall, as plain values:
//! the one row of its table `command-wall` ([`TABLE`]).
//!
//! Every command a step runs for somebody (a fleet's `command`, `after`
//! and `gates`, a pipeline's steps, a deploy's build, a service) runs
//! behind the wall agents work behind (`hosting::fenced`), the owner's
//! too: code others wrote into the project (a `build.rs`, a Makefile, a
//! test) runs in it, and with no wall would read the factory's data
//! folder, whose secret signs in as the owner. A build needs more of the
//! machine than its project's folder, and what that is depends on the
//! project, so it is a setting of the project's and no constant: the
//! toolchains found as the daemon starts (`toolchains`), the folders to
//! read (`reads`) and to change (`changes`) besides, and whether its
//! owner's own commands run with no wall at all (`wall: off`), which
//! counts only where the owner said it (`wall_by`, written by the factory).

use serde_json::{Map, Value, json};

/// The table a project's setting is the one row of.
pub const TABLE: &str = "command-wall";

/// The model its rows are, by which a value of one is checked ([`fits`]) wherever it is written.
pub const MODEL: &str = "command-wall";

/// What the setting is called, its table and its one row.
pub const ROW: &str = "What its commands are shown";

/// The cell that keeps who last said `wall`, written by the factory.
pub const WALL_BY: &str = "wall_by";

/// The setting as its row says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// Whether its owner's own commands run behind the wall: they do
    /// unless the row says `off`.
    pub wall: bool,
    /// Who said `wall` last, as an actor: what `off` counts by.
    pub wall_by: Option<String>,
    /// Whether the toolchains found as the daemon started are shown, to
    /// read: on unless the row says false.
    pub toolchains: bool,
    /// Folders and files shown to read besides, each written from the top or from `~`.
    pub reads: Vec<String>,
    /// Folders and files shown to change besides, written the same.
    pub changes: Vec<String>,
}

impl Default for Said {
    fn default() -> Self {
        Said { wall: true, wall_by: None, toolchains: true, reads: Vec::new(), changes: Vec::new() }
    }
}

fn listed(value: Option<&Value>) -> Vec<String> {
    let items = value.and_then(Value::as_array).into_iter().flatten();
    items.filter_map(Value::as_str).map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
}

/// The setting its row says: a cell that says nothing is as it is unsaid.
pub fn of_row(row: &Map<String, Value>) -> Said {
    let usual = Said::default();
    Said {
        wall: row.get("wall").and_then(Value::as_str).map_or(usual.wall, |wall| wall.trim() != "off"),
        wall_by: row.get(WALL_BY).and_then(Value::as_str).map(str::to_string),
        toolchains: row.get("toolchains").and_then(Value::as_bool).unwrap_or(usual.toolchains),
        reads: listed(row.get("reads")),
        changes: listed(row.get("changes")),
    }
}

/// The row a project is first given: behind the wall, with the toolchains found.
pub fn first_row() -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("title".into(), Value::from(ROW));
    row.insert("wall".into(), Value::from("on"));
    row.insert("toolchains".into(), Value::from(true));
    row
}

/// The table as a project is given it ([`TABLE`]), beside its board. Showing
/// more of the machine, or none of the wall, takes `shell` and stands
/// while the row says it, as an agent's `reads` and `wall` do.
pub fn table() -> Value {
    json!({
        "name": TABLE,
        "title": ROW,
        "description": "What the commands its steps run are shown behind their wall: the toolchains found as the \
                        factory started, folders to read and to change besides, and whether its owner's own run \
                        with no wall.",
        "model": MODEL,
        "takes": "projects:write",
        "beside": "board",
        "fields": {
            "title": { "type": "text", "required": true },
            "wall": { "type": "choice", "of": ["on", "off"], "takes": { "off": "shell" }, "stands": true },
            WALL_BY: { "type": "text", "writer_of": "wall" },
            "toolchains": { "type": "flag" },
            "reads": { "type": "list", "takes": "shell", "stands": true },
            "changes": { "type": "list", "takes": "shell", "stands": true },
        },
        "views": { TABLE: { "kind": "table" } },
        // Who showed the project's commands more of the machine, and when.
        "history": {
            "record.created": "{actor} added it",
            "record.updated": "{actor} changed its {changed}",
            "record.removed": "{actor} took it away",
        },
    })
}

/// Whether `written` says a folder or a file as the setting takes one:
/// from the top or from `~`, with no `..` in it.
pub fn written(written: &str) -> Result<(), String> {
    let from_home = written == "~" || written.starts_with("~/");
    let climbs = written.split(['/', '\\']).any(|part| part == "..");
    if (from_home || written.starts_with('/')) && !climbs {
        return Ok(());
    }
    Err(format!(
        "`{written}` cannot be shown to the project's commands: a folder or a file is written from the top \
         (`/opt/tools`) or from the home of whoever runs the factory (`~/.cargo`), with no `..` in it"
    ))
}

/// Whether a cell of its row (`name`), as the row holds it once changed, is
/// what the setting allows: a sentence of what it may be where it is not.
pub fn fits(row: &Map<String, Value>, name: &str) -> Result<(), String> {
    match (name, row.get(name)) {
        (_, None | Some(Value::Null)) => Ok(()),
        ("reads" | "changes", Some(Value::Array(items))) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .try_for_each(written),
        _ => Ok(()),
    }
}
