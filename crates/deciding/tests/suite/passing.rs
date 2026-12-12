//! Which stages a card goes through, by what it is (`deciding::passing`):
//! every way a card passes through a stage or is the stage's, where it
//! goes, and the sentences said of it.

use std::collections::BTreeSet;

use deciding::passing::{BY, Passing, passes, sentence, wrong};

fn lines(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

/// The design stage of a board of five columns, and a card that is a bug labelled `ui`.
fn design() -> Passing {
    Passing {
        title: "design".into(),
        column: "design".into(),
        labels: lines(&["ui"]),
        kinds: lines(&["shop-kinds-3", "bug", "Defect"]),
        pass: "ready".into(),
        columns: lines(&["backlog", "design", "ready", "review", "done"]),
        ..Passing::default()
    }
}

/// A case: what it is, what is asked, and where it goes and why, where it passes.
type Case = (&'static str, Passing, Option<(&'static str, &'static str)>);

#[test]
fn a_card_passes_through_a_stage_its_row_or_it_says_it_skips_and_is_the_stages_otherwise() {
    let cases: Vec<Case> = vec![
        ("nothing said: the stage's", design(), None),
        (
            "a kind it skips, by the word it ships as",
            Passing { skip: lines(&["kind:bug"]), ..design() },
            Some(("ready", "the stage skips cards of kind bug")),
        ),
        (
            "a kind it skips, as the board calls it, in other letters",
            Passing { skip: lines(&["kind:defect"]), ..design() },
            Some(("ready", "the stage skips cards of kind defect")),
        ),
        (
            "a label it skips",
            Passing { skip: lines(&["label:docs", "ui"]), ..design() },
            Some(("ready", "the stage skips cards labelled ui")),
        ),
        ("a kind it skips that the card is not", Passing { skip: lines(&["kind:task"]), ..design() }, None),
        ("only for its kind", Passing { only: lines(&["kind:bug"]), ..design() }, None),
        (
            "only for others",
            Passing { only: lines(&["kind:feature", "label:payments"]), ..design() },
            Some(("ready", "the stage is only for cards of kind feature or cards labelled payments")),
        ),
        (
            "the card says it skips it, by its title",
            Passing { skips: lines(&["Design"]), ..design() },
            Some(("ready", "the card says it skips Design")),
        ),
        (
            "the card goes through it whatever the row says",
            Passing {
                skip: lines(&["kind:bug"]),
                skips: lines(&["design"]),
                through: lines(&["design"]),
                ..design()
            },
            None,
        ),
        (
            "no pass: the board's next column",
            Passing { skip: lines(&["ui"]), pass: String::new(), ..design() },
            Some(("ready", "the stage skips cards labelled ui")),
        ),
        (
            "nowhere to go: the stage's",
            Passing {
                skip: lines(&["ui"]),
                pass: String::new(),
                column: "done".into(),
                title: "done".into(),
                ..design()
            },
            None,
        ),
        (
            "back where it came from passing through: the stage's",
            Passing { skip: lines(&["ui"]), pass: "backlog".into(), came: "backlog".into(), ..design() },
            None,
        ),
    ];
    let mut reached = BTreeSet::new();
    for (case, asked, expected) in cases {
        let came = passes(&asked).unwrap();
        let got = came.passes.then_some((came.to.as_str(), came.why.as_str()));
        assert_eq!(got, expected, "{case}");
        reached.insert(came.by);
    }
    assert_eq!(reached, BY.iter().copied().collect(), "a word no case reaches");
}

#[test]
fn where_a_card_would_pass_and_does_not_it_says_why_for_the_channel() {
    let nowhere = Passing { skip: lines(&["ui"]), pass: String::new(), column: "done".into(), ..design() };
    assert!(passes(&nowhere).unwrap().said.contains("has nowhere to pass it to: say the stage's `pass`"));
    let back = Passing { skip: lines(&["ui"]), pass: "backlog".into(), came: "backlog".into(), ..design() };
    assert!(passes(&back).unwrap().said.contains("so that it is not handed to and fro"));
}

#[test]
fn a_line_that_does_not_read_is_refused_and_said_of_the_row() {
    let refused = passes(&Passing { skip: lines(&["kind:"]), ..design() }).unwrap_err();
    assert!(refused.contains("`kind:` is no line of `skip`"), "{refused}");
    let refused = passes(&Passing { only: lines(&["kind:bug=shop-worker-2"]), ..design() }).unwrap_err();
    assert!(refused.contains("no line of `only`"), "{refused}");
    assert!(wrong("design", &[], &lines(&["kind:bug"])).is_none());
    let said = wrong("design", &[], &lines(&["label:"])).unwrap();
    assert!(
        said.starts_with("The stage design says which cards it is for in words it cannot read"),
        "{said}"
    );
}

#[test]
fn a_rules_sentence_says_which_cards_it_passes_through_and_where() {
    assert_eq!(sentence(&[], &[], "ready"), None);
    assert_eq!(
        sentence(&[], &lines(&["kind:bug"]), "ready").unwrap(),
        "Cards of kind bug pass through to Ready."
    );
    assert_eq!(
        sentence(&lines(&["label:payments"]), &[], "done").unwrap(),
        "It is only for cards labelled payments; any other card passes through to Done."
    );
    assert_eq!(
        sentence(&lines(&["kind:bug"]), &lines(&["trivial"]), "").unwrap(),
        "It is only for cards of kind bug, and not for cards labelled trivial; any other card passes through."
    );
}
