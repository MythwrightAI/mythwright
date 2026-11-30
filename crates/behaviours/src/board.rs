//! `std/board`: a project's board, its cards, its columns and where they
//! are kept, as the shipped blueprint of the same name does it
//! (`blueprints/std/board.bp`, version 15), decided in Rust.
//!
//! A board is a table, `board`, declared here as a plain value word for
//! word what the text declared, its columns the board's settings
//! (`columns`, which the board's settings file says); and one thing that
//! looks after all its cards (`std/cards`), started once for the board.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, one_of, takes};

pub const NAME: &str = "std/board";
pub const VERSION: &str = "18";

/// The columns a board starts with, left to right.
pub const COLUMNS: [&str; 5] = ["backlog", "ready", "doing", "review", "done"];

pub fn behaviour() -> Stands {
    let takes = takes(&[
        ("columns", "list", Some(json!(COLUMNS)), "The columns, left to right."),
        (
            "store",
            "text",
            Some(json!("local")),
            "Where the cards are kept: `local`, `files`, or `service`, a store service at `database`.",
        ),
        ("database", "text", Some(json!("")), "For `store: service`, the address of the store service."),
    ]);
    let takes = one_of(takes, "store", &["local", "files", "service"]);
    let mut meta = meta(NAME, VERSION, takes, &["collection.ensure"], &["projects", "board", "blueprints"]);
    meta.keeps_nothing = false;
    Stands { meta, next }
}

