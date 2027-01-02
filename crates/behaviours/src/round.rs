//! `std/lane-round`: one round of a card where it is worked, as the
//! shipped blueprint of the same name does it
//! (`blueprints/std/lane-round.bp`, version 15), decided in Rust; and the
//! going through its list that the text hands to `std/through`, which
//! calls itself once a thing, is this behaviour's own: it asks what comes
//! next (`segments.next`), calls it, and asks again, under its card, so no
//! tree grows a level a thing.
//!
//! The card waits on the cards it is after and for its place in the pool,
//! is taken, and the things done with it there are done one after another
//! (`std/work`, `std/keep`, `std/send` and whatever the project's
//! `segments` lays between); then it is handed on, left for a person with
//! why, or waits on what its agent asked. A round that fails leaves its
//! card for a person, as the text's `on_fail` does (the meta's).
//!
//! The usual three are the behaviours that stand in for those texts. A row
//! of `segments` still names whichever it names, text or behaviour: each
//! takes the same settings and ends in the same words, so the list cannot
//! tell. Each decision's key is the text's step's name, and each thing
//! done is called under the name the text calls it by
//! (`segment-<card>-<nth>`), so an agent's turn in hand is found again.

use behaviour::View;
use serde_json::{Map, Value, json};

use crate::stepped::{
    Did, SEGMENT_CELLS, Stands, Steps, ended, meta, naming_in, number, one_of, shown, takes, truthy,
};

pub const NAME: &str = "std/lane-round";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "One round of a card where it is worked: each thing its stage does with it, one after another.";
pub const VERSION: &str = "18";

pub fn behaviour() -> Stands {
    let (text, int, flag) = (
        |default: &str| Some(json!(default)),
        |default: i64| Some(json!(default)),
        |on: bool| Some(json!(on)),
    );
    let list = || Some(json!([]));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card's id."),
        ("channel", "text", text(""), "Where to report; nowhere if empty."),
        (
            "posts",
            "text",
            text("turn"),
            "Who says what its agent ends with and what the round leaves for a person: `turn`, its agent's \
             turn and the round, in `channel`, as always; `card` or `channel`, whatever asked for the round, \
             on the card first or in the channel first, from what the round gives out.",
        ),
        ("agent", "text", text(""), "Which agent; whoever the card's conversation was held with, if empty."),
        ("role", "text", text(""), "With no `agent` named: the role the card is worked by."),
        (
            "after_restart",
            "text",
            text("again"),
            "What becomes of the turn at a restart: `again` or `leave`.",
        ),
        (
            "restarts",
            "int",
            int(3),
            "How many times at most the daemon may be started again in the same work.",
        ),
        (
            "refused_means",
            "text",
            text("note"),
            "Where its agent was refused something: `note` or `blocked`.",
        ),
        ("finish", "list", list(), "How a card is finished here, as the stage's row says."),
        ("later", "list", list(), "With `finish`: what somebody else checks after its agent."),
        ("lasts", "text", text(""), "How long its agent's turn may take, as `45m`."),
        (
            "again_most",
            "int",
            int(1),
            "How often at most its agent is given it again for being nearly done, or for its time running out.",
        ),
        (
            "branch",
            "text",
            text(""),
            "What the card's branch is called, a template of `${item}` and `${title}`.",
        ),
        ("picks", "text", text("first"), "For a card's first round: which of the role's agents takes it."),
        ("push", "flag", flag(false), "Send the lane's branch to the repository's remote when it is done."),
        ("remote", "text", text("origin"), "The remote the branch is sent to, and asked with `fetch`."),
        ("key", "text", text(""), "A secret the factory keeps that the remote is asked and sent to with."),
        ("fetch", "flag", flag(false), "Ask the remote first when the card's place is made."),
        ("base", "text", text(""), "With `fetch`: the branch on the remote that new work is cut from."),
        ("worktree", "flag", flag(true), "Work in a git worktree of the card's own."),
        ("dir", "text", text(""), "A place the card already has: with it, none is made."),
        ("from", "text", text("ready"), "The column the card is taken from when its turn comes."),
        ("to", "text", text("review"), "The column the card goes to when its agent has finished."),
        ("back", "flag", flag(false), "The card was sent back from review."),
        (
            "note",
            "text",
            text(""),
            "What was said when it was sent back, or as it was put where it is worked.",
        ),
        ("answer", "flag", flag(false), "What was said is the answer to what the agent asked."),
        ("resumed", "flag", flag(false), "The card was in hand when the stage that had it was stopped."),
        ("unkept", "flag", flag(false), "The card is given again because its work could not be committed."),
        ("tries", "int", int(0), "How many times the card has been given again for that."),
        ("most", "int", int(2), "How many times a card is given again for that, before a person has it."),
        ("most_done", "int", int(6), "How many things at most are done in one round."),
        (
            "most_of",
            "text",
            text(""),
            "The record that says that, for the sentence that says how to raise it.",
        ),
        ("pool", "text", text(""), "The pool this round takes a place in before it begins."),
        ("place", "text", text(""), "The pool in which a place was already taken for the card, by its id."),
        ("asking", "text", text(""), "Which round of the card this is, in a word of whatever asks for it."),
        ("heard", "int", int(-1), "Which of the card's moves this round is told of, by the move's count."),
        ("segments", "list", list(), "The rows of the project's `segments`, as whoever asks read them."),
        ("of", "table", Some(json!({})), "Which of those rows are this round's list."),
        ("at", "list", list(), "Where in the list the card was when its agent asked."),
    ]);
    let takes = crate::turn::agent_choices(takes);
    let takes = naming_in(takes, "segments", SEGMENT_CELLS);
    let takes = one_of(takes, "refused_means", &["note", "blocked"]);
    let takes = one_of(takes, "posts", &["turn", "card", "channel"]);
    let does = [
        "board.get",
        "board.move",
        "board.update",
        "work.held",
        "segments.next",
        "channel.post",
        "place.changed",
        "place.head",
    ];
    let mut meta = meta(
        NAME,
        VERSION,
        DESCRIPTION,
        takes,
        &does,
        &["board", "channels", "agents", "shell", "projects", "secrets:use", "blueprints"],
    );
    // A round that fails leaves its card where it is for a person, and the
    // card says so, as one that ends without handing it on does.
    let left = json!({ "again": ["left", "${ run.error ?? 'its round failed' }"] });
    meta.on_fail = vec![json!({ "do": "board.update", "with": { "id": "${params.item}", "fields": left } })];
    Stands { meta, next }
}

