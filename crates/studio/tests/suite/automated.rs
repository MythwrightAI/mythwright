//! When an automation acts on a row, and what it may say (`typed::automations`),
//! as tables of cases: plain values, with no database.

use serde_json::{Map, Value, json};
use studio::{Collection, Record};
use typed::automations::{Automation, conditions, filled, fits, named, steps, words};

/// A table of builds: what they are called, how long each took, how it
/// went, when it was, and who ran it.
fn builds() -> Collection {
    let fields = json!([
        { "name": "title", "kind": "text", "required": true },
        { "name": "seconds", "kind": "number" },
        { "name": "time", "kind": "text", "label_chosen": "How long" },
        { "name": "result", "kind": "choice", "of": ["passed", "failed"] },
        { "name": "public", "kind": "flag" },
        { "name": "run_by", "kind": "actor" },
    ]);
    Collection {
        project: "shop".into(),
        name: "builds".into(),
        model: None,
        fields: serde_json::from_value(fields).unwrap(),
        views: Vec::new(),
        store: studio::Store::Local,
        owner: None,
        of_type: None,
        type_version: None,
        created: 0,
        updated: 0,
        formers: Vec::new(),
        history: Vec::new(),
        at: None,
        takes: None,
        reads: None,
        steers: None,
        shown: Default::default(),
        fields_kept: Default::default(),
    }
}

fn row(data: Value) -> Record {
    Record {
        id: "shop-builds-1".into(),
        project: "shop".into(),
        collection: "builds".into(),
        number: 1,
        data: data.as_object().cloned().unwrap_or_default(),
        position: 1.0,
        created_by: "user:ada".into(),
        created: 0,
        updated: 0,
        edited: 0,
        edited_by: Some("user:ada".into()),
        written_by: None,
        withheld: Default::default(),
    }
}

fn said(when: &str, conditions: Value) -> Automation {
    let tell = json!([{ "do": "tell", "to": ["user:ada"], "says": "{Title} took {How long}" }]);
    let data = json!({
        "title": "Slow", "table": "builds", "when": when, "if": conditions.to_string(), "then": tell.to_string(),
        "on": true, "then_by": "user:ada", "if_by": "user:bo", "table_by": "user:ada",
    });
    Automation::read("shop-automations-1", data.as_object().unwrap(), "user:made").unwrap()
}

#[test]
fn when_one_acts_goes_by_the_row_as_it_was_and_as_it_is() {
    let table = builds();
    let slow = json!([{ "field": "seconds", "is": "gt", "value": 1200 }]);
    let failed_slow = json!([
        { "field": "seconds", "is": "gt", "value": 1200 },
        { "field": "result", "is": "any", "value": ["failed"] },
    ]);
    let (under, over) = (json!({ "seconds": 900 }), json!({ "seconds": 1500 }));
    let none = Value::Null;
    // When, If, what the row was (nothing, one added), what it is, whether it is news, whether it acts.
    let cases = [
        ("comes to match as it is added", "matches", &slow, &none, &over, true, true),
        ("is added and does not match", "matches", &slow, &none, &under, true, false),
        ("comes to match as it is changed", "matches", &slow, &under, &over, true, true),
        ("goes on matching", "matches", &slow, &over, &json!({ "seconds": 1600 }), true, false),
        ("stops matching", "matches", &slow, &over, &under, true, false),
        (
            "has a word where a number is asked",
            "matches",
            &slow,
            &under,
            &json!({ "seconds": "1500" }),
            true,
            false,
        ),
        ("meets one condition of two", "matches", &failed_slow, &none, &over, true, false),
        (
            "meets both",
            "matches",
            &failed_slow,
            &over,
            &json!({ "seconds": 1500, "result": "failed" }),
            true,
            true,
        ),
        ("is added, with no conditions", "added", &json!([]), &none, &under, true, true),
        ("is changed, where one acts on those added", "added", &json!([]), &under, &over, true, false),
        ("is added and does not meet what one added is to", "added", &slow, &none, &under, true, false),
        ("is changed and matches still", "changed", &slow, &over, &json!({ "seconds": 1600 }), true, true),
        ("is changed in what is no news of it", "changed", &slow, &over, &over, false, false),
        (
            "is a row with no conditions come to match: as it is added alone",
            "matches",
            &json!([]),
            &under,
            &over,
            true,
            false,
        ),
        (
            "has a condition of a column that is gone",
            "added",
            &json!([{ "field": "gone", "is": "filled" }]),
            &none,
            &over,
            true,
            false,
        ),
        (
            "has a condition that says nothing to compare with",
            "added",
            &json!([{ "field": "seconds", "is": "gt" }]),
            &none,
            &over,
            true,
            false,
        ),
        (
            "is named by me, whoever wrote what it does",
            "matches",
            &json!([{ "field": "run_by", "is": "any", "value": ["me"] }]),
            &none,
            &json!({ "run_by": "user:ada" }),
            true,
            true,
        ),
    ];
    for (what, when, conditions, before, now, news, acts) in cases {
        let one = said(when, conditions.clone());
        let before = (!before.is_null()).then(|| row(before.clone()));
        assert_eq!(
            one.acts(&table, before.as_ref(), &row(now.clone()), (0, news)),
            acts,
            "a row that {what}"
        );
    }
}