/// The same under the versions before it declared a card's own review
/// policy (16) and where what its worker asks goes (17): a board applied
/// under either goes on under what it is now.
pub fn was() -> [Stands; 2] {
    ["16", "17"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was
    })
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match made(&mut steps) {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

fn made(steps: &mut Steps) -> Option<Value> {
    let board = steps.must("board", "collection.ensure", declared(steps))?;
    let project = steps.view.instance.get("project").cloned().unwrap_or(Value::Null);
    let cards = json!({ "blueprint": crate::cards::NAME, "as": "cards", "with": { "project": project } });
    steps.must("cards", "start", cards)?;
    Some(
        json!({ "columns": steps.about("columns"), "store": board.at("/store"), "database": board.at("/at") }),
    )
}

/// The table a card is a row of, and the ways it is laid out.
fn declared(steps: &Steps) -> Value {
    json!({
        "name": "board",
        "store": steps.about("store"),
        "at": steps.about("database"),
        "model": "card",
        "fields": fields(steps.about("columns")),
        "views": {
            "board": { "kind": "board", "by": "status" },
            "order": { "kind": "order", "by": "after", "done": "status", "group": "part_of" },
        },
        "history": history(),
    })
}

/// What a card is made of, on a board of these `columns`, as
/// `collection.ensure` takes its fields.
pub fn fields(columns: Value) -> Value {
    let hidden = || json!({ "type": "list", "quiet": true, "hidden": true });
    json!({
        "title": { "type": "text", "required": true },
        "body": { "type": "text" },
        "status": { "type": "choice", "of": columns, "required": true },
        "assignee": { "type": "actor" },
        "labels": { "type": "list" },
        "due": { "type": "date" },
        "moved": hidden(),
        "pressed": hidden(),
        "sent": { "type": "text", "quiet": true, "hidden": true },
        "given": { "type": "number", "quiet": true, "hidden": true },
        // Its own review policy, over its column's, a field at a time.
        "seats": { "type": "number" },
        "needed": { "type": "number" },
        "picks": { "type": "text", "suggests": ["first", "turn", "least", "rank"] },
        "seating": { "type": "text", "suggests": ["together", "each"] },
        "decides": { "type": "text", "suggests": ["all", "enough"] },
        // Where what its worker asks or reports for a person goes, over its
        // column's, a field at a time (`deciding::asks`).
        "asks_first": { "type": "text", "suggests": ["card", "channel"] },
        "asks_wait": { "type": "text", "suggests": ["1h", "never"] },
        "asks_then": { "type": "text", "suggests": ["channel", "nowhere"] },
        "asks_lead": { "type": "text", "suggests": ["on", "off"] },
        // Who is on it and what each does there, set in its Members tab
        // alone (so no form has a place for it), and said in its history in
        // the words of what changed.
        "members": { "type": "list", "quiet": true, "hidden": true },
        "question": { "type": "text", "quiet": true },
        "asker": { "type": "text", "quiet": true, "hidden": true },
        "plan": { "type": "text", "quiet": true },
        "part_of": { "type": "text", "quiet": true },
        "waiting": { "type": "text", "quiet": true },
        "rung": hidden(),
        "rounds": { "type": "number", "quiet": true },
        "taken": { "type": "text", "quiet": true, "hidden": true },
        "again": hidden(),
        "at": hidden(),
        // The cards it waits on, done before it is begun; and the cards it
        // is a fix for, which a comparison counts by (`card.fixed`).
        "after": { "type": "records", "of": "board" },
        "priority": { "type": "choice", "of": ["urgent", "high", "normal", "low"], "unsaid": "normal" },
        "fixes": { "type": "records", "of": "board" },
    })
}

/// A card's journey across the board, each a line of its history.
pub fn history() -> Value {
    json!({
        "board.item.created": "{actor} added it to {status}",
        "board.item.created.restored": "{actor} gave it back from the Trash, to {status}",
        "board.item.moved": "{actor} moved it from {from} to {to}[, saying: {note}][, giving it more rounds: {given}]",
        "board.item.updated": "{actor} {changes}",
        "board.item.updated.due": "changed its due date from {was} to {now}",
        "board.item.updated.after.added": "now waits on {added}",
        "board.item.updated.after.taken": "no longer waits on {taken}",
        "board.item.updated.fixes.added": "now fixes {added}",
        "board.item.updated.fixes.taken": "no longer fixes {taken}",
        "board.item.removed": "{actor} took it away",
        "board.item.pressed": "{actor} {did}",
        "board.item.held": "it waits in {status} for {waits} to be pressed",
        "board.item.*": "",
        "record.reworded": "its {field}, the number {was}, came to be {now}",
        "record.commented": "{actor} said: {body}",
        "record.attached": "{actor} attached {name}",
        "record.attached.restored": "{actor} gave {name} back from the Trash",
        "record.detached": "{actor} took away {name}[, moving it to {into}]",
        "record.asked": "{actor} asked to change its {cells}[: {why}]",
        "record.ask.declined": "{actor} declined a change of it[: {why}]",
        "card.finished": "it reached {stage}",
        "card.asked": "{asker} asked: {question}",
        "card.answered": "that answered what {asker} asked",
        "card.planned": "{agent} said how it is to be done",
        "card.waiting": "it waits its turn: {what}",
        "card.taken": "its turn came",
        "card.freed": "what it waited on is done",
        "card.contested": "{said}",
        "card.merged": "its branch {branch} was merged into the project's[ as {by} passed it]",
        "card.unmerged": "it was passed by hand, and its branch {branch} was not merged",
        "card.approved": "{by} approved it[: {words}]",
        "card.worked": "{agent} worked on it[, and its program was refused {refused}][, started as `{permission}`][. {change}]",
        "card.went_on": "the daemon was stopped while {agent} had it, and {agent} went on with it",
        "card.pushed": "its branch {branch} was sent to {remote}",
        "card.proposed": "a pull request was opened for it: {url}",
        "card.unkept": "what was changed could not be committed: {why}",
        "card.left": "it was left for a person[, having been sent back {rounds} times][: {why}]",
        "card.waits": "{why}",
        "card.council": "{said}",
        "card.marked": "{by} marked it: {mark}[ ({counted})][: {words}]",
        "card.slow": "its command was still running after {after}",
        "card.reverted": "{by} reverted its work",
        "card.fixed": "{by} says it fixes it",
        "card.*": "",
    })
}
