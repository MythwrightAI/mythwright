//! `std/turn`: an agent's turn on a card, as the shipped blueprint of the
//! same name does it (`blueprints/std/turn.bp`, version 8), decided in
//! Rust: what `std/work` gives a card to its agent with, and one of the
//! things that can be done with a card where it is, named in a row of
//! `segments`.
//!
//! An agent of the role is given the card, in the folder it is handed,
//! and asked what it is handed whole (`prompt`), or the row's own words
//! about the card (`told`, in `prompts/turn.md`). It may end its turn with
//! any of the words of `ends`, each with what it comes to; or, given
//! `seats`, so many look at once, each for itself. Where its time ran out
//! it is asked once, briefly, what is done and what is left; nearly done,
//! it is given the card once more, or as often as `again_most` says. Each decision's key is the text's
//! step's name, and its agent's turn is asked for by the word the text
//! asks with, so a turn in hand is found again whichever began it.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Did, Stands, Steps, beside, ended, meta, one_of, takes, truthy};

pub const NAME: &str = "std/turn";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "An agent's turn on a card.";
pub const VERSION: &str = "11";

pub fn behaviour() -> Stands {
    let (text, int) = (|default: &str| Some(json!(default)), |default: i64| Some(json!(default)));
    let list = || Some(json!([]));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card."),
        ("channel", "text", text(""), "Where its answer is posted, if anywhere."),
        (
            "posts",
            "text",
            text("turn"),
            "Who says its agent's answer: `turn`, this, in `channel`, as always; `card`, whatever asked for the \
             round, on the card first, from what this gives out (`reported`), and this posts it nowhere.",
        ),
        ("agent", "text", text(""), "Which agent; whoever the card is given to, or of the role, if empty."),
        ("role", "text", text(""), "The role whose agents the card is given to."),
        ("picks", "text", text("first"), "Which of the role's agents takes it the first time."),
        (
            "after_restart",
            "text",
            text("again"),
            "What becomes of the turn at a restart: `again` or `leave`.",
        ),
        ("restarts", "int", int(3), "How often at most the daemon may be started again in the same turn."),
        ("asking", "text", text(""), "Which asking of the card this is."),
        ("thread", "text", text("turn"), "What the card's conversation is called, before the card's id."),
        ("dir", "text", text(""), "Where the agent works; the project, if empty."),
        (
            "apart",
            "text",
            text(""),
            "Not one that holds a conversation of this name, while there is anyone else.",
        ),
        ("way", "text", text(""), "Which of several pieces of work on the card at once this turn is for."),
        ("hidden", "list", list(), "Folders of the project the agent is not shown."),
        ("not", "list", list(), "Agents that may not take it, by name."),
        ("ends", "list", list(), "The words the agent may end with, each as `word=what it comes to`."),
        ("seats", "int", int(0), "How many look at once, each for itself."),
        ("needed", "int", int(0), "How many of them have to choose `yes`."),
        ("yes", "text", text("approve"), "What each chooses for the work."),
        ("no", "text", text("send_back"), "What each chooses against it."),
        (
            "seat_waits",
            "text",
            text(""),
            "With `seats`: how long an external agent's seat is waited for, as `4h`; a day where nothing is said.",
        ),
        ("prompt", "text", text(""), "What it is asked; else the card and `told`."),
        ("told", "text", text(""), "Where no `prompt` is handed: what the agent is to do with the card."),
        ("note", "text", text(""), "With no `prompt`: what was said as it came."),
        ("stays", "text", text("where it is"), "Where the card stays when there is nobody to give it to."),
        (
            "refused_means",
            "text",
            text("note"),
            "Where the agent was refused something: `note` or `blocked`.",
        ),
        (
            "finish",
            "list",
            list(),
            "How the work is finished: each step the agent sees to before it is done.",
        ),
        ("later", "list", list(), "With `finish`: what somebody else checks after it."),
        ("lasts", "text", text(""), "How long its turn may take, as `45m`; no bound, if empty."),
        ("given", "int", int(0), "How often it was given again for being nearly done."),
        (
            "again_most",
            "int",
            int(1),
            "How often at most it is given again for being nearly done, or for its time running out, before \
             it is left for a person.",
        ),
    ]);
    let takes = crate::turn::agent_choices(takes);
    let takes = one_of(takes, "refused_means", &["note", "blocked"]);
    let takes = one_of(takes, "posts", &["turn", "card"]);
    let does = ["board.get", "turn.came", "text.put", "agent.task", "work.worked"];
    Stands {
        meta: meta(
            NAME,
            VERSION,
            DESCRIPTION,
            takes,
            &does,
            &["board", "channels", "agents", "blueprints:run"],
        ),
        next,
    }
}

