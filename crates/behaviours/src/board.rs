//! `std/board`: a project's board, its cards, its columns and where they
//! are kept, as the shipped blueprint of the same name does it
//! (`blueprints/std/board.bp`, version 15), decided in Rust.
//!
//! A board is a table, `board`, declared here as a plain value word for
//! word what the text declared, its columns the board's settings
//! (`columns`, which the board's settings file says); the kinds a card
//! may be, a table that sits beside the board (`kinds`), given the kinds
//! that ship once and the people's after that (`rows.defaults`); the
//! releases its cards may go out in, a table beside it too (`releases`),
//! which starts with none; and one thing that looks after all its cards
//! (`std/cards`), started once for the board.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, one_of, takes};

pub const NAME: &str = "std/board";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "A project's board: its cards, its columns and where they are kept.";
pub const VERSION: &str = "29";

/// The columns a board starts with, left to right.
pub const COLUMNS: [&str; 5] = ["backlog", "ready", "doing", "review", "done"];

/// The colour each column that ships is drawn in (one of `typed::hues::HUES`),
/// as a card's column is read as progress: waiting grey, ready yellow, being
/// worked blue, in review purple and done green. Declared of the board's
/// `status` wherever it offers the column; a column somebody adds has none,
/// and whoever may change the board's columns may choose another for any
/// (`colours_chosen`), which stands over this.
pub const COLUMN_HUES: [(&str, &str); 5] =
    [("backlog", "grey"), ("ready", "yellow"), ("doing", "blue"), ("review", "purple"), ("done", "green")];

/// The table of the kinds a card of the board may be.
pub const KINDS: &str = "kinds";

/// The table of the releases a card of the board may go out in.
pub const RELEASES: &str = "releases";

/// Where a release stands, in the order it goes through them; one that
/// says none is planned.
pub const STATES: [&str; 3] = ["planned", "staging", "released"];

/// The colours a kind may be drawn in, by name.
pub const COLOURS: [&str; 9] = ["grey", "accent", "amber", "green", "blue", "red", "purple", "rose", "olive"];

/// The kinds a board is given as it is made, each a row of its `kinds`
/// with the word it ships as (`shipped`), which a person does not change:
/// so that one taken away or called something else is never given again,
/// and one a later version adds is offered to a board that was given
/// these and not added to it (`studio::defaults`). Nothing reads what a
/// kind is but which kinds it may be part of (`parents`, `work::nested`),
/// which none of these says: a kind is what people make of it.
pub fn kinds() -> Value {
    json!([
        { "title": "Feature", "description": "A new capability or request", "colour": "purple", "shipped": "feature" },
        { "title": "Task", "description": "A specific piece of work", "colour": "blue", "shipped": "task" },
        { "title": "Bug", "description": "Something isn't working", "colour": "red", "shipped": "bug" },
        { "title": "Issue", "description": "A problem or question to look into", "colour": "amber", "shipped": "issue" },
    ])
}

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
        (
            "kinds",
            "list",
            Some(kinds()),
            "The kinds a card may be that a board made now is given, each a row of its `kinds`; a board that was given kinds before is given none of these, and is offered those it has not had.",
        ),
    ]);
    let takes = one_of(takes, "store", &["local", "files", "service"]);
    let mut meta = meta(
        NAME,
        VERSION,
        DESCRIPTION,
        takes,
        &["collection.ensure", "rows.defaults"],
        &["projects", "board", "records", "blueprints"],
    );
    // Called so where a person sees its process (card 901).
    meta.process_name = "The board".into();
    meta.keeps_nothing = false;
    // What it starts says its own events, whoever applied the board (decision 0060): a board begun under an
    // earlier version says so too, being answered by this program ([`was`]).
    meta.starts = vec![crate::cards::NAME.into()];
    Stands { meta, next }
}

