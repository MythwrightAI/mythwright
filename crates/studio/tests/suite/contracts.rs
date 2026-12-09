//! A pipeline's contract (`typed::contract`): what is read of it, what is
//! refused and in which words, what an event is made into, and the text it
//! is written back as. Tables of cases: plain values, with no database.

use serde_json::{Map, Value, json};
use typed::contract::{self, Change, Contract, read, render, shape};

const BUILDS: &str = r#"
name = "Build times"
fills = "build-times"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"

[[fields]]
from = "title"
to = "title"
kind = "text"

[[fields]]
from = "secs"
to = "seconds"
kind = "number"

[[fields]]
from = "secs"
to = "took"
kind = "text"
change = "duration"

[[fields]]
from = "result"
to = "result"
kind = "choice"
of = ["passed", "failed"]
"#;

fn builds() -> Contract {
    read(BUILDS).unwrap()
}

fn data(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn a_contract_is_read_with_what_it_leaves_out_said_by_default() {
    let contract = builds();
    assert_eq!((contract.name.as_str(), contract.fills.as_str()), ("Build times", "build-times"));
    assert_eq!((contract.source.kind.as_str(), contract.source.topic.as_str()), ("event", "build.ran"));
    let sync = &contract.sync;
    assert_eq!(
        (
            sync.when.as_str(),
            sync.key.as_str(),
            sync.approve.as_str(),
            sync.deletes.as_str(),
            sync.history,
            sync.makes
        ),
        ("each", "", "shape", "trash", true, true)
    );
    assert_eq!(contract.fields.len(), 4);
    assert_eq!(contract.fields[3].of, ["passed", "failed"]);
    assert_eq!(contract.shape, None);
}

#[test]
fn a_contract_written_back_is_read_as_the_same_and_written_the_same_again() {
    let mut contract = builds();
    contract.sync.key = "title".into();
    contract.sync.makes = false;
    contract.shape = Some(contract::Shape {
        blueprint: "insights-shaping".into(),
        with: data(json!({ "epoch": "2026-11-22", "kinds": ["build", "check"] })),
    });
    let written = render(&contract);
    let again = read(&written).unwrap();
    assert_eq!(again, contract);
    assert_eq!(render(&again), written);
    assert!(
        written.starts_with("name = \"Build times\"\nfills = \"build-times\"\n\n[source]\nkind = \"event\""),
        "{written}"
    );
}

#[test]
fn what_is_wrong_is_refused_a_sentence_each() {
    let cases: &[(&str, &str)] = &[
        ("name = 3", "`name` is words"),
        ("name = \"x\"\nfills = \"t\"\nwhat = 1", "`what` is no part of a contract"),
        ("fills = \"t\"", "`name` is what the pipeline is called"),
        ("name = \"x\"", "`fills` is the table it fills"),
        ("name = \"x\"\nfills = \"t\"\n[source]\nkind = \"event\"", "`[source] topic` is the topic"),
        (
            "name = \"x\"\nfills = \"t\"\n[source]\nkind = \"event\"\ntopic = \"Build Ran\"",
            "which is no topic",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[source]\nkind = \"carrier pigeon\"",
            "which is none of event, file, url, sqlite, package",
        ),
        ("name = \"x\"\nfills = \"t\"\n[sync]\nwhn = \"each\"", "`[sync] whn` is no part of a sync"),
        (
            "name = \"x\"\nfills = \"t\"\n[sync]\napprove = \"never\"",
            "`[sync] approve` is `shape` or `every`",
        ),
        ("name = \"x\"\nfills = \"t\"\n[sync]\ndeletes = \"all\"", "`[sync] deletes` is `trash` or `keep`"),
        ("name = \"x\"\nfills = \"t\"\n[sync]\nhistory = \"yes\"", "`[sync] history` is true or false"),
        ("name = \"x\"\nfills = \"t\"\n[sync]\nmakes = \"no\"", "`[sync] makes` is true or false"),
        (
            "name = \"x\"\nfills = \"t\"\n[sync]\nmakes = false",
            "`[sync] makes` is false, so its rows are found by a key",
        ),
        ("name = \"x\"\nfills = \"t\"\n[sync]\nwhen = \"sometimes\"", "`[sync] when` is `sometimes`"),
        (
            "name = \"x\"\nfills = \"t\"\n[sync]\nkey = \"id\"",
            "`[sync] key` is `id`, and no field is written to it",
        ),
        ("name = \"x\"\nfills = \"t\"", "a contract says at least one field"),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nto = \"a\"\nkind = \"text\"",
            "the field `a` says no `from`",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"A b\"\nkind = \"text\"",
            "is no name of a field",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"blob\"",
            "is a `blob`, which is none of",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"choice\"",
            "is a choice, and says no `of`",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"record\"",
            "says the one table it names",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"text\"\nchange = \"shout\"",
            "`change` is `shout`, which is none of",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"text\"\nchange = \"first:none\"",
            "`first:` takes how many",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"text\"\nchange = \"date:%Y\"",
            "`date:` takes how a day is written",
        ),
        (
            "name = \"x\"\nfills = \"t\"\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"text\"\n[[fields]]\nfrom = \"b\"\nto = \"a\"\nkind = \"text\"",
            "is written to twice",
        ),
        ("name = \"x\"\nfills = \"t\"\n[shape]\nblueprint = \"\"", "`[shape] blueprint` is the blueprint"),
        ("name = [", "it cannot be read as TOML"),
    ];
    for (text, why) in cases {
        let wrong = read(text).unwrap_err();
        assert!(wrong.iter().any(|said| said.contains(why)), "{text}\n  wanted: {why}\n  said: {wrong:?}");
    }
}