/// The same under the versions before whatever asks for a round could say
/// its agent's answer itself (9), and before an external agent might sit
/// in one of its seats (10): asked for under either, it is as now.
pub fn was() -> [Stands; 2] {
    ["9", "10"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was
    })
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match turned(&mut steps) {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

fn turned(steps: &mut Steps) -> Option<Value> {
    let item = steps.text("item");
    let card = steps.must("card", "board.get", json!({ "id": item }))?;
    // What the conversation is called, the piece of work it is for after
    // the card where it is one of several.
    let way = steps.text("way");
    let called = match way.is_empty() {
        true => format!("{}:{item}", steps.text("thread")),
        false => format!("{}:{item}:{way}", steps.text("thread")),
    };
    let (title, body) = (card.text_or("/title", ""), card.text_or("/body", ""));
    let words = steps.must(
        "words",
        "turn.came",
        json!({
            "item": item, "ends": steps.about("ends"), "seats": steps.about("seats"), "yes": steps.about("yes"),
            "no": steps.about("no"), "finish": steps.about("finish"), "later": steps.about("later"),
            "text": format!("{title} {body}"), "asking": steps.about("asking"), "given": steps.about("given"),
        }),
    )?;
    let asks = steps.must("asks", "text.put", asked(steps, &card, &words))?;
    let dir = steps.about("dir");
    let mut asked = json!({
            // Whoever was named, or else the agent the card names as given it.
            "slot": steps.text("agent"),
            "given": card.text_or("/assignee", ""),
            "role": steps.text("role"),
            "pick": steps.text("picks"),
            "after_restart": steps.text("after_restart"),
            "restarts": steps.about("restarts"),
            "asking": words.at("/asking"),
            "within": steps.text("lasts"),
            // What the rule that says who work goes to is told of this work.
            "about": { "card": item, "title": card.at("/title"), "labels": card.or("/labels", json!([])) },
            "if_available": true,
            "thread": called,
            "apart": steps.text("apart"),
            "cwd": dir,
            "hidden": steps.about("hidden"),
            "not": steps.about("not"),
            "channel": if steps.text("posts") == "card" { String::new() } else { steps.text("channel") },
            "options": words.at("/options"),
            "prompt": asks.at("/text"),
            "seats": steps.about("seats"),
            "needed": steps.about("needed"),
            "yes": steps.text("yes"),
            "no": steps.text("no"),
    });
    // Looked at by several, a seat may be an external agent's, waited for as long as the row says (version 11, card
    // 1345), as a review's and a council's are; one agent's turn on the card is work, and is never one's.
    if steps.int("seats") > 0 {
        asked = crate::review::seat_of(asked, &Value::Null, &json!(false), &steps.about("seat_waits"));
    }
    let turn = steps.must("turn", "agent.task", asked)?;
    // Where its time ran out and its program was stopped, the same agent is
    // asked once, briefly, in the same conversation, what is done and what
    // is left; what it says is what its turn comes to.
    let mut summed = Did::skipped();
    if turn.holds("/cut") {
        let with = json!({
            "slot": turn.at("/slot"), "thread": called, "cwd": dir, "hidden": steps.about("hidden"),
            "options": words.at("/options"), "asking": words.at("/cut"), "within": steps.text("lasts"),
            "prompt": words.at("/after"),
        });
        summed = steps.step("summed", "agent.task", with)?;
    }
    let first = |path: &str| match summed.at(path) {
        Value::Null => turn.text_or(path, ""),
        said => crate::stepped::shown(said),
    };
    let comes = steps.must(
        "comes",
        "work.worked",
        json!({
            "item": item,
            "available": turn.at("/available"),
            "named": turn.text_or("/named", ""),
            "told": steps.text("agent"),
            "external": turn.or("/external", json!(false)),
            "decision": first("/decision"),
            "by": turn.text_or("/slot", ""),
            "reply": first("/reply"),
            "ends": steps.about("ends"),
            "stays": steps.text("stays"),
            "seats": steps.about("seats"),
            "decided": turn.text_or("/came", ""),
            "words": turn.text_or("/words", ""),
            "refused": turn.or("/refused", json!([])),
            "refused_means": steps.text("refused_means"),
            "finish": steps.about("finish"),
            "given": steps.about("given"),
            "again_most": steps.about("again_most"),
            "cut": turn.or("/cut", json!(false)),
        }),
    )?;
    // Nearly done: given again, as often as `again_most` says, to the same
    // agent in the same conversation, told what is left of how it is
    // finished.
    let mut again = Did::skipped();
    if comes.holds("/nearly") {
        let with = beside(
            &steps.view.about,
            json!({ "agent": turn.at("/slot"), "note": comes.at("/why"), "given": steps.int("given") + 1 }),
        );
        let called = json!({ "blueprint": NAME, "as": format!("again-{item}"), "with": with });
        again = steps.must("again", "call", called)?;
    }
    if !steps.text("lasts").is_empty() || truthy(&steps.about("finish")) {
        let measured = json!({
            "name": "turn.ended",
            "value": turn.or("/duration_ms", json!(0)),
            "ok": comes.at("/came").as_str() == Some("on"),
            "labels": { "came": comes.at("/came"), "time": comes.at("/time"), "given": steps.about("given") },
        });
        steps.must("ended", "measure", measured)?;
    }
    let either = |path: &str, or: &str| match again.at(path) {
        Value::Null => comes.text_or(path, or),
        said => crate::stepped::shown(said),
    };
    let chosen = |path: &str| match again.at(path) {
        Value::Null => turn.text_or(path, ""),
        said => crate::stepped::shown(said),
    };
    // Said on the card first by whatever asked for the round: its agent's
    // answer, or those who looked together, given out to be said there. A
    // question is the round's to put on the card.
    let mut reported = Vec::new();
    let answered = match steps.int("seats") > 0 {
        true => turn.text_or("/words", ""),
        false => chosen("/reply"),
    };
    if steps.text("posts") == "card" && either("/came", "") != "asks" && !answered.trim().is_empty() {
        reported.push(json!({ "by": turn.text_or("/slot", ""), "says": answered }));
    }
    Some(json!({
        "reported": reported,
        "came": either("/came", "nothing"),
        "says": either("/says", ""),
        "why": either("/why", ""),
        "asker": either("/asker", ""),
        "question": either("/question", ""),
        "left_as": either("/left_as", ""),
        "refused": turn.or("/refused", json!([])),
        "permission": turn.text_or("/permission", ""),
        "slot": turn.text_or("/slot", ""),
        "there": turn.or("/available", json!(false)),
        "decision": chosen("/decision"),
        "reply": chosen("/reply"),
        "restarted": turn.or("/again", json!(0)),
        "unhidden": turn.or("/unhidden", json!(false)),
    }))
}

/// What the agent is asked: what it is handed, where it is handed
/// anything; otherwise `prompts/turn.md`, whose blanks are what it is to
/// do, the card, how it was planned where it was, and what was said as it
/// came.
fn asked(steps: &Steps, card: &Did, words: &Did) -> Value {
    let (item, given, note) = (steps.text("item"), steps.int("given"), steps.text("note"));
    let (prompt, told, seats) = (steps.text("prompt"), steps.text("told"), steps.int("seats"));
    let plan = card.at("/more/plan").clone();
    let checklist = words.at("/checklist").clone();
    json!({ "parts": [
        { "if": given > 0, "from": "turn/nearly.md", "with": { "item": item, "left": note } },
        { "if": checklist, "say": checklist },
        { "if": given < 1 && !prompt.is_empty(), "say": prompt },
        {
            "if": given < 1 && prompt.is_empty(),
            "from": "turn.md",
            "with": {
                "told": [
                    { "if": !told.is_empty(), "say": told },
                    { "if": told.is_empty() && seats < 1, "from": "turn/told.md" },
                    {
                        "if": told.is_empty() && seats > 0,
                        "from": "turn/looked.md",
                        "with": { "yes": steps.text("yes"), "no": steps.text("no") },
                    },
                ],
                "item": item,
                "title": card.at("/title"),
                "body": card.at("/body"),
                "planned": [{ "if": plan, "from": "lane-round/planned.md" }],
                "plan": card.or("/more/plan", json!("")),
                "said": [{ "if": !note.is_empty(), "from": "turn/said.md" }],
                "note": note,
            },
        },
    ] })
}

/// Settings shared by a turn and the blueprints that choose an agent for it.
/// Nothing said is the usual, and is one of them: a stage whose row leaves
/// the cell empty hands it on empty, and its round is not refused for it.
pub(crate) fn agent_choices(takes: Vec<behaviour::Setting>) -> Vec<behaviour::Setting> {
    let picks = [&[""], deciding::picks::Order::WORDS].concat();
    let takes = one_of(takes, "picks", &picks);
    one_of(takes, "after_restart", &["", "again", "leave"])
}