/// The same under the versions before it: before it declared a card's
/// own review policy (16), before where what its worker asks goes (17),
/// before a card had a kind and a card it is part of (18), and before a
/// kind had a description (19), before what a card waits on was named
/// back by the cards it waits on (`blocking`, 20), before a card could
/// go out in one of the board's releases (21), and before its columns that
/// ship were drawn in colours (22), and before a closed card said why it
/// was closed (`closed_as`, `duplicate_of`, 23), before a kind said the
/// kinds a card of it may be part of (`parents`, 24), and before a card
/// said which stages it skips and goes through (`skips`, `through`, 25), and
/// before a card said where its change can be tried (`try`, 26), and before
/// its history said its branch, its commits and where it landed (27), and
/// before it said that a link was taken away in its repository (28). A
/// board applied under one
/// goes on under what it is now: what it lacks is given it as the daemon
/// starts (`setup::kinds`, `setup::released`, `setup::grown`, which pairs
/// `after` with `blocking` and fills it from what the cards wait on, and
/// gives a `status` that says no colours those of the columns that ship).
pub fn was() -> [Stands; 13] {
    ["16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28"].map(|version| {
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
    let project = steps.view.instance.get("project").cloned().unwrap_or(Value::Null);
    // The kinds first: a card's kind names one of them.
    steps.must("kinds", "collection.ensure", kinds_table())?;
    // And the releases a card's release names one of: none to begin with.
    steps.must("releases", "collection.ensure", releases_table())?;
    let board = steps.must("board", "collection.ensure", declared(steps))?;
    let given = json!({ "collection": KINDS, "rows": steps.about("kinds") });
    steps.must("kinds_given", "rows.defaults", given)?;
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

/// The table of the kinds a card may be: what each is called, a line on
/// what it is for, the colour and icon it is drawn with, the kinds a card of it may be part of
/// (its `parents`, the board's hierarchy of card kinds: none is no rule, card 1032), and the word it
/// shipped as, which is the factory's. It is a setting of the board, kept in the journal wherever
/// the cards are kept, so that the board's settings file says it.
pub fn kinds_table() -> Value {
    json!({
        "name": KINDS,
        "title": "Kinds",
        "beside": "board",
        "fields": kind_fields(),
        "views": { "kinds": { "kind": "table" } },
        "history": {
            "record.created": "{actor} added it",
            "record.updated": "{actor} {changes}",
            "record.removed": "{actor} took it away",
        },
    })
}

/// What a kind is made of.
pub fn kind_fields() -> Value {
    json!({
        "title": { "type": "text", "required": true },
        "description": { "type": "text" },
        "colour": { "type": "choice", "of": COLOURS },
        "icon": { "type": "text" },
        // The kinds a card of it may be part of (`work::nested`): none, any.
        "parents": { "type": "records", "of": KINDS },
        "shipped": { "type": "text", "quiet": true, "hidden": true },
    })
}

/// The table of the releases a card may go out in, as issue trackers
/// keep them: what each is called ("0.3.0"), a line on it, the
/// day it is meant for, where it stands, and once it went out, the day it
/// did and the git tag it went out as. A board is given none: its people
/// make them. Nothing in the daemon reads a release: a card names one, and
/// whoever reads the board counts its cards by it.
pub fn releases_table() -> Value {
    json!({
        "name": RELEASES,
        "title": "Releases",
        "beside": "board",
        "fields": release_fields(),
        "views": { "releases": { "kind": "table" } },
        "history": {
            "record.created": "{actor} added it",
            "record.updated": "{actor} {changes}",
            "record.removed": "{actor} took it away",
        },
    })
}

/// What a release is made of.
pub fn release_fields() -> Value {
    json!({
        "title": { "type": "text", "required": true },
        "description": { "type": "text" },
        "state": { "type": "choice", "of": STATES, "unsaid": "planned" },
        "target": { "type": "date" },
        "released": { "type": "date" },
        "tag": { "type": "text" },
    })
}

/// What a card is made of, on a board of these `columns`, as
/// `collection.ensure` takes its fields.
pub fn fields(columns: Value) -> Value {
    let hidden = || json!({ "type": "list", "quiet": true, "hidden": true });
    let offered = |column: &str| columns.as_array().is_some_and(|all| all.iter().any(|one| one == column));
    let hues: serde_json::Map<String, Value> = COLUMN_HUES
        .iter()
        .filter(|(column, _)| offered(column))
        .map(|(column, hue)| (column.to_string(), json!(hue)))
        .collect();
    json!({
        "title": { "type": "text", "required": true },
        "body": { "type": "text" },
        "status": { "type": "choice", "of": columns, "required": true, "colours": hues },
        "assignee": { "type": "actor" },
        "labels": { "type": "list" },
        "due": { "type": "date" },
        "moved": hidden(),
        "pressed": hidden(),
        "sent": { "type": "text", "quiet": true, "hidden": true },
        "given": { "type": "number", "quiet": true, "hidden": true },
        "put_back": hidden(),
        // Its own review policy, over its column's, a field at a time.
        "seats": { "type": "number" },
        "needed": { "type": "number" },
        "picks": { "type": "text", "suggests": ["first", "turn", "least", "rank"] },
        "seating": { "type": "text", "suggests": ["together", "each"] },
        "decides": { "type": "text", "suggests": ["all", "enough"] },
        // Where what its worker asks or reports for a person goes, over its
        // column's, a field at a time (`deciding::asks`): set on a card
        // where it is to go otherwise, and so no column of a view by default.
        "asks_first": { "type": "text", "suggests": ["card", "channel"], "hidden": true },
        "asks_wait": { "type": "text", "suggests": ["1h", "never"], "hidden": true },
        "asks_then": { "type": "text", "suggests": ["channel", "nowhere"], "hidden": true },
        "asks_lead": { "type": "text", "suggests": ["on", "off"], "hidden": true },
        // Where its change can be tried, shown right above Approve and Send
        // back (`typed::tried`): a web address, and what to call it.
        "try": { "type": "text", "hidden": true },
        // The stages it passes through untouched, and those it goes through
        // whatever their rows say of the cards they are for, each by its
        // title or column (`deciding::passing`, card 1145): set on a card
        // whose way is to differ, and so no column of a view by default.
        "skips": { "type": "list", "hidden": true },
        "through": { "type": "list", "hidden": true },
        // Who is on it and what each does there, set in its Members tab
        // alone (so no form has a place for it), and said in its history in
        // the words of what changed.
        "members": { "type": "list", "quiet": true, "hidden": true },
        "question": { "type": "text", "quiet": true },
        "asker": { "type": "text", "quiet": true, "hidden": true },
        "plan": { "type": "text", "quiet": true },
        // What kind of card it is, of the board's own kinds; and the card
        // it is part of, any card of the board, whose parts it is among.
        "kind": { "type": "record", "of": KINDS },
        "part_of": { "type": "record", "of": "board" },
        // The release it is to go out in, at most one, of the board's own:
        // its own, whatever the card it is part of goes out in.
        "release": { "type": "record", "of": RELEASES },
        "waiting": { "type": "text", "quiet": true },
        "rung": hidden(),
        "rounds": { "type": "number", "quiet": true },
        "taken": { "type": "text", "quiet": true, "hidden": true },
        "again": hidden(),
        "at": hidden(),
        // The cards it waits on, done before it is begun, its dependencies
        // (`typed::depends`), each of which names it back in `blocking`;
        // and the cards it is a fix for, which a comparison counts by
        // (`card.fixed`).
        "after": { "type": "records", "of": "board", "reverse": "blocking", "depends": true },
        "blocking": { "type": "records", "of": "board", "reverse": "after" },
        "priority": { "type": "choice", "of": ["urgent", "high", "normal", "low"], "unsaid": "normal" },
        "fixes": { "type": "records", "of": "board" },
        // Why it was closed, once it is in the last column, and the card it
        // duplicates where it is a duplicate (`typed::closing`, whose
        // `REASONS` these are): let go of as it is moved out of it.
        // Hidden, so no column of a view to begin with: a closed card's face
        // and form say them.
        "closed_as": {
            "type": "choice",
            "of": ["completed", "not-planned", "duplicate"],
            "labels": { "completed": "Completed", "not-planned": "Not planned", "duplicate": "Duplicate" },
            "hidden": true,
        },
        "duplicate_of": { "type": "record", "of": "board", "hidden": true },
    })
}

/// A card's journey across the board, each a line of its history.
pub fn history() -> Value {
    json!({
        "board.item.created": "{actor} added it to {status}",
        "board.item.created.restored": "{actor} gave it back from the Trash, to {status}",
        "board.item.moved": "{actor} moved it from {from} to {to}[ as {closed}][, saying: {note}][, giving it more rounds: {given}]",
        "board.item.updated": "{actor} {changes}",
        "board.item.updated.due": "changed its due date from {was} to {now}",
        "board.item.updated.try": "changed where it can be tried from {was} to {now}",
        "board.item.updated.after.added": "now waits on {added}",
        "board.item.updated.after.taken": "no longer waits on {taken}",
        "board.item.updated.blocking.added": "now blocks {added}",
        "board.item.updated.blocking.taken": "no longer blocks {taken}",
        "board.item.blocked": "{actor} moved it to {to} while it waits on {waits}, not done yet",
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
        "agent.turn.again": "{actor}'s program met {file} as it was being written, and was tried again a moment later",
        "card.branched": "its branch {branch} was made",
        "card.committed": "{by} committed {short}: {subject}[, after {more} more]",
        "card.landed": "it landed on {branch} as {short}[, the last of {count}]",
        "card.pushed": "its branch {branch} was sent to {remote}",
        "card.proposed": "a pull request was opened for it: {url}",
        "card.unkept": "what was changed could not be committed: {why}",
        "place.unlinked": "a link was where git keeps a file of its own ({at}), as a program that works there may leave one: it was taken away before git wrote there",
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
