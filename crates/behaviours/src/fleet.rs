//! `std/fleet`: the agents that work a project's board and the way work
//! goes through them, as the shipped blueprint of the same name does it
//! (`blueprints/std/fleet.bp`, version 33), decided in Rust.
//!
//! What a fleet is, is settings: the team (`agents`) and the board's rows
//! (`stages`, `segments`, `actions`), declared as plain values
//! ([`crate::tables`]) and given their first rows once; and its own
//! settings, which are this instance's (`planned`, `push`, `fetch`, …).
//! What it decides is little: it brings the fleet to its rows
//! (`std/arrangement`) as it is applied and each time a row changes, says
//! once that it is up, hands a plan written into the project to
//! `std/plan`, and says where it reports what failed in it. What waits
//! for a person is told by what is attached to it (`std/told`,
//! `std/chain`), as the text attached them.

use behaviour::{Meta, Setting, Use, View};
use serde_json::{Map, Value, json};

use crate::stage::{Handler, handler, heard, heard_or, heard_text};
use crate::stepped::{
    ACTIVATES_WORDS, Did, SEGMENT_CELLS, STAGE_CELLS, STAGE_WORDS, Stands, Steps, ended, naming, naming_in,
    one_of, shown, takes, wording,
};
use crate::tables;

pub const NAME: &str = "std/fleet";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "The agents that work a project's board, and the way work goes through them.";
pub const VERSION: &str = "40";

/// What an external agent's slot says runs it (`extensions::EXTERNAL`), written here as the agents' events say it:
/// nothing here stands on the crate that keeps slots.
const OUTSIDE: &str = "external";

fn heard_by() -> Vec<Handler> {
    let project = || json!({ "project": "${params.project}" });
    // An external agent listed with the project brought in, given a role, stopped or taken away (card 1345): it may
    // sit in a seat of a review of its role, which is counted where the fleet is arranged.
    let outside = || json!({ "project": "${params.project}", "adapter": OUTSIDE });
    vec![
        handler("changed", "record.*", project()),
        handler("outside", "agent.slot.created", outside()),
        handler("seated", "agent.slot.updated", outside()),
        handler("stood", "agent.slot.stopped", outside()),
        handler("gone", "agent.slot.removed", outside()),
        handler("planned", "project.file.changed", project()),
        handler("trouble", "instance.failed", json!({})).own(),
        handler("let_be", "instance.failed", json!({})).own(),
        handler("slipped", "run.failed", json!({})).own(),
    ]
}

/// What is attached to the fleet, as the text's `uses`.
fn uses() -> Vec<Use> {
    let with = |all: Value| all.as_object().cloned().unwrap_or_default();
    vec![
        Use {
            key: "told".into(),
            behaviour: "std/told".into(),
            with: with(json!({ "project": "${params.project}", "channel": "${params.channel}" })),
        },
        Use {
            key: "chain".into(),
            behaviour: "std/chain".into(),
            with: with(json!({ "project": "${params.project}" })),
        },
    ]
}

/// The events a fleet and its stages may say. Any stage can be added
/// while it runs, so ask for the whole set when the fleet is applied.
const SAYS: &[&str] = &[
    "fleet.arranged",
    "pool.asked",
    "pool.released",
    "pool.granted",
    "pool.waiting",
    "pool.listening",
    "pool.paused",
    "pool.open",
    "pool.fill",
    "pool.refused",
    "pool.freed",
    "stage.tidy",
    "stage.due",
    "stage.again",
    "stage.came",
    "stage.passed",
    "stage.resumed",
    "stage.taken",
    "review.arranged",
    "review.came",
    "review.due",
    "review.ended",
    "review.policy",
    "review.passed",
    "review.failed",
    "review.undecided",
    "after.asked",
    "later.over",
    "card.marked",
    "card.routed",
    "card.taken",
    "card.asked",
    "card.answered",
    "card.left",
    "card.planned",
    "card.worked",
    "card.went_on",
    "card.unkept",
    "card.slow",
    "card.pushed",
    "card.approved",
    "card.council",
    "card.waiting",
    "card.waits",
    "card.changed_again",
    "card.fixed",
    "card.reverted",
    "card.merged",
    "card.unmerged",
    "train.joined",
    "train.go",
    "train.left",
    "train.back",
    "train.refused",
    "train.landed",
];

