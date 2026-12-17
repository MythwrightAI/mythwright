//! A view's filter joined by "and" or by "or" (`windowed::window::grouped`, card 1227), case for case with the client
//! (`crates/windowed/tests/cases/groupcases.json`): the rows each filter shows, as a row in hand is checked and as the database checks it,
//! and how groups are put together, read and refused.

use serde_json::{Value, json};
use windowed::window::filter::{Clause, Condition, Group, Reader};
use windowed::window::{Column, grouped, held_to, shows, shows_sql};

fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/groupcases.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn condition(field: &str, is: &str, value: Value) -> Clause {
    Clause::One(Condition { field: field.into(), is: is.into(), value: Some(value) })
}

#[test]
fn each_grouped_filter_shows_the_rows_its_case_says_in_hand_and_in_the_database() {
    let all = cases();
    let reader = Reader::new(
        all["reader"]["now"].as_i64().unwrap(),
        all["reader"]["zone"].as_str(),
        all["reader"]["me"].as_str().unwrap(),
    );
    let columns: Vec<Column> = all["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| {
            let of: Vec<&str> = field["of"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            Column::new(field["name"].as_str().unwrap(), field["kind"].as_str().unwrap(), &of)
        })
        .collect();
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    connection.execute_batch("CREATE TABLE rows (id TEXT, data TEXT)").unwrap();
    let rows = all["rows"].as_array().unwrap();
    for row in rows {
        connection
            .execute(
                "INSERT INTO rows VALUES (?1, ?2)",
                rusqlite::params![row["id"].as_str(), row.to_string()],
            )
            .unwrap();
    }
    for case in all["cases"].as_array().unwrap() {
        let of = case["of"].as_str().unwrap();
        let filter: Vec<Clause> = serde_json::from_value(case["filter"].clone()).unwrap();
        let held = held_to(&columns, &filter, None, &reader);
        let in_hand: Vec<&str> = rows
            .iter()
            .filter(|row| shows(&held, row.as_object().unwrap()))
            .map(|row| row["id"].as_str().unwrap())
            .collect();
        assert_eq!(json!(in_hand), case["shows"], "{of}, in hand");
        let sql = shows_sql(&held);
        let statement = format!("SELECT id FROM rows WHERE coalesce(({sql}), 0) ORDER BY id");
        let mut asked =
            connection.prepare(&statement).unwrap_or_else(|err| panic!("{of}: {statement}: {err}"));
        let found: Vec<String> = asked.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(json!(found), case["shows"], "{of}, in the database: {sql}");
    }
}

#[test]
fn a_filter_saved_as_a_list_of_conditions_reads_unchanged_and_a_group_is_written_by_its_join() {
    let flat = json!([{ "field": "ms", "is": "ge", "value": 20 }]);
    let read: Vec<Clause> = serde_json::from_value(flat.clone()).unwrap();
    assert_eq!(read, vec![condition("ms", "ge", json!(20))]);
    assert_eq!(serde_json::to_value(&read).unwrap(), flat, "written back as it was");
    let any = json!([{ "any": [{ "field": "ms", "is": "ge", "value": 20 }, { "all": [] }] }]);
    let read: Vec<Clause> = serde_json::from_value(any.clone()).unwrap();
    assert_eq!(
        read,
        vec![Clause::Group(Group::Any(vec![
            condition("ms", "ge", json!(20)),
            Clause::Group(Group::All(vec![]))
        ]))]
    );
    assert_eq!(serde_json::to_value(&read).unwrap(), any);
    assert!(serde_json::from_value::<Vec<Clause>>(json!([{ "or": [] }])).is_err(), "a group is any or all");
}

#[test]
fn groups_go_three_deep_and_a_filter_says_at_most_so_many_conditions() {
    let deep = |levels: usize| {
        let mut clause = condition("ms", "ge", json!(1));
        for _ in 0..levels {
            clause = Clause::Group(Group::Any(vec![clause]));
        }
        vec![clause]
    };
    assert_eq!(grouped::depth(&deep(0)), 0);
    assert!(grouped::shape(&deep(grouped::MOST_DEPTH)).is_ok());
    let wrong = grouped::shape(&deep(grouped::MOST_DEPTH + 1)).unwrap_err();
    assert!(wrong.contains("at most 3 deep"), "{wrong}");
    let many: Vec<Clause> = (0..=grouped::MOST_CONDITIONS).map(|_| condition("ms", "ge", json!(1))).collect();
    assert!(grouped::shape(&many).unwrap_err().contains("at most 100"));
}

#[test]
fn a_column_taken_away_takes_its_conditions_out_of_every_group_and_a_group_left_empty_goes_too() {
    let mut filter: Vec<Clause> = serde_json::from_value(json!([
        { "field": "route", "is": "contains", "value": "/api" },
        { "any": [{ "field": "route", "is": "contains", "value": "x" }, { "all": [{ "field": "route", "is": "contains", "value": "y" }] }, { "field": "ms", "is": "ge", "value": 2 }] },
        { "all": [{ "field": "route", "is": "lacks", "value": "z" }] }
    ]))
    .unwrap();
    grouped::retain(&mut filter, &|one: &Condition| one.field != "route");
    assert_eq!(
        serde_json::to_value(&filter).unwrap(),
        json!([{ "any": [{ "field": "ms", "is": "ge", "value": 2 }] }])
    );
    let mut renamed = filter.clone();
    grouped::each_mut(&mut renamed, &mut |one| one.value = Some(json!(3)));
    assert_eq!(grouped::leaves(&renamed)[0].value, Some(json!(3)));
}
