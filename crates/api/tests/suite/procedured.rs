//! A council's procedure and formats (card 1076, P4 of `docs/design/councils.md`): the blueprint a session runs is a
//! setting (`procedure`), so a procedure of one's own, loaded while the daemon runs, is what the council's next
//! session runs, and one under way finishes as it began; a ballot keeps the format it was handed with, whatever the
//! council is set to meanwhile; a score may have a pass mark (`pass`, a least mean) and a least number of scores
//! (`least`); and what a seat is handed of the round before about the same thing is its `memory`: nothing, its own
//! word and reason, or every seat's reasons unnamed.
//!
//! The example of two questions ships under `examples/councils/two-questions.js`: a verdict, then, where it is
//! approved, a score of what was approved.

use serde_json::{Value, json};

use crate::Rig;
use crate::sat::{council, ended, rig, rows_of, say, shop, thread};

/// The procedure of two questions that ships as an example.
const TWO: &str = include_str!("../../../../examples/councils/two-questions.js");

/// What each of an agent's turns was asked, oldest first, as the owner is shown them.
async fn prompts(rig: &Rig, slot: &str) -> Vec<String> {
    let (_, turns) = rig.get(&format!("/api/agents/{slot}/turns")).await;
    let mut all: Vec<Value> = turns["turns"].as_array().cloned().unwrap_or_default();
    all.sort_by_key(|one| one["created"].as_i64());
    all.iter().map(|one| one["prompt"].as_str().unwrap_or_default().to_string()).collect()
}

/// A seat that approves a verdict and scores a score: what it is asked for says which.
const JUDGES: &[&str] = &[
    "read",
    "where",
    "Score it from 0 to",
    "(",
    "say",
    "Good work.",
    "say",
    "DECISION: 8",
    ")",
    "say",
    "Fine.",
    "say",
    "DECISION: approve",
];

#[tokio::test]
async fn a_procedure_loaded_while_the_daemon_runs_is_what_the_next_session_runs_and_one_under_way_finishes_as_it_began()
 {
    let mut at = None;
    let rig = Rig::with("api-procedured-live", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-ann"), file("hold-ann"));
        let mut held: Vec<String> = ["read", "tell", &began, "began", "held", &hold, "ann"]
            .iter()
            .map(|one| one.to_string())
            .collect();
        held.extend(JUDGES[1..].iter().map(|one| one.to_string()));
        let held: Vec<&str> = held.iter().map(String::as_str).collect();
        config.adapters.push(("ann".into(), crate::standin::argv(&held)));
        config.adapters.push(("bo".into(), crate::standin::argv(JUDGES)));
        at = Some(dir.to_path_buf());
    })
    .await;
    let rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-ann");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-ann"));
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;

    // Asked, ann is held at work; meanwhile the procedure of two questions is loaded and the council set to run it.
    let after = rig.mark();
    let first = say(&rig, &channel, "@review look at the branch shop-12").await;
    crate::soon("ann to be asked", async { began.next_line().await.unwrap() }).await;
    let loaded = rig.send("/api/blueprints", json!({ "source": TWO, "file": "two-questions.js" })).await;
    assert_eq!(loaded["name"], "two-questions", "{loaded}");
    let applied =
        council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "procedure": "two-questions" })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    crate::pass(&hold, 8);
    let came = ended(&rig, after).await;
    assert_eq!(came["key"], json!(format!("council-review-{first}")), "{came}");
    assert_eq!(came["outputs"]["came"], "passed", "it finished as it began, one question: {came}");
    assert!(came["outputs"].get("questions").is_none(), "{came}");

    // The next session runs the procedure: a verdict, approved, then a score of what was approved.
    let after = rig.mark();
    let second = say(&rig, &channel, "@review look at the branch shop-12 again").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["key"], json!(format!("council-review-{second}")), "{came}");
    assert_eq!(came["outputs"]["came"], "scored", "{came}");
    let asked: Vec<&str> = came["outputs"]["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| one["came"].as_str())
        .collect();
    assert_eq!(asked, ["passed", "scored"], "{came}");
    let said = thread(&rig, &channel, &second).await;
    let last = said.last().unwrap();
    assert!(
        last.contains("Approved: 2 of 2") && last.contains("Scored 8 of 10 on average by 2 of 2"),
        "{said:?}"
    );
    // Each seat handed a ballot a question, each keeping the format it was handed with.
    let ballots = rows_of(&rig, "council-ballots").await;
    let mut kept: Vec<(i64, String, String)> = ballots
        .iter()
        .filter(|one| one["handed"].as_str().is_some_and(|handed| handed.contains("shop-12 again")))
        .map(|one| {
            let said = |key: &str| one[key].as_str().unwrap_or_default().to_string();
            (one["question"].as_i64().unwrap_or_default(), said("title"), said("format"))
        })
        .collect();
    kept.sort();
    let format = |question: i64, who: &str, format: &str| (question, who.to_string(), format.to_string());
    assert_eq!(
        kept,
        [
            format(1, "ann", "verdict: approve or reject"),
            format(1, "bo", "verdict: approve or reject"),
            format(2, "ann", "score: 0 to 10"),
            format(2, "bo", "score: 0 to 10"),
        ],
        "{ballots:?}"
    );
}

