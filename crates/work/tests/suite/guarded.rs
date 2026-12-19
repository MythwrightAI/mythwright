//! A column a gate guards: which moves cross it, who its row lets by, and the words of a refusal.

use work::guarded::{
    Crossing, Guard, Let, Mover, REFUSED, Required, Written, crosses, fits, lacks, passes, refused,
};

fn columns() -> Vec<String> {
    ["backlog", "queued", "worked", "looked", "shipped"].map(str::to_string).to_vec()
}

fn tests() -> Guard {
    Guard {
        row: "shop-segments-1".into(),
        title: "Tests".into(),
        stage: "work".into(),
        column: "looked".into(),
        closes: vec!["not-planned".into(), "duplicate".into()],
        ..Guard::default()
    }
}

fn person() -> Mover {
    Mover { actor: "user:ada".into(), ..Mover::default() }
}

fn agent() -> Mover {
    Mover { actor: "agent:shop-worker-1".into(), ..Mover::default() }
}

fn step(name: &str, listed: Option<&str>) -> Mover {
    Mover { actor: "user:ada".into(), blueprint: Some(name.into()), listed: listed.map(str::to_string) }
}

fn moving<'a>(columns: &'a [String], from: Option<&'a str>, to: &'a str) -> Crossing<'a> {
    Crossing { card: "shop-1", columns, from, to, closed_as: None }
}

#[test]
fn a_move_crosses_a_guarded_column_from_before_it_to_it_or_past_it_by_the_boards_order() {
    let columns = columns();
    for (from, to, crossed) in [
        (Some("worked"), "looked", true),
        (Some("worked"), "shipped", true),
        (Some("backlog"), "shipped", true),
        (None, "looked", true),
        (None, "queued", false),
        (Some("looked"), "shipped", false),
        (Some("shipped"), "worked", false),
        (Some("worked"), "queued", false),
        (Some("looked"), "looked", false),
    ] {
        assert_eq!(crosses(&columns, from, to, "looked"), crossed, "{from:?} to {to}");
    }
    assert!(!crosses(&columns, Some("worked"), "shipped", "nowhere"), "a column the board has not");
}

#[test]
fn a_who_entry_names_a_kind_of_mover_or_one_mover_whole() {
    let key = Mover { actor: "key:k1".into(), ..Mover::default() };
    let bot = Mover { actor: "conductor:shop".into(), ..Mover::default() };
    for (entry, mover, fit) in [
        ("person", person(), true),
        ("person", agent(), false),
        ("person", step("mine", None), false),
        ("agent", agent(), true),
        ("agent", person(), false),
        ("key", key.clone(), true),
        ("key", person(), false),
        ("blueprint", step("mine", None), true),
        ("blueprint", person(), false),
        ("user:ada", person(), true),
        ("user:ada", step("mine", None), false),
        ("agent:shop-worker-1", agent(), true),
        ("agent:shop-worker-2", agent(), false),
        ("key:k1", key, true),
        ("blueprint:mine", step("mine", None), true),
        ("blueprint:mine", step("theirs", None), false),
        ("conductor:shop", bot, true),
        ("", person(), false),
    ] {
        assert_eq!(fits(entry, &mover), fit, "{entry} of {mover:?}");
    }
}

#[test]
fn nobody_passes_a_guard_its_row_names_nobody_for_a_person_and_an_agent_included() {
    let columns = columns();
    for mover in [person(), agent(), step("mine", None)] {
        let said = passes(&[tests()], moving(&columns, Some("worked"), "looked"), &mover, "mw");
        assert!(said.is_err(), "{mover:?}");
    }
}

#[test]
fn the_step_that_went_through_the_guards_stage_list_passes_it_and_one_of_another_stage_does_not() {
    let columns = columns();
    let through = step("std/lane-round", Some("work"));
    assert_eq!(passes(&[tests()], moving(&columns, Some("worked"), "looked"), &through, "mw"), Ok(vec![]));
    let elsewhere = step("std/lane-round", Some("fixes"));
    assert!(passes(&[tests()], moving(&columns, Some("worked"), "looked"), &elsewhere, "mw").is_err());
}

#[test]
fn a_mover_the_row_names_is_let_by_and_said_to_be_with_the_rows_reason() {
    let columns = columns();
    let guard = Guard {
        who: vec!["agent".into(), "person".into()],
        because: "the owner tests by hand".into(),
        ..tests()
    };
    let let_by = passes(&[guard], moving(&columns, Some("worked"), "shipped"), &person(), "mw");
    let expected = Let {
        row: "shop-segments-1".into(),
        title: "Tests".into(),
        by: "person".into(),
        because: "the owner tests by hand".into(),
    };
    assert_eq!(let_by, Ok(vec![expected]));
}

