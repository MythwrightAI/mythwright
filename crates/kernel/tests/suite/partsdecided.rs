//! What each card of a told line's part of cards came to since the line
//! was told, read from the card's history whichever door decided it.

use kernel::parts::{Cards, Line, Told, Verdict, left};
use serde_json::{Value, json};

fn column() -> Cards {
    Cards { project: "shop".into(), column: "review".into(), fail_to: "doing".into(), ..Cards::default() }
}

fn label() -> Cards {
    Cards { column: String::new(), label: "round-1".into(), ..column() }
}

fn line(ts: i64, topic: &str, data: Value) -> Line {
    Line::of(topic, "user:ada", "Ada", ts, &data)
}

fn moved(ts: i64, from: &str, to: &str, note: &str) -> Line {
    line(ts, "board.item.moved", json!({ "from": from, "to": to, "note": note, "by": "user:ada" }))
}

fn approved(ts: i64) -> Line {
    line(ts, "card.approved", json!({ "card": "shop-1", "by": "Ada", "words": "" }))
}

fn failed(ts: i64, why: &str) -> Line {
    line(ts, "card.failed", json!({ "card": "shop-1", "by": "Ada", "words": why, "stays": "doing" }))
}

fn labelled(ts: i64) -> Line {
    let data =
        json!({ "changed": ["labels"], "was": { "labels": ["ui"] }, "now": { "labels": ["ui", "round-1"] } });
    line(ts, "board.item.updated", data)
}

/// A line told once, at 10.
const ONCE: Told = Told { first: 10, last: 10 };
/// The same told again, at 50.
const TWICE: Told = Told { first: 10, last: 50 };

