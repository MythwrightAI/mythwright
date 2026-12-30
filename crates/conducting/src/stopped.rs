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
                        project's version. A blueprint of the factory's is looked at for the projects it runs in, \
                        and not for when somebody starts it by hand in no project.";

/// One thing that names another project's version, and will be refused it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Line {
    /// The project it is in; none for a text of the factory's own, and for a process in no project.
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
    /// The way on, as commands to give in this order: for each project it
    /// stops in, the one that has the version found there, and then the one
    /// that gives the name alone back what it finds there now, where it
    /// finds anything. Where it is in no project, they are the factory's,
    /// and everybody may read that text from then on.
    pub commands: Vec<String>,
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

/// The line in the owner's inbox. It names nothing of what is listed, and
/// not how much that is: it may be told somebody in their place.
pub fn says() -> String {
    let cli = brand::CLI;
    format!(
        "Some of what your projects run may stop the next time it runs, because it uses a blueprint that belongs to \
         another project. Nothing is lost. `{cli} blueprint list --stopped` shows each place, and what to type so \
         that it goes on."
    )
}

/// What the daemon's own output says where a start could not look for it all, or tell of it: why is not said, since
/// that would name what is a project's.
pub fn not_looked() -> String {
    format!(
        "What this update stops could not be looked for in full, so nobody was told of it. The next start looks \
         again. Until then `{} blueprint list --stopped` shows the factory's owner what could be read.",
        brand::CLI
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
/// `planning`, `round`, `merging`, `reroute`) and script (`std/pipeline`, `std/contest`,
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
        // It asks the rule again of what the stage routed, whether the stage merges or not.
        ("std/reroute", "stages") => {
            cell == "routes" && matches!(word(row, "reroute"), "waiting" | "unlanded")
        }
        ("std/pipeline", "triggers") => row.get("paused") != Some(&Value::Bool(true)),
        ("std/contest" | "std/contended", "contests") => cell == "judging",
        ("std/fill", _) => fills && cell == typed::contract::CONTRACT,
        _ => false,
    }
}
