//! What a fleet's worker asks or reports for a person about a card goes
//! to the card first (`std/asks`): said there as the worker's comment,
//! naming the card's lead, which is asked there as card talk asks it; and
//! where nobody answers on the card within the wait, where the fleet
//! reports, with a link to the card, naming the lead or nobody. The stage
//! row and the card say otherwise, a field at a time.

use std::sync::Arc;
use std::time::Duration;

use kernel::{Clock, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, change, shop};
use crate::lanes::{move_card, said};

const HOUR: Duration = Duration::from_secs(3600);

/// The worker's report, as its stand-in ends with it.
const REPORT: &str = "I changed a file.";

/// A node on a clock the test moves. The worker (`writer`) changes a file
/// and reports it; one that asks (`asker`) asks which colour, and does it
/// once it is told; the helper says the colour where that is asked, and
/// `Noted.` otherwise; and one whose program fails (`broken`).
async fn ticking(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(label, move |config, _| {
        config.clock = Some(Arc::new(moved));
        let writes = ["swallow", "append", "CHANGES.md", "changed", "say", REPORT, "say", "DECISION: done"];
        let does = ["append", "CHANGES.md", "blue", "say", "Done in blue.", "say", "DECISION: done"];
        let asks = ["say", "Which colour should the lamp be?", "say", "DECISION: ask"];
        let asker = [&["read", "where", "Blue, please", "("][..], &does, &[")"], &asks].concat();
        let helps = ["read", "where", "Which colour", "(", "say", "Blue, please.", ")", "say", "Noted."];
        for (name, does) in [
            ("writer", writes.to_vec()),
            ("asker", asker),
            ("helper", helps.to_vec()),
            ("broken", vec!["swallow", "exit", "1"]),
            ("critic", vec!["swallow", "say", "Looks fine.", "say", "DECISION: approve"]),
        ] {
            config.adapters.push((name.into(), crate::standin::argv(&does)));
        }
    })
    .await;
    (Rig::owned(rig).await, clock)
}

/// A shop whose one worker runs on `worker`, with nobody to review: a card
/// worked waits in review for a person.
async fn shop_worked_by(rig: &Rig, worker: &str) {
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": worker },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": worker },
    ]);
    shop_of(rig, agents).await;
}

/// A shop of these rows of `agents`, the program's own say of where its
/// workers' sayings go.
async fn shop_of(rig: &Rig, agents: Value) {
    shop(rig, json!({ "agents": agents, "asks_first": "" })).await;
}

/// Waits until `count` sayings wait on their cards for an answer, until
/// `wait` from now on the test's clock.
async fn all_waiting(rig: &Rig, clock: &ManualClock, wait: Duration, count: usize) {
    let until = clock.now_ms() + wait.as_millis() as i64;
    let mut heard = rig.follow_after(0, "step.waiting");
    let mut seen = 0;
    while seen < count {
        let event = heard.next().await.unwrap();
        if event.data["until"].as_i64() == Some(until) {
            seen += 1;
        }
    }
}

/// The factory's own assistant, of no project, run on `adapter`.
async fn assistant(rig: &Rig, adapter: &str) {
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": adapter, "template": "helper" })).await;
}

async fn say(rig: &Rig, card: &str, words: &str) {
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
}

/// What was said on `card`, oldest first, as who said it and what, once
/// there are `count` comments.
pub(crate) async fn comments(rig: &Rig, card: &str, count: usize) -> Vec<(String, String)> {
    let mut written = rig.follow("collection.history");
    crate::soon(&format!("{count} comments on {card}"), async {
        loop {
            let history = rig.read(&format!("/api/records/{card}/history")).await;
            let said: Vec<(String, String)> = history["history"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|line| line["topic"] == "record.commented")
                .map(|line| {
                    let text = |key: &str| line["data"][key].as_str().unwrap_or_default().to_string();
                    (text("by"), text("body"))
                })
                .collect();
            if said.len() >= count {
                return said;
            }
            written.next().await.unwrap();
        }
    })
    .await
}