#[test]
fn a_source_or_a_time_that_comes_later_is_read_and_refused_as_not_yet() {
    let url = BUILDS.replace("kind = \"event\"\ntopic = \"build.ran\"", "kind = \"url\"");
    let wrong = read(&url).unwrap_err();
    assert_eq!(
        wrong,
        ["not yet: a pipeline fills a table from an event (`kind = \"event\"`); one from a url comes later"]
    );
    // A file is read once, when asked, on a timer or as it changes (smart connect, `connects.rs`, `synced.rs`), and as
    // each comes, or as it is called, is no time for one yet.
    let file = BUILDS.replace(
        "kind = \"event\"\ntopic = \"build.ran\"",
        "kind = \"file\"\npath = \"exports/sales.csv\"\nformat = \"csv\"\nseparator = \",\"",
    );
    for when in ["each", "called"] {
        let later = file.replace("when = \"each\"", &format!("when = \"{when}\""));
        let wrong = read(&later).unwrap_err();
        assert_eq!(wrong.len(), 1, "{when}: {wrong:?}");
        assert!(wrong[0].starts_with("not yet: a file is read once"), "{when}: {wrong:?}");
    }
    for when in ["once", "asked", "every 1h", "at 02:00", "watch", "called"] {
        let later = BUILDS.replace("when = \"each\"", &format!("when = \"{when}\""));
        let wrong = read(&later).unwrap_err();
        assert_eq!(wrong.len(), 1, "{when}: {wrong:?}");
        assert!(
            wrong[0].starts_with("not yet: a pipeline is filled as each event comes"),
            "{when}: {wrong:?}"
        );
    }
}

#[test]
fn an_event_is_made_into_the_fields_that_say_something_each_as_its_kind_takes_it() {
    let shaped = shape(
        &builds(),
        &data(json!({ "title": "build cli", "secs": "201", "result": "passed", "other": 1 })),
    );
    assert_eq!(
        Value::Object(shaped.fields),
        json!({ "title": "build cli", "seconds": 201, "took": "3 min 21 s", "result": "passed" })
    );
    assert!(shaped.refused.is_empty());
    // What is not said is not written, so a later event keeps what an earlier one said.
    let shaped = shape(&builds(), &data(json!({ "title": "", "result": "failed" })));
    assert_eq!(Value::Object(shaped.fields), json!({ "result": "failed" }));
}