/// `settings` saying which of them name blueprints that the fleet, or what it lays in its tables, begins.
fn named(settings: Vec<Setting>) -> Vec<Setting> {
    let settings = naming(naming(settings, "review"), "proposal");
    let settings = naming_in(naming_in(settings, "agents", &["activates"]), "stages", STAGE_CELLS);
    let settings = wording(settings, "agents", "activates", ACTIVATES_WORDS);
    let settings = wording(settings, "stages", "does", STAGE_WORDS);
    naming_in(naming_in(settings, "segments", SEGMENT_CELLS), "gate", SEGMENT_CELLS)
}

pub fn behaviour() -> Stands {
    let mut all = vec![
        ("project", "text", None, "The project whose board this works."),
        (
            "channel",
            "text",
            Some(json!("")),
            "Where changes are talked over and work is reported; the project's own name, if empty.",
        ),
        (
            "planned",
            "text",
            Some(json!("backlog")),
            "Where the cards of a plan end up: `backlog` or `ready`.",
        ),
    ];
    all.extend(crate::arrangement::fleet_settings());
    all.push((
        "agents",
        "list",
        Some(tables::first_agents()),
        "Who is in the fleet when it is first made: the rows the project's `agents` starts with.",
    ));
    all.push((
        "stages",
        "list",
        Some(tables::first_stages()),
        "What is done with a card when the fleet is first made: the rows the project's `stages` starts with.",
    ));
    all.push((
        "segments",
        "list",
        Some(json!([])),
        "What more is done with a card, and what it must have to come into a column, when the fleet is first made: \
         the rows the project's `segments` starts with.",
    ));
    all.push((
        "tests",
        "text",
        Some(json!("")),
        "The project's test command, as `cargo test`. Where it names one and the project's `segments` has no row \
         of a stage's, the rows of `gate` are laid in, each that says no command running this one. None: no gate, and nothing \
         changes.",
    ));
    all.push((
        "gate",
        "list",
        Some(tables::first_gate()),
        "The rows of `segments` laid in where the project names a test command (`tests`): its tests run where \
         cards are worked, and a card goes on to review only once they pass.",
    ));
    let does = [
        "system.check",
        "channel.ensure",
        "channel.post",
        "collection.ensure",
        "rows.read",
        "rows.start",
        "agent.present",
        "record.change",
    ];
    let holds = ["fleet", "channels", "board", "agents", "blueprints", "shell", "records", "projects"];
    let meta = Meta {
        name: NAME.into(),
        version: VERSION.into(),
        description: DESCRIPTION.into(),
        takes: named(one_of(takes(&all), "planned", &["backlog", "ready"])),
        hears: heard_by().iter().map(Handler::hears).collect(),
        does: does.iter().map(|one| one.to_string()).collect(),
        requires: holds
            .iter()
            .copied()
            .chain(["inbox"])
            .map(str::to_string)
            .chain(SAYS.iter().map(|topic| format!("emit:{topic}")))
            .collect(),
        holds: holds.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        uses: uses(),
        ..Meta::default()
    };
    Stands { meta, next }
}

/// The same under the versions before it: before its architect was first
/// told to put cards in order by a feature that gathers them, which
/// projects no longer have (34); before it was arranged again as an
/// external agent of the project came, went or took a role (35); and
/// before its team's `activates` took each blueprint written by its own
/// permission (`run:<name>`, decision 0034) where it took applying any
/// (`blueprints:run`, 36). A fleet applied under any goes on under what it
/// is now, and its rows keep their words; its team's table is declared
/// anew as it is applied again. And before it laid in a gate where its
/// project names a test command (37): with none named, which is all 37
/// could be applied with, it does what 37 did. And before its `segments`
/// could be given first rows (38): with none said, it does what 38 did.
/// Version 39 declared no field for finishing a parent with its parts.
pub fn was() -> [Stands; 6] {
    ["34", "35", "36", "37", "38", "39"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was
    })
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "" => up(&mut steps),
        "changed" => changed(&mut steps),
        "outside" | "seated" | "stood" | "gone" => outside(&mut steps),
        "planned" => planned(&mut steps),
        "trouble" | "let_be" | "slipped" => trouble(&mut steps),
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// The fleet's own settings, handed on to what arranges it.
fn handed(steps: &Steps, channel: Value, asked: Value) -> Value {
    let mut with = Map::new();
    with.insert("project".into(), steps.about("project"));
    with.insert("channel".into(), channel);
    with.insert("asked".into(), asked);
    for (name, ..) in crate::arrangement::fleet_settings() {
        with.insert(name.into(), steps.about(name));
    }
    json!({ "blueprint": crate::arrangement::NAME, "as": "arrangement", "with": with })
}