/// Waits until `card`'s worker's saying waits on the card for an answer,
/// until `wait` from now on the test's clock: the clock moved after this
/// moves past it.
async fn waiting(rig: &Rig, clock: &ManualClock, wait: Duration) {
    let until = clock.now_ms() + wait.as_millis() as i64;
    rig.event("step.waiting", move |event| event.data["until"].as_i64() == Some(until)).await;
}

/// Waits until a saying of a worker's is over, after `after`.
async fn over(rig: &Rig, after: u64) {
    rig.event("run.finished", move |event| event.seq > after && event.data["blueprint"] == "std/asks@1")
        .await;
}

/// Waits until `count` sayings of workers are over, after `after`: where two
/// wait out the same wait, the first over is not the second, which may not
/// have said anything yet (card 1008).
async fn all_over(rig: &Rig, after: u64, count: usize) {
    let mut heard = rig.follow_after(after, "run.finished");
    crate::soon(&format!("{count} sayings over after {after}"), async {
        let mut seen = 0;
        while seen < count {
            let event = heard.next().await.unwrap();
            if event.data["blueprint"] == "std/asks@1" {
                seen += 1;
            }
        }
    })
    .await;
}

/// Makes `card` ready, and waits for its worker to have said something on
/// it: what was said there then.
async fn worked(rig: &Rig, card: &str, count: usize) -> Vec<(String, String)> {
    move_card(rig, card, "ready", None).await;
    comments(rig, card, count).await
}

/// How many turns `slot` has been given.
async fn turns_of(rig: &Rig, slot: &str) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    // Every journal once: kept one way, the factory's and the project's are one, and read as two each turn was
    // counted twice (card 629).
    rig.said(query).await.iter().filter(|event| event.data["slot"] == slot).count()
}

