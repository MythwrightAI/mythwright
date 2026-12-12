//! What a council's seats come to, by what it is for: a table of cases
//! that reaches every word the count can answer, and what a council's
//! settings are read as.

use std::collections::BTreeSet;

use deciding::council::{Bar, OUTCOMES, Seat, asking, counted, counted_by, read, seated};
use serde_json::json;

fn seat(by: &str, decision: &str, words: &str) -> Seat {
    Seat { by: by.into(), decision: decision.into(), words: words.into() }
}

const WORDS: (&str, &str) = ("approve", "reject");

/// A case: what it is, the outcome, the seats, how many are needed, and the word and sentence it comes to.
type Case = (&'static str, &'static str, Vec<Seat>, i64, &'static str, &'static str);

#[test]
fn what_a_councils_seats_come_to_is_counted_by_what_it_is_for_and_never_ranks_them() {
    let (a, b, c) =
        (seat("ann", "approve", "Fine."), seat("bo", "reject", "No."), seat("cy", "", "could not answer"));
    let cases: Vec<Case> = vec![
        (
            "one approves alone",
            "verdict",
            vec![a.clone()],
            0,
            "passed",
            "Approved: 1 of 1 chose `approve` (1 needed).",
        ),
        (
            "of two, more than half is both: one against is not approved",
            "verdict",
            vec![a.clone(), b.clone()],
            0,
            "failed",
            "Not approved: 1 of 2 chose `approve`, 1 `reject` (2 needed).",
        ),
        (
            "of two, one needed: approved",
            "verdict",
            vec![a.clone(), b.clone()],
            1,
            "passed",
            "Approved: 1 of 2 chose `approve` (1 needed).",
        ),
        (
            "nobody against and too few for it: undecided",
            "verdict",
            vec![a.clone(), c.clone()],
            0,
            "undecided",
            "Undecided: 1 of 2 chose `approve`, none `reject` (2 needed).",
        ),
        (
            "scores, a seat that gave none left out of the count",
            "score",
            vec![seat("ann", "7", ""), seat("bo", "9", ""), seat("cy", "", "")],
            0,
            "scored",
            "Scored 8 of 10 on average by 2 of 3 (from 7 to 9).",
        ),
        (
            "a score past the scale is none",
            "score",
            vec![seat("ann", "11", ""), seat("bo", "x", "")],
            0,
            "unscored",
            "No score: none of the 2 seats gave one.",
        ),
        (
            "a summary counts who answered",
            "summary",
            vec![a.clone(), seat("bo", "", "  ")],
            0,
            "answered",
            "1 of 2 answered.",
        ),
        ("a summary nobody answered", "summary", vec![seat("", "", "")], 0, "unanswered", "0 of 1 answered."),
    ];
    let mut reached = BTreeSet::new();
    for (case, outcome, seats, needed, came, says) in cases {
        let got = counted(outcome, &seats, needed, WORDS, 10).unwrap_or_else(|why| panic!("{case}: {why}"));
        assert_eq!((got.came, got.says.as_str()), (came, says), "{case}");
        reached.insert(got.came);
    }
    let every = ["passed", "failed", "undecided", "scored", "unscored", "answered", "unanswered"];
    assert_eq!(reached, every.into_iter().collect(), "every word the count can answer has a case");
}

#[test]
fn a_score_with_a_pass_mark_passes_or_fails_by_its_mean_and_too_few_scores_are_no_score() {
    let (six, eight, none) = (seat("ann", "6", ""), seat("bo", "8", ""), seat("cy", "", ""));
    let bar = |pass: f64, least: i64| Bar { pass: Some(pass), least };
    let cases: Vec<(&str, Vec<Seat>, Bar, &str, &str)> = vec![
        (
            "a mean at the mark passes",
            vec![six.clone(), eight.clone()],
            bar(7.0, 0),
            "passed",
            "Passed: scored 7 of 10 on average by 2 of 2 (from 6 to 8; 7 to pass).",
        ),
        (
            "a mean under it does not",
            vec![six.clone(), six.clone(), none.clone()],
            bar(7.0, 0),
            "failed",
            "Not passed: scored 6 of 10 on average by 2 of 3 (from 6 to 6; 7 to pass).",
        ),
        (
            "with a mark, more than half have to score",
            vec![eight.clone(), none.clone(), none.clone()],
            bar(7.0, 0),
            "unscored",
            "No score: 1 of 3 scored, 2 needed.",
        ),
        (
            "as many as it says it takes",
            vec![six.clone(), eight.clone(), none.clone()],
            bar(5.0, 3),
            "unscored",
            "No score: 2 of 3 scored, 3 needed.",
        ),
        (
            "with no mark, `least` alone holds a score to enough scores",
            vec![eight.clone(), none.clone()],
            Bar { pass: None, least: 2 },
            "unscored",
            "No score: 1 of 2 scored, 2 needed.",
        ),
        (
            "a mark of nought is none",
            vec![six.clone()],
            Bar { pass: Some(0.0), least: 0 },
            "scored",
            "Scored 6 of 10 on average by 1 of 1 (from 6 to 6).",
        ),
    ];
    for (case, seats, bar, came, says) in cases {
        let got =
            counted_by("score", &seats, 0, WORDS, 10, bar).unwrap_or_else(|why| panic!("{case}: {why}"));
        assert_eq!((got.came, got.says.as_str()), (came, says), "{case}");
    }
    let one = [six.clone()];
    assert!(counted_by("score", &one, 0, WORDS, 10, bar(11.0, 0)).is_err(), "a mark past the scale");
    assert!(counted_by("score", &one, 0, WORDS, 10, bar(5.0, 2)).is_err(), "more scores than seats");
}

