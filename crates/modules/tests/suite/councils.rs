//! The councils written as JavaScript (`examples/councils/`, the council
//! test's four arrangements), each played as the runner would play it:
//! asked, what it decided answered by a stand-in written here, asked
//! again, until it ends. So each is a table of cases, views in and
//! answers out, with no runner and no agent; how one comes through a
//! factory is the API suite's (`councilled.rs`).

use std::sync::Arc;

use behaviour::{Answer, Behaviour, Decision};
use serde_json::{Value, json};

pub const ARGUE: &str = include_str!("../../../../examples/councils/argue.js");
pub const CRITIC: &str = include_str!("../../../../examples/councils/critic.js");
pub const RELAY: &str = include_str!("../../../../examples/councils/relay.js");
pub const PANEL: &str = include_str!("../../../../examples/councils/panel.js");

fn loaded(source: &str) -> Arc<dyn Behaviour> {
    modules::script(source, modules::script::FUEL).unwrap()
}

/// What a stand-in gives a decision: ended with this output, or failed.
enum Gives {
    Ended(Value),
    Failed(&'static str),
}

/// What a play came to: how it ended, what it said, and every decision it
/// made, in order, with what was asked of each agent.
struct Played {
    outcome: String,
    said: Value,
    decided: Vec<Decision>,
}

/// Plays `behaviour` from nothing with `about`, each decision answered by
/// `gives`, as the runner would: everything new of an answer begun, and
/// asked again once those have come back. An answer that waits with
/// nothing in hand would wait for ever, and fails the play.
fn play(behaviour: &dyn Behaviour, about: Value, mut gives: impl FnMut(&Decision) -> Gives) -> Played {
    let mut done: Vec<Value> = Vec::new();
    let mut decided = Vec::new();
    for _ in 0..100 {
        let view = json!({ "about": about, "done": done });
        let answer = behaviour.next(&view).unwrap_or_else(|failed| panic!("{failed}"));
        let read = behaviour::read(behaviour.meta(), &serde_json::from_value(view).unwrap(), &answer)
            .unwrap_or_else(|why| panic!("{why}"));
        let decisions = match read {
            Answer::End { outcome, said } => return Played { outcome, said, decided },
            Answer::Do(decisions) => decisions,
        };
        let new: Vec<Decision> = decisions
            .into_iter()
            .filter(|one| !done.iter().any(|done| done["key"] == json!(one.key)))
            .collect();
        assert!(!new.is_empty(), "it waits with nothing in hand: {answer}");
        // The run failed with what it said, as the runner fails it.
        if let Some(failing) = new.iter().find(|one| one.does == "fail") {
            return Played { outcome: "failed".into(), said: failing.with["message"].clone(), decided };
        }
        for one in new {
            let row = match gives(&one) {
                Gives::Ended(output) => {
                    json!({ "key": one.key, "do": one.does, "status": "ended", "output": output })
                }
                Gives::Failed(why) => {
                    json!({ "key": one.key, "do": one.does, "status": "failed", "why": why, "output": { "slot": "shop-editor-1" } })
                }
            };
            done.push(row);
            decided.push(one);
        }
    }
    panic!("it never ended");
}

/// A turn an agent ended with `decision`, saying `reply`.
fn turn(slot: &str, decision: &str, reply: &str) -> Gives {
    Gives::Ended(json!({ "slot": slot, "decision": decision, "reply": reply }))
}

/// What anything but an agent's turn comes to: the card, and where it is.
fn other(one: &Decision) -> Gives {
    match one.does.as_str() {
        "board.get" => Gives::Ended(json!({ "title": "Add a cart", "body": "A cart." })),
        "place.changed" => Gives::Ended(json!({ "dir": "/shop/.lanes/shop-1", "changed": "cart.txt" })),
        other => panic!("nothing here gives `{other}`"),
    }
}

/// Whether `one` is a turn of the panel's of the kind `kind` (`m`, the
/// moderator's; `s`, a speaker's), keyed by its number.
fn turn_of(one: &Decision, kind: char) -> bool {
    one.key.strip_prefix(kind).is_some_and(|nth| nth.parse::<u32>().is_ok())
}

fn prompt(one: &Decision) -> &str {
    one.with["prompt"].as_str().unwrap_or_default()
}

/// A council's seat, from its key (`r2-seat-3` is seat 3 of round 2).
fn seat(one: &Decision) -> (usize, usize) {
    let (round, seat) = one.key.trim_start_matches('r').split_once("-seat-").unwrap();
    (round.parse().unwrap(), seat.parse().unwrap())
}

#[test]
fn a_council_that_argues_it_out_passes_a_card_once_two_agree_in_the_third_round() {
    let argue = loaded(ARGUE);
    let script =
        [["approve"; 3], ["send_back", "undecided", "approve"], ["undecided", "send_back", "send_back"]];
    let played =
        play(&*argue, json!({ "item": "shop-1", "asking": "go-1" }), |one| match one.does.as_str() {
            "agent.task" => {
                let (round, seat) = seat(one);
                turn(
                    &format!("shop-reviewer-{seat}"),
                    script[seat - 1][round - 1],
                    &format!("<r{seat}#{round}>"),
                )
            }
            _ => other(one),
        });
    assert_eq!(played.outcome, "on");
    assert_eq!(played.said["came"], "on");
    assert_eq!(played.said["says"], "shop-reviewer-1: <r1#3>\n\nshop-reviewer-2: <r2#3>");
    let seats: Vec<&Decision> = played.decided.iter().filter(|one| one.does == "agent.task").collect();
    assert_eq!(seats.len(), 9, "three seats, three rounds");
    for one in &seats {
        let (round, at) = seat(one);
        // Each is shown every seat's words of the rounds before, and none of its own round's.
        let shown = (1..=3).flat_map(|s| (1..round).map(move |r| format!("<r{s}#{r}>")));
        assert!(shown.into_iter().all(|token| prompt(one).contains(&token)), "{}", prompt(one));
        assert!(!prompt(one).contains(&format!("#{round}>")), "{}", prompt(one));
        assert_eq!(one.with["asking"], format!("seat-{at}-go-1-r{round}"));
        assert_eq!(one.with["thread"], format!("argue:shop-1:seat-{at}"));
        assert_eq!(one.with["cwd"], "/shop/.lanes/shop-1");
    }
}

#[test]
fn a_council_that_never_agrees_is_left_after_four_rounds_and_one_that_sends_back_says_why() {
    let argue = loaded(ARGUE);
    let words = ["approve", "send_back", "undecided"];
    let split = play(&*argue, json!({ "item": "shop-2" }), |one| match one.does.as_str() {
        "agent.task" => turn(&format!("shop-reviewer-{}", seat(one).1), words[seat(one).1 - 1], "hm"),
        _ => other(one),
    });
    assert_eq!((split.outcome.as_str(), &split.said["came"]), ("left", &json!("left")));
    assert_eq!(split.decided.iter().filter(|one| one.does == "agent.task").count(), 12);
    let says = split.said["says"].as_str().unwrap();
    assert!(says.starts_with("shop-2: no two of the council agreed in 4 rounds"), "{says}");

    let back = ["send_back", "send_back", "approve"];
    let sent = play(&*argue, json!({ "item": "shop-3" }), |one| match one.does.as_str() {
        "agent.task" => turn(&format!("shop-reviewer-{}", seat(one).1), back[seat(one).1 - 1], "<no>"),
        _ => other(one),
    });
    assert_eq!(sent.outcome, "back");
    assert_eq!(sent.said["says"], "shop-reviewer-1: <no>\n\nshop-reviewer-2: <no>");
    // A seat whose program failed agrees with nobody, and the council goes on.
    let failing =
        play(&*argue, json!({ "item": "shop-4" }), |one| match (one.does.as_str(), one.key.as_str()) {
            ("agent.task", "r1-seat-1") => Gives::Failed("its program ended with 3"),
            ("agent.task", _) => turn("shop-reviewer-x", "approve", "fine"),
            _ => other(one),
        });
    assert_eq!(failing.outcome, "on");
}

#[test]
fn a_critic_that_says_good_lets_the_work_on_and_one_that_says_again_sends_it_back_with_its_words() {
    let critic = loaded(CRITIC);
    let about = json!({ "item": "shop-1", "by": "shop-worker-1", "reply": "<w#1>", "asking": "go-1",
        "told": "Say good or again.", "title": "Add a cart", "dir": "/d" });
    let good = play(&*critic, about.clone(), |_| turn("shop-critic-1", "good", "<c#1>"));
    assert_eq!((good.outcome.as_str(), &good.said["says"]), ("on", &json!("<c#1>")));
    let asked = &good.decided[0];
    assert!(
        prompt(asked).starts_with("Say good or again.") && prompt(asked).contains("<w#1>"),
        "{}",
        prompt(asked)
    );
    assert_eq!((&asked.with["cwd"], &asked.with["asking"]), (&json!("/d"), &json!("go-1-critic")));
    let again = play(&*critic, about.clone(), |_| turn("shop-critic-1", "again", "<c#2>"));
    assert_eq!((again.outcome.as_str(), &again.said["says"]), ("back", &json!("<c#2>")));
    let unsaid = play(&*critic, about.clone(), |_| turn("shop-critic-1", "", "hm"));
    assert_eq!(unsaid.outcome, "back", "anything but good is again");
    let failed = play(&*critic, about, |_| Gives::Failed("its program ended with 3"));
    assert_eq!(failed.outcome, "left");
}

#[test]
fn a_relay_whose_first_editor_fails_is_taken_over_by_another_and_finished_by_the_finisher() {
    let relay = loaded(RELAY);
    let about = json!({ "item": "shop-1", "by": "shop-worker-1", "reply": "<w#1>", "asking": "go-1" });
    let played = play(&*relay, about.clone(), |one| match one.key.as_str() {
        "edited" => Gives::Failed("its program ended with 3"),
        "taken_over" => turn("shop-editor-2", "done", "<e2#1>"),
        "finished" => turn("shop-finisher-1", "done", "<f#1>"),
        _ => other(one),
    });
    assert_eq!((played.outcome.as_str(), &played.said["says"]), ("on", &json!("<f#1>")));
    let keys: Vec<&str> = played.decided.iter().map(|one| one.key.as_str()).collect();
    assert_eq!(keys, ["card", "edited", "taken_over", "finished"]);
    let (over, finish) = (&played.decided[2], &played.decided[3]);
    assert_eq!(over.with["not"], json!(["shop-editor-1"]), "never the one that failed");
    assert!(prompt(over).contains("<w#1>"), "{}", prompt(over));
    assert!(
        prompt(finish).contains("shop-editor-2") && prompt(finish).contains("<e2#1>"),
        "{}",
        prompt(finish)
    );

    let nobody_fails = play(&*relay, about.clone(), |one| match one.does.as_str() {
        "agent.task" => turn("shop-x", "done", "ok"),
        _ => other(one),
    });
    assert_eq!(nobody_fails.decided.len(), 3, "one editor");
    // A finisher that fails fails the round, saying why.
    let failed = play(&*relay, about, |one| match one.key.as_str() {
        "finished" => Gives::Failed("its program ended with 3"),
        "edited" => turn("shop-editor-1", "done", "ok"),
        _ => other(one),
    });
    assert_eq!(failed.outcome, "failed");
    assert_eq!(failed.said, "its finisher could not do it: its program ended with 3");
}

#[test]
fn a_panel_speaks_in_the_order_its_moderator_names_and_ends_where_it_says() {
    let panel = loaded(PANEL);
    let moderator = ["seat-2", "seat-1", "seat-2", "approve"];
    let (mut turns, mut spoke) = (0, 0);
    let played = play(
        &*panel,
        json!({ "item": "shop-1", "asking": "go-1", "told": "Run it.", "members":
        ["seat-1", "seat-2", "seat-3"], "endings": ["approve", "send_back", "person"], "speakers": 6, "turns": 8 }),
        |one| match one.with.get("role").and_then(Value::as_str) {
            Some("moderator") => {
                turns += 1;
                turn("shop-moderator-1", moderator[turns - 1], &format!("<m#{turns}>"))
            }
            Some(_) => {
                spoke += 1;
                turn(&format!("shop-panelist-{spoke}"), "", &format!("<s#{spoke}>"))
            }
            None => other(one),
        },
    );
    assert_eq!((played.outcome.as_str(), &played.said["says"]), ("on", &json!("<m#4>")));
    let order: Vec<&str> = played.decided.iter().skip(2).map(|one| one.key.as_str()).collect();
    assert_eq!(order, ["m1", "s1", "m2", "s2", "m3", "s3", "m4"]);
    let threads: Vec<&Value> =
        played.decided.iter().filter(|one| turn_of(one, 's')).map(|one| &one.with["thread"]).collect();
    assert_eq!(
        threads,
        [&json!("panel:shop-1:seat-2"), &json!("panel:shop-1:seat-1"), &json!("panel:shop-1:seat-2")]
    );
    let last = played.decided.last().unwrap();
    assert!(["<s#1>", "<s#2>", "<s#3>"].iter().all(|token| prompt(last).contains(token)), "{}", prompt(last));
}

#[test]
fn a_moderator_that_never_ends_and_says_a_word_it_may_not_is_stopped_after_its_eight_turns() {
    let panel = loaded(PANEL);
    let moderator = ["seat-1", "merge", "seat-2", "seat-3", "seat-1", "seat-2", "seat-3", "seat-1"];
    let mut turns = 0;
    let played = play(
        &*panel,
        json!({ "item": "shop-2", "members": ["seat-1", "seat-2", "seat-3"],
        "endings": ["approve", "send_back", "person"], "speakers": 6, "turns": 8 }),
        |one| match one.with.get("role").and_then(Value::as_str) {
            Some("moderator") => {
                turns += 1;
                turn("shop-moderator-1", moderator[turns - 1], "hm")
            }
            Some(_) => turn("shop-panelist-1", "", "words"),
            None => other(one),
        },
    );
    assert_eq!(played.outcome, "left");
    assert!(played.said["says"].as_str().unwrap().starts_with("shop-2: the moderator used its 8 turns"));
    let moderated = played.decided.iter().filter(|one| turn_of(one, 'm')).count();
    let spoken = played.decided.iter().filter(|one| turn_of(one, 's')).count();
    assert_eq!((moderated, spoken), (8, 6));
    // Told back that its word was not one it could say, on the turn after.
    let third = played.decided.iter().find(|one| one.key == "m3").unwrap();
    assert!(prompt(third).contains("none of the words you may say there"), "{}", prompt(third));
    // Once the speaking turns are gone, only endings are offered.
    let eighth = played.decided.iter().find(|one| one.key == "m8").unwrap();
    assert_eq!(eighth.with["options"], json!(["approve", "send_back", "person"]));
}
