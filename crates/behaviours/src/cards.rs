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
pub const VERSION: &str = "10";

/// The events it says itself, of the board's own cards, whoever began the project's board (decision 0060): each it is
/// written to say is here, or a board begun by a small key is silent about it.
pub const SAYS: [&str; 7] = [
    "card.finished",
    "cards.measured",
    "after.again",
    "card.freed",
    "after.clear",
    "card.waiting",
    "card.answered",
];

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
        "board.list",
        "record.said",
        "record.comment",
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
        says: SAYS.map(str::to_string).to_vec(),
        holds: vec!["board".into(), "records".into()],
        // Applied again with its board, it goes on where it is.
        carried: true,
        ..Meta::default()
    };
    Stands { meta, next }
}

/// The versions before it, registered for as long as instances may be on them, each going on as it was: 9, before
/// one that may not say its events said so on the card, and left there what the card waits for and asks; and 8, before
/// a card's measures were said as it was done.
/// Each says its events by its own word as this one does: a board begun before that rule speaks once it is answered
/// by this program.
pub fn was() -> [Stands; 2] {
    let before = |version: &str, next: fn(&View) -> Value, not: &[&str]| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was.meta.does.retain(|one| !not.contains(&one.as_str()));
        was.next = next;
        was
    };
    let telling = ["board.list", "record.said", "record.comment"];
    [
        before("9", |view| answer(view, Since::Measures), &telling),
        before("8", |view| answer(view, Since::Before), &[&telling[..], &["board.measures"]].concat()),
    ]
}

/// What a version does that the one before it did not, the last of them everything.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Since {
    Before,
    /// It says a card's measures as it is done (9).
    Measures,
    /// Refused an event of its own, it says so on the card (10).
    Tells,
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    answer(view, Since::Tells)
}

/// What is next for `view`, in the version that does all of `since`.
fn answer(view: &View, since: Since) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "moved" => moved(&mut steps, since),
        "asked" => asked(&mut steps),
        "said" => said(&mut steps, since),
        "waits" => waits(&mut steps, since),
        "taken" => {
            let id = heard(&steps, "/data/card").clone();
            steps.step("put", "board.update", json!({ "id": id, "fields": { "waiting": "" } })).map(|_| ())
        }
        "due" => due(&mut steps, since),
        "first" => match its_own(&steps) {
            true => looked_again(&mut steps, since),
            false => Some(()),
        },
        "started" => looked_again(&mut steps, since),
        "taken_away" => taken_away(&mut steps, since),
        "planned_again" => planned_again(&mut steps, since),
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

/// Says the event `said`, as the step `key`, which matters to `cards`. One this may not say fails the run, as any
/// that cannot be said does; and each of those cards says so first, since nothing else shows on a card that it is
/// waiting for a word nobody will say. A part of a second board beside the project's own writes nothing there: the
/// first one says it (`behaviour::topics::beside`).
fn tell(steps: &mut Steps, since: Since, key: &str, said: Value, cards: &[Value]) -> Option<()> {
    if since < Since::Tells {
        return steps.must(key, "emit", said).map(|_| ());
    }
    let did = steps.step(key, "emit", said)?;
    if !did.failed {
        return Some(());
    }
    let why = did.error_or("it could not be said");
    if behaviour::topics::is_unsaid(&why) {
        unsaid(steps, key, &why, cards)?;
    }
    steps.fail(&format!("{key}-refused"), why);
    None
}

/// Says on each of `cards` that is of this board that an event of theirs was refused (`why`), and what mends it: once
/// in the same words, however often it is refused.
fn unsaid(steps: &mut Steps, key: &str, why: &str, cards: &[Value]) -> Option<()> {
    let instance = |name: &str| steps.view.instance.get(name).map(shown).filter(|id| !id.is_empty());
    let board = instance("parent").or_else(|| instance("id")).unwrap_or_default();
    let body = format!(
        "The board could not say what happens to this card: {why}. Until it may, a card that waits on another is not \
         taken, and an answer does not reach the agent that asked. Whoever applied the board mends it by applying it \
         again as themselves: `{} apply --process {board} --force`. Where they may not, or it is refused still, the \
         factory's owner does the same; the board then runs as the owner from then on",
        brand::CLI
    );
    let asked = json!({ "project": project(steps), "ids": cards });
    let ours = steps.step(&format!("{key}-whose"), "board.list", asked)?;
    let ours = ours.or("/ids", json!([])).as_array().cloned().unwrap_or_default();
    for (nth, card) in ours.iter().enumerate() {
        let there = steps.step(&format!("{key}-there-{nth}"), "record.said", json!({ "id": card }))?;
        if !there.text_or("/text", "").contains(&body) {
            steps.step(
                &format!("{key}-told-{nth}"),
                "record.comment",
                json!({ "id": card, "body": body }),
            )?;
        }
    }
    Some(())
}

/// A card was moved: only where there may be something to do.
fn moved(steps: &mut Steps, since: Since) -> Option<()> {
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
    let holds = what.or("/holds", json!([])).as_array().cloned().unwrap_or_default();
    // What is said of it as it is finished matters to it, and to those that wait on it: they are looked at after.
    let whose: Vec<Value> = std::iter::once(id.clone()).chain(holds.iter().cloned()).collect();
    if came == "finished" {
        let said = json!({ "topic": "card.finished", "card": id, "project": project(steps), "stage": heard(steps, "/data/to") });
        tell(steps, since, "finished", said, &whose)?;
        // What it came to, said once as it is done, for a pipeline to keep as a row with no program of its own
        // (card 915): the figures `board cost` and `board activity --times` give.
        if since >= Since::Measures {
            measured(steps, since, &id, &whose)?;
        }
    }
    if what.holds("/rests") {
        put(steps, "rested", &id, json!({ "waiting": "" }))?;
    }
    if came == "finished" {
        again(steps, since, "asks", &holds)?;
    }
    Some(())
}