#[test]
fn a_value_that_does_not_fit_is_left_out_with_why_and_the_rest_written() {
    let shaped = shape(&builds(), &data(json!({ "title": "x", "secs": "soon", "result": "lunch" })));
    assert_eq!(Value::Object(shaped.fields), json!({ "title": "x" }));
    let refused: Vec<(String, String)> = shaped.refused.into_iter().map(|one| (one.field, one.why)).collect();
    assert_eq!(
        refused,
        [
            ("seconds".to_string(), "`soon` is no number".to_string()),
            ("took".to_string(), "`soon` is no number of seconds".to_string()),
            ("result".to_string(), "`lunch` is none of passed, failed".to_string()),
        ]
    );
}

#[test]
fn a_contract_with_a_key_says_what_a_row_is_known_by_and_nothing_where_it_is_not_said() {
    let mut contract = builds();
    contract.sync.key = "title".into();
    let shaped = shape(&contract, &data(json!({ "title": "abcdef01" })));
    assert_eq!(shaped.key, Some(json!("abcdef01")));
    assert_eq!(shaped.none, "");
    let shaped = shape(&contract, &data(json!({ "secs": 3 })));
    assert_eq!(shaped.key, None);
    assert_eq!(shaped.none, "it says no `title`, which is what a row is known by");
}

#[test]
fn each_change_of_the_closed_list_does_what_it_says() {
    let cases: &[(&str, Value, Value)] = &[
        ("trim", json!("  a b  "), json!("a b")),
        ("duration", json!(45), json!("45 s")),
        ("duration", json!(180), json!("3 min")),
        ("duration", json!("201"), json!("3 min 21 s")),
        ("duration", json!(3840), json!("1 h 4 min")),
        ("waited", json!(2520), json!("42 min")),
        ("waited", json!(5400), json!("1 h 30 min")),
        ("waited", json!(90000), json!("1 d 1 h")),
        ("hours", json!(5400), json!(1.5)),
        ("hours", json!(90000), json!(25.0)),
        ("seconds-from-ms", json!(1500), json!(1.5)),
        // A time counted in milliseconds since 1970 as the time a date field keeps (card 1183: telemetry's times).
        ("moment-from-ms", json!(1_700_000_000_123u64), json!("2023-11-14T22:13:20.123Z")),
        ("moment-from-ms", json!("1700000000000"), json!("2023-11-14T22:13:20.000Z")),
        ("first:8", json!("abcdef0123"), json!("abcdef01")),
        ("lines", json!(["one", "two"]), json!("one\ntwo")),
        ("split:,", json!("a, b,,c"), json!(["a", "b", "c"])),
        ("date:%d/%m/%Y", json!("30/11/2026"), json!("2026-11-30")),
        ("date:%m-%d-%y", json!("11-30-26"), json!("2026-11-30")),
    ];
    for (change, value, now) in cases {
        let contract = read(&format!(
            "name = \"x\"\nfills = \"t\"\n[source]\nkind = \"event\"\ntopic = \"a.b\"\n[[fields]]\nfrom = \"v\"\nto = \"v\"\nkind = \"text\"\nchange = \"{change}\""
        ))
        .unwrap();
        assert!(Change::read(change).is_ok(), "{change}");
        let mut field = contract.fields[0].clone();
        field.kind = match now {
            Value::Number(_) => "number".into(),
            Value::Array(_) => "list".into(),
            _ => "text".into(),
        };
        let contract = Contract { fields: vec![field], ..contract };
        let shaped = shape(&contract, &data(json!({ "v": value })));
        let got = shaped.fields.get("v").cloned().unwrap_or(Value::Null);
        assert_eq!(
            got.as_f64().map(Value::from).unwrap_or(got.clone()),
            now.as_f64().map(Value::from).unwrap_or(now.clone()),
            "{change} of {value}"
        );
    }
}

#[test]
fn a_row_of_fills_is_held_to_its_contract_and_to_the_name_it_is_called() {
    let row = |title: &str, text: &str| data(json!({ "title": title, "contract": text }));
    assert_eq!(contract::fits(&row("Build times", BUILDS), "contract"), Ok(()));
    let said = contract::fits(&row("Builds", BUILDS), "title").unwrap_err();
    assert!(
        said.contains("its contract says `name = \"Build times\"` and its row is called `Builds`"),
        "{said}"
    );
    let said = contract::fits(&row("Build times", "name = 1"), "contract").unwrap_err();
    assert!(said.starts_with("its contract is refused: `name` is words"), "{said}");
    let said = contract::fits(&row("Build times", ""), "contract").unwrap_err();
    assert!(said.contains("the pipeline's contract, as TOML"), "{said}");
}

