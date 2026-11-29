//! What a card's worker reports, said on the card and, with nobody
//! answering there within the wait, where the fleet reports (`std/asks`),
//! stopped anywhere in the saying and the wait and started again.
//!
//! The scenario is a card worked in a shop where nobody reviews and
//! nobody leads the card: the worker's report is said on the card as its
//! comment, and an hour on, nobody having answered, in the channel with a
//! link to the card. Wherever the daemon goes, the report is on the card
//! once and in the channel once, and the card waits in review.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use kernel::{Clock, Event, ManualClock};
use serde_json::{Value, json};

use crate::found::Grain;
use crate::simulated::{ready, shop_came_to, shop_with_a_board};
use crate::simulation::{Came, Place, Play, Scenario, simulate};
use crate::{Rig, fleets};

const HOUR: Duration = Duration::from_secs(3600);

/// The clock of each play's factory, by its project's folder: plays are
/// made several at a time, each with a clock of its own.
fn clocks() -> &'static Mutex<HashMap<String, ManualClock>> {
    static CLOCKS: OnceLock<Mutex<HashMap<String, ManualClock>>> = OnceLock::new();
    CLOCKS.get_or_init(Default::default)
}

/// A factory on a clock the play moves, whose worker says its program is
/// there, waits to be let go as the simulation's stand-ins do, changes a
/// file and reports it.
async fn node() -> (Rig, PathBuf, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let mut at = None;
    let rig = Rig::with("api-asksplayed", |config, dir| {
        config.clock = Some(Arc::new(moved));
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold, ended) = (file("began"), file("hold"), file("ended"));
        let first = ["read", "tell", &began, "writer", "held", &hold, "writer"];
        let writes = ["write", "CHANGES-%:sum%.md", "changed", "say", "I changed a file."];
        let does = [&first[..], &writes[..], &["append", &ended, "writer"][..]].concat();
        config.adapters.push(("writer".into(), crate::standin::argv(&does)));
        at = Some(dir.to_path_buf());
    })
    .await;
    (Rig::owned(rig).await, at.unwrap(), clock)
}

/// A card is made ready and worked, its report said on it; an hour on,
/// nobody having answered, it is said in the channel.
#[derive(Clone)]
struct Reported;

impl Scenario for Reported {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        let (rig, at, clock) = node().await;
        let dir = shop_with_a_board(&rig, &[]).await;
        let agents = json!([
            { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
            { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "writer" },
        ]);
        fleets::fleet(&rig, json!({ "agents": agents, "asks_first": "" })).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        clocks().lock().unwrap().insert(dir.display().to_string(), clock);
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let id = ready(play, "Add a lamp").await;
                play.notes.insert("card", id);
            }
            // An hour on, once the report waits on the card for an answer:
            // that it does is said and not always kept (`step.waiting`), so
            // it is waited for here and is no place. Done again after a
            // stop, it finds what was said before the stop, and the wait
            // taken up wakes at the time it kept, which has gone by.
            _ => {
                let clock = clocks().lock().unwrap()[play.note("dir")].clone();
                let until = clock.now_ms() + HOUR.as_millis() as i64;
                play.rig
                    .event("step.waiting", move |event| event.data["until"].as_i64() == Some(until))
                    .await;
                clock.advance(HOUR);
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        match nth {
            // The report is said on the card.
            0 => play.times(|place| place.topic == "record.commented" && place.within("std/asks")) > 0,
            // And, nobody having answered, in the channel.
            _ => play.times(|place| place.topic == "run.finished" && place.within("std/asks")) > 0,
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let id = play.note("card").to_string();
        shop_came_to(play, &["shop-worker-1"]).await.with("said on the card", comments(play, &id).await)
    }
}

/// Who said what on the card, as its history keeps it.
async fn comments(play: &Play, card: &str) -> Value {
    let history = play.rig.read(&format!("/api/records/{card}/history")).await;
    let lines = history["history"].as_array().into_iter().flatten();
    lines
        .filter(|line| line["topic"] == "record.commented")
        .map(|line| json!([line["data"]["by"], line["data"]["body"]]))
        .collect()
}

/// Where the saying is under way: the stage asking who leads the card and
/// starting what says it, anything `std/asks` says, what is said on a
/// card, and a message in a channel.
fn in_the_saying(place: &Place) -> bool {
    let starting = place.within("std/working")
        && place.flow == "on.go"
        && ["lead", "asks"].contains(&place.step.as_str());
    starting
        || place.within("std/asks")
        || place.topic == "record.commented"
        || place.topic == "channel.message"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_report_said_on_its_card_and_then_in_the_channel_is_said_once_in_each_wherever_the_daemon_is_stopped()
 {
    let grain = Grain::asked_or(Grain::Where(in_the_saying));
    let found = simulate("a report said on its card and then in the channel", Reported, grain).await;
    found.holds();
}
