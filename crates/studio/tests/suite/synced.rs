//! A file kept in sync (`typed::reshaped`, card 821): the key a floor
//! guesses, what changed of a file's shape, the next version that comes
//! to with no agent, and what a next version must be.

use typed::Field;
use typed::contract::{self, read};
use typed::guessed::{Column, Guess, Read, floor};
use typed::reshaped::{for_next, kept_in_sync, next, reshaped};

fn column(name: &str, kind: &str, filled: usize, distinct: usize) -> Column {
    Column {
        name: name.into(),
        filled,
        distinct,
        longest: 10,
        guess: Guess {
            kind: kind.into(),
            of: if kind == "choice" { vec!["free".into(), "pro".into()] } else { Vec::new() },
            change: String::new(),
        },
    }
}

fn file(columns: Vec<Column>) -> Read {
    Read {
        path: "data/customers.csv".into(),
        format: "csv".into(),
        encoding: "utf-8".into(),
        separator: ",".into(),
        header: Some(true),
        rows: 4,
        columns,
    }
}

fn customers() -> Read {
    file(vec![
        column("Name", "text", 4, 3),
        column("Email", "text", 4, 4),
        column("Plan", "choice", 4, 2),
        column("Age", "number", 4, 4),
    ])
}

#[test]
fn kept_in_sync_a_floor_knows_a_row_by_a_column_every_row_says_and_none_shares_named_as_a_key_first() {
    let cases: &[(Vec<Column>, &str)] = &[
        // Every row says both, and no two share either: the one named as a key is is chosen.
        (vec![column("Name", "text", 4, 4), column("Email", "text", 4, 4)], "email"),
        // Two rows share a name: the email.
        (customers().columns, "email"),
        // A number no two rows share, where nothing is named as a key.
        (vec![column("Plan", "choice", 4, 2), column("Seat", "number", 4, 4)], "seat"),
        // Nothing that every row says and none shares: no key, which the contract is refused for until one is said.
        (vec![column("Name", "text", 3, 3), column("Plan", "choice", 4, 2)], ""),
    ];
    for (columns, want) in cases {
        let read = file(columns.clone());
        let kept = kept_in_sync(floor(&read, &[], &[]), &read);
        assert_eq!((kept.sync.when.as_str(), kept.sync.key.as_str()), ("asked", *want), "{columns:?}");
        let checked = contract::check(&kept);
        assert_eq!(checked.is_empty(), !want.is_empty(), "{checked:?}");
    }
}

#[test]
fn a_files_shape_changed_is_said_a_column_at_a_time_and_a_kind_its_field_still_takes_is_no_change() {
    let read = customers();
    let contract = kept_in_sync(floor(&read, &[], &[]), &read);
    let before = read.columns.clone();
    let mut now = before.clone();
    assert!(reshaped(&before, &now, &contract).is_empty());
    // A choice that now has too many values to be one is words still, and its field takes words.
    now[2].guess.kind = "text".into();
    assert!(reshaped(&before, &now, &contract).is_empty());
    // A column read as words that now holds numbers only is still words to its field.
    let mut numbers = before.clone();
    numbers[0].guess.kind = "number".into();
    assert!(reshaped(&before, &numbers, &contract).is_empty());
    now[3].guess.kind = "text".into();
    now.remove(0);
    now.push(column("Joined", "date", 4, 4));
    assert_eq!(
        reshaped(&before, &now, &contract),
        [
            "The column `Age` held a number and now holds text.",
            "The column `Joined` is new.",
            "The column `Name` is gone.",
        ]
    );
    // A column that says nothing now holds no kind to tell.
    let mut empty = before.clone();
    empty[3] = column("Age", "text", 0, 0);
    assert!(reshaped(&before, &empty, &contract).is_empty());
}

#[test]
fn the_next_version_leaves_a_gone_column_out_writes_another_kind_to_a_new_field_and_adds_a_new_column() {
    let read = customers();
    let was = kept_in_sync(floor(&read, &[], &[]), &read);
    let mut now = read.columns.clone();
    now[3].guess.kind = "text".into();
    now.remove(0);
    now.push(column("Joined", "date", 4, 4));
    let then = file(now);
    let taken = ["name".to_string(), "email".into(), "plan".into(), "age".into()];
    let next = next(&was, &read.columns, &then, &taken);
    let fields: Vec<(&str, &str, &str)> =
        next.fields.iter().map(|one| (one.from.as_str(), one.to.as_str(), one.kind.as_str())).collect();
    assert_eq!(
        fields,
        [
            ("Email", "email", "text"),
            ("Plan", "plan", "choice"),
            ("Age", "age_text", "text"),
            ("Joined", "joined", "date")
        ]
    );
    assert_eq!(
        (next.name.as_str(), next.sync.key.as_str(), next.sync.when.as_str()),
        (was.name.as_str(), "email", "asked")
    );
    assert!(contract::check(&next).is_empty(), "{:?}", contract::check(&next));
    // Written and read again it is the same: a contract like any.
    assert_eq!(read_back(&next), next);

    let table: Vec<Field> = [("name", "text"), ("email", "text"), ("plan", "choice"), ("age", "number")]
        .iter()
        .map(|(name, kind)| Field::plain(name.to_string(), kind.to_string(), Vec::new()))
        .collect();
    assert!(for_next(&next, &was, &then, &table).is_empty());
    let mut wrong = next.clone();
    wrong.name = "Clients".into();
    wrong.sync.key = "plan".into();
    wrong.fields[2].to = "age".into();
    assert_eq!(
        for_next(&wrong, &was, &then, &table),
        [
            "it is the next version of Customers, and is called so still: `name = \"Customers\"`",
            "a row is known by `email` still, which every row of the table is found by: `[sync] key = \"email\"`",
            "`age` of `customers` is a number, and the contract says text: write it to a new field",
        ]
    );
}

fn read_back(contract: &contract::Contract) -> contract::Contract {
    read(&contract::render(contract)).unwrap()
}
