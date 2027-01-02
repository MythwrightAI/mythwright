//! `std/project`: what a project is set up with, as the shipped blueprint
//! of the same name does it (`blueprints/std/project.bp`, version 2),
//! decided in Rust.
//!
//! What a project starts with is settings: rows, each a thing a project
//! may be given (its name, what it is called and said as, what gives it,
//! whether it is given unless said, what it needs and why, the table it
//! gives, what it is told of the project, where it is offered). The rows
//! that ship are [`rows`]; a factory keeps others as setups
//! (`setup::setups`). Each row that is on is given by `project.set_up`,
//! one step, applied as whoever sets the project up, so that a project
//! stopped half set up is set up the rest of the way when the daemon is
//! back: the step finds given what it had given.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, naming_in, takes};

pub const NAME: &str = "std/project";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "What a project is set up with: its board, its fleet, its library and what else its settings name.";
pub const VERSION: &str = "6";

/// What a project is set up with unless somebody says, a row for each
/// thing, given in order: what ships as the usual.
pub fn rows() -> Value {
    json!([
        {
            "name": "board", "title": "Board", "said": "a board",
            "says": "Where work is written up: cards, in columns from backlog to done.",
            "blueprint": "std/board", "table": "board",
        },
        {
            "name": "fleet", "title": "Fleet", "said": "a fleet",
            "says": "Who works the board: an architect to talk to and one worker to begin with, each a row you can change.",
            "blueprint": "std/fleet", "needs": ["board"], "why": "a fleet works a board",
            "told": ["project", "channel"], "with": { "segments": crate::tables::first_segments() },
        },
        {
            "name": "docs", "title": "Docs", "said": "docs",
            "says": "A library of the project's documents: the Markdown files of its docs folder as pages, with two to begin with.",
            "blueprint": "std/docs", "table": "docs",
        },
        // How long each card took is no setting: every card's times are on it
        // and on its board's Analytics (`agents::timeline`). A project that
        // was given them keeps its table and what keeps it (`std/timed`).
        {
            "name": "ab", "title": "A/B testing", "said": "A/B testing",
            "says": "A card worked several ways at once, each contender in a place of its own, judged as its test says, and the winner's work taken on to review.",
            "blueprint": "std/ab", "on": false, "needs": ["board", "fleet"],
            "why": "a test's contenders are the fleet's agents, and what it comes to goes on to the board's review",
            "table": "contests", "told": ["project"], "offered": "board",
        },
        {
            "name": "pipelines", "title": "Pipelines", "said": "pipelines",
            "says": "The project's own pipelines run as rows of its triggers say: by hand, as a branch moves, as a card comes to a column, so often, or at a time of day.",
            "blueprint": "std/pipeline", "on": false, "table": "triggers", "told": ["project"],
        },
        {
            "name": "environments", "title": "Environments", "said": "environments",
            "says": "Where what the project deploys runs, each with variables and secrets of its own: dev and prod to begin with, empty. Once there are some, whatever is applied for the project says which it runs under.",
            "blueprint": "std/environments", "on": false,
        },
        {
            "name": "flags", "title": "Flags", "said": "feature flags",
            "says": "Feature flags: a row for each, what it says in each environment written into that environment's variables as FLAG_<NAME>, turned on where the environment's rule says who approves only once one of them lets it.",
            "blueprint": "std/flags", "on": false, "needs": ["environments"],
            "why": "a flag says what it says in each of the project's environments", "table": "flags",
            "told": ["project"],
        },
        {
            "name": "design", "title": "Design library", "said": "a design library",
            "says": "Tokens with light and dark, a button, an input, a card and a nav bar drawn with them, and a sign-in screen on a canvas, as files of its design folder, shown on its Design page.",
            "blueprint": "std/design-library", "on": false,
        },
        // Nothing fills it as a project is made: its tables are each the project's own, made from its guide (card 864).
        {
            "name": "insights", "title": "Insights", "said": "insights",
            "says": "Tables your own scripts fill, a row for each thing they say happened: build times, deployments and the like. Starts empty, with a short guide to adding one.",
            "blueprint": "std/insights", "on": false,
        },
    ])
}

pub fn behaviour() -> Stands {
    let takes = takes(&[
        (
            "rows",
            "list",
            Some(rows()),
            "What the project is set up with, a row for each thing, given in order.",
        ),
        (
            "later",
            "flag",
            Some(json!(false)),
            "Whether the project was there before it is set up: what it has then counts.",
        ),
    ]);
    let takes = naming_in(takes, "rows", &["blueprint"]);
    let mut meta = meta(NAME, VERSION, DESCRIPTION, takes, &["project.set_up"], &["blueprints"]);
    // Kept as it goes: a project stopped half set up is set up the rest of
    // the way, as the text's step was taken up.
    meta.keeps_nothing = false;
    Stands { meta, next }
}

/// The same under the versions before it: one whose rows offered a
/// project's features, which are cards of its board now
/// (`setup::featured`, 3), and one whose fleet was given no row that says
/// what a card must have to be ready (4), or which parents finish with their parts (5). A project set up under any
/// goes on under what it is now.
pub fn was() -> [Stands; 3] {
    ["3", "4", "5"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was
    })
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let asked = json!({ "rows": steps.about("rows"), "later": steps.about("later") });
    match steps.must("given", "project.set_up", asked) {
        Some(given) => ended(
            json!({ "given": given.at("/given"), "there": given.at("/there"), "left": given.at("/left") }),
        ),
        None => steps.answer(),
    }
}