#[test]
fn who_wrote_one_is_everybody_who_wrote_what_it_goes_by_the_writer_of_what_it_does_first() {
    assert_eq!(said("added", json!([])).writers, ["user:ada", "user:bo"]);
    let data = json!({ "table": "builds", "then": "[{\"do\":\"say\",\"channel\":\"shop\",\"says\":\"x\"}]" });
    let made = Automation::read("a", data.as_object().unwrap(), "user:made").unwrap();
    assert_eq!((made.writers, made.on, made.limit), (vec!["user:made".to_string()], false, 60));
}

#[test]
fn what_is_wrong_with_its_conditions_is_said_of_its_table() {
    let table = builds();
    let cases = [
        (json!([{ "field": "gone", "is": "filled" }]), Some("no field called `gone`")),
        (json!([{ "field": "seconds", "is": "gt" }]), Some("says nothing to compare it with")),
        (json!([{ "field": "seconds", "is": "gt", "value": "soon" }]), Some("which is not a number")),
        (json!([{ "field": "seconds", "is": "contains", "value": "x" }]), Some("which a number is not")),
        (
            json!([{ "field": "seconds", "is": "gt", "value": 1200 }, { "field": "created", "is": "is", "value": "today" }]),
            None,
        ),
        (json!([]), None),
    ];
    for (conditions, wrong) in cases {
        let found = said("matches", conditions.clone()).conditions_wrong(&table);
        match wrong {
            None => assert_eq!(found, None, "{conditions}"),
            Some(words) => assert!(
                found.as_deref().is_some_and(|found| found.contains(words)),
                "{conditions}: {found:?}"
            ),
        }
    }
}

#[test]
fn a_cell_that_says_what_no_automation_may_is_refused_in_a_sentence() {
    let cases = [
        ("if", json!("not a list"), Some("`if` is a list of conditions")),
        ("if", json!(""), None),
        ("if", Value::Null, None),
        ("then", json!("[]"), Some("this does nothing")),
        ("then", json!("[{\"do\":\"shout\",\"says\":\"x\"}]"), Some("`then` is what is done")),
        ("then", json!("[{\"do\":\"tell\",\"to\":[],\"says\":\"x\"}]"), Some("say whom to tell")),
        ("then", json!("[{\"do\":\"tell\",\"to\":[\"user:a\"],\"says\":\" \"}]"), Some("needs some words")),
        ("then", json!("[{\"do\":\"set\",\"field\":\"result\",\"to\":\"failed\"}]"), None),
        ("limit", json!(0), Some("a whole number from 1 to 1000")),
        ("limit", json!(2.5), Some("a whole number")),
        ("limit", json!(5), None),
        ("table", json!("automations"), Some("not on automations")),
        ("table", json!(""), Some("`table` is the table")),
        ("title", json!(""), None),
    ];
    for (name, value, refused) in cases {
        let data: Map<String, Value> = [(name.to_string(), value.clone())].into_iter().collect();
        match (fits(&data, name), refused) {
            (Ok(()), None) => {}
            (Err(why), Some(words)) => assert!(why.contains(words), "{name} {value}: {why}"),
            (found, _) => panic!("{name} {value}: {found:?}"),
        }
    }
    assert!(conditions("[{\"field\":\"a\",\"is\":\"filled\"}]").is_ok());
    let eleven = ["{\"do\":\"say\",\"channel\":\"c\",\"says\":\"x\"}"; 11].join(",");
    assert!(steps(&format!("[{eleven}]")).unwrap_err().contains("10 things at most"));
}

