//! A council of a channel asked once, its seats' answers ballots kept
//! private (`std/council` 7, `std/council-session` 5; card 1076, P2 of
//! `docs/design/councils.md`): two agents of the project, each a ballot
//! written as a row before it is asked; one answers with no word its
//! ballot counts and is asked once more in the same thread, then approves.
//! Stopped anywhere, no ballot is written or handed twice, no seat is asked
//! twice, the one asked again is asked again once, nothing is said twice,
//! and each ballot ends written what its seat came to.
//!
//! Blind (`std/council` 8, `std/council-session` 6; P3), its agents behind walls: each seat's ballot is handed in a
//! channel of its own, made and its agent brought in as it is handed. Stopped anywhere, no seat channel is made twice,
//! nobody is brought in twice, and each seat's channel holds its ballot, its answers and nothing of the other's.
//!
//! Of two questions (P4: a procedure of one's own, the example `two-questions`, loaded as the play is staged), the
//! verdict approved and then a score each seat misses twice: stopped anywhere, no question's ballot is written or
//! handed twice and none of its seats asked twice.
//!
//! Talked over first (P5, `discussion = always`, two turns): stopped anywhere, the room's thread is opened once, no
//! turn of the talk is asked twice, and the votes come after it in that thread.
//!
//! With a captain (P6, a third agent of the project): stopped anywhere, it is handed its ballot once and asked once,
//! and its words are said once, under the count.
//!
//! Drawn (P7, two seats of the role both agents have, picked `first`): stopped anywhere, the seats are drawn once, so
//! the same agents sit every question, and nobody is drawn twice.

use serde_json::{Value, json};

use kernel::Event;

use crate::observed::{alive, asked, node_whose_writer_walled, rows, under_way};
use crate::simulation::{Came, Grain, Place, Play, Scenario, simulate};

const SEATS: [&str; 2] = ["shop-ann", "shop-bo"];
const ASKED: &str = "@review look at the branch shop-12";

/// What the first seat does: answers with no word its ballot counts, and approves once asked again.
const MISSES: &[&str] = &[
    "where",
    "did not end with",
    "(",
    "say",
    "Approve, on a second look.",
    "say",
    "DECISION: approve",
    ")",
    "say",
    "Looks fine to me.",
];

/// Each ballot as it ended: who sat, how it ended, its word and whether it was asked again.
async fn ballots(play: &Play) -> Value {
    let read = play.rig.read("/api/collections/shop/council-ballots/records").await;
    let mut said: Vec<String> = read["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let data = &row["data"];
            format!(
                "{} {} {} {} {}",
                data["question"], data["title"], data["status"], data["word"], data["asked_again"]
            )
        })
        .collect();
    said.sort();
    json!(said)
}

/// A council that keeps ballots, open (its room) or blind (a channel each seat).
#[derive(Clone)]
pub(crate) struct Balloted {
    blind: bool,
    /// Its procedure the example of two questions, loaded live.
    questions: bool,
    /// Its agents talk it over first, two turns.
    talks: bool,
    /// A captain words its report, `shop-cleo`.
    captain: bool,
    /// Its seats two of the role `reviewer`, drawn.
    drawn: bool,
}

/// The procedure of two questions that ships as an example.
const TWO: &str = include_str!("../../../../../examples/councils/two-questions.js");

/// A channel's id by its name, where it is there.
async fn channel(play: &Play, name: &str) -> Option<String> {
    let channels = play.rig.read("/api/channels").await;
    let found = channels["channels"].as_array().into_iter().flatten().find(|one| one["name"] == name);
    found.and_then(|one| one["id"].as_str()).map(str::to_string)
}

