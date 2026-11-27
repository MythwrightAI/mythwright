//! A bot and a watch, each a behaviour that ships as a script, stopped
//! anywhere in what they do and started again.
//!
//! A bot is asked twice, once in the channel and once under a message,
//! and answers with what its command printed: wherever the daemon goes,
//! each is answered once, where it was asked. A watch of a card says each
//! line written into the card's history once: wherever the daemon goes, it
//! says the same lines, each once, in the order they were written.

use kernel::Event;
use serde_json::{Value, json};

use crate::found::Grain;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// What is in `channel`, oldest first: who said what, and to what.
async fn said_in(play: &Play, channel: &str) -> Vec<Value> {
    let messages = play.rig.read(&format!("/api/channels/{channel}/messages")).await;
    messages["messages"].as_array().cloned().unwrap_or_default()
}

fn bodies(said: &[Value], author: &str) -> Vec<Value> {
    said.iter().filter(|one| one["author"] == author).map(|one| one["body"].clone()).collect()
}

/// Whether `event` is a run of a handler of the behaviour named so ending.
fn ended(event: &Event, of: &str) -> bool {
    let of_it = event.data["blueprint"].as_str().is_some_and(|named| named.starts_with(of));
    event.topic == "run.finished" && of_it && event.data["flow"] != "main"
}

