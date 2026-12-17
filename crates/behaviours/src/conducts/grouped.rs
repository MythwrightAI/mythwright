//! `std/conductor` 6: as 5, and a soft rule of the conductor's (card 1480):
//! an agent that asks a question in a message (a `decide` block) with more
//! choices under no heading than the factory says (`decide.group_after`, 10
//! where nobody says; 0 for never) is answered under its message, addressed
//! to it, that putting them under headings (`group:` lines) would help
//! whoever answers. Never a refusal: the block stands as it was posted and is
//! answered as it is. The words are the conductor's told text
//! `conductor/group-choices.md`, which a person may change, with `{agent}`,
//! `{count}` and `{after}` filled as it is said.
//!
//! Heard by the conductor of the message's project, or the factory's for a
//! channel of none, each message taking its own turn (by its id), so that a
//! busy channel holds up nothing else the conductor does.

use behaviour::{Case, View};
use kernel::topics::decide;
use serde_json::{Value, json};

use super::{case, done, fifth, next};
use crate::stage::{Handler, handler};
use crate::stepped::{Stands, Steps, ended, takes};

pub const VERSION: &str = "6";
/// The words it answers in.
pub const GROUP_CHOICES: &str = "conductor/group-choices.md";
/// What it reads of the factory's settings of its questions.
const SETTINGS: &str = "decide.settings";
/// What it says with: under the agent's message, as the conductor of its place.
const POST: &str = "conductor.reply";

/// What it hears beside: what an agent says in a channel.
fn heard_asking() -> Handler {
    handler("asked", "channel.message", json!({ "author_kind": "agent" })).by("${event.data.id}")
}

/// Version 6: version 5, and the soft rule on an agent's long list of choices.
pub fn behaviour() -> Stands {
    let mut stands = fifth();
    stands.meta.version = VERSION.into();
    stands.meta.hears.push(heard_asking().hears());
    stands.meta.does.extend([SETTINGS.to_string(), POST.to_string()]);
    stands.meta.words.push(GROUP_CHOICES.into());
    stands.meta.takes.extend(takes(&[(
        "group_choices",
        "bool",
        Some(json!(true)),
        "Whether it suggests headings to an agent that asks with more choices under none than the factory's \
         `decide.group_after` says (card 1480).",
    )]));
    stands.meta.cases.extend(cases());
    stands.next = next_sixth;
    stands
}

/// What is next for `view`, in version 6: an agent's message looked at, and anything else as in version 5.
pub fn next_sixth(view: &View) -> Value {
    if view.by != "asked" {
        return next(view);
    }
    let mut steps = Steps::new(view);
    match asked(&mut steps) {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// An agent said something: where it asks with more choices under no heading than the factory says, it is told how
/// headings would help, under its message.
fn asked(steps: &mut Steps) -> Option<()> {
    let heard = steps.view.heard.clone();
    let data = &heard["data"];
    // The conductor of the message's place answers it: a project's own, or the factory's for a channel of none.
    let place = data["project"].as_str().unwrap_or_default();
    if place != steps.text("project") || steps.about("group_choices") == json!(false) {
        return Some(());
    }
    let body = data["body"].as_str().unwrap_or_default();
    if !body.contains(decide::DECIDE) {
        return Some(());
    }
    let most = decide::decides(body).iter().filter(|one| one.wrong.is_none()).map(decide::ungrouped).max();
    let Some(count) = most.filter(|count| *count > 0) else {
        return Some(());
    };
    let settings = steps.step("settings", SETTINGS, json!({}))?;
    let after = settings.at("/group_after").as_u64().unwrap_or(0) as usize;
    if after == 0 || count <= after {
        return Some(());
    }
    let words = steps.view.words.get(GROUP_CHOICES).and_then(Value::as_str).unwrap_or_default();
    let agent = data["author_name"].as_str().unwrap_or_default();
    let body = words
        .replace("{agent}", &format!("@{agent}"))
        .replace("{count}", &count.to_string())
        .replace("{after}", &after.to_string());
    let said = json!({ "message": data["id"], "body": body.trim() });
    steps.step("suggested", POST, said)?;
    Some(())
}

/// Version 6's: an agent's long list under no heading answered under its message, and nothing said otherwise.
fn cases() -> Vec<Case> {
    let words =
        json!({ GROUP_CHOICES: "{agent} {count} choices, past {after}: put them under `group:` headings." });
    let about = json!({ "project": "shop", "group_choices": true });
    let message = |body: &str, project: Value| {
        json!({ "topic": "channel.message", "data": {
            "id": "m1", "channel": "c1", "project": project, "author_kind": "agent", "author_name": "scout", "body": body,
        } })
    };
    let fourteen: Vec<String> = (1..=14).map(|nth| format!("Choice {nth}")).collect();
    let long = format!("Which?\n\n```decide\n{}\n```\n", fourteen.join("\n"));
    let grouped = format!(
        "Which?\n\n```decide\ngroup: First\n{}\ngroup: Second\n{}\n```\n",
        fourteen[..7].join("\n"),
        fourteen[7..].join("\n")
    );
    let eight = format!("Which?\n\n```decide\n{}\n```\n", fourteen[..8].join(" | "));
    let read = json!({ "key": "settings", "do": SETTINGS, "with": {} });
    let settings = |after: u64| {
        done("settings", SETTINGS, json!({ "most": 100, "find_after": 12, "group_after": after }))
    };
    vec![
        case(
            "an agent that asks with fourteen choices under no heading is told under its message how headings help",
            json!({ "about": about, "words": words, "by": "asked", "heard": message(&long, json!("shop")),
                "done": [settings(10)] }),
            json!({ "do": [read.clone(), { "key": "suggested", "do": POST, "with": {
                "message": "m1",
                "body": "@scout 14 choices, past 10: put them under `group:` headings.",
            } }] }),
        ),
        case(
            "the same choices under headings are said nothing of, with nothing read",
            json!({ "about": about, "words": words, "by": "asked", "heard": message(&grouped, json!("shop")) }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "eight choices under no heading are fewer than the factory says",
            json!({ "about": about, "words": words, "by": "asked", "heard": message(&eight, json!("shop")),
                "done": [settings(10)] }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "with the factory's setting at nothing it suggests nothing",
            json!({ "about": about, "words": words, "by": "asked", "heard": message(&long, json!("shop")),
                "done": [settings(0)] }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "the conductor turned from it suggests nothing",
            json!({ "about": { "project": "shop", "group_choices": false }, "words": words, "by": "asked",
                "heard": message(&long, json!("shop")) }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "another place's message is its own conductor's",
            json!({ "about": about, "words": words, "by": "asked", "heard": message(&long, Value::Null) }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}