/// The same under the versions before whatever asks for a round could say
/// what its agent ends with itself (16), and before it said, as it hands its
/// card on, the stage whose list it went through (17, which its stage's
/// guards let by): asked for under either, it is as now.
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
    match round(&mut steps) {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

/// What a round gives where it ended before its list was gone through.
fn early() -> Value {
    said(&Did::skipped())
}

fn round(steps: &mut Steps) -> Option<Value> {
    let (item, project, from) = (steps.text("item"), steps.text("project"), steps.text("from"));
    let (pool, place_taken, channel) = (steps.text("pool"), steps.text("place"), steps.text("channel"));
    let planned = steps.must("planned", "board.get", json!({ "id": item }))?;
    // A card that waits on others is not begun until each of them is done.
    if truthy(&planned.or("/more/after", json!([]))) && place_taken.is_empty() {
        let waited = json!({
            "event": "after.clear",
            "where": format!("event.data.card == {}", Value::from(item.clone())),
            "say": { "topic": "after.asked", "card": item, "project": project },
        });
        steps.must("due", "wait", waited)?;
    }
    // Its turn, asked for as the wait begins to listen.
    let mut place = Did::skipped();
    if !pool.is_empty() {
        let asked = json!({ "topic": "pool.asked", "pool": pool, "about": item });
        let waited = crate::stage::place_waited(&steps.view.instance, asked);
        place = steps.must("place", "wait", waited)?;
    }
    if place.holds("/event/data/waited") {
        steps.must("taken", "emit", json!({ "topic": "card.taken", "card": item, "project": project }))?;
    }
    let card = steps.must("card", "board.get", json!({ "id": item }))?;
    // A card taken out of the way while it waited its turn is not worked.
    let status = card.text_or("/status", "");
    if status != from && status != "doing" {
        return Some(early());
    }
    let heard = steps.about("heard");
    let held = |card: &Did| {
        json!({
            "status": card.at("/status"), "from": from, "doing": "doing",
            "moved": card.or("/moved", json!([])), "heard": heard,
        })
    };
    let still = steps.must("still", "work.held", held(&card))?;
    // A card somebody has moved since this round was told of it is no
    // longer the round's.
    match still.at("/came").as_str() {
        Some("gone") => return Some(early()),
        Some("take") => {
            steps.must("claim", "board.move", json!({ "id": item, "to": "doing" }))?;
        }
        _ => {}
    }
    let first = steps.must("first", "segments.next", first_asked(steps, &card))?;
    let mut answer = first.out.clone();
    let mut gave = Value::Null;
    if first.holds("/calls") {
        gave = called(steps, "one", &answer)?;
    }
    // A place the round took for itself is given back as soon as the first
    // thing has been done.
    if !pool.is_empty() && place_taken.is_empty() {
        steps.must("free", "emit", json!({ "topic": "pool.released", "pool": pool, "as": "" }))?;
    }
    let after = |was: &Value, gave: &Value| json!({ "item": item, "found": true, "here": from, "was": was, "gave": gave });
    answer = steps.must("second", "segments.next", after(&answer, &gave))?.out;
    // The rest of the list, a thing at a time, each called under the name
    // the text calls it by and asked after as the text asks.
    while truthy(&answer["calls"]) {
        let nth = number(&answer["nth"]);
        gave = called(steps, &format!("segment-{nth}"), &answer)?;
        answer = steps.must(&format!("after-{nth}"), "segments.next", after(&answer, &gave))?.out;
    }
    let last = steps.must(
        "last",
        "segments.next",
        json!({ "item": item, "found": true, "here": from, "was": answer, "last": true }),
    )?;
    let came = last.text_or("/came", "");
    let says = last.text_or("/says", "");
    // Where whatever asked for the round says it, the round says nothing.
    let posts = steps.text("posts");
    let posted = !matches!(posts.as_str(), "card" | "channel");
    if came == "left" && posted && !channel.is_empty() && !says.is_empty() {
        steps.step("told", "channel.post", json!({ "channel": channel, "body": says }))?;
    }
    // The card as it is when it is to be handed on, and whether it is still
    // as this round has it.
    if came == "on" {
        let now = steps.step("now", "board.get", json!({ "id": item }))?;
        if now.ok {
            let mine = steps.must("mine", "work.held", held(&now))?;
            if mine.at("/came").as_str() == Some("mine") {
                // It went through its stage's list to its end: said, so that the stage's guards let it by, with the
                // commit its work is at where a row of its stage guards a column, for what checks that what
                // passed is what went on (`std/ready`).
                let listed = steps.about("of").get("stage").cloned().unwrap_or(Value::Null);
                let mut moved = json!({ "id": item, "to": steps.text("to"), "listed": listed });
                if guarded(&steps.about("segments"), &listed) {
                    let place =
                        steps.step("where-on", "place.changed", json!({ "item": item, "stat": false }))?;
                    let dir = place.text_or("/dir", "");
                    let head = steps.step("commit-on", "place.head", json!({ "item": item, "dir": dir }))?;
                    moved["commit"] = json!(head.text_or("/commit", ""));
                }
                steps.must("review", "board.move", moved)?;
            }
        }
    }
    // A round that ends with its card neither handed on nor to be given to
    // its agent again leaves it in doing, and the card says so.
    let fields = |fields: Value| json!({ "id": item, "fields": fields });
    if came == "left" {
        steps.step("leaves", "board.update", fields(json!({ "again": ["left", last.at("/why")] })))?;
    }
    if came == "asks" {
        steps.step("waits", "board.update", fields(json!({ "again": ["asked", ""] })))?;
        steps.step("asked_at", "board.update", fields(json!({ "at": last.at("/at") })))?;
    }
    let mut gave = said(&last);
    gave["posts"] = json!(if posted { "turn".to_string() } else { posts });
    Some(gave)
}

/// Whether a row of the stage `stage` guards a column (its `guards` says one).
fn guarded(rows: &Value, stage: &Value) -> bool {
    rows.as_array().into_iter().flatten().any(|row| {
        &row["stage"] == stage && row["guards"].as_str().is_some_and(|column| !column.trim().is_empty())
    })
}

/// Calls the thing `answer` says is next for the card, under the name the
/// text calls it by, and gives what it gave. One that fails fails the
/// round, as the text's does.
fn called(steps: &mut Steps, key: &str, answer: &Value) -> Option<Value> {
    let item = steps.text("item");
    let mut with = Map::new();
    with.insert("project".into(), steps.about("project"));
    with.insert("item".into(), Value::from(item.clone()));
    if let Some(given) = answer["with"].as_object() {
        with.extend(given.clone());
    }
    let nth = number(&answer["nth"]);
    let decided = json!({
        "blueprint": shown(&answer["name"]), "as": format!("segment-{item}-{nth}"), "with": with,
    });
    Some(steps.must(key, "call", decided)?.out)
}

/// What the first of the list is asked with: the usual three and the rows
/// as they are laid into them, or, where the card was answered, the one
/// that asked; and all that is begun with it.
fn first_asked(steps: &Steps, card: &Did) -> Value {
    let about = |name: &str| steps.about(name);
    json!({
        "rows": about("segments"),
        "usual": [
            { "order": 10, "does": crate::work::NAME },
            { "order": 20, "does": crate::keep::NAME },
            { "order": 30, "does": crate::send::NAME, "only": about("push") },
        ],
        "of": about("of"),
        "item": about("item"),
        "labels": card.or("/labels", json!([])),
        "part_of": card.text_or("/more/part_of", ""),
        "found": true,
        "status": "doing",
        "here": about("from"),
        "doing": "doing",
        "begin": true,
        "asking": true,
        "through": true,
        "answer": about("answer"),
        "at": about("at"),
        "given": about("tries"),
        "most_given": about("most"),
        "most_done": about("most_done"),
        "most_of": steps.text("most_of"),
        "own": {
            "posts": steps.text("posts"),
            "role": steps.text("role"),
            "picks": steps.text("picks"),
            "after_restart": steps.text("after_restart"),
            "restarts": about("restarts"),
            "refused_means": steps.text("refused_means"),
            "finish": about("finish"),
            "later": about("later"),
            "lasts": steps.text("lasts"),
            "again_most": about("again_most"),
            "branch": steps.text("branch"),
            "fetch": about("fetch"),
            "remote": steps.text("remote"),
            "base": steps.text("base"),
            "key": steps.text("key"),
        },
        "journey": {
            "channel": steps.text("channel"),
            "title": card.text_or("/title", ""),
            "agent": steps.text("agent"),
            "worktree": about("worktree"),
            "dir": steps.text("dir"),
            "back": about("back"),
            "note": steps.text("note"),
            "answer": about("answer"),
            "resumed": about("resumed"),
            "unkept": about("unkept"),
            "tries": about("tries"),
            "most": about("most"),
            "place": steps.text("place"),
            "asking": steps.text("asking"),
        },
    })
}

/// What the round came to: the word the list ended with, and what goes
/// with it.
fn said(last: &Did) -> Value {
    let came = last.at("/came").as_str().unwrap_or_default();
    json!({
        // Whether the round got as far as giving its place back.
        "available": last.at("/journey/available"),
        "asked": came == "asks",
        // Who asked and what, for whatever asked for this round to say.
        "asker": last.text_or("/asker", ""),
        "question": last.text_or("/question", ""),
        // Whether the card is to be given to its agent again, and what it
        // is to be told.
        "again": came == "back",
        "why": last.text_or("/says", ""),
        "back": last.or("/back", json!(false)),
        // Whether the card is left for a person, and why.
        "left": came == "left",
        "leaves": last.text_or("/why", ""),
        "left_as": last.text_or("/journey/left_as", ""),
        // What is said of it for a person, for whatever says it: the
        // sentence for where the work is reported, and who worked it and
        // what its agent ended with (`report`, which `std/work` gives and
        // a turn after it does not).
        "says": last.text_or("/says", ""),
        "by": last.text_or("/journey/by", ""),
        "reply": last.text_or("/journey/report", ""),
        // And what other agents' turns in the list reported, each its own.
        "reported": last.or("/journey/reported", json!([])),
    })
}