/// The card `id`'s measures, said as it is done (`cards.measured`).
fn measured(steps: &mut Steps, since: Since, id: &Value, whose: &[Value]) -> Option<()> {
    let read = steps.must("measures", "board.measures", json!({ "id": id }))?;
    let mut said = read.out.clone();
    said["topic"] = json!("cards.measured");
    said["card"] = id.clone();
    said["project"] = project(steps);
    tell(steps, since, "measured", said, whose)
}

/// Each card of `ids` is looked at again, one after another. Refused of
/// one, it is said on them all: none after it is looked at.
fn again(steps: &mut Steps, since: Since, key: &str, ids: &[Value]) -> Option<()> {
    for (nth, card) in ids.iter().enumerate() {
        let said = json!({ "topic": "after.again", "card": card, "project": project(steps) });
        tell(steps, since, &format!("{key}-{nth}"), said, ids)?;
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
fn said(steps: &mut Steps, since: Since) -> Option<()> {
    if !heard(steps, "/data/through").is_null() {
        return Some(());
    }
    let id = heard(steps, "/data/id").clone();
    let what = steps.must("what", "board.said", json!({ "id": id, "by": heard(steps, "/data/by") }))?;
    if what.text_or("/came", "") != "answer" {
        return Some(());
    }
    let taken = |steps: &mut Steps| {
        steps.must("answer-taken", "board.update", json!({ "id": id, "fields": { "question": "" } }))
    };
    // From 10 the question comes off once its answer is said: one that is refused leaves it open, for the project's own
    // where this is a second one beside it, and for the next answer where nobody may say it yet.
    if since < Since::Tells {
        taken(steps)?;
    }
    let said = json!({
        "topic": "card.answered", "card": id, "project": project(steps), "asker": what.at("/asker"),
        "body": heard(steps, "/data/body"),
    });
    tell(steps, since, "answer-answered", said, std::slice::from_ref(&id))?;
    if since >= Since::Tells {
        taken(steps)?;
    }
    Some(())
}

/// A card has to wait its turn where a limited number are worked at once:
/// it says so, and why.
fn waits(steps: &mut Steps, since: Since) -> Option<()> {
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
    tell(steps, since, "told", said, &[id])
}

/// Whether the cards a card waits on are done.
fn due(steps: &mut Steps, since: Since) -> Option<()> {
    let topic = heard_text(steps, "/topic");
    if topic == "after.clear" {
        return Some(());
    }
    let id = heard(steps, "/data/card").clone();
    let asked = json!({ "id": id, "done": done(steps), "asked": topic == "after.asked" });
    let what = steps.must("what", "board.after", asked)?;
    if what.holds("/lifts") {
        // Said before it is written, from 10: what the card says it waits for is how it is found again
        // (`board.held`), so one whose word is refused keeps it, for whoever may say it.
        if since < Since::Tells {
            put(steps, "lifted", &id, json!({ "waiting": "" }))?;
        }
        let said = json!({ "topic": "card.freed", "card": id, "project": project(steps) });
        tell(steps, since, "freed", said, std::slice::from_ref(&id))?;
        if since >= Since::Tells {
            put(steps, "lifted", &id, json!({ "waiting": "" }))?;
        }
    }
    if what.holds("/news") {
        put(steps, "put", &id, json!({ "waiting": what.at("/says") }))?;
        let said = json!({ "topic": "card.waiting", "card": id, "project": project(steps), "what": what.at("/says") });
        tell(steps, since, "told", said, std::slice::from_ref(&id))?;
    }
    if what.holds("/answers") {
        let said = json!({ "topic": "after.clear", "card": id, "project": project(steps) });
        tell(steps, since, "clear", said, &[id])?;
    }
    Some(())
}

/// As it comes up, as it is applied again and as the daemon starts: a
/// card moved with nobody told has its move said, and a card that says
/// it waits on others is looked at again, by its row.
fn looked_again(steps: &mut Steps, since: Since) -> Option<()> {
    steps.step("said", "board.settle", json!({ "project": project(steps) }))?;
    let open = steps.step("open", "board.held", json!({ "project": project(steps), "done": done(steps) }))?;
    if open.ok {
        let ids = open.or("/ids", json!([])).as_array().cloned().unwrap_or_default();
        again(steps, since, "each", &ids)?;
    }
    Some(())
}

/// A card was taken off the board: those that waited on it are looked at
/// again.
fn taken_away(steps: &mut Steps, since: Since) -> Option<()> {
    let asked = json!({ "project": project(steps), "done": done(steps), "by": heard(steps, "/data/id") });
    let open = steps.must("open", "board.held", asked)?;
    let ids = open.or("/ids", json!([])).as_array().cloned().unwrap_or_default();
    again(steps, since, "each", &ids)
}

/// What a card waits on was said again: it is looked at again.
fn planned_again(steps: &mut Steps, since: Since) -> Option<()> {
    let changed = heard(steps, "/data/changed").as_array().cloned().unwrap_or_default();
    if !changed.iter().any(|one| shown(one) == "after") {
        return Some(());
    }
    let id = heard(steps, "/data/id").clone();
    let said = json!({ "topic": "after.again", "card": id, "project": project(steps) });
    tell(steps, since, "planned_again", said, &[id])
}