/// Every message of a channel's, and of each of its threads, as `<author>: <body>`, in the order of the words: a
/// thing said twice where it was meant once is a fault.
async fn all_said(play: &Play, id: &str) -> Value {
    let top = play.rig.read(&format!("/api/channels/{id}/messages")).await;
    let mut said = Vec::new();
    for one in top["messages"].as_array().cloned().unwrap_or_default() {
        // A person by what they are, since each play's factory gives its owner an id of its own.
        let line = |one: &Value| {
            let author = one["author"].as_str().unwrap_or("");
            let author = if author.starts_with("user:") { "a person" } else { author };
            format!("{author}: {}", one["body"].as_str().unwrap_or(""))
        };
        said.push(line(&one));
        let root = one["id"].as_str().unwrap_or_default();
        let under = play.rig.read(&format!("/api/channels/{id}/messages?thread={root}")).await;
        for reply in under["messages"].as_array().cloned().unwrap_or_default() {
            if reply["id"] != one["id"] {
                said.push(format!("  {}", line(&reply)));
            }
        }
    }
    said.sort();
    json!(said)
}

/// The seat channel of `seat`, as its applier reads the channels: its id, where it is there.
async fn seat_channel(play: &Play, seat: &str) -> Option<String> {
    let channels = play.rig.read("/api/channels").await;
    let title = format!("@review in #shop · {seat}");
    let found =
        channels["channels"].as_array().into_iter().flatten().find(|one| one["title"] == title.as_str());
    found.and_then(|one| one["id"].as_str()).map(str::to_string)
}

