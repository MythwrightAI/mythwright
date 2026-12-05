//! A file read as rows (`sources::read`, `sources::csv`): how its letters
//! are written, what it is, what parts a line and whether its first line
//! names the columns, its rows, its columns with what each holds, its
//! sample cut short, and what is refused and in which words.

use serde_json::{Value, json};
use sources::csv::{records, separator};
use sources::read::{self, MOST_ROWS, decoded, format_of, said};

fn rows(path: &str, text: &str) -> Vec<Value> {
    read::read(path, text.as_bytes()).unwrap().rows.into_iter().map(Value::Object).collect()
}

#[test]
fn a_line_is_parted_as_rfc_4180_writes_it() {
    let cases: &[(&str, char, &[&[&str]])] = &[
        ("a,b,c\n1,2,3\n", ',', &[&["a", "b", "c"], &["1", "2", "3"]]),
        ("a,b\r\n1,2\r\n", ',', &[&["a", "b"], &["1", "2"]]),
        ("a;\"b;c\"\n", ';', &[&["a", "b;c"]]),
        ("\"he said \"\"hi\"\"\",x\n", ',', &[&["he said \"hi\"", "x"]]),
        ("\"two\nlines\",x\n\n\ny,z", ',', &[&["two\nlines", "x"], &["y", "z"]]),
        ("a,,c\n", ',', &[&["a", "", "c"]]),
        ("a\tb\n", '\t', &[&["a", "b"]]),
    ];
    for (text, sep, want) in cases {
        let (got, more) = records(text, *sep, 100).unwrap();
        let want: Vec<Vec<String>> =
            want.iter().map(|one| one.iter().map(|v| v.to_string()).collect()).collect();
        assert_eq!((got, more), (want, false), "{text:?}");
    }
}

#[test]
fn a_quote_never_closed_is_refused_with_its_line() {
    assert_eq!(
        records("a,b\n\"c,d\n", ',', 10).unwrap_err(),
        "a value is opened with a quote on line 2 and never closed"
    );
}

#[test]
fn what_parts_a_line_is_guessed_from_the_first_lines() {
    assert_eq!(separator("name;city;age\nAda;London;36\nGrace;NYC;45\n"), ';');
    assert_eq!(separator("name,city\nAda,\"London, UK\"\n"), ',');
    assert_eq!(separator("name\tcity\nAda\tLondon\n"), '\t');
    assert_eq!(separator("a|b|c\n1|2|3\n"), '|');
    assert_eq!(separator("just words\nmore words\n"), ',');
}

#[test]
fn letters_are_read_as_utf_8_utf_16_by_its_mark_or_else_one_byte_each() {
    assert_eq!(decoded("café".as_bytes()), ("café".to_string(), "utf-8"));
    assert_eq!(decoded(&[0xEF, 0xBB, 0xBF, b'a']), ("a".to_string(), "utf-8"));
    assert_eq!(decoded(&[0xFF, 0xFE, b'h', 0, b'i', 0]), ("hi".to_string(), "utf-16"));
    assert_eq!(decoded(&[0xFE, 0xFF, 0, b'h', 0, b'i']), ("hi".to_string(), "utf-16"));
    assert_eq!(decoded(&[b'c', b'a', b'f', 0xE9]), ("café".to_string(), "latin-1"));
}

#[test]
fn what_a_file_is_goes_by_its_ending_and_else_by_how_it_begins() {
    let cases = [
        ("a.csv", "x", Some("csv")),
        ("a.TSV", "x", Some("csv")),
        ("a.json", "x", Some("json")),
        ("a.jsonl", "x", Some("jsonl")),
        ("a.ndjson", "x", Some("jsonl")),
        ("export", "  [{\"a\":1}]", Some("json")),
        ("export", "{\"a\":1}\n{\"a\":2}\n", Some("jsonl")),
        ("export", "{\n \"rows\": []\n}", Some("json")),
        ("export", "a,b\n", Some("csv")),
        ("export", "   ", None),
    ];
    for (path, text, want) in cases {
        assert_eq!(format_of(path, text), want, "{path} {text:?}");
    }
}

#[test]
fn a_first_line_of_names_is_the_columns_and_one_of_values_is_not() {
    let named = read::read("p.csv", b"name,age\nAda,36\n").unwrap();
    assert_eq!(
        (named.columns.clone(), named.header),
        (vec!["name".to_string(), "age".to_string()], Some(true))
    );
    assert_eq!(named.rows.len(), 1);
    let unnamed = read::read("p.csv", b"Ada,36\nGrace,45\n").unwrap();
    assert_eq!(
        (unnamed.columns.clone(), unnamed.header),
        (vec!["column_1".to_string(), "column_2".to_string()], Some(false))
    );
    assert_eq!(unnamed.rows.len(), 2);
    // A name said twice is no header.
    assert_eq!(read::read("p.csv", b"a,a\n1,2\n").unwrap().header, Some(false));
}