#[tokio::test]
async fn a_ballot_keeps_the_format_it_was_handed_with_when_its_council_is_set_otherwise_before_it_is_answered()
 {
    let mut at = None;
    let rig = Rig::with("api-procedured-kept", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-ann"), file("hold-ann"));
        let mut held: Vec<String> = ["read", "tell", &began, "began", "held", &hold, "ann"]
            .iter()
            .map(|one| one.to_string())
            .collect();
        held.extend(JUDGES[1..].iter().map(|one| one.to_string()));
        let held: Vec<&str> = held.iter().map(String::as_str).collect();
        config.adapters.push(("ann".into(), crate::standin::argv(&held)));
        at = Some(dir.to_path_buf());
    })
    .await;
    let rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-ann");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-ann"));
    let (_, channel) = shop(&rig, &["ann"]).await;
    council(&rig, json!({ "seats": ["agent:ann"] })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12").await;
    crate::soon("ann to be asked", async { began.next_line().await.unwrap() }).await;
    // Set to score with a pass mark while her ballot is in hand: what she was handed is a verdict still.
    council(&rig, json!({ "seats": ["agent:ann"], "outcome": "score", "pass": 7 })).await;
    crate::pass(&hold, 8);
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    assert_eq!(came["outputs"]["figures"]["approved"], 1, "{came}");
    let ballots = rows_of(&rig, "council-ballots").await;
    assert_eq!(ballots[0]["format"], "verdict: approve or reject", "{ballots:?}");
    // The next is handed the format it is set to now.
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12 once more").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "8 is over the mark of 7: {came}");
    assert_eq!(came["outputs"]["figures"]["mean"], 8.0, "{came}");
    let ballots = rows_of(&rig, "council-ballots").await;
    assert_eq!(ballots[1]["format"], "score: 0 to 10, passing at 7", "{ballots:?}");
}

