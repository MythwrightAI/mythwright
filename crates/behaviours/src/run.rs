//! `std/run`: a command of the project's own, run for one card where its
//! work is, as the shipped blueprint of the same name does it
//! (`blueprints/std/run.bp`, version 8), decided in Rust: a segment, one
//! small thing a stage does with a card, named in a row of the project's
//! `segments`.
//!
//! It ends in a word: `on`, the command passed; `back`, it did not and the
//! card goes back with the end of what was printed; `left`, it did not and
//! its row says such a card is left for a person, or no command was said.
//! Still running past `warn_after`, it says so of the card (`card.slow`),
//! once, and the command goes on. Each decision's key is the text's step's
//! name, and the command's is watched as the text's is.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Did, Stands, Steps, ended, meta, one_of, takes};

pub const NAME: &str = "std/run";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Runs a command of the project's own for one card, where its work is.";
pub const VERSION: &str = "9";

pub fn behaviour() -> Stands {
    let text = |default: &str| Some(json!(default));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card."),
        ("title", "text", text(""), "What the card is called."),
        ("labels", "text", text(""), "The labels it holds, with a comma between."),
        ("command", "text", text(""), "The command, run by a shell where `in` says."),
        ("in", "text", text("card"), "Where the command is run: `card` or `project`."),
        ("record_to", "text", text(""), "A table of the project each run of the command is kept in."),
        ("warn_after", "text", text(""), "How long the command may run before somebody is told, as `20m`."),
        ("asking", "text", text(""), "Which coming of the card this is."),
        ("worktree", "flag", Some(json!(false)), "Whether the card is worked in a place of its own."),
        (
            "fails",
            "text",
            text("back"),
            "What becomes of a card whose command did not pass: `back` or `left`.",
        ),
        (
            "tail",
            "int",
            Some(json!(1200)),
            "How many characters of the end of what a command that did not pass printed its card goes back \
             with.",
        ),
    ]);
    let takes = one_of(takes, "in", &["card", "project"]);
    let takes = one_of(takes, "fails", &["back", "left"]);
    let does = [
        "place.changed",
        "segments.where",
        "shell",
        "segments.ran",
        "place.head",
        "segments.recorded",
        "record.add",
    ];
    Stands { meta: meta(NAME, VERSION, DESCRIPTION, takes, &does, &["shell", "projects", "records"]), next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match ran(&mut steps) {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

fn ran(steps: &mut Steps) -> Option<Value> {
    let (item, project, command) = (steps.text("item"), steps.text("project"), steps.text("command"));
    let (title, warn_after, record_to) =
        (steps.text("title"), steps.text("warn_after"), steps.text("record_to"));
    let place = steps.step("where", "place.changed", json!({ "item": item, "stat": false }))?;
    let at = steps.must(
        "at",
        "segments.where",
        json!({
            "item": item, "command": command, "in": steps.about("in"), "dir": place.text_or("/dir", ""),
            "there": place.or("/there", json!(true)), "worktree": steps.about("worktree"),
        }),
    )?;
    let mut ran = Did::skipped();
    if !command.is_empty() && at.holds("/runs") {
        let env = json!({ "CARD": item, "CARD_TITLE": title, "CARD_LABELS": steps.text("labels") });
        // Still running past its time: said of the card, and nothing stops.
        let watch = match warn_after.is_empty() {
            true => Value::Null,
            false => json!([{ "after": warn_after, "emit": {
                "topic": "card.slow", "card": item, "project": project, "title": title, "command": command,
                "after": warn_after, "running_ms": "${self.duration_ms}", "asking": steps.text("asking"),
            } }]),
        };
        let with = json!({ "run": command, "cwd": at.at("/dir"), "env": env });
        ran = steps.step_with("ran", "shell", with, Value::Null, watch)?;
    }
    let printed = |path: &str| ran.text_or(path, "");
    let mut asked = json!({
        "item": item, "command": command, "ok": ran.ok, "fails": steps.about("fails"),
        "printed": printed("/stdout"), "also": printed("/stderr"), "why": ran.error.clone().unwrap_or_default(),
        "unrun": at.at("/why"),
    });
    // As much of what it printed as the row says, where it says.
    if steps.int("tail") > 0 {
        asked["tail"] = steps.about("tail");
    }
    let comes = steps.must("comes", "segments.ran", asked)?;
    if !record_to.is_empty() && ran.ran() {
        let dir = at.at("/dir").clone();
        let head = steps.step("head", "place.head", json!({ "item": item, "dir": dir }))?;
        let row = steps.must(
            "row",
            "segments.recorded",
            json!({
                "item": item, "command": command, "ok": ran.ok, "code": ran.or("/code", json!("")),
                "duration_ms": ran.or("/duration_ms", json!(0)), "printed": printed("/stdout"),
                "also": printed("/stderr"), "why": ran.error.clone().unwrap_or_default(),
                "commit": head.text_or("/commit", ""),
            }),
        )?;
        // A run is known by its id, when it began and the card, and sorted by it.
        let declaring = json!({
            "title": { "type": "text", "indexed": true },
            "day": { "type": "date" },
            "time": { "type": "text" },
            "card": { "type": "record", "of": "board" },
            "result": { "type": "choice", "of": ["passed", "failed"] },
            "code": { "type": "number" },
            "seconds": { "type": "number" },
            "command": { "type": "text" },
            "commit": { "type": "text" },
            "printed": { "type": "text", "hidden": true },
        });
        let kept = json!({
            "collection": record_to, "fields": row.at("/row"), "by_hand": false, "declaring": declaring,
        });
        steps.step("kept", "record.add", kept)?;
    }
    Some(json!({ "came": comes.at("/came"), "says": comes.at("/says") }))
}
