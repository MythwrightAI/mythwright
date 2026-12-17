//! Text that reads as a number, in a column of numbers: one table of cases
//! with the client (`crates/windowed/tests/cases/numbercases.json`) for filters, sorts and
//! figures, in hand and as the database says them.

use serde_json::{Map, Value, json};
use windowed::window::filter::{self, Condition, Reader};
use windowed::window::{Column, Order, Sort, figures, key_sql};

#[test]
fn text_that_reads_as_a_number_is_text_to_filters_sorts_and_figures_alike() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/numbercases.json");
    let table: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let column = Column::new("points", "number", &[]);
    let rows: Vec<(i64, Map<String, Value>)> = (1..)
        .zip(table["rows"].as_array().unwrap())
        .map(|(number, cell)| (number, Map::from_iter([("points".to_string(), cell.clone())])))
        .collect();

    let connection = rusqlite::Connection::open_in_memory().unwrap();
    connection.execute("CREATE TABLE records (number INTEGER, data TEXT)", []).unwrap();
    for (number, data) in &rows {
        connection
            .execute(
                "INSERT INTO records VALUES (?1, ?2)",
                rusqlite::params![number, json!(data).to_string()],
            )
            .unwrap();
    }
    let read = |rest: String| -> Vec<i64> {
        let mut statement = connection.prepare(&format!("SELECT number FROM records {rest}")).unwrap();
        statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
    };

    let reader = Reader::new(0, Some("UTC"), "user:ada");
    for case in table["filters"].as_array().unwrap() {
        let condition = Condition {
            field: column.name.clone(),
            is: case[0].as_str().unwrap().to_string(),
            value: Some(case[1].clone()),
        };
        let test = filter::test(&column, &condition, &reader).unwrap();
        let shown: Vec<i64> = rows
            .iter()
            .filter(|(_, data)| filter::passes(&column, &test, data.get(&column.name)))
            .map(|(number, _)| *number)
            .collect();
        assert_eq!(json!(shown), case[2], "{case}, in hand");
        let shown = read(format!("WHERE {} ORDER BY number", filter::sql(&column, &test)));
        assert_eq!(json!(shown), case[2], "{case}, in the database");
    }

    for case in table["sorts"].as_array().unwrap() {
        let down = case[0] == "down";
        let sort = Sort { field: column.name.clone(), down };
        let order = Order::of(std::slice::from_ref(&column), Some(&sort)).unwrap();
        let mut places: Vec<_> = rows.iter().map(|(number, data)| order.place(data, *number)).collect();
        places.sort_by(|one, two| order.cmp(one, two));
        let came: Vec<i64> = places.iter().map(|place| place.number).collect();
        assert_eq!(json!(came), case[1], "{case}, in hand");
        let way = if down { "DESC" } else { "ASC" };
        let came = read(format!("ORDER BY {} {way}, number {way}", key_sql(&column)));
        assert_eq!(json!(came), case[1], "{case}, in the database");
    }

    let held: Vec<Map<String, Value>> = rows.iter().map(|(_, data)| data.clone()).collect();
    for case in table["figures"].as_array().unwrap() {
        let came = figures::figure(&held, &column, case[0].as_str().unwrap());
        assert_eq!(came, case[1].as_f64(), "{case}");
    }
}