#[tokio::test]
async fn a_score_with_a_pass_mark_fails_under_it_and_with_fewer_scores_than_it_takes_is_unscored() {
    let six: &[&str] = &["read", "say", "Not yet.", "say", "DECISION: 6"];
    let none: &[&str] = &["read", "say", "Hard to say."];
    let rig = rig("api-procedured-pass", &[("ann", six), ("bo", none), ("cy", six)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo", "cy"]).await;
    let seats = json!(["agent:ann", "agent:bo", "agent:cy"]);
    council(&rig, json!({ "seats": seats, "outcome": "score", "pass": 7 })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review how good is shop-12?").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "failed", "a mean of 6 by 2 of 3, the mark 7: {came}");
    // Three scores needed, two given: no score at all.
    council(&rig, json!({ "seats": seats, "outcome": "score", "pass": 7, "least": 3 })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review how good is shop-12 now?").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "unscored", "{came}");
}

#[tokio::test]
async fn a_seat_is_handed_its_own_word_and_reason_of_the_round_before_and_with_memory_all_every_seats_reasons_unnamed()
 {
    let rejects: &[&str] = &["read", "say", "The total is wrong.", "say", "DECISION: reject"];
    let approves: &[&str] = &["read", "say", "The cart adds up.", "say", "DECISION: approve"];
    let rig = rig("api-procedured-memory", &[("ann", approves), ("bo", rejects)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;
    for asked in ["@review look at the branch shop-12", "@review look at the branch shop-12 again"] {
        let after = rig.mark();
        say(&rig, &channel, asked).await;
        ended(&rig, after).await;
    }
    // Its usual, `own`: each is handed its own word and reason, and nothing of the other's.
    let (ann, bo) = (prompts(&rig, "ann").await, prompts(&rig, "bo").await);
    assert!(!ann[0].contains("The cart adds up.") && ann[1].contains("The cart adds up."), "{ann:?}");
    assert!(bo[1].contains("The total is wrong.") && !bo[1].contains("The cart adds up."), "{bo:?}");
    assert!(!ann[1].contains("The total is wrong."), "{ann:?}");

    // `all`: every seat's reasons, named by nobody.
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "memory": "all" })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review the branch shop-12, a third look").await;
    ended(&rig, after).await;
    let ann = prompts(&rig, "ann").await;
    assert!(ann[2].contains("The total is wrong.") && ann[2].contains("The cart adds up."), "{ann:?}");
    assert!(!ann[2].contains("bo:") && !ann[2].contains("bo ("), "{ann:?}");

    // `fresh`: nothing of the round before.
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "memory": "fresh" })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review the branch shop-12, a fourth look").await;
    ended(&rig, after).await;
    let ann = prompts(&rig, "ann").await;
    assert!(!ann[3].contains("The cart adds up.") && !ann[3].contains("The total is wrong."), "{ann:?}");
}

#[tokio::test]
async fn a_seat_is_handed_what_it_said_the_round_before_for_every_question_and_not_for_the_first_alone() {
    // Card 1334: memory was handed for the first question alone.
    let rig = rig("api-procedured-every", &[("ann", JUDGES)]).await;
    let (_, channel) = shop(&rig, &["ann"]).await;
    let loaded = rig.send("/api/blueprints", json!({ "source": TWO, "file": "two-questions.js" })).await;
    assert_eq!(loaded["name"], "two-questions", "{loaded}");
    council(&rig, json!({ "seats": ["agent:ann"], "procedure": "two-questions" })).await;
    for asked in ["@review look at the branch shop-12", "@review look at the branch shop-12 again"] {
        let after = rig.mark();
        say(&rig, &channel, asked).await;
        let came = ended(&rig, after).await;
        assert_eq!(came["outputs"]["came"], "scored", "{came}");
    }
    // A verdict, then a score, each round: the second round's score is handed the score's reason, and its verdict
    // the verdict's.
    let ann = prompts(&rig, "ann").await;
    assert_eq!(ann.len(), 4, "{ann:?}");
    assert!(!ann[0].contains("Fine.") && !ann[1].contains("Good work."), "{ann:?}");
    assert!(ann[2].contains("Fine.") && !ann[2].contains("Good work."), "{ann:?}");
    assert!(ann[3].contains("Good work.") && !ann[3].contains("Fine."), "{ann:?}");
    // And each ballot's word the round before is its own question's.
    let ballots = rows_of(&rig, "council-ballots").await;
    let mut before: Vec<(i64, String)> = ballots
        .iter()
        .filter(|one| one["round"] == 2)
        .map(|one| {
            (
                one["question"].as_i64().unwrap_or_default(),
                one["word_before"].as_str().unwrap_or_default().into(),
            )
        })
        .collect();
    before.sort();
    assert_eq!(before, [(1, "approve".to_string()), (2, "8".to_string())], "{ballots:?}");
}