#[test]
fn a_score_says_its_middle_and_its_mean_to_a_tenth() {
    let seats = [seat("a", "6", ""), seat("b", "7", ""), seat("c", "7", ""), seat("d", "10", "")];
    let got = counted("score", &seats, 0, WORDS, 10).unwrap();
    assert_eq!(
        got.figures,
        json!({ "seats": 4, "scored": 4, "scale": 10, "mean": 7.5, "median": 7.0, "lowest": 6.0, "highest": 10.0 })
    );
}

#[test]
fn what_cannot_be_counted_is_said_in_a_sentence() {
    let one = [seat("ann", "approve", "")];
    let refused: Vec<(&str, Result<_, String>)> = vec![
        ("no seats", counted("verdict", &[], 0, WORDS, 10)),
        ("an outcome there is not", counted("ranking", &one, 0, WORDS, 10)),
        ("more needed than sit", counted("verdict", &one, 2, WORDS, 10)),
        ("the same word both ways", counted("verdict", &one, 0, ("approve", "approve"), 10)),
        ("a scale of nothing", counted("score", &one, 0, WORDS, 0)),
    ];
    for (case, got) in refused {
        assert!(got.is_err(), "{case}");
    }
    assert_eq!(OUTCOMES, ["verdict", "score", "summary"]);
}

#[test]
fn a_councils_seats_are_read_as_their_kinds_and_settings_that_make_no_sense_are_refused() {
    let said = |seats: &[&str]| seats.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    let read =
        seated(&said(&["agent:ann", "person:@ada", "bot:./check"]), ("independent", "verdict"), 0).unwrap();
    let kinds: Vec<(&str, &str)> = read.iter().map(|(kind, who)| (kind.as_str(), who.as_str())).collect();
    assert_eq!(kinds, [("agent", "ann"), ("person", "ada"), ("bot", "./check")]);
    let refused = [
        (said(&[]), ("independent", "verdict"), 0, "a council has a seat at least"),
        (said(&["ann"]), ("independent", "verdict"), 0, "a seat is `agent:<name>`"),
        (said(&["robot:x"]), ("independent", "verdict"), 0, "a seat is `agent:<name>`"),
        (said(&["agent:ann"]), ("together", "verdict"), 0, "`together` is neither"),
        (said(&["agent:ann"]), ("independent", "ranking"), 0, "`ranking` is none of them"),
        (said(&["agent:ann"]), ("independent", "verdict"), 2, "2 cannot approve of 1 seats"),
        (
            said(&["agent:ann", "person:ada"]),
            ("discuss", "verdict"),
            0,
            "two of its seats at least are agents",
        ),
    ];
    for (seats, settings, needed, why) in refused {
        let got = seated(&seats, settings, needed).unwrap_err();
        assert!(got.contains(why), "{seats:?}: {got}");
    }
}

#[test]
fn who_may_ask_a_council_beside_people_is_each_an_agent_with_no_seat_on_it_and_anything_else_is_refused() {
    let said = |askers: &[&str]| askers.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    let seats = vec![("agent".to_string(), "ann".to_string()), ("person".to_string(), "ada".to_string())];
    assert_eq!(asking(&said(&[]), &seats).unwrap(), Vec::<String>::new(), "none, unless said");
    assert_eq!(asking(&said(&["agent:cleo", "agent: @dan"]), &seats).unwrap(), ["agent:cleo", "agent:dan"]);
    let refused = [
        (said(&["cleo"]), "each `agent:<name>`; `cleo` is not one"),
        (said(&["person:ada"]), "`person:ada` is not one"),
        (said(&["bot:./check"]), "`bot:./check` is not one"),
        (said(&["agent:"]), "`agent:` is not one"),
        (said(&["agent:ann"]), "`agent:ann` sits on the council, so it cannot also ask it"),
    ];
    for (askers, why) in refused {
        let got = asking(&askers, &seats).unwrap_err();
        assert!(got.contains(why), "{askers:?}: {got}");
    }
}

#[test]
fn the_word_a_person_or_a_command_chose_is_read_from_how_their_answer_begins_or_its_last_decision_line() {
    let cases: [(&str, &str, &str); 9] = [
        ("Approve, it reads well.", "verdict", "approve"),
        ("**reject**: the total is wrong", "verdict", "reject"),
        ("I am not sure.", "verdict", ""),
        ("Checked it.\nDECISION: reject\n", "verdict", "reject"),
        ("checked\nDECISION: maybe", "verdict", ""),
        ("7, mostly right", "score", "7"),
        ("8.5 out of ten", "score", "8.5"),
        ("11", "score", ""),
        ("Approve", "summary", ""),
    ];
    for (words, outcome, word) in cases {
        assert_eq!(read(words, outcome, WORDS, 10), word, "{words:?} as a {outcome}");
    }
}