async fn set(rig: &Rig, card: &str, fields: Value) {
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/board/items/{card}"), Some(&rig.token), Some(fields)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}

fn worker() -> String {
    "agent:shop-worker-1".to_string()
}

#[tokio::test]
async fn a_workers_report_is_said_on_the_card_naming_the_agent_that_follows_it_which_answers_there_and_nothing_goes_to_the_channel()
 {
    let (rig, clock) = ticking("api-leads-followed").await;
    shop_worked_by(&rig, "writer").await;
    assistant(&rig, "helper").await;
    let id = add(&rig, "Add a lamp", &[]).await;
    say(&rig, &id, "@assistant keep an eye on this one").await;
    comments(&rig, &id, 2).await;

    // Worked, its report is the worker's comment, naming the assistant,
    // which answers it there.
    let before = rig.mark();
    let lines = worked(&rig, &id, 4).await;
    assert_eq!(lines[2], (worker(), format!("@assistant {REPORT}")), "{lines:?}");
    assert_eq!(lines[3], ("agent:assistant".to_string(), "Noted.".to_string()), "{lines:?}");
    assert_eq!(turns_of(&rig, "assistant").await, 2, "asked by the person, and by the report");
    over(&rig, before).await;

    // Answered on the card, nothing goes to the channel, then or later.
    clock.advance(2 * HOUR);
    let asks = rig.read(&format!("/api/board/items/{id}/asks")).await;
    assert_eq!(asks["lead"], "assistant", "{asks}");
    let channel = said(&rig).await;
    assert!(!channel.contains(REPORT) && !channel.contains(&format!("[{id}]")), "{channel}");
}

#[tokio::test]
async fn a_report_nobody_answers_on_the_card_goes_to_the_channel_after_the_wait_naming_the_lead_or_nobody() {
    let (rig, clock) = ticking("api-leads-unanswered").await;
    shop_worked_by(&rig, "writer").await;

    // With nobody leading it, nobody is named, on the card or after.
    let id = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    waiting(&rig, &clock, HOUR).await;
    assert_eq!(comments(&rig, &id, 1).await, [(worker(), REPORT.to_string())]);
    assert!(!said(&rig).await.contains(REPORT), "not before its time");
    clock.advance(HOUR);
    over(&rig, before).await;
    let told = format!(
        "shop-worker-1 reported on [{id}](/shop/board#{id}) (on the card, where nobody has answered in 1h):\n\n{REPORT}"
    );
    assert!(said(&rig).await.contains(&told), "{}", said(&rig).await);

    // An agent it is given to leads it: named, and asked, it fails to answer, and the channel names it.
    assistant(&rig, "broken").await;
    let lamp = add(&rig, "Add a shade", &[]).await;
    set(&rig, &lamp, json!({ "assignee": "agent:assistant" })).await;
    let before = rig.mark();
    move_card(&rig, &lamp, "ready", None).await;
    waiting(&rig, &clock, HOUR).await;
    let lines = comments(&rig, &lamp, 1).await;
    assert_eq!(lines[0], (worker(), format!("@assistant {REPORT}")), "{lines:?}");
    rig.event("agent.turn.finished", |event| event.data["slot"] == "assistant").await;
    clock.advance(HOUR);
    over(&rig, before).await;
    let told = format!("@assistant shop-worker-1 reported on [{lamp}](/shop/board#{lamp}) (on the card");
    assert!(said(&rig).await.contains(&told), "{}", said(&rig).await);
}

#[tokio::test]
async fn a_workers_question_is_said_on_the_card_naming_its_lead_whose_answer_there_has_the_round_go_on() {
    let (rig, clock) = ticking("api-leads-asked").await;
    shop_worked_by(&rig, "asker").await;
    assistant(&rig, "helper").await;
    let id = add(&rig, "Add a lamp", &[]).await;
    say(&rig, &id, "@assistant keep an eye on this one").await;
    comments(&rig, &id, 2).await;

    // The question names the assistant first, and whoever `tells` names;
    // the assistant's answer is the answer, and the worker does the work.
    let lines = worked(&rig, &id, 6).await;
    assert_eq!(lines[2].0, worker(), "{lines:?}");
    assert!(lines[2].1.starts_with("@assistant @ada Which colour should the lamp be?"), "{lines:?}");
    assert_eq!(lines[3], ("agent:assistant".to_string(), "Blue, please.".to_string()), "{lines:?}");
    assert_eq!(lines[4], (worker(), "@assistant Done in blue.".to_string()), "{lines:?}");
    // And it is asked of the report too, which it answers there.
    assert_eq!(lines[5].0, "agent:assistant", "{lines:?}");
    let card = crate::fleets::card(&rig, &id).await;
    assert_eq!(card["status"], "review", "{card}");

    clock.advance(2 * HOUR);
    let channel = said(&rig).await;
    assert!(!channel.contains("Which colour") && !channel.contains("Done in blue"), "{channel}");
}

#[tokio::test]
async fn a_row_or_a_card_says_where_its_workers_report_goes_first_how_long_it_waits_then_and_whom_it_names() {
    let (rig, clock) = ticking("api-leads-settings").await;
    shop_worked_by(&rig, "writer").await;
    assistant(&rig, "helper").await;

    // The row says the channel first: said there at once, by the worker as
    // it always was, the lead named under it, and not on the card.
    change(&rig, "stages", "work", json!({ "asks_first": "channel" })).await;
    let first = add(&rig, "Add a lamp", &[]).await;
    say(&rig, &first, "@assistant keep an eye on this one").await;
    comments(&rig, &first, 2).await;
    let before = rig.mark();
    move_card(&rig, &first, "ready", None).await;
    over(&rig, before).await;
    // Said by the worker itself there, as it always was, and the lead named.
    let told = format!(
        "{REPORT}\n@assistant shop-worker-1 reported on [{first}](/shop/board#{first}), as said here."
    );
    assert!(said(&rig).await.contains(&told), "{}", said(&rig).await);
    assert_eq!(comments(&rig, &first, 2).await.len(), 2, "nothing more on the card");
    let asks = rig.read(&format!("/api/board/items/{first}/asks")).await;
    assert_eq!(
        asks["cells"][0],
        json!({ "name": "asks_first", "value": "channel", "from": "column", "wrong": null })
    );
    change(&rig, "stages", "work", json!({ "asks_first": "" })).await;

    // A card that waits for good, and one that goes nowhere more: on the
    // card, and never in the channel.
    let never = add(&rig, "Add a shelf", &[]).await;
    set(&rig, &never, json!({ "asks_wait": "never" })).await;
    let before = rig.mark();
    move_card(&rig, &never, "ready", None).await;
    over(&rig, before).await;
    assert_eq!(comments(&rig, &never, 1).await, [(worker(), REPORT.to_string())]);
    let nowhere = add(&rig, "Add a till", &[]).await;
    set(&rig, &nowhere, json!({ "asks_then": "nowhere" })).await;
    let before = rig.mark();
    move_card(&rig, &nowhere, "ready", None).await;
    waiting(&rig, &clock, HOUR).await;
    clock.advance(2 * HOUR);
    over(&rig, before).await;
    let channel = said(&rig).await;
    assert!(
        !channel.contains(&format!("[{never}]")) && !channel.contains(&format!("[{nowhere}]")),
        "{channel}"
    );
    let asks = rig.read(&format!("/api/board/items/{never}/asks")).await;
    assert_eq!(asks["cells"][1]["from"], "card", "{asks}");
    assert!(asks["says"].as_str().unwrap().contains("for good (this card's)"), "{asks}");

    // A card that names nobody: the assistant that follows it is not named
    // nor asked, and the channel names nobody.
    let unnamed = add(&rig, "Add a sign", &[]).await;
    set(&rig, &unnamed, json!({ "asks_lead": "off" })).await;
    say(&rig, &unnamed, "@assistant keep an eye on this one").await;
    comments(&rig, &unnamed, 2).await;
    let turns = turns_of(&rig, "assistant").await;
    let before = rig.mark();
    move_card(&rig, &unnamed, "ready", None).await;
    waiting(&rig, &clock, HOUR).await;
    assert_eq!(comments(&rig, &unnamed, 3).await[2], (worker(), REPORT.to_string()));
    clock.advance(HOUR);
    over(&rig, before).await;
    assert_eq!(turns_of(&rig, "assistant").await, turns, "nobody named, nobody asked");
    let told = format!("\nshop-worker-1 reported on [{unnamed}](/shop/board#{unnamed}) (on the card");
    assert!(said(&rig).await.contains(&told), "{}", said(&rig).await);
}

#[tokio::test]
async fn what_applies_to_a_card_is_said_with_where_each_field_came_from_and_a_word_none_is_said_wrong() {
    let (rig, _clock) = ticking("api-leads-shown").await;
    shop_worked_by(&rig, "writer").await;
    change(&rig, "stages", "work", json!({ "asks_wait": "2h" })).await;
    let id = add(&rig, "Add a lamp", &[]).await;
    set(&rig, &id, json!({ "asks_lead": "off", "asks_then": "soon" })).await;
    let asks = rig.read(&format!("/api/board/items/{id}/asks")).await;
    let cells: Vec<(&str, &str, &str)> = asks["cells"]
        .as_array()
        .unwrap()
        .iter()
        .map(|cell| {
            (cell["name"].as_str().unwrap(), cell["value"].as_str().unwrap(), cell["from"].as_str().unwrap())
        })
        .collect();
    assert_eq!(
        cells,
        [
            ("asks_first", "card", "default"),
            ("asks_wait", "2h", "column"),
            ("asks_then", "channel", "default"),
            ("asks_lead", "off", "card"),
        ]
    );
    assert_eq!(asks["cells"][2]["wrong"], "`asks_then` is `channel` or `nowhere`; it says `soon`", "{asks}");
    assert_eq!(asks["stage"], "work", "{asks}");
    assert_eq!(asks["lead"], Value::Null, "{asks}");
}

#[tokio::test]
async fn a_report_whose_card_was_reviewed_and_merged_since_never_reaches_the_channel_and_one_left_where_it_was_does()
 {
    let (rig, clock) = ticking("api-leads-moved-on").await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "critic", "permission": "read" },
    ]);
    shop_of(&rig, agents).await;
    // Reviewed and merged as its report waits on it, it was acted on.
    let id = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "done", before).await;
    assert_eq!(comments(&rig, &id, 1).await[0], (worker(), REPORT.to_string()));
    // Whether its wait heard the card move on, or it found the card moved
    // on before it began to wait, it says nothing more, then or later.
    over(&rig, before).await;
    clock.advance(2 * HOUR);
    assert!(!said(&rig).await.contains(&format!("[{id}]")), "{}", said(&rig).await);

    // With nobody to review it, it stays where it was, and an hour on the channel has it.
    change(&rig, "agents", "reviewer", json!({ "count": 0 })).await;
    let left = add(&rig, "Add a shade", &[]).await;
    let before = rig.mark();
    move_card(&rig, &left, "ready", None).await;
    waiting(&rig, &clock, HOUR).await;
    clock.advance(HOUR);
    over(&rig, before).await;
    assert!(said(&rig).await.contains(&format!("reported on [{left}]")), "{}", said(&rig).await);
}

