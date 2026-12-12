//! A command for the conductor shown in a block of code, a span of code or
//! a quotation (as lifeos-assistant wrote one for the owner to post, on
//! 2026-12-07) is shown, not said to it: the conductor does not answer it,
//! and the one agent of the channel takes what a person said there. The
//! same words said outside them are taken; a command whose words cannot be
//! read is answered with the one thing wrong with them.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What lifeos-assistant posted, the block as it was written.
const SUGGESTED: &str = "Post this in the channel and the conductor asks for the morning note:\n\n```\n\
                         @conductor emit daily-note.asked project=lifeos date=2026-12-07 part=morning\n```";

/// A factory with the project `lifeos`, its channel `floor`, and its one agent there, which answers
/// whatever it is asked with `SUGGESTED`.
async fn lifeos() -> Rig {
    let rig = Rig::with("api-quoted", |config, _| {
        config.adapters.push(("suggests".into(), crate::standin::argv(&["swallow", "say", SUGGESTED])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "lifeos", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "floor", "project": "lifeos" })).await;
    let agent =
        json!({ "name": "lifeos-assistant", "adapter": "suggests", "project": "lifeos", "channel": "floor" });
    rig.send("/api/agents", agent).await;
    rig
}

/// Says `words` on the floor as the owner: the message's id.
async fn say(rig: &Rig, words: &str) -> String {
    let body = Some(json!({ "body": words }));
    let (status, message) =
        rig.call(Method::POST, "/api/channels/floor/messages", Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::OK, "{message}");
    message["id"].as_str().unwrap().to_string()
}

/// Whether `author` is the conductor: the project's, or the factory's bot before it hands over.
fn conductor(author: &Value) -> bool {
    author == "conductor:lifeos" || author == "bot:conductor"
}

/// What `author` said under the message `id` (the conductor, as `conductor`), waited for.
async fn answer(rig: &Rig, id: &str, author: &str) -> Value {
    let (id, author) = (id.to_string(), author.to_string());
    let by =
        move |said: &Value| if author == "conductor" { conductor(said) } else { said == author.as_str() };
    rig.event("channel.message", move |event| {
        event.data["reply_to"] == id.as_str() && by(&event.data["author"])
    })
    .await
    .data
    .clone()
}

#[tokio::test]
async fn a_command_shown_in_code_or_a_quotation_draws_no_answer_and_the_same_words_said_are_taken() {
    let rig = lifeos().await;
    let asked = say(&rig, "@lifeos-assistant what do I post for the morning note?").await;
    let suggested = answer(&rig, &asked, "agent:lifeos-assistant").await;
    assert_eq!(suggested["body"].as_str().unwrap().trim(), SUGGESTED);
    assert_eq!(suggested["mentions"], json!(["conductor"]), "the name is still a name: {suggested}");
    // A person's, in a span of code and in a quotation: said to the channel's one agent, which answers them.
    let mut shown = vec![suggested["id"].as_str().unwrap().to_string()];
    for words in [
        "Typing `@conductor emit daily-note.asked project=lifeos part=morning` is how it is asked?",
        "> @conductor emit daily-note.asked project=lifeos part=morning\nis what it said to post",
    ] {
        let id = say(&rig, words).await;
        answer(&rig, &id, "agent:lifeos-assistant").await;
        shown.push(id);
    }
    // The same words said: taken, and answered after all of those.
    let said =
        say(&rig, "@conductor emit daily-note.asked project=lifeos date=2026-12-07 part=morning").await;
    let taken = answer(&rig, &said, "conductor").await;
    assert!(taken["body"].as_str().unwrap().starts_with("Said `daily-note.asked` ("), "{taken}");
    let floor = rig.read("/api/channels/floor/messages?limit=200").await;
    let answered: Vec<&Value> = floor["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|message| conductor(&message["author"]))
        .filter(|message| shown.iter().any(|id| message["reply_to"] == id.as_str()))
        .collect();
    assert!(answered.is_empty(), "the conductor answered what was only shown to it: {answered:#?}");
    assert_eq!(rig.count_of("daily-note.asked").await, 1);
}

#[tokio::test]
async fn a_command_whose_words_cannot_be_read_is_answered_with_the_one_thing_wrong_and_not_the_whole_list() {
    let rig = lifeos().await;
    let id = say(&rig, "@conductor agent stop").await;
    let wrong = answer(&rig, &id, "conductor").await;
    assert_eq!(
        wrong["body"],
        "`agent stop` needs <name>: it is written `agent stop <name> [--idle]`.\n\n\
         `@conductor help` says everything I take.",
    );
    // A block of code begun after a command is no part of it.
    let id = say(&rig, "@conductor emit daily-note.asked part=morning ```").await;
    let wrong = answer(&rig, &id, "conductor").await;
    assert!(wrong["body"].as_str().unwrap().starts_with("Three backticks mark a block of code"), "{wrong}");
    assert!(!wrong["body"].as_str().unwrap().contains("I take these"), "{wrong}");
    assert_eq!(rig.count_of("daily-note.asked").await, 0);
}