#[test]
fn a_card_closed_for_a_reason_its_row_names_passes_and_one_closed_as_done_does_not() {
    let columns = columns();
    for (closed, passed) in
        [(Some("not-planned"), true), (Some("duplicate"), true), (Some("completed"), false), (None, false)]
    {
        let crossing = Crossing { closed_as: closed, ..moving(&columns, Some("worked"), "shipped") };
        assert_eq!(passes(&[tests()], crossing, &agent(), "mw").is_ok(), passed, "{closed:?}");
    }
}

#[test]
fn moves_that_cross_no_guard_and_rows_that_guard_nothing_are_passed_with_nothing_said() {
    let columns = columns();
    let none = Guard { column: String::new(), ..tests() };
    assert_eq!(passes(&[none], moving(&columns, Some("worked"), "shipped"), &agent(), "mw"), Ok(vec![]));
    assert_eq!(passes(&[tests()], moving(&columns, Some("looked"), "shipped"), &agent(), "mw"), Ok(vec![]));
    assert_eq!(passes(&[tests()], moving(&columns, Some("looked"), "worked"), &agent(), "mw"), Ok(vec![]));
}

#[test]
fn a_refusal_says_what_to_do_in_the_rows_words_where_it_has_them() {
    let columns = columns();
    let crossing = moving(&columns, Some("worked"), "looked");
    let said = refused(&tests(), &crossing, &agent(), "mw");
    assert_eq!(
        said,
        "shop-1 goes to looked only past Tests, which the work stage runs as it hands a card on: move it back to be \
         worked, or let agent:shop-worker-1 by in the row's `who` (`mw record set shop-segments-1 \
         who=agent:shop-worker-1`)."
    );
    let because = Guard { because: "tests must be passing".into(), ..tests() };
    assert!(
        refused(&because, &crossing, &agent(), "mw").contains("hands a card on: tests must be passing: move")
    );
    let own = Guard { refused: "No, {mover}: {title} first ({row}).".into(), ..tests() };
    assert_eq!(
        refused(&own, &crossing, &agent(), "mw"),
        "No, agent:shop-worker-1: Tests first (shop-segments-1)."
    );
    assert!(REFUSED.contains("{card}") && REFUSED.contains("{cli}"));
}

/// A row that says only what a card must have written to come into `queued`.
fn details(requires: &[&str]) -> Guard {
    Guard {
        row: "shop-segments-2".into(),
        title: "Details".into(),
        column: "queued".into(),
        closes: vec!["duplicate".into()],
        requires: requires.iter().map(|one| Required::read(one).unwrap()).collect(),
        ..Guard::default()
    }
}

/// What a card with twelve characters of details, one label and no size holds, on a board with a field for each.
fn held(field: &str) -> Option<Written> {
    let holds = match field {
        "body" => 12,
        "labels" => 2,
        "size" => 0,
        _ => return None,
    };
    Some(Written { called: if field == "body" { "details" } else { field }.into(), holds })
}

#[test]
fn a_field_that_must_be_written_is_said_by_its_name_and_the_least_it_holds() {
    for (said, field, least) in [("body", "body", 1), (" body : 40 ", "body", 40), ("size:1", "size", 1)] {
        assert_eq!(Required::read(said), Ok(Required { field: field.into(), least }), "{said}");
    }
    for said in ["", ":4", "body:", "body:some", "body:0", "body:-1"] {
        assert!(Required::read(said).unwrap_err().contains("`body:40`"), "{said}");
    }
}

