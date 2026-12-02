//! What a query is read as, from what was typed: a table of cases.

use search::query::{self, Query, When};

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

fn strings(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| one.to_string()).collect()
}

#[test]
fn what_is_typed_is_read_as_words_phrases_words_left_out_and_filters() {
    let cases: Vec<(&str, Query)> = vec![
        ("", Query::default()),
        ("checkout", Query { words: strings(&["checkout"]), unfinished: true, ..Query::default() }),
        ("checkout ", Query { words: strings(&["checkout"]), ..Query::default() }),
        ("check out", Query { words: strings(&["check", "out"]), unfinished: true, ..Query::default() }),
        (
            "\"reserves stock\" first",
            Query {
                words: strings(&["first"]),
                phrases: strings(&["reserves stock"]),
                unfinished: true,
                ..Query::default()
            },
        ),
        ("\"reserves stock\"", Query { phrases: strings(&["reserves stock"]), ..Query::default() }),
        (
            "checkout -stock -\"pay on\"",
            Query {
                words: strings(&["checkout"]),
                without: strings(&["stock", "pay on"]),
                ..Query::default()
            },
        ),
        (
            "kind:card kind:rows refunds",
            Query {
                words: strings(&["refunds"]),
                unfinished: true,
                kinds: strings(&["card", "record"]),
                ..Query::default()
            },
        ),
        (
            "project:Shop by:ada label:UI",
            Query {
                projects: strings(&["shop"]),
                by: strings(&["ada"]),
                labels: strings(&["ui"]),
                ..Query::default()
            },
        ),
        (
            "status:doing size:3 cuisine:\"north thai\"",
            Query {
                fields: fields(&[("status", "doing"), ("size", "3"), ("cuisine", "north thai")]),
                ..Query::default()
            },
        ),
        ("path:docs/*", Query { fields: fields(&[("path", "docs/*")]), ..Query::default() }),
        (
            "after:2026-11-01 before:7d",
            Query {
                after: Some(When::Day(query::day("2026-11-01").unwrap())),
                before: Some(When::Ago(7 * 86_400_000)),
                ..Query::default()
            },
        ),
        ("after:today", Query { after: Some(When::DaysAgo(0)), ..Query::default() }),
        ("before:yesterday", Query { before: Some(When::DaysAgo(1)), ..Query::default() }),
        ("after:2w", Query { after: Some(When::Ago(14 * 86_400_000)), ..Query::default() }),
        // A filter being typed says nothing yet.
        ("refunds kind:", Query { words: strings(&["refunds"]), ..Query::default() }),
        // What says no day is passed over, with why.
        (
            "before:soon x",
            Query {
                words: strings(&["x"]),
                unfinished: true,
                unread: strings(&[
                    "`before:soon` says no day: write a day (`2026-11-01`), `today`, `yesterday` or a time before now (`7d`, `2w`)",
                ]),
                ..Query::default()
            },
        ),
        // Punctuation is only punctuation.
        ("checkout AND (", Query { words: strings(&["checkout", "AND"]), ..Query::default() }),
        ("--", Query::default()),
        ("\"", Query::default()),
        ("a:b*", Query { fields: fields(&[("a", "b*")]), ..Query::default() }),
        ("東京 都", Query { words: strings(&["東京", "都"]), unfinished: true, ..Query::default() }),
        ("12:30", Query { words: strings(&["12", "30"]), unfinished: true, ..Query::default() }),
    ];
    for (typed, read) in cases {
        assert_eq!(query::read(typed), read, "{typed:?}");
    }
}

#[test]
fn a_day_and_a_time_before_now_are_when_they_say() {
    let now = query::day("2026-11-29").unwrap() * 86_400_000 + 15 * 3_600_000;
    assert_eq!(query::day("1970-01-01"), Some(0));
    assert_eq!(query::day("2000-03-01"), Some(11_017));
    assert_eq!(query::day("2026-13-01"), None);
    assert_eq!(query::day("2026-1-1"), None);
    assert_eq!(When::DaysAgo(0).at(now), query::day("2026-11-29").unwrap() * 86_400_000);
    assert_eq!(When::DaysAgo(1).at(now), query::day("2026-11-28").unwrap() * 86_400_000);
    assert_eq!(When::Ago(3_600_000).at(now), now - 3_600_000);
    assert_eq!(kernel::flags::day_of(When::Day(query::day("2026-02-28").unwrap()).at(now)), "2026-02-28");
}

#[test]
fn a_kind_is_read_as_the_index_calls_it() {
    for (said, kind) in [
        ("row", "record"),
        ("Rows", "record"),
        ("cards", "card"),
        ("docs", "document"),
        ("people", "person"),
        ("recipe", "recipe"),
    ] {
        assert_eq!(query::kind(said), kind, "{said}");
    }
}