#[test]
fn a_contract_that_does_not_fit_the_table_it_fills_is_said_to_and_why() {
    let fields: Vec<typed::Field> = serde_json::from_value(json!([
        { "name": "title", "kind": "text" },
        { "name": "seconds", "kind": "text" },
        { "name": "result", "kind": "choice", "of": ["passed", "failed"] },
    ]))
    .unwrap();
    let wrong = contract::fits_table(&builds(), &fields);
    assert_eq!(
        wrong,
        [
            "`seconds` of `build-times` is a text, and the contract says number",
            "`build-times` has no field `took`: add it to the table, or write to another",
        ]
    );
}

#[test]
fn a_choice_the_contract_may_be_and_the_table_does_not_offer_is_said_naming_the_field_and_values() {
    let cases: [(&[&str], &[&str]); 4] = [
        (&["passed", "failed"], &[]),
        (&["passed", "failed", "cancelled"], &[]),
        (
            &["passed"],
            &[
                "the contract's `result` may be `failed`, which `result` of `build-times` does not offer (it offers passed): take it out of the contract, or add it to the table's column first",
            ],
        ),
        (
            &["up"],
            &[
                "the contract's `result` may be `passed`, `failed`, which `result` of `build-times` does not offer (it offers up): take them out of the contract, or add them to the table's column first",
            ],
        ),
    ];
    for (offers, said) in cases {
        let fields: Vec<typed::Field> = serde_json::from_value(json!([
            { "name": "title", "kind": "text" },
            { "name": "result", "kind": "choice", "of": offers },
        ]))
        .unwrap();
        assert_eq!(contract::unoffered(&builds(), &fields), said, "{offers:?}");
    }
}

#[test]
fn a_value_the_table_refuses_is_left_out_with_why_and_of_the_key_nothing_is_written() {
    let mut contract = builds();
    let mut shaped = shape(&contract, &data(json!({ "title": "x", "secs": 3, "result": "failed" })));
    shaped.refuse(
        &contract,
        "result",
        "`failed` is not a `result` of `build-times`; there are: passed".into(),
    );
    assert_eq!(Value::Object(shaped.fields.clone()), json!({ "title": "x", "seconds": 3, "took": "3 s" }));
    assert_eq!((shaped.refused.len(), shaped.none.as_str()), (1, ""));
    contract.sync.key = "title".into();
    let mut shaped = shape(&contract, &data(json!({ "title": "x" })));
    shaped.refuse(&contract, "title", "it is too long".into());
    assert_eq!(shaped.key, None);
    assert_eq!(shaped.none, "its `title`, which is what a row is known by, is refused: it is too long");
}

#[test]
fn a_column_the_table_needs_and_the_contract_writes_nothing_to_is_said_naming_each() {
    let column = |name: &str, required: bool| json!({ "name": name, "kind": "text", "required": required });
    let cases = [
        (vec![column("title", true), column("owner", false)], None),
        (
            vec![column("title", true), column("owner", true)],
            Some(
                "`build-times` needs `owner`, and the contract writes nothing to it, so no row of it could be written: add a field to the contract for it (its `to` the column's name), or make it not required in the table",
            ),
        ),
        (
            vec![column("owner", true), column("team", true)],
            Some(
                "`build-times` needs `owner`, `team`, and the contract writes nothing to them, so no row of it could be written: add a field to the contract for each (its `to` the column's name), or make them not required in the table",
            ),
        ),
    ];
    for (columns, said) in cases {
        let fields: Vec<typed::Field> = serde_json::from_value(json!(columns)).unwrap();
        assert_eq!(contract::unwritten(&builds(), &fields).as_deref(), said, "{columns:?}");
    }
}

#[test]
fn a_contract_that_makes_no_rows_is_never_what_a_needed_column_waits_on() {
    let fields: Vec<typed::Field> =
        serde_json::from_value(json!([{ "name": "owner", "kind": "text", "required": true }])).unwrap();
    let mut contract = builds();
    contract.sync.key = "title".into();
    contract.sync.makes = false;
    assert_eq!(contract::unwritten(&contract, &fields), None);
}