#[test]
fn a_card_comes_into_a_column_or_past_it_only_with_what_its_row_requires_written_whoever_moves_it() {
    let columns = columns();
    // What the row requires, where the card goes from and to, why it is closed, and what it is refused for.
    type Crossed<'a> = (Option<&'a str>, &'a str, Option<&'a str>);
    let cases: &[(&[&str], Crossed<'_>, Option<&str>)] = &[
        (&["body"], (Some("backlog"), "queued", None), None),
        (&["body:12"], (Some("backlog"), "queued", None), None),
        (
            &["body:13"],
            (Some("backlog"), "queued", None),
            Some("its details are 12 characters long, and 13 is the least"),
        ),
        (&["size"], (Some("backlog"), "queued", None), Some("its `size` is not written")),
        // Past it, and added there or past it, are held alike.
        (&["size"], (Some("backlog"), "shipped", None), Some("its `size` is not written")),
        (&["size"], (None, "worked", None), Some("its `size` is not written")),
        (&["size", "body:40"], (None, "queued", None), Some("its `size` is not written; its details")),
        // Closed for a reason the row lets past, and any move that does not come there, ask for nothing.
        (&["size"], (Some("backlog"), "shipped", Some("duplicate")), None),
        (&["size"], (Some("backlog"), "shipped", Some("completed")), Some("its `size` is not written")),
        (&["size"], (Some("worked"), "queued", None), Some("its `size` is not written")),
        (&["size"], (Some("worked"), "backlog", None), None),
        (&["size"], (Some("queued"), "queued", None), None),
        (&["size"], (Some("queued"), "worked", None), None),
        (&["size"], (None, "backlog", None), None),
        (
            &["colour"],
            (Some("backlog"), "queued", None),
            Some("`colour`, which its row shop-segments-2 requires, is no field of a card here"),
        ),
    ];
    for (requires, (from, to, closed), refused) in cases {
        let crossing = Crossing { closed_as: *closed, ..moving(&columns, *from, to) };
        let said = lacks(&[details(requires)], &crossing, "mw", &held).map(|lacked| lacked.told);
        match refused {
            None => assert_eq!(said, None, "{requires:?} {from:?} to {to}"),
            Some(words) => {
                assert!(said.as_deref().is_some_and(|said| said.contains(words)), "{requires:?}: {said:?}")
            }
        }
    }
}

#[test]
fn a_row_that_says_only_what_is_written_refuses_nothing_else_and_one_that_is_a_gate_too_holds_both() {
    let columns = columns();
    let crossing = moving(&columns, Some("backlog"), "queued");
    let only = details(&["body"]);
    assert!(!only.gates());
    assert_eq!(passes(std::slice::from_ref(&only), crossing, &agent(), "mw"), Ok(vec![]));
    // A row that names a stage, or somebody it lets by, is a gate as it was; whom it lets by writes what it requires
    // all the same.
    let let_by = Guard { who: vec!["person".into()], ..details(&["size"]) };
    assert!(let_by.gates() && tests().gates());
    assert!(passes(std::slice::from_ref(&let_by), crossing, &person(), "mw").is_ok());
    assert!(passes(std::slice::from_ref(&let_by), crossing, &agent(), "mw").is_err());
    assert!(lacks(&[let_by], &crossing, "mw", &held).is_some());
    // A gate that requires nothing is asked for nothing written.
    assert_eq!(lacks(&[tests()], &moving(&columns, Some("worked"), "looked"), "mw", &held), None);
}

#[test]
fn what_is_not_written_is_refused_with_what_to_do_and_in_the_rows_words_where_it_has_them() {
    let columns = columns();
    let because = Guard { because: "whoever works it goes by what it says".into(), ..details(&["size"]) };
    let moved = moving(&columns, Some("backlog"), "queued");
    assert_eq!(
        lacks(std::slice::from_ref(&because), &moved, "mw", &held).unwrap().told,
        "shop-1 does not come into queued yet: its `size` is not written: whoever works it goes by what it says. Write \
         that on the card, then move it again. From the command line: `mw board set shop-1 size=<words>`."
    );
    let added = Crossing { card: "A new card", ..moving(&columns, None, "queued") };
    assert!(
        lacks(&[because], &added, "mw", &held).unwrap().told.ends_with(
            "Say it as the card is added, or add the card to an earlier column until it is written."
        )
    );
    let own = Guard { refused: "{card} first wants {missing}.".into(), ..details(&["size"]) };
    assert_eq!(
        lacks(&[own], &moved, "mw", &held).unwrap().told,
        "shop-1 first wants its `size` is not written."
    );
}

#[test]
fn what_a_card_is_refused_for_is_kept_on_it_by_who_moved_it_and_where_it_stays_unless_its_row_keeps_none() {
    let columns = columns();
    let because = Guard { because: "whoever works it goes by what it says".into(), ..details(&["size"]) };
    let kept = |guard: Guard, from| {
        lacks(&[guard], &moving(&columns, from, "queued"), "mw", &held).expect("it is refused").kept
    };
    assert_eq!(
        kept(because, Some("backlog")).as_deref(),
        Some(
            "{who} moved it to queued, and it stays in backlog: its `size` is not written (whoever works it goes by \
             what it says). Write that on the card, then move it again."
        )
    );
    assert_eq!(kept(details(&["size"]), None), None, "there is no card yet to keep it on");
    assert_eq!(kept(Guard { unsaid: true, ..details(&["size"]) }, Some("backlog")), None);
}
