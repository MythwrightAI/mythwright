//! `std/cards`: what the cards of a board can do beyond being moved, as
//! the shipped blueprint of the same name does it
//! (`blueprints/std/cards.bp`, version 7), decided in Rust: hold a
//! question, say why they wait, count how often they were sent back, and
//! wait on other cards.
//!
//! It stands, one for a board, and is asked once for each thing it hears,
//! under the name the text's handler had, what is heard of one card taking
//! its turn by that card. It keeps nothing: what a card keeps is on its
//! own row, and what any of it means is asked of the board (`board.came`,
//! `board.said`, `board.waits`, `board.after`, `board.held`), each a step,
//! since each reads the rows.

use behaviour::{Meta, View};
use serde_json::{Value, json};

use crate::stage::{Handler, handler, heard, heard_or, heard_text, its_own};
use crate::stepped::{Did, Stands, Steps, ended, one_of, shown, takes};

pub const NAME: &str = "std/cards";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "What the cards of a board can do beyond being moved: hold a question, say why they wait, and count how often they were sent back.";
pub const VERSION: &str = "9";

fn heard_by() -> Vec<Handler> {
    let project = || json!({ "project": "${params.project}" });
    vec![
        handler("moved", "board.item.moved", project()).by("${event.data.id}"),
        handler("asked", "card.asked", project()).by("${event.data.card}"),
        handler("said", "record.commented", json!({ "project": "${params.project}", "collection": "board" }))
            .by("${event.data.id}"),
        handler("waits", "pool.waiting", project()).by("${event.data.about}"),
        handler("taken", "card.taken", project()).by("${event.data.card}"),
        handler("due", "after.*", project()).by("${event.data.card}"),
        handler("first", "instance.active", json!({})).own(),
        handler("started", "system.started", json!({})),
        handler("taken_away", "board.item.removed", project()),
        handler("planned_again", "board.item.updated", project()),
    ]
}

pub fn behaviour() -> Stands {
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("done", "text", Some(json!("done")), "The column a card is finished in."),
        (
            "follows",
            "text",
            Some(json!("on")),
            "Whether an agent named in what is said on a card answers what people say there after it without being \
             named again, until the card is in `done`, somebody tells it to stop (`@<agent> stop`) or another agent \
             is named there: `on` or `off`.",
        ),
        (
            "history",
            "int",
            Some(json!(30)),
            "How many lines of what happened to a card an agent asked on it is shown, the last of them.",
        ),
        (
            "comments",
            "int",
            Some(json!(40)),
            "How many of what was said on a card an agent asked on it is shown, the newest of them.",
        ),
    ]);
    let takes = one_of(takes, "follows", &["on", "off"]);
    let does = [
        "board.came",
        "board.update",
        "board.said",
        "board.waits",
        "board.after",
        "board.settle",
        "board.held",
        "board.measures",
    ];
    let meta = Meta {
        // Called so where a person sees its process (card 901).
        process_name: "What the board's cards can do".into(),
        name: NAME.into(),
        version: VERSION.into(),
        description: DESCRIPTION.into(),
        takes,
        hears: heard_by().iter().map(Handler::hears).collect(),
        does: does.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        holds: vec!["board".into(), "records".into()],
        // Applied again with its board, it goes on where it is.
        carried: true,
        ..Meta::default()
    };
    Stands { meta, next }
}

/// Version 8, before a card's measures were said as it was done: registered for as long as instances may be on it,
/// each going on as it was.
pub fn was() -> Stands {
    let mut was = behaviour();
    was.meta.version = "8".into();
    was.meta.does.retain(|one| one != "board.measures");
    was.next = next_was;
    was
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    answer(view, true)
}

fn next_was(view: &View) -> Value {
    answer(view, false)
}