#[test]
fn a_row_keeps_what_it_says_and_leaves_out_an_empty_value() {
    assert_eq!(
        rows("p.csv", "name,age,city\nAda,,London\n"),
        vec![json!({ "name": "Ada", "city": "London" })]
    );
}

#[test]
fn json_is_a_list_of_objects_or_an_object_holding_one_with_objects_inside_a_level_down() {
    let list =
        read::read("p.json", br#"[{"id":1,"who":{"name":"Ada","age":36}},{"id":2,"tags":["a"]}]"#).unwrap();
    // An object's names are read in the order of their letters, as JSON keeps no other.
    assert_eq!(list.columns, ["id", "who.age", "who.name", "tags"]);
    let held = read::read("p.json", br#"{"count":2,"data":[{"a":1},{"a":2}]}"#).unwrap();
    assert_eq!((held.columns, held.rows.len()), (vec!["a".to_string()], 2));
    let lines = read::read("p.jsonl", b"{\"a\":1}\n\n{\"b\":true}\n").unwrap();
    assert_eq!((lines.columns, lines.format), (vec!["a".to_string(), "b".to_string()], "jsonl".to_string()));
}

#[test]
fn what_cannot_be_read_is_refused_in_a_sentence() {
    let cases: &[(&str, &[u8], &str)] = &[
        ("p.json", b"{\"a\": 1}", "`p.json` holds no list of rows"),
        ("p.json", b"[1, 2]", "row 1 of `p.json` is no object of named values"),
        ("p.json", b"[", "`p.json` is no JSON that can be read"),
        ("p.jsonl", b"{\"a\":1}\nnope\n", "line 2 of `p.jsonl` is no JSON"),
        ("p.csv", b"", "`p.csv` holds nothing to read"),
        ("p.csv", b"name,age\n", "`p.csv` has no rows to make a table of"),
        ("p.csv", b"a,\"b\n", "`p.csv` cannot be read: a value is opened with a quote on line 1"),
    ];
    for (path, bytes, begins) in cases {
        let refused = read::read(path, bytes).unwrap_err();
        assert!(refused.starts_with(begins), "{path}: {refused}");
    }
    // A round of a file kept in sync reads one of no rows, or of nothing, as none: its guard asks of it.
    for bytes in [&b""[..], b"name,age\n", b"[]"] {
        assert_eq!(read::read_any("p.csv", bytes).map(|rows| rows.rows.len()), Ok(0));
    }
}

#[test]
fn a_file_of_more_rows_than_a_connect_takes_is_refused() {
    let mut text = String::from("n\n");
    for n in 0..=MOST_ROWS {
        text.push_str(&format!("{n}\n"));
    }
    let refused = read::read("big.csv", text.as_bytes()).unwrap_err();
    assert!(refused.contains("has more than 50000 rows"), "{refused}");
}

#[test]
fn reading_says_each_columns_kind_and_a_sample_cut_short_and_no_sample_where_only_names_go() {
    let long = "x".repeat(250);
    let text = format!("name,joined,score,notes\nAda,30/11/2026,3.5,{long}\nGrace,01/12/2026,4,short\n");
    let read = said("people.csv", text.as_bytes(), (false, false), false).unwrap();
    let kinds: Vec<(&str, &str, &str)> = read
        .read
        .columns
        .iter()
        .map(|one| (one.name.as_str(), one.guess.kind.as_str(), one.guess.change.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            ("name", "text", ""),
            ("joined", "date", "date:%d/%m/%Y"),
            ("score", "number", ""),
            ("notes", "text", "")
        ]
    );
    assert_eq!(
        (read.read.rows, read.read.separator.as_str(), read.read.encoding.as_str()),
        (2, ",", "utf-8")
    );
    let cut = read.sample[0]["notes"].as_str().unwrap();
    assert_eq!(cut.chars().count(), 201, "200 letters and a mark that says it was cut");
    assert_eq!(read.fingerprint.len(), 64);
    let names = said("people.csv", text.as_bytes(), (true, false), false).unwrap();
    assert!(names.sample.is_empty() && names.names_only);
    let private = said("people.csv", text.as_bytes(), (false, false), true).unwrap();
    assert!(
        private.sample.is_empty() && private.names_only,
        "a file a table keeps private sends its names alone"
    );
}