/// Who is in a channel, each by what they are: a person as such.
async fn members(play: &Play, id: &str) -> Value {
    let read = play.rig.read(&format!("/api/channels/{id}")).await;
    let mut who: Vec<String> = read["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| one["actor"].as_str())
        .map(|actor| if actor.starts_with("user:") { "a person".to_string() } else { actor.to_string() })
        .collect();
    who.sort();
    json!(who)
}

impl Scenario for Balloted {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_whose_writer_walled("api-simulated", MISSES, self.blind).await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
        rig.post("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
        for (name, adapter) in SEATS.iter().zip(["writer", "critic"]) {
            let agent = json!({ "name": name, "adapter": adapter, "project": "shop", "channel": "shop", "role": "reviewer" });
            rig.send("/api/agents", agent).await;
        }
        let seats: Vec<String> = SEATS.iter().map(|name| format!("agent:{name}")).collect();
        let blind = if self.blind { "yes" } else { "no" };
        let mut params = json!({ "channel": "shop", "name": "review", "seats": seats, "blind": blind });
        if self.drawn {
            params["seats"] = json!(["role:reviewer", "role:reviewer"]);
            params["pick"] = json!("first");
        }
        if self.captain {
            let cleo =
                json!({ "name": "shop-cleo", "adapter": "critic", "project": "shop", "channel": "shop" });
            rig.send("/api/agents", cleo).await;
            params["reporter"] = json!("agent:shop-cleo");
        }
        if self.talks {
            params["discussion"] = json!("always");
            params["turns"] = json!(2);
        }
        if self.questions {
            rig.send("/api/blueprints", json!({ "source": TWO, "file": "two-questions.js" })).await;
            params["procedure"] = json!("two-questions");
        }
        let applied = json!({ "blueprint": "std/council", "key": "council-shop-review", "params": params, "wait": true });
        let (_, answer) = rig.post("/api/apply", applied).await;
        assert!(answer["instance"].is_string(), "{answer}");
        Play::on(rig, &at).await
    }

    /// Ada asks the council, unless what she said is there already.
    async fn act(&self, _: usize, play: &mut Play) {
        let shop = channel(play, "shop").await.expect("#shop");
        let read = play.rig.read(&format!("/api/channels/{shop}/messages")).await;
        let there = read["messages"].as_array().into_iter().flatten().any(|one| one["body"] == ASKED);
        if !there {
            play.rig.send(&format!("/api/channels/{shop}/messages"), json!({ "body": ASKED })).await;
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "instance.finished"
            && event.data["key"].as_str().is_some_and(|key| key.starts_with("council-review-"))
    }

    async fn came_to(&self, play: &Play) -> Came {
        let shop = channel(play, "shop").await.unwrap_or_default();
        let room = channel(play, "shop-review-room").await.unwrap_or_default();
        let mut came = Came::default()
            .with("what #shop holds", all_said(play, &shop).await)
            .with("what the room holds", all_said(play, &room).await)
            .with("the sessions' rows", rows(&play.rig, "shop", "council-sessions").await)
            .with("the ballots", ballots(play).await)
            .with("alive", alive(&play.rig, None).await)
            .with("runs under way", under_way(&play.rig).await);
        // Blind, what each seat's channel holds, and who is in it.
        for seat in SEATS.iter().filter(|_| self.blind) {
            let id = seat_channel(play, seat).await;
            let said = match &id {
                Some(id) => all_said(play, id).await,
                None => json!(null),
            };
            came = came.with(&format!("what {seat}'s channel holds"), said);
            let members = match &id {
                Some(id) => members(play, id).await,
                None => json!(null),
            };
            came = came.with(&format!("who is in {seat}'s channel"), members);
        }
        came.asked = asked(&play.rig, &SEATS).await;
        came
    }
}

/// Every step of the session that writes, hands, asks or says something, and each seat's turn as it is queued.
fn of_the_session(place: &Place) -> bool {
    let handing = [
        "opened",
        "row",
        "ballot-row-1",
        "ballot-row-2",
        "seat-channel-1",
        "seat-channel-2",
        "seat-in-1",
        "seat-in-2",
        "ballot-1",
        "ballot-2",
        "seat-1",
        "seat-2",
        "seat-1-again-asks",
        "seat-1-again",
        "ballot-answered-1",
        "ballot-answered-2",
        "q2-ballot-row-1",
        "q2-ballot-row-2",
        "q2-ballot-1",
        "q2-ballot-2",
        "q2-seat-1",
        "q2-seat-2",
        "q2-seat-1-again",
        "q2-seat-2-again",
        "q2-ballot-answered-1",
        "q2-ballot-answered-2",
        "talk",
        "turn-1",
        "turn-2",
        "captain-ballot",
        "captain",
        "draw",
        "row-ended",
        "said",
        "told",
    ];
    (place.within("std/council-session")
        && place.topic == "step.started"
        && handing.contains(&place.step.as_str()))
        || (place.topic == "agent.turn.queued" && SEATS.contains(&place.who.as_str()))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_that_keeps_ballots_writes_and_hands_each_once_and_asks_a_miss_again_once_wherever_it_is_stopped()
 {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    simulate(
        "a council asked once, its ballots kept, one asked again",
        Balloted { blind: false, questions: false, talks: false, captain: false, drawn: false },
        grain,
    )
    .await
    .holds();
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_blind_council_makes_each_seat_channel_and_brings_each_agent_in_once_and_hands_and_asks_there_wherever_it_is_stopped()
 {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    let blind = Balloted { blind: true, questions: false, talks: false, captain: false, drawn: false };
    simulate("a blind council asked once, a channel each seat, one asked again", blind, grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_of_two_questions_hands_and_asks_each_questions_ballots_once_wherever_it_is_stopped() {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    let two = Balloted { blind: false, questions: true, talks: false, captain: false, drawn: false };
    simulate("a council asked two questions, its procedure loaded live", two, grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_that_talks_it_over_first_opens_its_talk_and_asks_each_turn_once_wherever_it_is_stopped() {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    let talks = Balloted { blind: false, questions: false, talks: true, captain: false, drawn: false };
    simulate("a council that talks it over first, two turns, then votes", talks, grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_with_a_captain_hands_it_its_ballot_and_asks_it_once_wherever_it_is_stopped() {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    let captained = Balloted { blind: false, questions: false, talks: false, captain: true, drawn: false };
    simulate("a council whose captain words its report", captained, grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_of_drawn_seats_draws_them_once_wherever_it_is_stopped() {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    let drawn = Balloted { blind: false, questions: false, talks: false, captain: false, drawn: true };
    simulate("a council whose seats are drawn from a role", drawn, grain).await.holds();
}
