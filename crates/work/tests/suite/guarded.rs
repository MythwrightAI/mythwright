//! A column a gate guards: which moves cross it, who its row lets by, and the words of a refusal.

use work::guarded::{Crossing, Guard, Let, Mover, REFUSED, crosses, fits, passes, refused};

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
