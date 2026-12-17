//! `std/send`: a card's branch sent to the repository's remote, as the
//! shipped blueprint of the same name does it (`blueprints/std/send.bp`,
//! version 2), decided in Rust: one of the things done with a card where
//! it is worked, after its work is kept, where the stage's row says
//! `push`.
//!
//! With a key it is sent as the key, and never as whoever runs the
//! daemon. That it reached the remote is said of the card (`card.pushed`);
//! a branch that could not be sent is said where the work is reported, and
//! the card goes on all the same. Each decision's key is the text's step's
//! name.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, takes};

pub const NAME: &str = "std/send";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Sends a card's branch to the repository's remote once its work is kept.";
pub const VERSION: &str = "3";

pub fn behaviour() -> Stands {
    let text = |default: &str| Some(json!(default));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card."),
        ("channel", "text", text(""), "Where it reports; nowhere if empty."),
        ("title", "text", text(""), "What the card is called, said with the branch."),
        ("remote", "text", text("origin"), "The remote the branch is sent to."),
        ("key", "text", text(""), "A secret the factory keeps that the remote is sent to with."),
    ]);
    let meta = meta(
        NAME,
        VERSION,
        DESCRIPTION,
        takes,
        &["place.changed", "place.send", "channel.post"],
        &["board", "channels", "shell", "projects", "secrets:use"],
    );
    Stands { meta, next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match sent(&mut steps) {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn sent(steps: &mut Steps) -> Option<()> {
    let (item, project, channel) = (steps.text("item"), steps.text("project"), steps.text("channel"));
    let (remote, key) = (steps.text("remote"), steps.text("key"));
    let place = steps.step("where", "place.changed", json!({ "item": item, "stat": false }))?;
    let publish = steps.step_with(
        "publish",
        "place.send",
        json!({ "item": item, "dir": place.text_or("/dir", ""), "remote": remote }),
        json!({ "FACTORY_REMOTE_KEY": { "secret": key } }),
        Value::Null,
    )?;
    // Its branch as sending it said, where it said.
    let branch = publish.text_or("/branch", &format!("lane/{item}"));
    if publish.ok {
        let pushed = json!({
            "topic": "card.pushed", "card": item, "project": project, "branch": branch,
            "remote": remote, "title": steps.text("title"),
        });
        steps.must("pushed", "emit", pushed)?;
    }
    if !channel.is_empty() && publish.ok && key.is_empty() {
        let body = format!("{item}: its branch {branch} was sent to {remote}");
        steps.must("sent", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    if !channel.is_empty() && publish.ok && !key.is_empty() {
        let body = format!("{item}: its branch {branch} was sent to {remote} with the key {key}");
        steps.must("sent_as", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    if !channel.is_empty() && publish.failed {
        let body =
            format!("{item}: its branch was not sent to {remote}: {}", publish.error_or("the push failed"));
        steps.must("unsent", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    Some(())
}
