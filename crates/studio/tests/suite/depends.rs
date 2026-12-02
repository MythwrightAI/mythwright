//! A table's dependencies as plain values (`typed::depends`): what a
//! declaration may say of them, what a change of a row's list came to,
//! the ring a change would close, and what moving a blocked card does.

use serde_json::{Map, Value, json};
use typed::Field;
use typed::depends::{Start, changed, check, declared, kept, pair, ring, ring_said, turned_on};

fn ids(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

fn about(said: Value) -> Map<String, Value> {
    said.as_object().cloned().unwrap_or_default()
}

fn records(name: &str, of: &str, reverse: Option<&str>, depends: bool) -> Field {
    Field {
        reverse: reverse.map(str::to_string),
        depends,
        ..Field::plain(name.into(), "records".into(), vec![of.into()])
    }
}

#[test]
fn a_reverse_and_a_dependency_are_read_as_a_behaviour_writes_them() {
    let said = declared("after", "records", &about(json!({ "reverse": "Blocking", "depends": true })));
    assert_eq!(said.ok(), Some((Some("blocking".to_string()), true)));
    assert_eq!(declared("notes", "text", &about(json!({}))).ok(), Some((None, false)));
    // Only rows of a table are named back.
    assert!(declared("notes", "text", &about(json!({ "reverse": "x" }))).is_err());
    // A dependency is said back by the rows it names.
    let lone = declared("after", "records", &about(json!({ "depends": true })));
    assert!(lone.is_err_and(|why| why.message.contains("reverse")));
}

#[test]
fn a_reverse_names_rows_of_its_own_table_by_a_field_that_names_them_back() {
    let pair_of = |table: &str| {
        vec![
            records("after", table, Some("blocking"), true),
            records("blocking", table, Some("after"), false),
        ]
    };
    assert!(check("board", &pair_of("board")).is_ok());
    assert!(check("board", &pair_of("kinds")).is_err_and(|why| why.message.contains("own table")));
    let lone = vec![records("after", "board", Some("blocking"), true)];
    assert!(check("board", &lone).is_err_and(|why| why.message.contains("declare the two together")));
    let both = vec![
        records("after", "board", Some("blocking"), true),
        records("blocking", "board", Some("after"), true),
    ];
    assert!(check("board", &both).is_err());
    let own = vec![records("after", "board", Some("after"), false)];
    assert!(check("board", &own).is_err());
    assert_eq!(
        pair(&pair_of("board")).map(|pair| (pair.by, pair.blocking)),
        Some(("after".into(), "blocking".into()))
    );
    assert_eq!(pair(&[records("fixes", "board", None, false)]), None);
}

#[test]
fn dependencies_turned_on_are_two_fields_named_clear_of_what_the_table_has() {
    let [by, blocking] = turned_on("tasks", &["title", "blocked_by"]);
    assert_eq!((by.name.as_str(), blocking.name.as_str()), ("blocked_by_2", "blocking"));
    assert!(by.depends && !blocking.depends && by.added && blocking.added);
    assert_eq!(by.reverse.as_deref(), Some("blocking"));
    assert_eq!(blocking.reverse.as_deref(), Some("blocked_by_2"));
    assert_eq!(
        (by.label_chosen.as_deref(), blocking.label_chosen.as_deref()),
        (Some("Blocked by"), Some("Blocking"))
    );
    assert!(check("tasks", &[by, blocking]).is_ok());
}

#[test]
fn what_a_list_came_to_is_what_it_names_now_and_what_it_named() {
    let cases = [
        (vec![], vec!["a", "b"], vec!["a", "b"], vec![]),
        (vec!["a", "b"], vec!["b", "c"], vec!["c"], vec!["a"]),
        (vec!["a"], vec!["a", "a"], vec![], vec![]),
        (vec!["a", "b"], vec![], vec![], vec!["a", "b"]),
    ];
    for (before, after, added, taken) in cases {
        assert_eq!(
            changed(&ids(&before), &ids(&after)),
            (ids(&added), ids(&taken)),
            "{before:?} to {after:?}"
        );
    }
    assert_eq!(kept(&ids(&["a"]), "b", true), ids(&["a", "b"]));
    assert_eq!(kept(&ids(&["a", "b"]), "b", true), ids(&["a", "b"]));
    assert_eq!(kept(&ids(&["a", "b", "a"]), "a", false), ids(&["b"]));
}

/// What each row waits on, as a table of rows.
fn waits(table: &[(&str, &[&str])]) -> impl FnMut(&str) -> Vec<String> {
    let table: Vec<(String, Vec<String>)> = table.iter().map(|(id, on)| (id.to_string(), ids(on))).collect();
    move |id| table.iter().find(|(one, _)| one == id).map(|(_, on)| on.clone()).unwrap_or_default()
}

#[test]
fn a_ring_is_found_wherever_the_rows_come_back_and_nowhere_else() {
    // A chain, a diamond and something missing close no ring.
    assert_eq!(ring("a", waits(&[("a", &["b"]), ("b", &["c"])])), None);
    assert_eq!(ring("a", waits(&[("a", &["b", "c"]), ("b", &["d"]), ("c", &["d"])])), None);
    assert_eq!(ring("a", waits(&[("a", &["gone"])])), None);
    // Waiting on itself, on what waits on it, and around three.
    assert_eq!(ring("a", waits(&[("a", &["a"])])), Some(ids(&["a", "a"])));
    assert_eq!(ring("a", waits(&[("a", &["b"]), ("b", &["a"])])), Some(ids(&["a", "b", "a"])));
    assert_eq!(
        ring("a", waits(&[("a", &["x", "b"]), ("b", &["c"]), ("c", &["a"])])),
        Some(ids(&["a", "b", "c", "a"]))
    );
    // A ring elsewhere that does not come back is walked once and left.
    assert_eq!(ring("a", waits(&[("a", &["b"]), ("b", &["c"]), ("c", &["b"])])), None);
    let said = ring_said(&ids(&["a", "b", "a"]), |id| format!("{id}!"));
    assert!(
        said.starts_with("a cannot wait on what waits on it: a! waits on b! waits on a! (a → b → a)"),
        "{said}"
    );
}

#[test]
fn a_blocked_start_is_allowed_unless_the_board_says_otherwise() {
    assert_eq!(Start::read("").ok(), Some(Start::Allow));
    assert_eq!(Start::read("refuse").ok(), Some(Start::Refuse));
    assert_eq!(Start::read(" warn ").ok(), Some(Start::Warn));
    assert!(Start::read("never").is_err_and(|why| why.message.contains("`allow`")));
    let mut field = records("after", "board", Some("blocking"), true);
    assert_eq!(Start::of(&field), Start::Allow);
    field.blocked_start = Some("refuse".into());
    assert_eq!(Start::of(&field), Start::Refuse);
    let said = typed::depends::refused("shop-3", &[("shop-1".into(), "Write the API".into())]);
    assert!(said.starts_with("shop-3 waits on shop-1 (Write the API), not done yet"), "{said}");
}
