//! A table whose rows are written by what keeps it (`by_hand: false`,
//! declared or chosen; `crate::shown`), held to that in the daemon.
//!
//! Its rows are what happened (a build, a run, a deploy), written by the
//! blueprint that keeps it or the pipeline that fills it, and credited to
//! the factory for it (`crate::through`). A row added, changed or taken
//! away by anybody else (a person, an agent, a script, a key, from the
//! client, `mw record` or the API) would be making up what never
//! happened, so it is refused in a sentence that names what keeps the
//! table and what to do instead ([`refused`]). What is said on a row and
//! attached to it is no write of the row, and is taken as on any row.
//!
//! A row that came out wrong is mended through what keeps it, or by a
//! deliberate act of somebody who may change the table's columns
//! (`columns`, as saying who writes its rows takes): `--override` of `mw
//! record add | set | remove`, `?override=true` of the API ([`Over`],
//! [`may_mend`]). What it does is theirs: its event says so ([`MENDED`]),
//! the row is stamped as last edited by them, and the line of its history
//! names them and says it was by hand ([`SAID`]). An agent holds
//! `columns` only where somebody gave it that.

use kernel::{Error, Principal, Result};
use serde::Deserialize;

use crate::Collection;

/// The behaviours that fill a table as a pipeline does, which a refusal
/// names by the pipeline.
pub const PIPELINES: [&str; 2] = ["std/fill", "std/connect"];

/// How the name of a blueprint that ships begins (or of one of a
/// project's own used in its place, which takes vouching for). Such a
/// blueprint writes a kept table as the factory's own code does, whoever
/// declared it: the shipped ones share tables by design (a pipeline fills
/// a table made before it, an A/B test's entries are written by the stage
/// it lays, `std/contended`, a council's sessions by `std/council-session`).
pub const SHIPPED: &str = "std/";

/// How a write of a row stands to what keeps its table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Writing {
    /// Asked for at a door: refused of a kept table but from what keeps it.
    #[default]
    Asked,
    /// A deliberate mending by hand ([`may_mend`]), said so.
    Mending,
    /// The factory's own code for a table with a page of its own, which
    /// keeps it for whoever acts there (a pin put on a design, resolved).
    Keeping,
}

/// What a write's event says where it mended a row by hand, over what
/// keeps its table.
pub const MENDED: &str = "mended";

/// What [`MENDED`] is, in the words of an event's description.
pub const MENDED_IS: &str = "that somebody who may change the table's columns wrote it by hand, over what keeps the table (`override`)";

/// What the line of a row's history says after its sentence where it was mended.
pub const SAID: &str = " · by hand, over what keeps it";

/// What a request that writes a row says where it mends one
/// (`?override=true`).
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct Over {
    #[serde(default, rename = "override")]
    pub on: bool,
}

/// Says of a write's event that it mended a row by hand, where it did.
pub fn mark(mended: bool, data: &mut serde_json::Value) {
    if mended {
        data[MENDED] = serde_json::json!(true);
    }
}

/// Refuses a mending unless `by` may change the table's columns.
pub fn may_mend(table: &Collection, by: &Principal) -> Result<()> {
    if by.can(kernel::added::SCOPE) {
        return Ok(());
    }
    Err(Error::denied(format!(
        "mending a row of `{}` by hand, over what keeps it, takes changing the table's columns (`{}`), which {} \
         does not hold",
        table.name,
        kernel::added::SCOPE,
        by.name
    )))
}

/// Why `doing` (`added`, `changed`, `taken away`) a row of `table` is
/// refused to whoever asked: `keeper` is the blueprint that declared the
/// table, where it is known, and `through` the blueprint whose step asked,
/// where one did.
pub fn refused(table: &Collection, keeper: Option<&str>, through: Option<&str>, doing: &str) -> Error {
    let (name, project, cli) = (&table.name, &table.project, brand::CLI);
    let called = table.shown.title_chosen.as_deref().or(table.shown.title.as_deref()).unwrap_or(name);
    let (kept_by, instead) = match keeper {
        _ if table.shown.by_hand != Some(false) => (
            "what keeps it, as somebody said in its Details".to_string(),
            format!(
                "Have what keeps it write it, or have people write its rows again (`{cli} record kept {project} {name} by-hand`)"
            ),
        ),
        Some(keeper) if PIPELINES.contains(&keeper) => (
            format!("the pipeline `{called}`"),
            format!(
                "Say what happened as an event the pipeline hears (`{cli} emit`), or change the pipeline (`{cli} pipeline`)"
            ),
        ),
        Some(keeper) => (format!("the blueprint `{keeper}`"), "Have that blueprint write it".to_string()),
        None => ("the blueprint that declares it".to_string(), "Have that blueprint write it".to_string()),
    };
    let not = through
        .filter(|through| Some(*through) != keeper)
        .map(|through| format!(", which `{through}` is not"))
        .unwrap_or_default();
    Error::conflict(format!(
        "the rows of `{name}` of `{project}` are written by {kept_by} and nothing else{not}, so a row is not \
         {doing} here. {instead}; to mend a wrong row, somebody who may change the table's columns says \
         `--override` (`?override=true`), which its history keeps as theirs"
    ))
}