#[test]
fn a_card_is_what_it_was_last_decided_at_any_door_until_it_is_brought_back() {
    use Verdict::{Fail, Pass};
    let done = Cards { pass_to: "done".into(), ..column() };
    let there = moved(5, "doing", "review", "");
    let back = |ts| moved(ts, "doing", "review", "");
    // The part, when it was told, the card's history, where it is, and what it comes to: the verdict, why, whether
    // it stands, and whether the card waits to be decided.
    type Came = (Option<(Verdict, &'static str, bool)>, bool);
    type Case = (&'static str, Cards, Told, Vec<Line>, &'static str, Came);
    let cases: Vec<Case> = vec![
        ("nobody decided it", column(), ONCE, vec![there.clone()], "review", (None, true)),
        (
            "passed, it stays and waits no more",
            column(),
            ONCE,
            vec![there.clone(), approved(20)],
            "review",
            (Some((Pass, "", true)), false),
        ),
        (
            "failed where it stood, it is failed with why, and waits no more",
            label(),
            ONCE,
            vec![failed(20, "It leans.")],
            "doing",
            (Some((Fail, "It leans.", true)), false),
        ),
        (
            "failed where it stood and moved on since, it is asked about again",
            label(),
            ONCE,
            vec![failed(20, "It leans."), moved(30, "doing", "review", "")],
            "review",
            (Some((Fail, "It leans.", false)), true),
        ),
        (
            "approved and moved on in one write, it is passed once",
            done.clone(),
            ONCE,
            vec![there.clone(), approved(20), moved(20, "review", "done", "")],
            "done",
            (Some((Pass, "", true)), false),
        ),
        (
            "moved by hand to where a passed one goes, it is passed",
            done.clone(),
            ONCE,
            vec![there.clone(), moved(20, "review", "done", "")],
            "done",
            (Some((Pass, "", true)), false),
        ),
        (
            "failed or sent back, it says why",
            column(),
            ONCE,
            vec![there.clone(), moved(20, "review", "doing", " The icon is wrong. ")],
            "doing",
            (Some((Fail, "The icon is wrong.", true)), false),
        ),
        (
            "passed and then sent back, it is failed",
            column(),
            ONCE,
            vec![approved(20), moved(30, "review", "doing", "No.")],
            "doing",
            (Some((Fail, "No.", true)), false),
        ),
        (
            "brought back, it is decided again, and the last is still said",
            column(),
            ONCE,
            vec![moved(20, "review", "doing", "No."), back(30)],
            "review",
            (Some((Fail, "No.", false)), true),
        ),
        (
            "brought back and passed",
            column(),
            ONCE,
            vec![moved(20, "review", "doing", "No."), back(30), approved(40)],
            "review",
            (Some((Pass, "", true)), false),
        ),
        (
            "moved somewhere else it is not decided, and is not there to be",
            column(),
            ONCE,
            vec![moved(20, "review", "done", "")],
            "done",
            (None, false),
        ),
        (
            "what was decided before the line was told is nothing of it",
            column(),
            ONCE,
            vec![approved(3), moved(4, "review", "doing", "No."), there.clone()],
            "review",
            (None, true),
        ),
        (
            "told again, it asks of a card passed again",
            column(),
            TWICE,
            vec![approved(20)],
            "review",
            (Some((Pass, "", false)), true),
        ),
        (
            "and what is decided after that stands",
            column(),
            TWICE,
            vec![approved(20), moved(60, "review", "doing", "No.")],
            "doing",
            (Some((Fail, "No.", true)), false),
        ),
        // Of a label, the column the card stood in as the line was told is what it left.
        (
            "a label's card that left where it stood for where failed ones go is failed, though it is listed still",
            label(),
            ONCE,
            vec![there.clone(), moved(20, "review", "doing", "No.")],
            "doing",
            (Some((Fail, "No.", true)), false),
        ),
        (
            "a label's card brought back where it stood",
            label(),
            ONCE,
            vec![
                moved(20, "review", "doing", "No."),
                moved(25, "doing", "staging", ""),
                moved(30, "staging", "review", ""),
            ],
            "review",
            (Some((Fail, "No.", false)), true),
        ),
        (
            "a label's card begun by whoever works it left no column it stood in to be looked over",
            label(),
            ONCE,
            vec![moved(20, "staging", "review", ""), moved(30, "review", "doing", "")],
            "doing",
            (None, true),
        ),
        (
            "a label's card that was given the label after the line was told is the line's from then on",
            label(),
            ONCE,
            vec![moved(20, "ready", "doing", ""), back(30), labelled(40)],
            "review",
            (None, true),
        ),
        (
            "a label's card passed stays",
            label(),
            ONCE,
            vec![approved(20)],
            "review",
            (Some((Pass, "", true)), false),
        ),
    ];
    for (what, cards, told, lines, status, (came, waits)) in cases {
        let decided = cards.decided(&lines, status, told);
        let said = decided.as_ref().map(|one| (one.verdict, one.why.as_str(), one.stands));
        assert_eq!(said, came, "{what}");
        assert_eq!(cards.waits(status, &["round-1".into()], decided.as_ref()), waits, "{what}");
    }
}

#[test]
fn who_decided_is_whoever_the_history_names_and_an_approval_names_its_own() {
    let step = json!({ "card": "shop-1", "by": "the council", "words": "Good." });
    let lines = [Line::of("card.approved", "user:ada", "factory", 20, &step)];
    let decided = column().decided(&lines, "review", ONCE).unwrap();
    assert_eq!((decided.who.as_str(), decided.why.as_str(), decided.ts), ("the council", "Good.", 20));
    let decided = column().decided(&[moved(30, "review", "doing", "No.")], "doing", ONCE).unwrap();
    assert_eq!((decided.who.as_str(), decided.actor.as_str()), ("Ada", "user:ada"));
}

#[test]
fn how_many_are_left_is_said_in_words() {
    assert_eq!(left(1, 2), "1 of 2 left");
    assert_eq!(left(0, 2), "none left");
    assert_eq!(left(0, 0), "");
}

#[test]
fn a_review_counts_only_when_the_card_moves_on_and_expires_on_return() {
    let cards = Cards { pass_to: "done".into(), ..column() };
    let mut lines = vec![line(20, "card.approved", json!({"by":"reviewer","through":"std/reviewing"}))];
    assert_eq!(cards.decided(&lines, "review", ONCE), None);
    lines.push(moved(21, "review", "review", ""));
    lines.push(moved(22, "review", "done", ""));
    let passed = cards.decided(&lines, "done", ONCE).unwrap();
    assert_eq!((passed.who.as_str(), passed.ts, passed.stands), ("reviewer", 20, true));
    lines.push(moved(23, "done", "review", ""));
    assert!(cards.waits("review", &[], cards.decided(&lines, "review", ONCE).as_ref()));
    lines.push(moved(24, "review", "done", ""));
    assert_eq!(cards.decided(&lines, "done", ONCE).unwrap().ts, 24);
    lines.truncate(1);
    lines.push(approved(25));
    assert_eq!(cards.decided(&lines, "review", ONCE).unwrap().ts, 25);
}
