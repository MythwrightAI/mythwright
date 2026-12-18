//! A form of the command line's catalogue (`catalogue`) said to the factory's bot (card 1636): the request it makes
//! is the one `mw` sends, held to the channel; it is sent once however often the message is handed on, as whoever
//! said it held to the least of what they hold, what the form reaches and the bot's ceiling; what is said back is
//! the form's for every reader; and a form nobody marked for a channel is not taken in one.

use std::sync::{Arc, Mutex};

use catalogue::{Place, Refused, Request, Verb, Words};
use kernel::{BoxFut, Principal};
use serde_json::{Value, json};
use talk::bidden::Routes;

use crate::{Rig, agent};

/// The daemon's routes as a test stands them in: each request kept with the scopes it was asked with, and
/// answered as the test says.
struct Kept {
    asked: Mutex<Vec<(Vec<String>, Request)>>,
    answer: Result<Value, Refused>,
}

impl Kept {
    fn answering(answer: Result<Value, Refused>) -> Arc<Kept> {
        Arc::new(Kept { asked: Mutex::default(), answer })
    }

    fn asked(&self) -> Vec<(Vec<String>, Request)> {
        self.asked.lock().unwrap().clone()
    }
}

impl Routes for Kept {
    fn ask<'a>(
        &'a self,
        _: &'a Principal,
        _: Verb,
        path: String,
        _: Option<Value>,
    ) -> BoxFut<'a, Result<Value, String>> {
        Box::pin(async move { Err(format!("no route here answers `{path}`")) })
    }

    fn request<'a>(&'a self, who: &'a Principal, request: Request) -> BoxFut<'a, Result<Value, Refused>> {
        self.asked.lock().unwrap().push((who.scopes.clone(), request));
        let answer = self.answer.clone();
        Box::pin(async move { answer })
    }
}

/// What a project given back whole answers.
fn back() -> Value {
    json!({ "restored": { "kind": "project", "called": "Yard", "thing": "yard" }, "at": "yard" })
}

