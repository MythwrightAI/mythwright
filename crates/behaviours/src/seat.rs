//! `std/seat`: one seat of a council whose seats are taken each
//! (`seating: each`, `deciding::policy`), begun by its reviewing stage for
//! one card. Its agent is asked in that agent's own queue, and takes it
//! when it is ready; what it chose is the seat's mark on the card
//! (`card.marked`), which the stage weighs with the marks of the rest.
//!
//! It asks what a seat of `std/review` asks, in the seat's own
//! conversation (`review:<card>:<seat>`), apart from the agents of the
//! other seats of the card. It keeps what it did, so that after a stop its
//! agent's turn is found by its word and a mark made is not made twice.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, takes};

pub const NAME: &str = "std/seat";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "One seat of a council that reviews a card, asked in its agent's own queue.";
pub const VERSION: &str = "2";

pub fn behaviour() -> Stands {
    let text = |default: &str| Some(json!(default));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card's id."),
        ("stage", "text", text("review"), "The column whose stage asked for it."),
        ("council", "text", None, "Which council of the card this seat is of, as its stage names it."),
        ("seat", "int", Some(json!(1)), "Which seat it is."),
        ("seats", "int", Some(json!(1)), "How many seats the council has, as the seat is told."),
        ("role", "text", text("reviewer"), "The role whose agents sit."),
        ("picks", "text", text("first"), "Which of the role's free agents sits."),
        (
            "agent",
            "text",
            text(""),
            "The agent the card names to sit here, by name, in place of one of the role.",
        ),
        (
            "after_restart",
            "text",
            text("again"),
            "What becomes of its agent's turn at a restart: `again` or `leave`.",
        ),
        (
            "restarts",
            "int",
            Some(json!(3)),
            "How many times at most the daemon may be started again in its middle.",
        ),
        (
            "another_program",
            "flag",
            Some(json!(false)),
            "Whether it is never given to an agent on the program that worked the card, nor to that agent.",
        ),
        ("seat_waits", "text", text(""), "How long an external agent sitting here is waited for, as `4h`."),
    ]);
    let takes = crate::turn::agent_choices(takes);
    let does = ["board.get", "place.changed", "text.put", "agent.task"];
    let mut meta = meta(NAME, VERSION, DESCRIPTION, takes, &does, &["board", "agents", "projects"]);
    meta.keeps_nothing = false;
    Stands { meta, next }
}

/// The same under the version before an external agent might sit (1): a seat begun under it goes on under what it
/// is now.
pub fn was() -> Stands {
    let mut was = behaviour();
    was.meta.version = "1".into();
    was
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match sat(&mut steps) {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn sat(steps: &mut Steps) -> Option<()> {
    let (item, project, seat) = (steps.about("item"), steps.about("project"), steps.int("seat"));
    let card = steps.must("card", "board.get", json!({ "id": item }))?.out;
    // Where the card was worked, and what was changed there; whatever it came to.
    let shown = steps.step("shown", "place.changed", json!({ "item": item }))?.out;
    let asks = steps.must("asks", "text.put", crate::review::asks_parts(&card))?.out;
    let seats = steps.about("seats");
    let asked = crate::review::asked_parts(&item, &card, &asks, &shown, &seats);
    let asked = steps.must("asked", "text.put", asked)?.out;
    let thread = format!("review:{}", crate::stepped::shown(&item));
    let mut looked = json!({
        "role": steps.about("role"),
        "pick": steps.about("picks"),
        "thread": format!("{thread}:{seat}"),
        "apart": format!("{thread}:"),
        "options": [deciding::tally::YES, deciding::tally::NO],
        "after_restart": steps.about("after_restart"),
        "restarts": steps.about("restarts"),
        "asking": steps.view.instance.get("id").cloned().unwrap_or(Value::Null),
        "about": { "card": item, "title": card.get("title").cloned().unwrap_or(Value::Null), "seat": seat },
        "cwd": shown.get("dir").cloned().unwrap_or(json!("")),
        "prompt": asked.get("text").cloned().unwrap_or(Value::Null),
    });
    // Named by the card, it is the one who sits, of whatever role.
    if let Some(agent) = steps.about("agent").as_str().filter(|agent| !agent.is_empty()) {
        looked["slot"] = json!(agent);
    }
    let looked =
        crate::review::seat_of(looked, &card, &steps.about("another_program"), &steps.about("seat_waits"));
    let looked = steps.step("looked", "agent.task", looked)?;
    // A seat nobody could take, or whose agent could not do it, marks
    // neither, in the words of why.
    let (by, decision, words) = match (looked.ok, looked.holds("/available")) {
        (true, true) => {
            (looked.text_or("/slot", ""), looked.text_or("/decision", ""), looked.text_or("/reply", ""))
        }
        (true, false) => ("nobody".into(), String::new(), "nobody was there to look".into()),
        (false, _) => ("nobody".into(), String::new(), looked.error_or("its agent could not do it")),
    };
    let mark = if decision.is_empty() { "neither".to_string() } else { decision.clone() };
    let said = json!({
        "topic": "card.marked", "card": item, "project": project, "stage": steps.about("stage"),
        "council": steps.about("council"), "seat": seat, "by": by, "mark": mark, "decision": decision,
        "words": words,
    });
    steps.must("marked", "emit", said)?;
    Some(())
}
