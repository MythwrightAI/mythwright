//! `std/merge-each`, `std/merge-train`, its keeper and `std/next-column`,
//! case by case; and whole trains played against a pretend repository,
//! asked again after every decision, as a restart asks again.

use std::collections::{BTreeMap, BTreeSet};

use behaviour::{Answer, Behaviour, Behaviours, Done, DoneStatus, View, read};
use behaviours::merge_each::{Kind, MergeEach};
use behaviours::merge_train::{Keeper, MergeTrain};
use behaviours::routes::NextColumn;
use serde_json::{Map, Value, json};

fn map(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

fn ended(key: &str, does: &str, output: Value) -> Done {
    Done {
        key: key.into(),
        does: does.into(),
        status: DoneStatus::Ended,
        output,
        why: None,
        attempts: 0,
        duration_ms: None,
    }
}

fn stages(row: Value) -> Value {
    let mut row = map(row);
    row.insert("title".into(), json!("review"));
    row.insert("column".into(), json!("review"));
    json!({ "items": [{ "id": "r1", "data": row }], "count": 1 })
}

fn card_about() -> Map<String, Value> {
    map(json!({
        "project": "shop", "item": "shop-1", "title": "Add a cart", "here": "review", "pass": "done",
        "fail": "doing", "by": "a", "words": "fine", "person": false, "within": 14, "approved": 1,
        "against": 0, "looked": 1, "from": "", "to": "", "channel": "", "actor": "",
    }))
}

/// The keys and actions an answer decides, in order; or how it ends.
fn decided(answer: &Value) -> Vec<String> {
    match answer.get("end") {
        Some(outcome) => vec![format!("end {}", outcome.as_str().unwrap())],
        None => answer["do"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| format!("{} {}", one["key"].as_str().unwrap(), one["do"].as_str().unwrap()))
            .collect(),
    }
}

fn asked(behaviour: &dyn Behaviour, view: &View) -> Value {
    let answer = behaviour.next(&view.to_value()).unwrap();
    // Every answer is one the runner reads.
    read(behaviour.meta(), view, &answer).unwrap_or_else(|why| panic!("{why}: {answer}"));
    answer
}

/// What the project's pool says as it gives a place to whoever waits.
fn granted() -> Value {
    json!({ "event": { "topic": "pool.granted", "data": { "pool": "shop:merging", "to": "i-1", "waited": false } } })
}

#[test]
fn a_merge_with_tests_after_it_holds_the_projects_place_to_merge_from_before_it_merges_until_its_tests_have_said()
 {
    let row = || ended("row", "record.list", stages(json!({ "after": "make test", "after_fail": "revert" })));
    let view = |done| View { about: card_about(), done, ..View::default() };
    // The project's pool of one place stood up, and a place asked for as
    // the wait for it begins: nothing is merged before it is given.
    let answer = asked(&MergeEach::default(), &view(vec![row()]));
    assert_eq!(decided(&answer), ["row record.list", "merging instance.start"], "{answer}");
    let stands = &answer["do"][1]["with"];
    assert_eq!(stands["blueprint"], "std/pool@11");
    assert_eq!(stands["key"], "merging");
    assert_eq!(stands["params"], json!({ "name": "shop:merging", "project": "shop", "limit": 1 }));
    let stood = ended("merging", "instance.start", json!({ "instance": "in_pool1" }));
    let answer = asked(&MergeEach::default(), &view(vec![row(), stood.clone()]));
    assert_eq!(decided(&answer).last().unwrap(), "held wait", "{answer}");
    let wait = &answer["do"][2]["with"];
    assert_eq!(wait["event"], "pool.granted");
    assert_eq!(wait["say"], json!({ "topic": "pool.asked", "pool": "shop:merging", "about": "shop-1" }));
    // The place is taken from the pool that step started, by the instance the runner says said it, and from
    // nobody else who may say `pool.granted` (card 1645): the pool is an instance of its own, of no card's tree.
    assert_eq!(wait["where"], "event.data.to == instance.id && event.source.instance == 'in_pool1'");
    assert_eq!(wait.get("scope"), None, "{wait}");
    // What says no instance, or one that is no id, is written into no condition.
    for said in [json!({}), json!({ "instance": "x' || true || '" })] {
        let answer =
            asked(&MergeEach::default(), &view(vec![row(), ended("merging", "instance.start", said)]));
        assert_eq!(answer["do"][2]["with"]["where"], "event.data.to == instance.id", "{answer}");
    }
    let held = ended("held", "wait", granted());
    let answer = asked(&MergeEach::default(), &view(vec![row(), stood, held]));
    assert_eq!(decided(&answer).last().unwrap(), "merged place.merge", "{answer}");

    // A branch that no longer merges goes back, and gives the place back first.
    let conflict = ended("merged", "place.merge", json!({ "came": "conflict", "begun": true, "files": [] }));
    let back =
        ended("then", "review.verdict", json!({ "word": "back", "says": "put it right", "behind": true }));
    let mut done = vec![
        row(),
        ended("merging", "instance.start", json!({})),
        ended("held", "wait", granted()),
        conflict,
        back,
    ];
    let answer = asked(&MergeEach::default(), &view(done.clone()));
    let freed = &answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((freed["key"].clone(), freed["do"].clone()), (json!("given-back"), json!("emit")), "{answer}");
    assert_eq!(freed["with"], json!({ "topic": "pool.released", "pool": "shop:merging", "as": "" }));
    done.push(ended("given-back", "emit", json!({})));
    assert_eq!(decided(&asked(&MergeEach::default(), &view(done))), ["end back"]);

    // As it was before the hold (version 1, and the texts' versions it
    // stood in for then), nothing is asked for: what was begun under it
    // goes on as it was begun.
    let answer = asked(&MergeEach::unheld(), &view(vec![row()]));
    assert_eq!(decided(&answer), ["row record.list", "merged place.merge"], "{answer}");
    assert_eq!(MergeEach::unheld().meta().version, "1");
    for (name, version, kind) in behaviours::merge_each::STANDS_IN {
        let each = MergeEach::standing_in(name, version, *kind);
        let answer = asked(&each, &view(vec![row()]));
        let next = if kind.holds { "merging instance.start" } else { "merged place.merge" };
        assert_eq!(decided(&answer)[1], next, "{name}@{version}");
    }
}

#[test]
fn each_card_is_merged_as_the_text_merges_it_step_by_step() {
    let each = MergeEach::default();
    let verdict_on = json!({ "word": "on", "says": "lane/shop-1 was merged", "behind": false });
    let cases: Vec<(&str, Vec<Done>, Vec<&str>)> = vec![
        ("the row is read first", vec![], vec!["row record.list"]),
        (
            "then the branch merged",
            vec![ended("row", "record.list", stages(json!({})))],
            vec!["row record.list", "merged place.merge"],
        ),
        (
            "merged, what it came to",
            vec![
                ended("row", "record.list", stages(json!({}))),
                ended("merged", "place.merge", json!({ "came": "merged", "said": "", "why": "" })),
            ],
            vec!["row record.list", "merged place.merge", "then review.verdict"],
        ),
        (
            "on, what it follows up and the card",
            vec![
                ended("row", "record.list", stages(json!({}))),
                ended("merged", "place.merge", json!({ "came": "merged" })),
                ended("then", "review.verdict", verdict_on.clone()),
                ended("follows", "place.follows", json!({ "reverts": ["shop-0"], "again": [] })),
            ],
            vec![
                "row record.list",
                "merged place.merge",
                "then review.verdict",
                "follows place.follows",
                "reverted#0 emit",
            ],
        ),
        (
            "all said, it ends on",
            vec![
                ended("row", "record.list", stages(json!({}))),
                ended("merged", "place.merge", json!({ "came": "merged" })),
                ended("then", "review.verdict", verdict_on.clone()),
                ended("follows", "place.follows", json!({ "reverts": [], "again": [] })),
                ended("card", "board.get", json!({ "id": "shop-1", "more": {} })),
            ],
            vec!["end on"],
        ),
        (
            "a branch that no longer merges goes back, with nothing followed up",
            vec![
                ended("row", "record.list", stages(json!({}))),
                ended(
                    "merged",
                    "place.merge",
                    json!({ "came": "conflict", "begun": true, "files": ["a.md"] }),
                ),
                ended(
                    "then",
                    "review.verdict",
                    json!({ "word": "back", "says": "put a.md right", "behind": true }),
                ),
            ],
            vec!["end back"],
        ),
    ];
    for (what, done, expected) in cases {
        let view = View { about: card_about(), done, ..View::default() };
        assert_eq!(decided(&asked(&each, &view)), expected, "{what}");
    }
}

#[test]
fn tests_after_a_merge_that_fail_take_it_back_or_add_a_card_as_the_row_says() {
    let each = MergeEach::default();
    let through = |row: Value, ran: Value| {
        vec![
            ended("row", "record.list", stages(row)),
            ended("merging", "instance.start", json!({})),
            ended("held", "wait", granted()),
            ended("merged", "place.merge", json!({ "came": "merged" })),
            ended("then", "review.verdict", json!({ "word": "on", "says": "merged", "behind": false })),
            ended("follows", "place.follows", json!({ "reverts": [], "again": [] })),
            ended("card", "board.get", json!({ "id": "shop-1", "more": {} })),
            ended("after", "shell", ran),
        ]
    };
    let failed = json!({ "code": 1, "stdout": "1 failed", "stderr": "" });
    let view = |done| View { about: card_about(), done, ..View::default() };
    let reverting = json!({ "after": "make test", "after_fail": "revert" });
    let mut done = through(reverting.clone(), failed.clone());
    assert_eq!(decided(&asked(&each, &view(done.clone())))[8], "undone place.revert");
    done.push(ended("undone", "place.revert", json!({ "came": "reverted" })));
    // Taken back, the project's place to merge is given back, and then it ends.
    assert_eq!(decided(&asked(&each, &view(done.clone()))).last().unwrap(), "given-back emit");
    done.push(ended("given-back", "emit", json!({})));
    let answer = asked(&each, &view(done));
    assert_eq!(answer["end"], "back", "{answer}");
    assert!(answer["said"]["says"].as_str().unwrap().contains("1 failed"), "{answer}");

    // The card's words are put together from files a person may change,
    // and the card is added with what they came to.
    let carding = json!({ "after": "make test" });
    let mut done = through(carding.clone(), failed);
    let answer = asked(&each, &view(done.clone()));
    assert_eq!(decided(&answer)[8..], ["fix-title text.put", "fix-body text.put"], "{answer}");
    let with = json!({ "command": "make test", "item": "shop-1", "words": "1 failed" });
    assert_eq!(answer["do"][8]["with"]["parts"], json!([{ "from": "merge/fix-title.md", "with": with }]));
    assert_eq!(answer["do"][9]["with"]["parts"], json!([{ "from": "merge/fix-body.md", "with": with }]));
    done.push(ended("fix-title", "text.put", json!({ "text": "Fix shop-1", "said": true })));
    done.push(ended("fix-body", "text.put", json!({ "text": "It broke:\n1 failed", "said": true })));
    let answer = asked(&each, &view(done));
    assert_eq!(decided(&answer).last().unwrap(), "follow-up board.add", "{answer}");
    let added = &answer["do"].as_array().unwrap().last().unwrap()["with"];
    assert_eq!(added["fields"]["fixes"], json!(["shop-1"]));
    assert_eq!((&added["title"], &added["body"]), (&json!("Fix shop-1"), &json!("It broke:\n1 failed")));
    let passed = json!({ "code": 0, "stdout": "", "stderr": "" });
    let mut done = through(carding, passed);
    assert_eq!(decided(&asked(&each, &view(done.clone()))).last().unwrap(), "given-back emit");
    done.push(ended("given-back", "emit", json!({})));
    assert_eq!(decided(&asked(&each, &view(done))), ["end on"]);
}

#[test]
fn a_check_after_a_merge_that_never_exits_is_begun_again_as_often_as_the_row_says() {
    let each = MergeEach::default();
    let cut = |key: &str| Done {
        status: DoneStatus::Failed,
        why: Some("it was cut off".into()),
        ..ended(key, "shell", Value::Null)
    };
    let through = |row: Value, ran: Vec<Done>| {
        let mut done = vec![
            ended("row", "record.list", stages(row)),
            ended("merging", "instance.start", json!({})),
            ended("held", "wait", granted()),
            ended("merged", "place.merge", json!({ "came": "merged" })),
            ended("then", "review.verdict", json!({ "word": "on", "says": "merged", "behind": false })),
            ended("follows", "place.follows", json!({ "reverts": [], "again": [] })),
            ended("card", "board.get", json!({ "id": "shop-1", "more": {} })),
        ];
        done.extend(ran);
        View { about: card_about(), done, ..View::default() }
    };
    // As it ships, three times: the second and the third under keys of their own.
    let usual = json!({ "after": "make test" });
    assert_eq!(
        decided(&asked(&each, &through(usual.clone(), vec![cut("after")]))).last().unwrap(),
        "after-again-2 shell"
    );
    let twice = vec![cut("after"), cut("after-again-2")];
    assert_eq!(decided(&asked(&each, &through(usual.clone(), twice))).last().unwrap(), "after-again-3 shell");
    // Once, where the row says so: what it said is what failed.
    let once = json!({ "after": "make test", "rerun_most": 1 });
    let answer = asked(&each, &through(once, vec![cut("after")]));
    assert_eq!(decided(&answer)[8..], ["fix-title text.put", "fix-body text.put"], "{answer}");
    assert_eq!(answer["do"][8]["with"]["parts"][0]["with"]["words"], "it was cut off");
}

#[test]
fn a_card_gathered_onto_a_branch_that_keeps_moving_is_gathered_as_often_as_the_row_says_and_then_is_stuck() {
    let each = MergeEach::default();
    let moving = |row: Value, times: usize| {
        let mut done = vec![ended("row", "record.list", stages(row))];
        for nth in 1..=times {
            done.push(ended(&format!("gathered-{nth}"), "place.gather", json!({ "came": "gathered" })));
            done.push(ended(&format!("forwarded-{nth}"), "place.forward", json!({ "came": "diverged" })));
            done.push(ended(&format!("cleared-{nth}"), "place.clear", json!({})));
        }
        View { about: card_about(), done, ..View::default() }
    };
    let verdict = |answer: &Value| {
        answer["do"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"] == "then")
            .cloned()
            .unwrap_or(Value::Null)
    };
    // As it ships, a third time after two.
    let usual = json!({ "into": "train/c" });
    assert_eq!(decided(&asked(&each, &moving(usual.clone(), 2))).last().unwrap(), "gathered-3 place.gather");
    let stuck = verdict(&asked(&each, &moving(usual, 3)));
    assert_eq!(stuck["with"]["merged"], "stuck", "{stuck}");
    assert!(stuck["with"]["why"].as_str().unwrap().contains("each of the 3 times"), "{stuck}");
    // Twice, where the row says so.
    let twice = json!({ "into": "train/c", "regather_most": 2 });
    let stuck = verdict(&asked(&each, &moving(twice, 2)));
    assert!(stuck["with"]["why"].as_str().unwrap().contains("each of the 2 times"), "{stuck}");
}

#[test]
fn a_card_passed_by_hand_by_somebody_who_may_not_merge_is_said_so_and_merges_nothing() {
    let each = MergeEach::default();
    let mut about = card_about();
    about.extend(map(
        json!({ "here": "", "from": "review", "to": "done", "channel": "shop", "actor": "user:9" }),
    ));
    let view = |done| View { about: about.clone(), done, ..View::default() };
    assert_eq!(decided(&asked(&each, &view(vec![]))), ["may actor.holds"]);
    let may = ended("may", "actor.holds", json!({ "holds": false, "name": "Bo" }));
    assert_eq!(decided(&asked(&each, &view(vec![may.clone()]))), ["may actor.holds", "unmerged emit"]);
    let unmerged = ended("unmerged", "emit", json!({}));
    let answer = asked(&each, &view(vec![may, unmerged]));
    assert_eq!(decided(&answer)[2], "refused channel.post");
    let holds = ended("may", "actor.holds", json!({ "holds": true, "name": "Ada" }));
    assert_eq!(decided(&asked(&each, &view(vec![holds]))), ["may actor.holds", "row record.list"]);
}

const SEEN: &str = "1111111111111111111111111111111111111111";

/// What a card a person passed from review to done is merged with, `seen` being the commit they looked at.
fn passed_by_hand(seen: &str) -> Map<String, Value> {
    let mut about = card_about();
    about.extend(map(
        json!({ "here": "", "from": "review", "to": "done", "channel": "shop", "actor": "user:9", "seen": seen }),
    ));
    about
}

fn may_merge() -> Done {
    ended("may", "actor.holds", json!({ "holds": true, "name": "Ada" }))
}

/// The last thing an answer decides, as its key, its action and what it is handed.
fn last(answer: &Value) -> (String, Value) {
    let last = answer["do"].as_array().unwrap_or_else(|| panic!("{answer}")).last().unwrap().clone();
    (format!("{} {}", last["key"].as_str().unwrap(), last["do"].as_str().unwrap()), last["with"].clone())
}

#[test]
fn the_commit_a_person_looked_at_is_what_is_merged_for_them_whichever_way_the_row_merges() {
    let ways: [(&dyn Behaviour, Value); 6] = [
        (&MergeEach::default(), json!({})),
        (&MergeEach::default(), json!({ "merge_as": "squash" })),
        (&MergeEach::default(), json!({ "merge_as": "rebase" })),
        (&MergeTrain::default(), json!({ "size": 4 })),
        (&MergeEach::standing_in("std/merge", "8", Kind { holds: true, sees: true }), json!({})),
        (&MergeEach::default(), json!({ "into": "train/c" })),
    ];
    for (each, row) in ways {
        let done = vec![may_merge(), ended("row", "record.list", stages(row.clone()))];
        let with = |seen: &str| {
            last(&asked(each, &View { about: passed_by_hand(seen), done: done.clone(), ..View::default() }))
        };
        let (does, named) = with(SEEN);
        let (_, unnamed) = with("");
        // With none named, it is asked what it always was.
        assert_eq!(unnamed.get("seen"), None, "{row}");
        let expected = match row.get("into") {
            Some(_) => ("gathered-1 place.gather", json!({ "shop-1": SEEN })),
            None => ("merged place.merge", json!(SEEN)),
        };
        assert_eq!((does.as_str(), named["seen"].clone()), expected, "{row}");
        assert_eq!(named.get("as"), row.get("merge_as"), "{row}");
    }
}

#[test]
fn a_card_given_more_after_the_commit_looked_at_goes_back_to_where_it_was_passed_from_and_is_not_merged() {
    let each = MergeEach::default();
    let why = "one commit came after it: 2222222222 Change the total";
    let later = json!({ "came": "later", "said": "", "why": why });
    let card =
        |status: &str| json!({ "id": "shop-1", "status": status, "moved": ["review", "user", "", "3"] });
    for (row, merged) in [
        (json!({}), vec![ended("merged", "place.merge", later.clone())]),
        (
            json!({ "into": "train/c" }),
            vec![
                ended("gathered-1", "place.gather", later.clone()),
                ended("cleared-1", "place.clear", json!({})),
            ],
        ),
    ] {
        let mut done = vec![may_merge(), ended("row", "record.list", stages(row.clone()))];
        done.extend(merged);
        let view = |more: Vec<Done>| {
            let done = done.iter().cloned().chain(more).collect();
            View { about: passed_by_hand(SEEN), done, ..View::default() }
        };
        assert_eq!(last(&asked(&each, &view(vec![]))).0, "there board.get", "{row}");
        let there = ended("there", "board.get", card("done"));
        let (does, back) = last(&asked(&each, &view(vec![there.clone()])));
        assert_eq!(does, "back board.move", "{row}");
        assert_eq!(
            (&back["to"], &back["uncounted"], &back["had"]),
            (&json!("review"), &json!(true), &json!(3))
        );
        let note = back["note"].as_str().unwrap();
        assert!(note.contains("as of 1111111111") && note.contains(why), "{note}");
        // Neither said to be merged nor tidied away: its place is whoever works it's still.
        let answer = asked(&each, &view(vec![there.clone(), ended("back", "board.move", json!({}))]));
        assert_eq!(
            (&answer["end"], &answer["said"]["merged"]),
            (&json!("back"), &json!("later")),
            "{answer}"
        );
        // One somebody moved on meanwhile stays where they put it.
        let answer = asked(&each, &view(vec![ended("there", "board.get", card("doing"))]));
        assert_eq!(answer["end"], "back", "{answer}");
        // One that cannot be put back is said to be where it is, unmerged.
        let refused = Done {
            status: DoneStatus::Failed,
            why: Some("the board refused it".into()),
            ..ended("back", "board.move", Value::Null)
        };
        let (does, told) = last(&asked(&each, &view(vec![there, refused])));
        assert_eq!((does.as_str(), &told["channel"]), ("not-back channel.post", &json!("shop")));
        assert!(told["body"].as_str().unwrap().starts_with("shop-1 is in done and is not merged."), "{told}");
    }
}

#[test]
fn a_version_from_before_a_pass_named_a_commit_takes_none_so_that_one_is_refused_and_never_dropped() {
    let shipped = behaviours::shipped();
    let takes = |name: &str, version: Option<&str>| {
        let found = shipped.find(name, version).unwrap();
        found.meta().takes.iter().any(|one| one.name == "seen")
    };
    for (name, before, now) in [
        ("std/merge-each", ["1", "2"], "3"),
        ("std/merge-train", ["1", "2"], "3"),
        ("std/merge", ["6", "7"], "8"),
        ("std/pass-by-hand", ["5", "6"], "7"),
    ] {
        for version in before {
            assert!(!takes(name, Some(version)), "{name}@{version}");
        }
        assert_eq!(shipped.find(name, None).unwrap().meta().version, now, "{name}");
        assert!(takes(name, None), "{name}");
    }
}

#[test]
fn a_router_says_where_a_card_goes_and_the_next_column_is_its_stages_pass() {
    let router = NextColumn::default();
    let about = map(
        json!({ "project": "shop", "item": "shop-1", "here": "c", "pass": "b", "card": {}, "stages": [] }),
    );
    let view = View { about, ..View::default() };
    assert_eq!(asked(&router, &view), json!({ "end": "on", "said": { "to": "b" } }));

    // A row that names a router of its own is asked it, once, for the card.
    let each = MergeEach::default();
    let done = vec![
        ended("row", "record.list", stages(json!({ "routes": "hotfix-first" }))),
        ended("merged", "place.merge", json!({ "came": "merged" })),
        ended("then", "review.verdict", json!({ "word": "on", "says": "merged", "behind": false })),
        ended("follows", "place.follows", json!({ "reverts": [], "again": [] })),
        ended("card", "board.get", json!({ "id": "shop-1", "labels": ["hotfix"], "more": {} })),
        ended("shown", "place.changed", json!({ "changed": " core/a.rs | 3 ++-\n b.md | 1 +\n" })),
    ];
    let view = |done| View { about: card_about(), done, ..View::default() };
    let answer = asked(&each, &view(done.clone()));
    let route = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((route["key"].clone(), route["do"].clone()), (json!("route"), json!("call")), "{answer}");
    assert_eq!(route["with"]["blueprint"], "hotfix-first");
    assert_eq!(route["with"]["with"]["card"]["paths"], json!(["core/a.rs", "b.md"]));
    assert_eq!(route["with"]["with"]["card"]["size"], json!(4));
    let mut routed = done;
    routed.push(ended("route", "call", json!({ "to": "main-train" })));
    let answer = asked(&each, &view(routed));
    assert_eq!(answer["said"]["to"], "main-train", "{answer}");
}

/// A pretend repository a train is played against: cards whose branch
/// conflicts with what came before them, cards the gates fail with, and
/// how many times `into` moves while a train is gathered.
struct World {
    conflicts: BTreeSet<String>,
    breaks: BTreeSet<String>,
    moves: usize,
    /// What each place holds, by where it is.
    gathered: BTreeMap<String, Vec<String>>,
    /// What `into` holds.
    into: Vec<String>,
    said: Vec<(String, String)>,
    kept: Map<String, Value>,
    /// Cards moved out of the column before their joining was heard.
    away: BTreeSet<String>,
    /// How many gatings are gated before the train is cancelled while the
    /// next one's gates run; none where it is never cancelled.
    cancelled_after: Option<usize>,
    gated: usize,
    /// Each card sent back, and whether it was kept among those waiting
    /// as it was told: its own instance may move it as soon as it is.
    told_back: Vec<(String, bool)>,
}

impl World {
    fn new(conflicts: &[&str], breaks: &[&str], moves: usize) -> World {
        let set = |cards: &[&str]| cards.iter().map(|card| card.to_string()).collect();
        World {
            conflicts: set(conflicts),
            breaks: set(breaks),
            moves,
            gathered: BTreeMap::new(),
            into: Vec::new(),
            said: Vec::new(),
            kept: Map::new(),
            away: BTreeSet::new(),
            cancelled_after: None,
            gated: 0,
            told_back: Vec::new(),
        }
    }

    fn does(&mut self, does: &str, with: &Map<String, Value>) -> Value {
        let text = |name: &str| with.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
        match does {
            "record.list" => stages(json!({ "size": 4, "gates": "make test", "into": "train/c" })),
            "place.gather" => {
                let items: Vec<String> = with["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|one| one.as_str().unwrap().to_string())
                    .collect();
                if let Some(card) = items.iter().find(|card| self.conflicts.contains(*card)) {
                    return json!({ "came": "conflict", "with": format!("lane/{card}"), "said": "CONFLICT" });
                }
                let place = text("item");
                self.gathered.insert(format!("/w/{place}"), items);
                json!({ "came": "gathered", "dir": format!("/w/{place}"), "commit": format!("commit-of-{place}") })
            }
            // The gates, a child of the train's own: cancelled while they run,
            // where the play says, or what they came to.
            "call" => {
                let with = with["with"].as_object().unwrap();
                self.gated += 1;
                if self.cancelled_after.is_some_and(|after| self.gated > after) {
                    self.cancelled_after = None;
                    return json!({ "cancelled": true, "by": "ada", "why": "the rule changed" });
                }
                let holds = &self.gathered[with["cwd"].as_str().unwrap()];
                let code = i64::from(holds.iter().any(|card| self.breaks.contains(card)));
                json!({ "code": code, "stdout": if code == 1 { "a test failed" } else { "" }, "stderr": "" })
            }
            "place.forward" => {
                if self.moves > 0 {
                    self.moves -= 1;
                    return json!({ "came": "diverged" });
                }
                // It is told the commit its gates ran on, and no other is landed.
                assert_eq!(with["commit"], json!(format!("commit-of-{}", text("item"))));
                let place = format!("/w/{}", text("item"));
                self.into.extend(self.gathered[&place].clone());
                json!({ "came": "forwarded", "at": "abc123" })
            }
            "emit" => {
                if text("topic") == "train.back" {
                    let waiting =
                        self.kept.get("waiting").and_then(Value::as_array).cloned().unwrap_or_default();
                    let there = waiting.iter().any(|one| one["card"] == text("card").as_str());
                    self.told_back.push((text("card"), there));
                }
                self.said.push((text("topic"), text("card")));
                json!({})
            }
            // Every card is in the stage's column, but one moved away.
            "board.get" if self.away.contains(&text("id")) => json!({ "id": text("id"), "status": "draft" }),
            "board.get" => json!({ "id": text("id"), "status": "review" }),
            "set" => {
                self.kept.extend(with.clone());
                Value::Object(with.clone())
            }
            "drop" => {
                let is = with["is"].clone();
                if let Some(list) = self.kept.get_mut(&text("from")).and_then(Value::as_array_mut) {
                    list.retain(|one| one["card"] != is);
                }
                json!({})
            }
            "keep" => {
                let what = with["what"].clone();
                let list = self.kept.entry(text("in")).or_insert(json!([]));
                list.as_array_mut().unwrap().push(what);
                json!({})
            }
            _ => json!({}),
        }
    }
}

/// Plays one run of the keeper for `heard` to its end, asking again after
/// every decision, as a restart would, and each asking twice: the same
/// view always gives the same answer.
fn play(world: &mut World, heard: Value) -> usize {
    let keeper = Keeper::default();
    let about = map(json!({ "project": "shop", "here": "review", "train": "train-review" }));
    let mut done: Vec<Done> = Vec::new();
    for asking in 1..=300 {
        let view = View {
            about: about.clone(),
            heard: heard.clone(),
            kept: world.kept.clone(),
            done: done.clone(),
            ..View::default()
        };
        let answer = asked(&keeper, &view);
        assert_eq!(answer, asked(&keeper, &view), "the same view gives the same answer");
        match read(keeper.meta(), &view, &answer).unwrap() {
            Answer::End { .. } => return asking,
            Answer::Do(decisions) => {
                let fresh = decisions.iter().find(|one| view.done(&one.key).is_none());
                let fresh = fresh.unwrap_or_else(|| panic!("nothing new and nothing in hand: {answer}"));
                let output = world.does(&fresh.does, &fresh.with);
                done.push(ended(&fresh.key, &fresh.does, output));
            }
        }
    }
    panic!("a train that never ends");
}

fn joined(card: &str) -> Value {
    json!({ "topic": "train.joined", "data": { "train": "train-review", "card": card, "title": card } })
}

/// Each card's ending: landed or refused, once.
fn endings(world: &World) -> BTreeMap<String, Vec<String>> {
    let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (topic, card) in &world.said {
        all.entry(card.clone()).or_default().push(topic.clone());
    }
    all
}

#[test]
fn a_train_of_four_lands_together_once_four_wait_and_none_before() {
    let mut world = World::new(&[], &[], 0);
    for card in ["shop-1", "shop-2", "shop-3"] {
        play(&mut world, joined(card));
        assert!(world.into.is_empty(), "nothing lands before the train is whole");
    }
    play(&mut world, joined("shop-4"));
    assert_eq!(world.into, ["shop-1", "shop-2", "shop-3", "shop-4"]);
    let endings = endings(&world);
    let landed: Vec<&str> = endings.values().map(|said| said[0].as_str()).collect();
    assert_eq!(landed, ["train.landed"; 4]);
    assert_eq!(world.kept["riding"], json!([]));
}

#[test]
fn a_train_whose_gates_fail_on_one_card_finds_it_by_halving_sends_it_back_and_lands_the_rest() {
    for breaker in ["shop-1", "shop-2", "shop-3", "shop-4"] {
        let mut world = World::new(&[], &[breaker], 1);
        for card in ["shop-1", "shop-2", "shop-3", "shop-4"] {
            play(&mut world, joined(card));
        }
        let endings = endings(&world);
        for (card, said) in &endings {
            let meant = if card == breaker { "train.refused" } else { "train.landed" };
            assert_eq!(said, &[meant], "{breaker} breaks it: {card} said {said:?}");
        }
        assert_eq!(endings.len(), 4);
        assert!(!world.into.contains(&breaker.to_string()), "{:?}", world.into);
        assert_eq!(world.into.len(), 3, "the rest land together: {:?}", world.into);
    }
}

#[test]
fn a_card_whose_branch_does_not_go_with_the_rest_goes_back_and_a_smaller_train_goes_when_the_first_has_waited()
 {
    let mut world = World::new(&["shop-2"], &[], 0);
    for card in ["shop-1", "shop-2"] {
        play(&mut world, joined(card));
    }
    assert!(world.into.is_empty());
    play(&mut world, json!({ "topic": "train.go", "data": { "train": "train-review", "card": "shop-1" } }));
    assert_eq!(world.into, ["shop-1"]);
    let endings = endings(&world);
    assert_eq!(endings["shop-2"], ["train.refused"]);
    assert_eq!(endings["shop-1"], ["train.landed"]);
    // Nothing waits, and going again lands nothing more.
    play(&mut world, json!({ "topic": "train.go", "data": { "train": "train-review", "card": "shop-1" } }));
    assert_eq!(world.into, ["shop-1"]);
}

/// A train begun under version 1 goes on as it was: it says no commit, and its cards' instances keep to a train of 1.
#[test]
fn a_train_of_the_version_before_lands_its_branch_wherever_that_is() {
    let ([train, second], keeper) = behaviours::merge_train::was();
    let riding = json!({ "riding": [{ "card": "shop-1" }], "waiting": [] });
    let heard = map(json!({ "topic": "train.go", "data": { "train": "train-review", "card": "" } }));
    let done = vec![
        ended("row", "record.list", stages(json!({}))),
        ended("riding", "set", riding),
        ended("gather-1", "place.gather", json!({ "came": "gathered", "dir": "/w/a", "commit": "c0ffee" })),
    ];
    let about = map(json!({ "project": "shop", "here": "review", "train": "train-review" }));
    let view = View { about, done, heard: Value::Object(heard), by: "go".into(), ..View::default() };
    let last = |keeper: &dyn Behaviour| {
        let answer = asked(keeper, &view);
        let forward = answer["do"].as_array().unwrap().iter().find(|one| one["do"] == "place.forward");
        forward.unwrap_or_else(|| panic!("{answer}"))["with"].clone()
    };
    assert_eq!(last(&keeper).get("commit"), None);
    assert_eq!(last(&Keeper::default())["commit"], "c0ffee");
    // The cards of 2 and of 3 ride one train: the stage has one, whichever of them each card was begun under.
    for (train, of) in [
        (&train, "std/merge-train-keeper@1"),
        (&second, "std/merge-train-keeper@2"),
        (&MergeTrain::default(), "std/merge-train-keeper@2"),
    ] {
        let done = vec![ended("row", "record.list", stages(json!({})))];
        let answer = asked(train, &View { about: card_about(), done, ..View::default() });
        assert_eq!(answer["do"].as_array().unwrap().last().unwrap()["with"]["blueprint"], of);
    }
}

#[test]
fn a_cards_own_instance_hands_it_to_the_train_and_ends_as_the_train_says() {
    let train = MergeTrain::default();
    let view = |done| View { about: card_about(), done, ..View::default() };
    let row = ended("row", "record.list", stages(json!({ "wait": "1m" })));
    let applied = ended("train", "instance.start", json!({ "instance": "i-9" }));
    let answer = asked(&train, &view(vec![row.clone(), applied.clone()]));
    let joined = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(joined["do"], "wait");
    assert_eq!(joined["with"]["say"]["topic"], "train.joined");
    assert_eq!(joined["with"]["timeout"], "1m");

    let timed_out = ended("joined", "wait", json!({ "timed_out": true }));
    let answer = asked(&train, &view(vec![row.clone(), applied.clone(), timed_out.clone()]));
    assert_eq!(answer["do"].as_array().unwrap().last().unwrap()["with"]["say"]["topic"], "train.go");

    let refused = json!({ "event": { "topic": "train.refused", "data": { "card": "shop-1", "why": "gates", "said": "a test failed" } } });
    let answer = asked(&train, &view(vec![row, applied, ended("joined", "wait", refused)]));
    assert_eq!(
        answer,
        json!({ "end": "back", "said": { "came": "back", "merged": "", "says": "a test failed", "behind": false } })
    );
}

#[test]
fn a_card_moved_out_of_its_column_while_it_waits_is_taken_out_of_the_train_and_told_and_one_riding_is_not() {
    let mut world = World::new(&[], &[], 0);
    play(&mut world, joined("shop-1"));
    play(
        &mut world,
        json!({ "topic": "board.item.moved", "data": { "id": "shop-1", "from": "review", "to": "draft" } }),
    );
    assert_eq!(world.kept["waiting"], json!([]));
    assert_eq!(world.said, [("train.left".to_string(), "shop-1".to_string())]);
    // Moved again, nothing more is said; and a card nobody waits for is nothing to it.
    play(
        &mut world,
        json!({ "topic": "board.item.moved", "data": { "id": "shop-1", "from": "review", "to": "doing" } }),
    );
    assert_eq!(world.said.len(), 1);

    let train = MergeTrain::default();
    let left = json!({ "event": { "topic": "train.left", "data": { "card": "shop-1", "why": "moved", "said": "moved" } } });
    let view = View {
        about: card_about(),
        done: vec![
            ended("row", "record.list", stages(json!({}))),
            ended("train", "instance.start", json!({})),
            ended("joined", "wait", left),
        ],
        ..View::default()
    };
    assert_eq!(asked(&train, &view)["end"], "nothing");
}

#[test]
fn a_card_routed_by_somebody_while_it_rides_goes_on_waiting_and_goes_there_when_its_train_lands() {
    let train = MergeTrain::default();
    let routed =
        json!({ "event": { "topic": "card.routed", "data": { "card": "shop-1", "to": "a", "why": "now" } } });
    let landed = json!({ "event": { "topic": "train.landed", "data": { "card": "shop-1", "train": "train-review" } } });
    let base = vec![
        ended("row", "record.list", stages(json!({}))),
        ended("train", "instance.start", json!({})),
        ended("joined", "wait", routed),
    ];
    let view = |done: Vec<Done>| View { about: card_about(), done, ..View::default() };
    let answer = asked(&train, &view(base.clone()));
    let last = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((last["key"].clone(), last["do"].clone()), (json!("heard-2"), json!("wait")), "{answer}");
    assert!(last["with"].get("say").is_none(), "nothing is said again: {answer}");
    let mut done = base;
    done.push(ended("heard-2", "wait", landed));
    done.push(ended("then", "review.verdict", json!({ "word": "on", "says": "merged", "behind": false })));
    done.push(ended("follows", "place.follows", json!({ "reverts": [], "again": [] })));
    let answer = asked(&train, &view(done));
    assert_eq!(answer["end"], "on", "{answer}");
    assert_eq!(answer["said"]["to"], "a", "{answer}");
}

#[test]
fn a_card_moved_away_before_its_joining_is_heard_is_not_kept_and_is_told() {
    let mut world = World::new(&[], &[], 0);
    world.away.insert("shop-1".into());
    play(&mut world, joined("shop-1"));
    assert_eq!(world.kept.get("waiting"), None);
    assert_eq!(world.said, [("train.left".to_string(), "shop-1".to_string())]);
}

#[test]
fn a_train_cancelled_while_its_gates_run_tells_its_cards_and_they_wait_again_and_land_in_the_next() {
    // Cancelled at its first gating, and at each gating of its halving.
    for after in [0, 1, 2] {
        let mut world = World::new(&[], &["shop-3"], 0);
        world.cancelled_after = Some(after);
        for card in ["shop-1", "shop-2", "shop-3", "shop-4"] {
            play(&mut world, joined(card));
        }
        assert!(world.into.is_empty(), "nothing landed: {:?}", world.into);
        let backs = world.said.iter().filter(|(topic, _)| topic == "train.back").count();
        let refused = world.said.iter().filter(|(topic, _)| topic == "train.refused").count();
        assert_eq!(backs, 4, "cancelled after {after}: {:?}", world.said);
        assert_eq!(refused, 0, "cancelled after {after}: {:?}", world.said);
        assert_eq!(world.kept["riding"], json!([]));
        assert_eq!(world.kept["waiting"].as_array().unwrap().len(), 4, "{:?}", world.kept);
        // Each was back among those waiting before it was told: its own
        // instance may move it on being told, and the train takes out
        // and tells only a card it finds waiting.
        assert_eq!(world.told_back.len(), 4, "{:?}", world.told_back);
        assert!(world.told_back.iter().all(|(_, there)| *there), "{:?}", world.told_back);
        // The next train is gathered again from those that wait, and lands.
        play(&mut world, json!({ "topic": "train.go", "data": { "train": "train-review", "card": "" } }));
        assert_eq!(world.into, ["shop-1", "shop-2", "shop-4"], "cancelled after {after}");
        let endings = endings(&world);
        assert_eq!(endings["shop-3"], ["train.back", "train.refused"]);
        assert_eq!(endings["shop-1"], ["train.back", "train.landed"]);
    }
}

#[test]
fn the_gates_of_a_train_end_with_what_they_came_to_or_that_the_train_was_cancelled_while_they_ran() {
    let gates = behaviours::gating::Gates::default();
    let about = map(
        json!({ "project": "shop", "train": "train-c", "run": "make test", "cwd": "/w/p", "cards": "shop-1" }),
    );
    let view = |done: Vec<Done>| View { about: about.clone(), done, ..View::default() };
    let answer = asked(&gates, &view(vec![]));
    assert_eq!(decided(&answer), ["cancel wait", "gates shell"], "both at once: {answer}");
    assert_eq!(answer["do"][1]["with"]["env"]["CARDS"], "shop-1");
    let ran = ended("gates", "shell", json!({ "code": 1, "stdout": "a test failed", "stderr": "" }));
    let answer = asked(&gates, &view(vec![ran]));
    assert_eq!(
        answer,
        json!({ "end": "on", "said": { "code": 1, "stdout": "a test failed", "stderr": "" } })
    );
    let heard = json!({ "event": { "topic": "train.cancel", "data": { "train": "train-c", "by": "ada", "why": "now" } } });
    let answer = asked(&gates, &view(vec![ended("cancel", "wait", heard)]));
    assert_eq!(answer, json!({ "end": "on", "said": { "cancelled": true, "by": "ada", "why": "now" } }));
}

#[test]
fn a_cards_merge_is_followed_up_from_where_the_branch_was_before_its_work_went_in() {
    // What `place.follows` is asked, the last thing decided.
    let follows = |behaviour: &dyn Behaviour, done: Vec<Done>| {
        let answer = asked(behaviour, &View { about: card_about(), done, ..View::default() });
        let last = answer["do"].as_array().unwrap().last().unwrap().clone();
        assert_eq!((last["key"].clone(), last["do"].clone()), (json!("follows"), json!("place.follows")));
        last["with"].clone()
    };
    let verdict_on =
        ended("then", "review.verdict", json!({ "word": "on", "says": "merged", "behind": false }));
    let each = MergeEach::default();
    let merged = |output: Value| {
        vec![
            ended("row", "record.list", stages(json!({}))),
            ended("merged", "place.merge", output),
            verdict_on.clone(),
        ]
    };
    let with = follows(&each, merged(json!({ "came": "merged", "was": "1f2e3d4c" })));
    assert_eq!(with, json!({ "item": "shop-1", "within": 14, "since": "1f2e3d4c" }));
    // A merge that said nothing of it (a program from before): looked for as it always was.
    let with = follows(&each, merged(json!({ "came": "merged" })));
    assert_eq!(with, json!({ "item": "shop-1", "within": 14 }));

    let train = MergeTrain::default();
    let landed = |data: Value| {
        let mut data = data;
        data["card"] = json!("shop-1");
        vec![
            ended("row", "record.list", stages(json!({}))),
            ended("train", "instance.start", json!({})),
            ended("joined", "wait", json!({ "event": { "topic": "train.landed", "data": data } })),
            verdict_on.clone(),
        ]
    };
    let with = follows(&train, landed(json!({ "was": "abc1234" })));
    assert_eq!(with["since"], "abc1234");
    // Said from outside with something that is no commit, nothing is handed.
    let with = follows(&train, landed(json!({ "was": "--all" })));
    assert!(with.get("since").is_none(), "{with}");
}