/// What is next for `view`, saying a card's measures as it is done where `measures`.
fn answer(view: &View, measures: bool) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "moved" => moved(&mut steps, measures),
        "asked" => asked(&mut steps),
        "said" => said(&mut steps),
        "waits" => waits(&mut steps),
        "taken" => {
            let id = heard(&steps, "/data/card").clone();
            steps.step("put", "board.update", json!({ "id": id, "fields": { "waiting": "" } })).map(|_| ())
        }
        "due" => due(&mut steps),
        "first" => match its_own(&steps) {
            true => looked_again(&mut steps),
            false => Some(()),
        },
        "started" => looked_again(&mut steps),
        "taken_away" => taken_away(&mut steps),
        "planned_again" => planned_again(&mut steps),
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn project(steps: &Steps) -> Value {
    steps.about("project")
}

fn done(steps: &Steps) -> String {
    steps.text("done")
}

/// The card on whose row `fields` are written, where the board keeps
/// them: one that keeps no such field cannot say it, and the run goes on.
fn put(steps: &mut Steps, key: &str, id: &Value, fields: Value) -> Option<Did> {
    steps.step(key, "board.update", json!({ "id": id, "fields": fields }))
}

/// A card was moved: only where there may be something to do.
fn moved(steps: &mut Steps, measures: bool) -> Option<()> {
    let by_hand = heard(steps, "/data/through").is_null();
    let (from, to) = (heard_text(steps, "/data/from"), heard_text(steps, "/data/to"));
    if !(by_hand || to == "doing" || to == done(steps) || from == "review") {
        return Some(());
    }
    let id = heard(steps, "/data/id").clone();
    let asked = json!({
        "id": id, "from": heard(steps, "/data/from"), "to": heard(steps, "/data/to"), "by_hand": by_hand,
        "uncounted": heard_or(steps, "/data/uncounted", json!(false)),
        "given": heard_or(steps, "/data/given", json!(0)),
        "worked": "doing", "looked": "review", "done": done(steps),
    });
    let what = steps.must("what", "board.came", asked)?;
    let came = what.text_or("/came", "");
    if what.holds("/settles") {
        steps.must("settled", "board.update", json!({ "id": id, "fields": { "question": "" } }))?;
    }
    if came == "taken" {
        let from = heard(steps, "/data/from").clone();
        put(steps, "taken", &id, json!({ "taken": from }))?;
    }
    if came == "back" {
        put(steps, "counted", &id, json!({ "rounds": what.at("/rounds") }))?;
    }
    if came == "finished" {
        let said = json!({ "topic": "card.finished", "card": id, "project": project(steps), "stage": heard(steps, "/data/to") });
        steps.must("finished", "emit", said)?;
        // What it came to, said once as it is done, for a pipeline to keep as a row with no program of its own
        // (card 915): the figures `board cost` and `board activity --times` give.
        if measures {
            measured(steps, &id)?;
        }
    }
    if what.holds("/rests") {
        put(steps, "rested", &id, json!({ "waiting": "" }))?;
    }
    if came == "finished" {
        let holds = what.or("/holds", json!([])).as_array().cloned().unwrap_or_default();
        again(steps, "asks", &holds)?;
    }
    Some(())
}

/// The card `id`'s measures, said as it is done (`cards.measured`).
fn measured(steps: &mut Steps, id: &Value) -> Option<()> {
    let read = steps.must("measures", "board.measures", json!({ "id": id }))?;
    let mut said = read.out.clone();
    said["topic"] = json!("cards.measured");
    said["card"] = id.clone();
    said["project"] = project(steps);
    steps.must("measured", "emit", said)?;
    Some(())
}

/// Each card of `ids` is looked at again, one after another.
fn again(steps: &mut Steps, key: &str, ids: &[Value]) -> Option<()> {
    for (nth, card) in ids.iter().enumerate() {
        let said = json!({ "topic": "after.again", "card": card, "project": project(steps) });
        steps.must(&format!("{key}-{nth}"), "emit", said)?;
    }
    Some(())
}

/// An agent asked instead of guessing: who asked is kept on the card
/// first, and then the question.
fn asked(steps: &mut Steps) -> Option<()> {
    let id = heard(steps, "/data/card").clone();
    put(steps, "whose", &id, json!({ "asker": heard(steps, "/data/asker") }))?;
    let question = heard(steps, "/data/question").clone();
    steps.must("put", "board.update", json!({ "id": id, "fields": { "question": question } }))?;
    Some(())
}

