//! `std/keep`: what an agent changed is kept, as the shipped blueprint of
//! the same name does it (`blueprints/std/keep.bp`, version 2), decided in
//! Rust: one of the things done with a card where it is worked, after the
//! agent has finished.
//!
//! What was left uncommitted in the card's place is committed on the
//! card's branch, as the agent's. A commit that cannot be made is said of
//! the card and where the work is reported, with what git said; and the
//! card goes back to its agent, or is left for a person. Each decision's
//! key is the text's step's name.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Did, Stands, Steps, ended, meta, takes};

pub const NAME: &str = "std/keep";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Keeps what an agent changed on a card's branch once the agent has finished.";
pub const VERSION: &str = "3";

pub fn behaviour() -> Stands {
    let text = |default: &str| Some(json!(default));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card."),
        ("channel", "text", text(""), "Where it reports; nowhere if empty."),
        ("title", "text", text(""), "What the card is called: what the commit says after the card's id."),
        ("by", "text", text(""), "The agent whose work it is: the commit's author."),
        ("tries", "int", Some(json!(0)), "How many times the card has been given again for work not kept."),
        ("most", "int", Some(json!(2)), "How many times it is given again for that, before a person has it."),
    ]);
    let does = ["place.changed", "place.keep", "place.unkept", "channel.post"];
    Stands {
        meta: meta(NAME, VERSION, DESCRIPTION, takes, &does, &["board", "channels", "shell", "projects"]),
        next,
    }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match kept(&mut steps) {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

fn kept(steps: &mut Steps) -> Option<Value> {
    let (item, project, channel) = (steps.text("item"), steps.text("project"), steps.text("channel"));
    let place = steps.step("where", "place.changed", json!({ "item": item, "stat": false }))?;
    let keep = steps.step(
        "keep",
        "place.keep",
        json!({
            "item": item, "dir": place.text_or("/dir", ""), "by": steps.text("by"),
            "message": format!("{item}: {}", steps.text("title")), "unkept_ok": true,
        }),
    )?;
    let unkept = keep.failed || !keep.text_or("/unkept", "").is_empty();
    let why = || match &keep.error {
        Some(error) => error.clone(),
        None => keep.text_or("/unkept", "the commit failed"),
    };
    let mut next = Did::skipped();
    if unkept {
        let said = json!({ "topic": "card.unkept", "card": item, "project": project, "why": why() });
        steps.must("unkept", "emit", said)?;
        let with = json!({
            "unkept": keep.text_or("/unkept", ""), "named": keep.or("/named", json!(true)),
            "tries": steps.about("tries"), "most": steps.about("most"), "by": steps.text("by"),
        });
        next = steps.must("next", "place.unkept", with)?;
    }
    // All that git said, for whoever opens the message.
    let said = match keep.at("/said") {
        Value::Null => keep.error.clone().unwrap_or_default(),
        said => crate::stepped::shown(said),
    };
    if !channel.is_empty() && next.ok {
        let body = format!(
            "{item}: what was changed could not be committed, so it has not gone on and nothing was sent anywhere; it \
             is still in .lanes/{item}: {}. {}",
            why(),
            next.text_or("/says", "")
        );
        steps.must(
            "uncommitted",
            "channel.post",
            json!({ "channel": channel, "body": body, "detail": said }),
        )?;
    }
    Some(json!({
        "came": next.text_or("/ends", "on"),
        "why": said,
        "unkept": next.or("/again", json!(false)),
    }))
}