/// What a play applies: the behaviour (by the name alone), or the text it
/// took the place of (sent as it shipped), so that the two are played at
/// the same places and must come to the same.
#[derive(Clone, Copy)]
enum Ran {
    Behaviour,
    Text(&'static str),
}

impl Ran {
    fn applied(self, blueprint: &str, key: &str, params: Value) -> Value {
        let mut applied = json!({ "blueprint": blueprint, "key": key, "params": params, "wait": true });
        if let Ran::Text(text) = self {
            applied["source"] = json!(text);
        }
        applied
    }
}

const BOT: &str = include_str!("../../../../blueprints/std/bot.bp");
const WATCH: &str = include_str!("../../../../blueprints/std/watch.bp");

#[derive(Clone)]
struct Answered(Ran);

impl Scenario for Answered {
    const ACTS: usize = 3;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-answering").await;
        rig.send("/api/channels", json!({ "name": "general" })).await;
        Play::on(rig, &at).await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        // A person looks first: what they did before the daemon went is done.
        let said = said_in(play, "general").await;
        let asked = |body: &str| said.iter().find(|one| one["body"] == body).cloned();
        match nth {
            // The bot, applied with the same key as often as it is asked for.
            0 => {
                let says = crate::standin::line(&[
                    "put", "heard ", "var", "MESSAGE", "put", " from ", "var", "AUTHOR",
                ]);
                let params = json!({ "channel": "general", "name": "parrot", "run": says });
                let applied = self.0.applied("std/bot", "bot-parrot", params);
                let (status, _) = play
                    .rig
                    .call(reqwest::Method::POST, "/api/apply", Some(&play.rig.token), Some(applied))
                    .await;
                if status != reqwest::StatusCode::OK {
                    std::future::pending::<()>().await;
                }
                play.notes.insert("applied", "yes".into());
            }
            1 => {
                if asked("@parrot how are we?").is_none() {
                    play.rig
                        .send("/api/channels/general/messages", json!({ "body": "@parrot how are we?" }))
                        .await;
                }
            }
            _ => {
                let root = asked("@parrot how are we?").unwrap()["id"].as_str().unwrap().to_string();
                if asked("@parrot and here?").is_none() {
                    let under = json!({ "body": "@parrot and here?", "thread": root });
                    play.rig.send("/api/channels/general/messages", under).await;
                }
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        // Applied; and then each answer, and the run that said it over:
        // what the bot says is the channel's to say, of no run.
        let over = play.times(|place| place.topic == "run.finished" && place.within("std/bot"));
        match nth {
            0 => play.notes.contains_key("applied") && over > 0,
            // Said as its run ends: that event is not yet among the places passed.
            _ => over > nth || over == nth && ended(event, "std/bot"),
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let said = said_in(play, "general").await;
        let threads: Vec<Value> =
            said.iter().filter(|one| !one["thread"].is_null()).map(|one| one["body"].clone()).collect();
        Came::default()
            .with("what the bot said", json!(bodies(&said, "bot:parrot")))
            .with("what was said under a message", json!(threads))
    }

    /// Stopped while its command runs, the command is not run again: it
    /// is not safe to run twice, so that answer says it was cut short.
    fn meant(&self, place: &Place, usual: &Came) -> Came {
        if place.topic != "step.started" || place.step != "answer" {
            return usual.clone();
        }
        let mut said = usual.clone();
        for what in ["what the bot said", "what was said under a message"] {
            let Some(Value::Array(lines)) = said.same.get_mut(what) else { continue };
            let asked = if what == "what the bot said" { place.nth - 1 } else { 0 };
            if (what == "what the bot said" || place.nth == 2)
                && let Some(line) = lines.get_mut(asked)
            {
                *line = json!(CUT_SHORT);
            }
        }
        said
    }
}

/// What a bot says where the daemon stopped while its command ran.
const CUT_SHORT: &str =
    "I could not answer: was interrupted by a restart, and this action is not safe to repeat automatically";

async fn played_bot(ran: Ran) {
    let grain = Grain::asked_or(Grain::Where(|place| place.within("std/bot")));
    let found = simulate("a bot asked twice", Answered(ran), grain).await;
    found.holds();
    let by_hand = ["SIMULATE", "SIMULATE_AT"].iter().any(|said| std::env::var(said).is_ok());
    assert!(by_hand || found.tried.len() >= 8, "{} places of the bot were played", found.tried.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_bot_asked_twice_answers_each_once_where_it_was_asked_wherever_the_daemon_is_stopped() {
    played_bot(Ran::Behaviour).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_text_a_bot_was_comes_to_the_same_wherever_the_daemon_is_stopped() {
    played_bot(Ran::Text(BOT)).await;
}

#[derive(Clone)]
struct Watched(Ran);

impl Scenario for Watched {
    const ACTS: usize = 4;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-watched").await;
        rig.send("/api/projects", json!({ "name": "Shop" })).await;
        rig.board("shop").await;
        let added = rig.send("/api/board/shop/items", json!({ "title": "Add a cart" })).await;
        let card = added["id"].as_str().unwrap().to_string();
        crate::lanes::history(&rig, &card, "Ada added it to draft").await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("card", card);
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        // A person looks first: what they did before the daemon went is done.
        let card = play.note("card").to_string();
        let status =
            crate::fleets::card(&play.rig, &card).await["status"].as_str().unwrap_or_default().to_string();
        match nth {
            0 => {
                let params = json!({ "record": card, "channel": "general", "name": "cart" });
                let applied = self.0.applied("std/watch", "watch-cart", params);
                let (code, _) = play
                    .rig
                    .call(reqwest::Method::POST, "/api/apply", Some(&play.rig.token), Some(applied))
                    .await;
                if code != reqwest::StatusCode::OK {
                    std::future::pending::<()>().await;
                }
                play.notes.insert("applied", "yes".into());
            }
            1 if status == "draft" => crate::lanes::move_card(&play.rig, &card, "doing", None).await,
            2 => {
                let history = play.rig.read(&format!("/api/records/{card}/history")).await;
                if !history.to_string().contains("With tax, please.") {
                    let said = json!({ "body": "With tax, please." });
                    play.rig.send(&format!("/api/records/{card}/comments"), said).await;
                }
            }
            3 if status != "review" => crate::lanes::move_card(&play.rig, &card, "review", None).await,
            _ => {}
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        let over = play.times(|place| place.topic == "run.finished" && place.within("std/watch"));
        match nth {
            0 => play.notes.contains_key("applied") && over > 0,
            _ => over > nth || over == nth && ended(event, "std/watch"),
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let said = said_in(play, "general").await;
        let card = play.note("card");
        let lines: Vec<Value> = bodies(&said, "bot:cart")
            .into_iter()
            .map(|line| json!(line.as_str().unwrap_or_default().replace(card, "<card>")))
            .collect();
        Came::default().with("what the watch said", json!(lines))
    }
}

async fn played_watch(ran: Ran) {
    let grain = Grain::asked_or(Grain::Where(|place| place.within("std/watch")));
    let found = simulate("a watch of a card", Watched(ran), grain).await;
    found.holds();
    let by_hand = ["SIMULATE", "SIMULATE_AT"].iter().any(|said| std::env::var(said).is_ok());
    assert!(by_hand || found.tried.len() >= 8, "{} places of the watch were played", found.tried.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_watch_of_a_card_says_each_line_of_its_history_once_wherever_the_daemon_is_stopped() {
    played_watch(Ran::Behaviour).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_text_a_watch_was_comes_to_the_same_wherever_the_daemon_is_stopped() {
    played_watch(Ran::Text(WATCH)).await;
}