/// Something was said on a card: while a question is open, what someone
/// other than whoever asked says is the answer.
fn said(steps: &mut Steps) -> Option<()> {
    if !heard(steps, "/data/through").is_null() {
        return Some(());
    }
    let id = heard(steps, "/data/id").clone();
    let what = steps.must("what", "board.said", json!({ "id": id, "by": heard(steps, "/data/by") }))?;
    if what.text_or("/came", "") != "answer" {
        return Some(());
    }
    steps.must("answer-taken", "board.update", json!({ "id": id, "fields": { "question": "" } }))?;
    let said = json!({
        "topic": "card.answered", "card": id, "project": project(steps), "asker": what.at("/asker"),
        "body": heard(steps, "/data/body"),
    });
    steps.must("answer-answered", "emit", said)?;
    Some(())
}

/// A card has to wait its turn where a limited number are worked at once:
/// it says so, and why.
fn waits(steps: &mut Steps) -> Option<()> {
    let id = heard(steps, "/data/about").clone();
    let asked = json!({
        "id": id, "project": project(steps), "why": heard_or(steps, "/data/why", json!("")),
        "limit": heard(steps, "/data/limit"),
    });
    let what = steps.must("what", "board.waits", asked)?;
    if !what.holds("/mine") {
        return Some(());
    }
    put(steps, "put", &id, json!({ "waiting": what.at("/says") }))?;
    let said =
        json!({ "topic": "card.waiting", "card": id, "project": project(steps), "what": what.at("/says") });
    steps.must("told", "emit", said)?;
    Some(())
}

/// Whether the cards a card waits on are done.
fn due(steps: &mut Steps) -> Option<()> {
    let topic = heard_text(steps, "/topic");
    if topic == "after.clear" {
        return Some(());
    }
    let id = heard(steps, "/data/card").clone();
    let asked = json!({ "id": id, "done": done(steps), "asked": topic == "after.asked" });
    let what = steps.must("what", "board.after", asked)?;
    if what.holds("/lifts") {
        put(steps, "lifted", &id, json!({ "waiting": "" }))?;
        let said = json!({ "topic": "card.freed", "card": id, "project": project(steps) });
        steps.must("freed", "emit", said)?;
    }
    if what.holds("/news") {
        put(steps, "put", &id, json!({ "waiting": what.at("/says") }))?;
        let said = json!({ "topic": "card.waiting", "card": id, "project": project(steps), "what": what.at("/says") });
        steps.must("told", "emit", said)?;
    }
    if what.holds("/answers") {
        let said = json!({ "topic": "after.clear", "card": id, "project": project(steps) });
        steps.must("clear", "emit", said)?;
    }
    Some(())
}

/// As it comes up, as it is applied again and as the daemon starts: a
/// card moved with nobody told has its move said, and a card that says
/// it waits on others is looked at again, by its row.
fn looked_again(steps: &mut Steps) -> Option<()> {
    steps.step("said", "board.settle", json!({ "project": project(steps) }))?;
    let open = steps.step("open", "board.held", json!({ "project": project(steps), "done": done(steps) }))?;
    if open.ok {
        let ids = open.or("/ids", json!([])).as_array().cloned().unwrap_or_default();
        again(steps, "each", &ids)?;
    }
    Some(())
}

/// A card was taken off the board: those that waited on it are looked at
/// again.
fn taken_away(steps: &mut Steps) -> Option<()> {
    let asked = json!({ "project": project(steps), "done": done(steps), "by": heard(steps, "/data/id") });
    let open = steps.must("open", "board.held", asked)?;
    let ids = open.or("/ids", json!([])).as_array().cloned().unwrap_or_default();
    again(steps, "each", &ids)
}

/// What a card waits on was said again: it is looked at again.
fn planned_again(steps: &mut Steps) -> Option<()> {
    let changed = heard(steps, "/data/changed").as_array().cloned().unwrap_or_default();
    if !changed.iter().any(|one| shown(one) == "after") {
        return Some(());
    }
    let said = json!({ "topic": "after.again", "card": heard(steps, "/data/id"), "project": project(steps) });
    steps.must("planned_again", "emit", said)?;
    Some(())
}
