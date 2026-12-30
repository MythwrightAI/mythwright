//! What the list of what an update stopped says (card 1918): each text
//! somebody loaded, each process on one, and each row or setting handed to
//! one, that names another project's version of a blueprint. A step of a
//! loaded text finds what its own project finds, and another project's
//! version is one nobody has (`runner`'s `reach`), so each is refused when
//! it is next begun: the list is for the owner to put right first.
//!
//! Here are a line of it, the words in the owner's inbox, and which cells
//! of which tables a blueprint that ships takes ([`takes`]): a row those
//! hold is refused where a project runs its own in place of what ships. How
//! the texts, processes and rows are looked through is `api`'s `stopped`.

use serde::Serialize;
use serde_json::{Map, Value};

/// The word this list is kept under, once it was told of (`crate::owners`).
pub const LIST: &str = "blueprints";
/// What the list cannot say, said with it.
pub const NOTE: &str = "Only what is written out is found. A name that a blueprint puts together as it runs, or is \
                        told by what it asks, is not on this list, and stops all the same where it is another \
                        project's version.";

/// One thing that names another project's version, and will be refused it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Line {
    /// The project it is in; none for a text of the factory's own.
    pub project: Option<String>,
    /// `text`, `process`, `row` or `setting`.
    pub what: &'static str,
    /// The text (`name@version`), the process's id, or the row's.
    pub id: String,
    /// What the process runs, the row's table and cell, or the setting's name.
    pub at: String,
    /// The version, as it is named there.
    pub names: String,
    /// The version that finds (`name@version`).
    pub version: String,
    /// The projects that have that version.
    pub whose: Vec<String>,
    /// For a text of the factory's: the projects it stops in.
    pub stops_in: Vec<String>,
    /// It is written out where nothing says that it is begun.
    pub may: bool,
    /// The way on, as a command.
    pub load: String,
    /// The command that prints the version's text, where one does.
    pub text: Option<String>,
}

/// A text or a table that could not be looked through.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Unread {
    pub project: Option<String>,
    pub id: String,
    pub why: String,
}

/// The list, as it is now.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Stopped {
    pub lines: Vec<Line>,
    pub unread: Vec<Unread>,
    pub note: &'static str,
}

/// The line in the owner's inbox. It names nothing of what is listed: it may be told somebody in their place.
pub fn says(lines: usize) -> String {
    let cli = brand::CLI;
    let counted = if lines == 1 { "1 thing".to_string() } else { format!("{lines} things") };
    format!(
        "Since this update, a blueprint somebody loaded no longer runs another project’s version of one. The list \
         of what may stop for that has {counted} on it. `{cli} blueprint list --stopped` shows it to the factory’s \
         owner, with the command that puts each right."
    )
}

fn word<'a>(row: &'a Map<String, Value>, cell: &str) -> &'a str {
    row.get(cell).and_then(Value::as_str).unwrap_or_default()
}

/// What works the cards of the stage `row` says (`runs` of `std/arrangement`).
fn stage_of(row: &Map<String, Value>) -> &'static str {
    match word(row, "does") {
        "work" => "std/working",
        "" | "review" => "std/reviewing",
        _ => "std/planning",
    }
}

/// Whether the segment `row` is of the stage `stage`.
fn is_of(row: &Map<String, Value>, stage: &Map<String, Value>) -> bool {
    let of = kernel::text::slug(word(row, "stage"));
    ["title", "column"].iter().any(|cell| !of.is_empty() && kernel::text::slug(word(stage, cell)) == of)
}

/// Whether the blueprint that ships as `name` is handed the `cell` of the
/// `row` of a table (its name, and the model it is) and begins what it
/// names, or hands it on where it is asked for: so a project's own of that name is refused what is not its
/// project's. `stages` are the project's. What each takes is in its own
/// module of `behaviours` (`arrangement`, `role`, `working`, `reviewing`,
/// `planning`, `round`, `merging`) and script (`std/pipeline`, `std/contest`,
/// `std/contended`, `std/fill`): a cell one more of them takes is said here too.
pub fn takes(
    name: &str,
    (table, model): (&str, Option<&str>),
    cell: &str,
    row: &Map<String, Value>,
    stages: &[&Map<String, Value>],
) -> bool {
    let fills = model == Some(typed::contract::MODEL);
    let merges = row.get("merge") == Some(&Value::Bool(true)) || word(row, "by_hand") == "merge";
    let staged = |by: &str| stages.iter().any(|stage| stage_of(stage) == by && is_of(row, stage));
    match (name, table) {
        ("std/arrangement", "agents" | "stages" | "segments") => true,
        ("std/role", "agents") => row.get("count").and_then(Value::as_f64) != Some(0.0),
        // It hands every segment on, whichever stage each is of.
        ("std/working", "segments") => stages.iter().any(|stage| stage_of(stage) == name),
        ("std/lane-round", "segments") => cell == "does" && staged("std/working"),
        ("std/reviewing" | "std/planning", "segments") => cell == "does" && staged(name),
        ("std/working" | "std/reviewing" | "std/planning", "stages") if stage_of(row) == name => match cell {
            "review" => name == "std/reviewing",
            "does" => name == "std/planning",
            "proposal" => word(row, "does") == "plan",
            "merges" => merges,
            _ => false,
        },
        ("std/merge-each" | "std/merge-train" | "std/merge" | "std/pass-by-hand", "stages") => {
            cell == "routes" && merges
        }
        ("std/pipeline", "triggers") => row.get("paused") != Some(&Value::Bool(true)),
        ("std/contest" | "std/contended", "contests") => cell == "judging",
        ("std/fill", _) => fills && cell == typed::contract::CONTRACT,
        _ => false,
    }
}