/// A file's contract that says `when`, kept in sync by `title`.
fn file_when(when: &str) -> String {
    BUILDS
        .replace(
            "kind = \"event\"\ntopic = \"build.ran\"",
            "kind = \"file\"\npath = \"exports/sales.csv\"\nformat = \"csv\"\nseparator = \",\"",
        )
        .replace("when = \"each\"", &format!("when = \"{when}\"\nkey = \"title\""))
}

#[test]
fn a_file_is_synced_once_when_asked_on_a_timer_at_a_time_of_day_or_as_it_changes_and_nothing_else() {
    use typed::when::{When, of_file};
    let read_as = [
        ("once", When::Once),
        ("asked", When::Asked),
        ("every 1h", When::Every(3_600_000)),
        ("every 90s", When::Every(90_000)),
        ("every 1m", When::Every(60_000)),
        ("at 02:00 Europe/Zagreb", When::At("02:00 Europe/Zagreb".into())),
        ("at mon,thu 09:30 UTC", When::At("mon,thu 09:30 UTC".into())),
        ("watch", When::Watch),
        ("  watch ", When::Watch),
    ];
    for (said, when) in read_as {
        assert_eq!(of_file(said), Ok(when.clone()), "{said}");
        assert_eq!(when.by_itself(), !["once", "asked"].contains(&said.trim()), "{said}");
        // Each is a contract a file's pipeline may say, kept in sync by its key.
        let text = file_when(said.trim());
        assert!(read(&text).is_ok(), "{said}: {:?}", read(&text).unwrap_err());
    }
    let refused = [
        ("every", "says how long after a round the next begins"),
        ("every 30s", "more often than once a minute"),
        ("every soon", "says no while"),
        ("at 02:00", "says no zone"),
        ("at 25:00 UTC", "is no time of day"),
        ("at 02:00 Mars/Olympus", "Mars/Olympus"),
        ("watch closely", "says something after `watch`"),
        ("asked twice", "says something after `asked`"),
        ("each", "not yet: a file is read once"),
        ("hourly", "none of once, asked, every 1h, at 02:00 Europe/Zagreb and watch"),
    ];
    for (said, why) in refused {
        let wrong = of_file(said).unwrap_err();
        assert!(wrong.contains(why), "{said}\n  wanted: {why}\n  said: {wrong}");
        let wrong = read(&file_when(said)).unwrap_err();
        assert!(wrong.iter().any(|one| one.contains(why)), "{said}: {wrong:?}");
    }
    // What each is, in words.
    let words = [
        ("every 1h", "every 1h"),
        ("every 90m", "every 1h30m"),
        ("at 02:00 UTC", "every day at 02:00 in UTC"),
        ("watch", "as the file changes"),
        ("asked", "each time somebody presses Sync now"),
    ];
    for (said, words) in words {
        assert_eq!(of_file(said).unwrap().said(), words, "{said}");
    }
    // Synced by itself, a file's rows are known by a key, as one synced when asked is.
    let keyless = file_when("every 1h").replace("key = \"title\"\n", "");
    let wrong = read(&keyless).unwrap_err();
    assert!(wrong.iter().any(|one| one.contains("knows each row by a key")), "{wrong:?}");
}

/// `BUILDS` with its `result` offering `of`, and the colours `colours` where said.
fn offering(of: &str, colours: &str) -> Result<Contract, Vec<String>> {
    read(&BUILDS.replace("of = [\"passed\", \"failed\"]", &format!("of = {of}\n{colours}")))
}