#[test]
fn the_words_name_the_rows_fields_by_their_headings_or_their_names() {
    let table = builds();
    assert_eq!(words("{Title} took {How long}, {title} {Title}"), ["Title", "How long", "title"]);
    for (word, name) in [
        ("Title", Some("title")),
        ("how LONG", Some("time")),
        ("time", Some("time")),
        ("Created", Some("created")),
        ("gone", None),
    ] {
        assert_eq!(named(&table, word).as_deref(), name, "{word}");
    }
    let said = |word: &str| (word == "Title").then(|| "gate".to_string());
    for (says, filled_in) in [
        ("{Title} took {Time}", "gate took {Time}"),
        ("no words", "no words"),
        ("left open {Title", "left open {Title"),
        ("{Title}{Title}", "gategate"),
    ] {
        assert_eq!(filled(says, said), filled_in);
    }
}

/// What writing a row costs the databases, by their own steps, in a project
/// with no table of automations, beside no automation of its table, one and ten that it does not set off; and one
/// that it does.
#[tokio::test]
async fn a_row_that_sets_nothing_off_costs_a_look_at_its_tables_automations_and_nothing_more() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    let rig = crate::Rig::new().await;
    let ada = crate::ada();
    rig.studio.projects.create("Shop", None, &ada).await.unwrap();
    let fields = json!({ "title": { "type": "text", "required": true }, "seconds": { "type": "number" } });
    let builds = studio::collections::Spec::read(&fields, &json!(null), Some("local")).unwrap();
    rig.studio.collections.ensure("shop", "builds", builds, None, &ada).await.unwrap();
    let records = &rig.studio.records;
    let row = |title: &str, seconds: i64| {
        json!({ "title": title, "seconds": seconds }).as_object().cloned().unwrap()
    };
    let id = records.add("shop", "builds", row("gate", 10), &ada, None).await.unwrap().id;
    rig.studio.halt();
    let done = Arc::new(AtomicU64::new(0));
    for db in rig.journal.dbs() {
        let counting = done.clone();
        let told = db.call(move |connection| {
            connection.progress_handler(
                1,
                Some(move || {
                    counting.fetch_add(1, Ordering::SeqCst);
                    false
                }),
            )
        });
        told.await.unwrap();
    }
    let changed = async |seconds: i64| {
        let before = done.load(Ordering::SeqCst);
        records.update(&id, row("gate", seconds), &ada, None).await.unwrap();
        done.load(Ordering::SeqCst) - before
    };
    let automation = |over: i64| {
        let then = json!([{ "do": "tell", "to": ["user:ada"], "says": "{Title}" }]).to_string();
        let condition = json!([{ "field": "seconds", "is": "gt", "value": over }]).to_string();
        json!({ "title": "slow", "table": "builds", "when": "matches", "if": condition, "then": then, "on": true })
            .as_object()
            .cloned()
            .unwrap()
    };
    let bare = changed(11).await;
    // As `std/automations` declares it; the model gives it the rest.
    let kept = json!({
        "title": { "type": "text", "required": true }, "table": { "type": "text", "required": true },
        "then": { "type": "text", "required": true }, "when": { "type": "choice", "of": ["matches", "added", "changed"] },
    });
    let mut spec = studio::collections::Spec::read(&kept, &json!(null), Some("local")).unwrap();
    spec.model = Some("automation".into());
    rig.studio.collections.ensure("shop", "automations", spec, None, &ada).await.unwrap();
    let none = changed(15).await;
    records.add("shop", "automations", automation(1_000_000), &ada, None).await.unwrap();
    let one = changed(12).await;
    for _ in 1..10 {
        records.add("shop", "automations", automation(1_000_000), &ada, None).await.unwrap();
    }
    let ten = changed(13).await;
    records.add("shop", "automations", automation(100), &ada, None).await.unwrap();
    let due = changed(140).await;
    println!(
        "steps of a row changed in a project with no table of automations {bare}; beside automations: none {none}, one {one}, ten {ten}; one of eleven due {due}"
    );
    // A table with none is asked whether it has any, which costs what it did before there were any to ask of; each
    // it has is read and judged, and none of that grows with the rows of either table.
    assert!(
        none <= bare + 12 && one <= none + 80 && ten <= none + 10 * 40,
        "bare {bare}, none {none}, one {one}, ten {ten}"
    );
    assert!(due > ten, "one due is kept and said: {due} beside {ten}");
}