/// Words said to a form, by name.
struct Said(Vec<(&'static str, String)>);

impl Words for Said {
    fn word(&self, name: &str) -> &str {
        self.0.iter().find(|(one, _)| *one == name).map_or("", |(_, said)| said.as_str())
    }
}

/// What the bot said in the rig's channels, in order.
async fn bot_said(rig: &Rig) -> Vec<String> {
    let all = rig.events("channel.message").await.into_iter();
    let bots = all.filter(|event| event.data["author"].as_str().is_some_and(|by| by.starts_with("bot:")));
    bots.map(|event| event.data["body"].as_str().unwrap_or_default().to_string()).collect()
}

#[tokio::test]
async fn the_request_a_channel_makes_is_the_command_lines_held_to_a_project_of_the_channels_workspace() {
    let terminal = catalogue::trash::restore("trash_1", false, None);
    assert_eq!((terminal.verb, terminal.path.as_str()), (Verb::Post, "/api/trash/trash_1/restore"));
    assert_eq!(terminal.body, Some(json!({ "beside": false })));
    let form = catalogue::command("trash restore").unwrap();
    let channel = form.channel.as_ref().unwrap();
    let said = Said(vec![("id", "trash_1".into())]);
    let place = Place { channel: "ch_1", project: None, workspace: Some("ws_1") };
    let spoken = (channel.request)(&said, &place).unwrap();
    assert_eq!((spoken.verb, &spoken.path), (terminal.verb, &terminal.path));
    assert_eq!(
        spoken.body,
        Some(
            json!({ "beside": false, "only": { "kind": "project", "channel": "ch_1", "workspace": "ws_1" } })
        )
    );
    assert_eq!(channel.reaches, ["projects:read", "projects:write"]);

    // A project's channel gives back no sibling, and a word that is not an id is never part of an address.
    let floor = Place { channel: "ch_2", project: Some("shop"), workspace: Some("ws_1") };
    assert!((channel.request)(&said, &floor).unwrap_err().contains("This is the channel of `shop`"));
    // Nor where the channel's workspace cannot be told.
    let unknown = Place { channel: "ch_1", project: None, workspace: None };
    assert!((channel.request)(&said, &unknown).unwrap_err().contains("cannot tell which workspace"));
    let odd = Said(vec![("id", "../projects/yard".into())]);
    assert!((channel.request)(&odd, &place).unwrap_err().contains("is not an id in the Trash"));
    // In a terminal the same word is written by its bytes.
    assert_eq!(catalogue::trash::restore("a/b c", true, None).path, "/api/trash/a%2Fb%20c/restore");
}

#[tokio::test]
async fn what_a_restore_answered_is_read_once_for_both_doors_and_said_in_a_channel_without_what_it_was_called()
 {
    let read = catalogue::trash::Restored::read(&back()).unwrap();
    assert_eq!(read.line(), "gave back project `Yard`: it is at `yard`");
    let mut part = back();
    part["left"] = json!(["its channel `ch_9` is still archived: no"]);
    let partly = catalogue::trash::Restored::read(&part).unwrap();
    assert!(
        partly
            .line()
            .ends_with("not all that went with it came back:\n  its channel `ch_9` is still archived: no")
    );
    // An answer that is not whole is no answer.
    for broken in [
        json!(null),
        json!({ "at": "yard" }),
        json!({ "restored": { "kind": "project" }, "at": "y", "left": 3 }),
    ] {
        assert!(catalogue::trash::Restored::read(&broken).is_err(), "{broken}");
    }

    let channel = catalogue::trash::RESTORE.channel.as_ref().unwrap();
    let said = Said(vec![("id", "trash_1".into())]);
    assert_eq!((channel.answered)(&said, &back()), "`trash_1` is given back: a project of this workspace.");
    let incomplete = (channel.answered)(&said, &part);
    assert!(incomplete.contains("but 1 of what went with it did not come back"), "{incomplete}");
    assert!(!incomplete.contains("ch_9") && !incomplete.contains("Yard"), "{incomplete}");
    let unread = (channel.answered)(&said, &json!(null));
    assert!(unread.contains("look whether it is there"), "{unread}");
    // A refusal is a sentence written for its reason, never the route's own words.
    let by = |reason: Option<&str>, status: u16, why: &str| Refused {
        status,
        why: why.into(),
        reason: reason.map(str::to_string),
    };
    let denied =
        by(Some("denied"), 403, "Ada (key `narrow`) is not allowed to do this (needs `projects:write`)");
    assert_eq!(
        (channel.refused)(&said, &denied),
        "You may not give `trash_1` back here (needs `projects:write`)."
    );
    let odd = by(Some("denied"), 403, "Ada may not (needs `x` and `y`) or so (needs `pro jects`)");
    assert_eq!((channel.refused)(&said, &odd), "You may not give `trash_1` back here (needs `x`).");
    let missing =
        by(Some("missing"), 404, "there is nothing in the Trash of this workspace called `trash_1`");
    assert!(
        (channel.refused)(&said, &missing).starts_with("There is nothing in the Trash of this workspace")
    );
    let whole = (channel.refused)(&said, &by(Some("whole"), 409, "Barn took `barn-talk`"));
    assert!(
        whole.contains("It is still in the Trash: `mw trash restore trash_1` gives it back whole"),
        "{whole}"
    );
    let place = (channel.refused)(&said, &by(Some("place"), 400, "#floor is the channel of `shop`"));
    assert!(place.starts_with("A project is given back only in a channel of its workspace's own"), "{place}");
    let taken = (channel.refused)(&said, &by(Some("taken"), 409, "there is a project called `yard` again"));
    assert!(!taken.contains("yard") && taken.contains("trash restore trash_1"), "{taken}");
    // Where the outcome is not known, it says to look, never that nothing happened.
    for unknown in
        [by(Some("unknown"), 500, "the disk"), by(None, 502, ""), by(None, 400, "could not be asked")]
    {
        let said_of = (channel.refused)(&said, &unknown);
        assert!(said_of.contains("is not known here: look whether it is there"), "{said_of}");
        assert!(!said_of.contains("the disk") && !said_of.contains("asked"), "{said_of}");
    }
}

#[tokio::test]
async fn only_a_form_marked_for_a_channel_is_taken_in_one_and_its_line_is_among_what_the_bot_takes() {
    let takes: Vec<&str> = talk::commanded::takes().into_iter().map(|(written, _)| written).collect();
    assert!(takes.contains(&"trash restore <id>"), "{takes:?}");
    assert_eq!(takes.last(), Some(&"help"));
    for form in catalogue::COMMANDS {
        assert_eq!(takes.contains(&form.written), form.channel.is_some(), "{}", form.key);
    }
    // The rest of the Trash is a terminal's.
    for said in ["trash", "trash forget trash_1", "trash list", "trash --keep 0"] {
        let words: Vec<String> = said.split(' ').map(str::to_string).collect();
        let read = talk::commanded::Command::read(&words, None);
        assert!(read.is_err(), "`{said}` is taken: {:?}", read.ok());
    }
    let words: Vec<String> = ["trash", "restore", "trash_1"].map(str::to_string).to_vec();
    assert!(matches!(
        talk::commanded::Command::read(&words, None),
        Ok(talk::commanded::Command::Catalogued { .. })
    ));
    // Every scope a form reaches is among what the bot reaches, and named.
    let reaches = talk::commanded::reaches();
    assert!(reaches.contains(&"projects:write") && reaches.contains(&"board:write"), "{reaches:?}");
}

#[tokio::test]
async fn a_message_handed_on_twice_is_done_once_as_whoever_said_it_held_to_the_least_of_three() {
    let rig = Rig::new().await;
    let poster = agent("poster", &["channels", "projects", "board"]);
    rig.channels.create("general", None, "everything", &poster).await.unwrap();
    let message =
        rig.channels.post("general", &poster, "@conductor trash restore trash_1", None).await.unwrap();
    let routes = Kept::answering(Ok(back()));
    for _ in 0..2 {
        talk::bidden::answer(&rig.channels, routes.as_ref(), &poster, &message, Some("ws_1")).await;
    }
    let asked = routes.asked();
    assert_eq!(asked.len(), 1, "{asked:?}");
    // What the poster holds, held to what the form reaches: never the board, which the poster holds too.
    assert_eq!(asked[0].0, ["projects:read", "projects:write"]);
    // Held to the workspace whose switches were read for it.
    assert_eq!(asked[0].1.body.as_ref().unwrap()["only"]["workspace"], "ws_1");
    assert_eq!(bot_said(&rig).await, ["`trash_1` is given back: a project of this workspace."]);

    // A ceiling below the form's reach is what is asked; a poster below both is what they hold.
    rig.channels
        .hold_speaker(Some(vec!["channels".into(), "projects:read".into()]), &crate::ada())
        .await
        .unwrap();
    let held = rig.channels.post("general", &poster, "@conductor trash restore trash_2", None).await.unwrap();
    talk::bidden::answer(&rig.channels, routes.as_ref(), &poster, &held, Some("ws_1")).await;
    assert_eq!(routes.asked()[1].0, ["projects:read"]);
    rig.channels.hold_speaker(None, &crate::ada()).await.unwrap();
    let reader = agent("reader", &["channels", "projects:read"]);
    rig.channels.join(&crate::own(), "general", "agent:reader", "reader").await.unwrap();
    let less = rig.channels.post("general", &reader, "@conductor trash restore trash_3", None).await.unwrap();
    talk::bidden::answer(&rig.channels, routes.as_ref(), &reader, &less, Some("ws_1")).await;
    assert_eq!(routes.asked()[2].0, ["projects:read"]);
}

#[tokio::test]
async fn a_form_switched_off_in_a_workspace_is_not_asked_there_and_is_elsewhere() {
    let rig = Rig::new().await;
    let poster = agent("poster", &["channels", "projects"]);
    rig.channels.create("general", None, "everything", &poster).await.unwrap();
    let speaker = &rig.channels.speaker;
    // Whoever does not manage the factory switches nothing, and what is no form a channel says is not switched.
    assert!(speaker.switch("ws_1", "trash restore", false, &poster).await.is_err());
    assert!(speaker.switch("ws_1", "trash forget", false, &crate::ada()).await.is_err());
    assert_eq!(
        speaker.switch("ws_1", "trash restore", false, &crate::ada()).await.unwrap(),
        ["trash restore"]
    );
    assert_eq!(rig.topics("channel.speaker_switched").await.len(), 1);
    // The same again writes nothing.
    speaker.switch("ws_1", "trash restore", false, &crate::ada()).await.unwrap();
    assert_eq!(rig.topics("channel.speaker_switched").await.len(), 1);

    let routes = Kept::answering(Ok(back()));
    let here = rig.channels.post("general", &poster, "@conductor trash restore trash_1", None).await.unwrap();
    talk::bidden::answer(&rig.channels, routes.as_ref(), &poster, &here, Some("ws_1")).await;
    assert!(routes.asked().is_empty());
    assert!(
        bot_said(&rig).await[0].starts_with("`trash restore` is switched off in this workspace's channels")
    );
    let elsewhere =
        rig.channels.post("general", &poster, "@conductor trash restore trash_1", None).await.unwrap();
    talk::bidden::answer(&rig.channels, routes.as_ref(), &poster, &elsewhere, Some("ws_2")).await;
    assert_eq!(routes.asked().len(), 1);
    assert!(speaker.switch("ws_1", "trash restore", true, &crate::ada()).await.unwrap().is_empty());
    assert!(speaker.off().is_empty());
    // Where the channel's workspace cannot be told, its switches cannot be read, and nothing is asked.
    let nowhere =
        rig.channels.post("general", &poster, "@conductor trash restore trash_1", None).await.unwrap();
    talk::bidden::answer(&rig.channels, routes.as_ref(), &poster, &nowhere, None).await;
    assert_eq!(routes.asked().len(), 1);
    let said = bot_said(&rig).await;
    assert!(said.last().unwrap().starts_with("I cannot tell which workspace this channel is in"), "{said:?}");
}