#[test]
fn a_choice_whose_words_have_spaces_is_kept_as_the_table_keeps_its_choices_and_one_it_cannot_keep_is_refused()
{
    let contract = offering(r#"["daemon", "daemon with a page", "page"]"#, "").unwrap();
    // What came is the option it says however it is written, kept as lowercase words joined by dashes (card 996).
    for said in ["daemon with a page", "Daemon with a page", "daemon-with-a-page"] {
        let shaped = shape(&contract, &data(json!({ "result": said })));
        assert_eq!(
            (Value::Object(shaped.fields), shaped.refused.len()),
            (json!({ "result": "daemon-with-a-page" }), 0)
        );
    }
    let shaped = shape(&contract, &data(json!({ "result": "with a page" })));
    let refused: Vec<String> = shaped.refused.into_iter().map(|one| one.why).collect();
    assert_eq!(refused, ["`with a page` is none of daemon, daemon with a page, page"]);
    // The table's column keeps the words so: the contract may be each, and is said where it may be one more.
    let fields: Vec<typed::Field> = serde_json::from_value(json!([
        { "name": "title", "kind": "text" },
        { "name": "result", "kind": "choice", "of": ["daemon", "daemon-with-a-page", "page"] },
    ]))
    .unwrap();
    assert_eq!(contract::unoffered(&contract, &fields), Vec::<String>::new());
    let more = offering(r#"["daemon", "daemon with a page", "page", "a window"]"#, "").unwrap();
    assert!(contract::unoffered(&more, &fields)[0].starts_with("the contract's `result` may be `a window`,"));
    // A colour is said of the option as it is written.
    assert!(
        offering(r#"["daemon with a page", "page"]"#, r#"colours = { "daemon with a page" = "blue" }"#)
            .is_ok()
    );
    // Two that a table keeps as one, and one with no letter or digit, are refused, saying so.
    let cases: [(&str, &str); 2] = [
        (
            r#"["a page", "a-page"]"#,
            "the field `result` offers `a page` and `a-page`, which a table keeps as one, `a-page`: offer one of them",
        ),
        (
            r#"["passed", "--"]"#,
            "the field `result` offers `--`, which has no letter or digit, and a table keeps a choice by its letters \
             and digits: write it in some",
        ),
    ];
    for (of, said) in cases {
        assert_eq!(offering(of, "").unwrap_err(), [said], "{of}");
    }
}

#[test]
fn an_event_of_many_items_is_said_by_its_list_and_refused_with_a_file_or_a_shape() {
    let items = BUILDS.replace("topic = \"build.ran\"", "topic = \"build.ran\"\nitems = \"items\"");
    let read_back = read(&items).unwrap();
    assert_eq!(read_back.source.items, "items");
    assert_eq!(read(&render(&read_back)).unwrap(), read_back, "written back, read the same");
    assert!(render(&read_back).contains("items = \"items\"\n"));
    assert_eq!(read(BUILDS).unwrap().source.items, "", "an event that is one row says no list");
    let cases = [
        (
            items.replace("items = \"items\"", "items = \"Items\""),
            "`[source] items` is `Items`, which is no name",
        ),
        (
            format!("{items}\n[shape]\nblueprint = \"shaping\"\n"),
            "a contract whose event carries `items` is shaped by its fields alone",
        ),
    ];
    for (text, why) in cases {
        let wrong = read(&text).unwrap_err().join("; ");
        assert!(wrong.contains(why), "{why}: {wrong}");
    }
}

#[test]
fn a_keep_is_read_written_back_and_refused_outside_its_days() {
    let kept = read(&format!("{BUILDS}\n[keep]\ndays = 7\n")).unwrap();
    assert_eq!(kept.keep, Some(contract::Keep { days: 7, trash_days: 1 }), "a day in the Trash unless said");
    assert_eq!(read(&render(&kept)).unwrap(), kept);
    assert_eq!(kept.keep.unwrap().cut(10 * 86_400_000), 3 * 86_400_000);
    assert_eq!(builds().keep, None, "kept for ever where it says nothing");
    let wrong = read(&format!("{BUILDS}\n[keep]\ndays = 0\ntrash_days = 31\nhow = \"long\"\n")).unwrap_err();
    assert_eq!(wrong.len(), 3, "{wrong:?}");
    assert!(wrong.iter().any(|said| said.contains("`[keep] how` is no part of a keep")), "{wrong:?}");
    assert!(
        wrong.iter().any(|said| said.contains("`[keep] days`") && said.contains("from 1 to 3650")),
        "{wrong:?}"
    );
    assert!(wrong.iter().any(|said| said.contains("`[keep] trash_days`")), "{wrong:?}");
    let unsaid = read(&format!("{BUILDS}\n[keep]\ntrash_days = 1\n")).unwrap_err();
    assert_eq!(
        unsaid,
        vec!["`[keep]` says `days`: how many days a row not written since is kept".to_string()]
    );
}

#[test]
fn views_are_read_declared_with_the_table_written_back_and_refused_where_they_name_no_field() {
    let field = &builds().fields[0].to;
    let text = format!(
        "{BUILDS}\n[[views]]\nname = \"Latest\"\nsort = \"{field}\"\ndown = true\n\n[[views]]\nname = \"By it\"\ngroup = \"{field}\"\n"
    );
    let looked = read(&text).unwrap();
    assert_eq!(looked.views.len(), 2);
    assert_eq!(read(&render(&looked)).unwrap(), looked);
    let declared = contract::looked::declared(&looked);
    assert_eq!(declared["Latest"], json!({ "kind": "table", "sorts": [{ "field": field, "down": true }] }));
    assert_eq!(declared["By it"], json!({ "kind": "table", "group": field }));
    assert_eq!(
        contract::looked::declared(&builds()),
        json!({ "all": { "kind": "table" } }),
        "a table's one view where it says none"
    );
    let wrong =
        read(&format!("{BUILDS}\n[[views]]\nname = \"Odd\"\nsort = \"nowhere\"\n\n[[views]]\ndown = true\n"))
            .unwrap_err();
    assert!(
        wrong.iter().any(|said| said.contains("`sort` is `nowhere`, which is none of the contract's fields")),
        "{wrong:?}"
    );
    assert!(wrong.iter().any(|said| said.contains("view 2 says no `name`")), "{wrong:?}");
    assert!(wrong.iter().any(|said| said.contains("says `down` and sorts by nothing")), "{wrong:?}");
}

#[test]
fn a_view_laid_out_as_a_chart_is_read_declared_with_what_it_draws_written_back_and_refused_where_it_cannot_be()
 {
    let text = format!(
        "{BUILDS}\n[[views]]\nname = \"By result\"\ngroup = \"result\"\n\n[[views]]\nname = \"Over time\"\nlayout = \"chart\"\nchart = {{ kind = \"lines\", x = \"created\", y = [\"seconds\"], colour = \"result\", y_from = 0 }}\n"
    );
    let looked = read(&text).unwrap();
    let chart = looked.views[1].chart.clone().unwrap();
    assert_eq!(
        (looked.views[1].layout.as_str(), chart.kind.as_deref(), chart.colour.as_deref()),
        ("chart", Some("lines"), Some("result"))
    );
    assert_eq!(read(&render(&looked)).unwrap(), looked, "written back as it was read");
    let declared = contract::looked::declared(&looked);
    assert_eq!(
        declared["Over time"],
        json!({ "kind": "chart", "chart": { "kind": "lines", "x": "created", "y": ["seconds"], "colour": "result", "y_from": 0 } })
    );
    assert_eq!(
        declared["By result"],
        json!({ "kind": "table", "group": "result" }),
        "a table where no layout is said"
    );

    let refused =
        |view: &str| read(&format!("{BUILDS}\n[[views]]\nname = \"Odd\"\n{view}")).unwrap_err().join(" | ");
    for (view, said) in [
        ("layout = \"chart\"\n", "is laid out as a chart and says nothing of what it draws"),
        (
            "chart = { kind = \"lines\", y = [\"seconds\"] }\n",
            "says `chart` and is not laid out as one: say `layout = \"chart\"`",
        ),
        (
            "layout = \"chart\"\nchart = { x = \"when\", y = [\"seconds\", \"cost\"] }\n",
            "the view `Odd`'s chart draws `when`, which is none of the contract's fields",
        ),
        (
            "layout = \"board\"\n",
            "is laid out as `board`; a contract's view is laid out as one of table, list, gallery, chart",
        ),
        (
            "layout = \"chart\"\nchart = { kind = \"lines\", across = \"seconds\" }\n",
            "the view `Odd` says `chart`, which is what it draws",
        ),
    ] {
        assert!(refused(view).contains(said), "{view}: {}", refused(view));
    }
    assert!(
        refused("layout = \"chart\"\nchart = { x = \"when\", y = [\"seconds\", \"cost\"] }\n")
            .contains("`cost`")
    );
}
