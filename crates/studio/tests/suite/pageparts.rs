//! A project's parts as pages (card 905, B3), case for case with the
//! client's table (`crates/studio/tests/cases/partcases.json`): which tables are parts, the
//! fixed kinds, the word each kind's row is called by, and that a part's
//! row is called by that word alone.

use serde_json::{Map, Value, json};
use typed::parts::{FIXED, Part, Table, fits, part_word, parts_of};

fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/partcases.json");
    serde_json::from_str(
        &std::fs::read_to_string(path).expect("the table of parts is in the client's sources"),
    )
    .expect("the table is a mapping of cases")
}

fn table(said: &Value) -> Table {
    let text = |name: &str| said[name].as_str().map(str::to_string);
    Table {
        name: text("name").unwrap(),
        store: text("store").unwrap(),
        model: text("model"),
        beside: text("beside"),
        private: said["private"].as_bool().unwrap_or(false),
    }
}

#[test]
fn a_projects_parts_are_its_listed_tables_and_every_fixed_kind_and_never_a_library_a_setting_or_a_private_table()
 {
    let cases = cases();
    assert_eq!(json!(FIXED), cases["fixed"]);
    let fixed: Vec<Part> =
        FIXED.iter().map(|kind| Part { kind: kind.to_string(), key: kind.to_string() }).collect();
    for case in cases["parts"].as_array().unwrap() {
        let tables: Vec<Table> = case[0].as_array().unwrap().iter().map(table).collect();
        let mut meant: Vec<Part> = case[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| Part { kind: one[0].as_str().unwrap().into(), key: one[1].as_str().unwrap().into() })
            .chain(fixed.clone())
            .collect();
        meant.sort();
        assert_eq!(parts_of(&tables), meant, "{}", case[0]);
    }
}

#[test]
fn a_parts_row_is_called_by_its_kinds_word_and_by_nothing_else() {
    let cases = cases();
    for case in cases["words"].as_array().unwrap() {
        assert_eq!(json!(part_word(case[0].as_str().unwrap())), case[1], "{}", case[0]);
    }
    for case in cases["fits"].as_array().unwrap() {
        let data: Map<String, Value> = case[0].as_object().unwrap().clone();
        let came = fits(&data, case[1].as_str().unwrap());
        assert_eq!(came.is_ok(), case[2].as_bool().unwrap(), "{} {}: {came:?}", case[0], case[1]);
        if let Err(said) = came {
            assert!(said.contains("rename the table"), "{said}");
        }
    }
}