#[tokio::test]
async fn what_another_agents_turn_in_the_round_answers_goes_to_the_card_first_and_to_the_channel_after_the_wait()
 {
    let (rig, clock) = ticking("api-leads-looked").await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic" },
        { "title": "looker", "role": "looker", "count": 1, "adapter": "critic", "permission": "read" },
    ]);
    shop_of(&rig, agents).await;
    let look = json!({
        "title": "Look", "stage": "work", "order": 15, "does": "std/turn", "role": "looker",
        "ends": ["approve=on send_back=back"], "with": ["told=Look at what was changed and say whether it may be kept"],
    });
    crate::fleets::add_row(&rig, "segments", look).await;
    let id = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    all_waiting(&rig, &clock, HOUR, 2).await;
    let mut lines = comments(&rig, &id, 2).await;
    lines.sort();
    assert_eq!(
        lines,
        [("agent:shop-looker-1".to_string(), "Looks fine.".to_string()), (worker(), REPORT.to_string())]
    );
    assert!(!said(&rig).await.contains("Looks fine."), "nothing in the channel before its time");
    clock.advance(HOUR);
    // Both sayings, the worker's and the looker's, waited out the same hour: each is over before the channel is read.
    all_over(&rig, before, 2).await;
    let channel = said(&rig).await;
    assert!(
        channel.contains(&format!("shop-looker-1 reported on [{id}]")) && channel.contains("Looks fine."),
        "{channel}"
    );
    assert!(channel.contains(&format!("shop-worker-1 reported on [{id}]")), "{channel}");
}

#[tokio::test]
async fn a_reply_under_the_workers_saying_on_the_card_is_an_answer_there_and_nothing_goes_to_the_channel() {
    let (rig, clock) = ticking("api-leads-replied").await;
    shop_worked_by(&rig, "writer").await;
    let id = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    waiting(&rig, &clock, HOUR).await;
    assert_eq!(comments(&rig, &id, 1).await, [(worker(), REPORT.to_string())]);
    // Ada replies under it, in its thread, and not on the card itself.
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let first =
        history["history"].as_array().unwrap().iter().find(|line| line["topic"] == "record.commented");
    let at = first.unwrap()["seq"].as_u64().unwrap();
    let reply = json!({ "body": "Seen, thanks.", "parent": rig.number(at) });
    rig.send(&format!("/api/records/{id}/comments"), reply).await;
    over(&rig, before).await;
    clock.advance(2 * HOUR);
    let lines = comments(&rig, &id, 2).await;
    assert_eq!(lines[1].1, "Seen, thanks.", "{lines:?}");
    assert!(!said(&rig).await.contains(&format!("[{id}]")), "{}", said(&rig).await);
}