fn seeded(steps: &Steps) -> bool {
    steps.view.kept.get("seeded").and_then(Value::as_bool).unwrap_or(false)
}

/// Whether a row of the project's `segments` is of a stage's list.
fn staged(steps: &mut Steps, project: &Value) -> Option<bool> {
    let read = steps.must("laid", "rows.read", json!({ "project": project, "collection": "segments" }))?;
    let of_a_stage = |row: &Value| {
        let cells = row.get("data").unwrap_or(row);
        cells["stage"].as_str().is_some_and(|stage| !stage.trim().is_empty())
    };
    Some(read.at("/rows").as_array().is_some_and(|rows| rows.iter().any(of_a_stage)))
}

/// Applied: its tables are there, given their first rows once, the fleet
/// is brought to them, and the first time it is said to be up.
fn up(steps: &mut Steps) -> Option<()> {
    let project = steps.about("project");
    // Where it reported until now, where it was up before: applied again
    // with another channel (its team's settings name one), it moves.
    let was = channel(steps);
    let check =
        steps.must("check", "system.check", json!({ "min_free_mem_mb": 256, "min_free_disk_mb": 512 }))?;
    let asked = json!({ "name": steps.about("channel"), "otherwise": project, "project": project });
    let made = steps.must("channel", "channel.ensure", asked)?;
    let channel = made.at("/id").clone();
    if !check.holds("/ok") {
        let body = format!("This device is short on resources: {}", check.text_or("/says", ""));
        steps.must("warn", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    let agents = steps.must("agents", "collection.ensure", tables::agents(&project))?;
    let stages = steps.must("stages", "collection.ensure", tables::stages(&project))?;
    let segments = steps.must("segments", "collection.ensure", tables::segments(&project))?;
    steps.must("actions", "collection.ensure", tables::actions(&project))?;
    let seeded = seeded(steps);
    for (key, table, made) in [("first_agents", "agents", &agents), ("first_stages", "stages", &stages)] {
        if !seeded && made.at("/records").as_f64() == Some(0.0) {
            let rows = json!({ "project": project, "collection": table, "rows": steps.about(table) });
            steps.must(key, "rows.start", rows)?;
        }
    }
    let bare = segments.at("/records").as_f64() == Some(0.0);
    let first = steps.about("segments");
    if !seeded && bare && first.as_array().is_some_and(|rows| !rows.is_empty()) {
        let rows = json!({ "project": project, "collection": "segments", "rows": first });
        steps.must("first_segments", "rows.start", rows)?;
    }
    // A project that names its test command is given its gate, where its `segments` has no row of a stage's yet:
    // as it is first made, or applied again naming one. A row somebody wrote stands, and is never laid over; one that
    // only says what a card must have is of no stage, and is no reason to leave the gate out.
    let tests = steps.text("tests");
    if !tests.trim().is_empty() && (bare || !staged(steps, &project)?) {
        let rows = tables::gated(&steps.about("gate"), &tests);
        steps.must(
            "first_gate",
            "rows.start",
            json!({ "project": project, "collection": "segments", "rows": rows }),
        )?;
    }
    let arranged = steps.must("arranged", "call", handed(steps, channel.clone(), json!("apply")))?;
    if !seeded {
        let asked = json!({
            "project": project, "channel": channel, "here": arranged.at("/planning"),
            "counted": arranged.at("/working"),
        });
        let there = steps.must("there", "agent.present", asked)?;
        let body = greeting(&shown(&project), &there, &made.text_or("/speaker", ""));
        steps.must("up", "channel.post", json!({ "channel": channel, "body": body }))?;
    } else if moved(&was, &made) {
        let asked = json!({
            "project": project, "channel": channel, "here": arranged.at("/planning"),
            "counted": arranged.at("/working"),
        });
        let there = steps.must("there_now", "agent.present", asked)?;
        let body = moved_here(&shown(&project), &there);
        steps.must("moved", "channel.post", json!({ "channel": channel, "body": body }))?;
        // Said where it was, unless that is archived or gone meanwhile.
        let body = moved_away(&shown(&project), &made.text_or("/name", ""));
        steps.step("moved_from", "channel.post", json!({ "channel": was, "body": body }))?;
    }
    steps.must("kept", "set", json!({ "seeded": true, "channel": channel }))?;
    Some(())
}

/// What is said once, when the fleet is first there: who is in it and
/// what each is for, what to do next, where it is changed, and how the
/// factory's bot is asked what it takes here.
pub fn greeting(project: &str, there: &Did, speaker: &str) -> String {
    let came = there.text_or("/came", "");
    let first = there.text_or("/first", "");
    let count = there.at("/count").as_f64();
    let mut said = format!("The fleet for {project} is up");
    match came.as_str() {
        "both" => said.push_str(&format!(". {first} is here to talk a change over with, and ")),
        "heard" => said
            .push_str(&format!(". {first} is here to talk a change over with, and nobody works cards yet.")),
        "counted" => said.push_str(": "),
        "nobody" => said.push_str(", and nobody is in it yet."),
        _ => {}
    }
    match count {
        Some(1.0) => said.push_str("one agent works cards."),
        Some(many) if many > 1.0 => {
            said.push_str(&format!("{} agents work cards.", there.text_or("/count", "")))
        }
        _ => {}
    }
    if came == "both" || came == "heard" {
        said.push_str("\n\n");
        if there.holds("/alone") {
            said.push_str(&format!("Say what you want changed in this channel and {first} answers"));
        } else if one_heard(there) {
            // Where the fleets of other projects listen here too, naming
            // the project is enough (`kernel::shared`).
            said.push_str(&format!(
                "Begin what you write here with `@` and its name, or name {project}, and {first} answers"
            ));
        } else {
            said.push_str(&format!("Begin what you write here with `@` and its name, and {first} answers"));
        }
        said.push_str("; asked for the plan of a change, it writes one whose tickets become cards.");
    }
    if came == "both" {
        said.push_str(
            " Or add a card to the board yourself and move it to ready: it is worked when its turn comes.",
        );
    }
    if came == "counted" {
        said.push_str("\n\nAdd a card to the board and move it to ready: it is worked when its turn comes.");
    }
    said.push_str(
        "\n\nWho is in the fleet and what they do with a card are two tables of the project, `agents` and \
         `stages`: change a row of either and the fleet follows.",
    );
    said.push_str(&format!("\n\nWrite `@{speaker} help` here for what I take as a command."));
    said
}

/// Whether the channel it kept (by its id, or by its name where a
/// version before kept that) is not the one it is now to report in.
fn moved(was: &Value, made: &Did) -> bool {
    let was = shown(was);
    !was.is_empty() && was != made.text_or("/id", "") && was != made.text_or("/name", "")
}

/// Whether one agent of the fleet takes part where it reports.
fn one_heard(there: &Did) -> bool {
    there.at("/heard").as_array().is_some_and(|heard| heard.len() == 1)
}

/// What is said where the fleet reports from now, applied again with
/// another channel: that it reports there, and who answers there.
pub fn moved_here(project: &str, there: &Did) -> String {
    let first = there.text_or("/first", "");
    let mut said = format!(
        "The fleet for {project} reports here now: what becomes of the cards of its board is said here, each \
         line saying it is {project}'s."
    );
    if first.is_empty() {
        return said;
    }
    if there.holds("/alone") {
        said.push_str(&format!(" Say what you want changed in this channel and {first} answers."));
    } else if one_heard(there) {
        said.push_str(&format!(
            " Begin what you write here with `@{first}`, or name {project}, and {first} answers for {project}."
        ));
    } else {
        said.push_str(&format!(
            " Begin what you write here with `@` and the name of one of {project}'s agents."
        ));
    }
    said
}

/// What is said where the fleet reported until it was moved.
pub fn moved_away(project: &str, to: &str) -> String {
    format!(
        "The fleet for {project} reports in #{to} now, and says nothing more here. This channel can be archived \
         or removed as any other."
    )
}

/// Where it reports, as it kept it.
fn channel(steps: &Steps) -> Value {
    steps.view.kept.get("channel").cloned().unwrap_or(json!(""))
}

/// A row of its tables was added, changed or taken away: the fleet is
/// brought to what they now say, and a row it could not take is said.
fn changed(steps: &mut Steps) -> Option<()> {
    let collection = heard_text(steps, "/data/collection");
    if !["agents", "stages", "segments", "actions"].contains(&collection.as_str()) {
        return Some(());
    }
    let asked = json!(format!("row {}", crate::stage::seq(steps)));
    let again = steps.step("again", "call", handed(steps, channel(steps), asked))?;
    if !again.failed {
        return Some(());
    }
    let asked = json!({
        "topic": heard(steps, "/topic"), "id": heard(steps, "/data/id"), "collection": collection,
        "changed": heard_or(steps, "/data/changed", json!([])),
    });
    let row = steps.must("row", "record.change", asked)?;
    let body = format!(
        "The fleet did not take {}: {}. The rest of the fleet is as it was. Put the row right and the fleet follows.",
        row.text_or("/says", ""),
        crate::stage::reason(&again)
    );
    let said = json!({ "channel": channel(steps), "body": body, "detail": again.error_or("") });
    steps.must("refused", "channel.post", said)?;
    Some(())
}

/// An external agent of the project came, went, or was given a role or another: the fleet is arranged again, since
/// how many look at a card of a review counts those of its role (version 36, card 1345). What arranging says of a
/// row it could not take is said where a row changed; nothing changed here is a row.
fn outside(steps: &mut Steps) -> Option<()> {
    let asked = json!(format!("agent {}", heard_text(steps, "/data/slot")));
    steps.step("again", "call", handed(steps, channel(steps), asked))?;
    Some(())
}

/// A plan was written, or written again: its tickets are added to the
/// board as cards (`std/plan`).
fn planned(steps: &mut Steps) -> Option<()> {
    let folders = heard(steps, "/data/folders").as_array().cloned().unwrap_or_default();
    let in_plans = folders.iter().any(|one| shown(one) == "docs/plans");
    let (kind, change) = (heard_text(steps, "/data/kind"), heard_text(steps, "/data/change"));
    if !in_plans || kind != "md" || change == "removed" {
        return Some(());
    }
    let with = json!({
        "project": steps.about("project"), "path": heard(steps, "/data/path"),
        "ready": steps.text("planned") == "ready", "channel": channel(steps),
        "wrote": heard_or(steps, "/source/actor", json!("")),
    });
    // What goes wrong with a plan it says itself.
    steps.step("tickets", "call", json!({ "blueprint": "std/plan", "with": with }))?;
    Some(())
}

/// What fails in the fleet is said once, by its reason, where it stops.
fn trouble(steps: &mut Steps) -> Option<()> {
    let by = steps.view.by.clone();
    let called_by = shown(&heard_or(steps, "/data/called_by", json!("")));
    let me = shown(steps.view.instance.get("id").unwrap_or(&Value::Null));
    let says = match by.as_str() {
        "trouble" => called_by.is_empty(),
        "let_be" => {
            !called_by.is_empty()
                && crate::stepped::truthy(&heard_or(steps, "/data/let_be", json!(false)))
                && called_by != me
        }
        _ => heard_text(steps, "/data/flow") != "main",
    };
    if !says {
        return Some(());
    }
    let error = heard(steps, "/data/error").clone();
    let why = heard_or(steps, "/data/reason", error.clone());
    let (detail, run) = match by.as_str() {
        "slipped" => (
            json!(format!(
                "{} of {}: {}",
                heard_text(steps, "/data/flow"),
                heard_text(steps, "/data/blueprint"),
                shown(&error)
            )),
            heard_or(steps, "/source/run", json!("")),
        ),
        _ => (error.clone(), heard_or(steps, "/data/run", json!(""))),
    };
    let said = json!({
        "channel": channel(steps), "body": format!("Something in the fleet failed: {}", shown(&why)),
        "detail": detail, "about_run": run,
    });
    steps.must(&by, "channel.post", said)?;
    Some(())
}
