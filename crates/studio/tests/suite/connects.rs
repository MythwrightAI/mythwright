//! A file's columns guessed and its contract checked (`typed::guessed`,
//! smart connect): the kind each column is from its values, the name it
//! is written to, the floor contract a file comes to with no agent, what a
//! contract for a file must be, an agent's answer found, and what one
//! contract changed of another. Tables of cases: plain values.

use typed::contract::{self, Contract, read, read_held};
use typed::guessed::{self, Column, Guess, Read, changed, field_name, floor, for_file, in_answer, kind_of};

fn values(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

fn guess(kind: &str, change: &str) -> Guess {
    Guess { kind: kind.into(), of: Vec::new(), change: change.into() }
}

#[test]
fn a_columns_kind_is_guessed_from_every_value_it_holds() {
    let cases: &[(&[&str], Guess)] = &[
        (&[], guess("text", "")),
        (&["", " "], guess("text", "")),
        (&["1", "2.5", "-3", ""], guess("number", "")),
        (&["007", "12"], guess("text", "")),
        (&["0.5", "0"], guess("number", "")),
        (&["yes", "No", "TRUE"], guess("flag", "")),
        (&["1", "0"], guess("number", "")),
        (&["2026-11-30", "2026-12-01"], guess("date", "")),
        (&["30/11/2026", "1/12/2026"], guess("date", "date:%d/%m/%Y")),
        (&["11/30/2026", "12/1/2026"], guess("date", "date:%m/%d/%Y")),
        (&["01.02.2026", "03.04.2026"], guess("date", "date:%d.%m.%Y")),
        (&["30/11/2026", "2026-12-01"], guess("text", "")),
        (&["Ada", "Grace"], guess("text", "")),
        (&["2026-11-30T10:00:00Z"], guess("text", "")),
    ];
    for (said, want) in cases {
        assert_eq!(kind_of(&values(said)), *want, "{said:?}");
    }
}

#[test]
fn a_few_values_said_often_are_a_choice_in_the_order_they_come() {
    let plans = values(&["pro", "free", "pro", "free", "pro", "team", "free", "pro"]);
    assert_eq!(
        kind_of(&plans),
        Guess { kind: "choice".into(), of: values(&["pro", "free", "team"]), change: String::new() }
    );
    // Said too seldom for a choice, they are words.
    assert_eq!(kind_of(&values(&["pro", "free", "team"])).kind, "text");
    let many: Vec<String> = (0..40).map(|n| format!("value {}", n % 12)).collect();
    assert_eq!(kind_of(&many).kind, "text", "more than ten different values are no choice");
}

#[test]
fn a_column_is_written_to_a_field_name_none_has_already_and_none_a_row_has_itself() {
    let cases = [
        ("Customer Name", 0, vec![], "customer_name"),
        ("  E-mail address ", 0, vec![], "e_mail_address"),
        ("2024 sales", 0, vec![], "n_2024_sales"),
        ("", 3, vec![], "column_4"),
        ("ID", 0, vec![], "file_id"),
        ("created", 0, vec![], "file_created"),
        ("Name", 1, vec!["name".to_string()], "name_2"),
        ("Café", 0, vec![], "caf"),
    ];
    for (column, at, taken, want) in cases {
        assert_eq!(field_name(column, at, &taken), want, "{column:?}");
    }
}

fn customers() -> Read {
    let column = |name: &str, kind: &str, change: &str| Column {
        name: name.into(),
        filled: 3,
        distinct: 3,
        longest: 10,
        guess: Guess { kind: kind.into(), of: Vec::new(), change: change.into() },
    };
    Read {
        path: "exports/customer_list.csv".into(),
        format: "csv".into(),
        encoding: "utf-8".into(),
        separator: ",".into(),
        header: Some(true),
        rows: 3,
        columns: vec![
            column("Name", "text", ""),
            column("Joined", "date", "date:%d/%m/%Y"),
            column("ID", "number", ""),
        ],
    }
}

#[test]
fn the_floor_is_called_after_the_file_reads_it_once_and_names_what_the_project_has_not_got() {
    let floor = floor(&customers(), &["customer-list".to_string()], &[]);
    assert_eq!((floor.name.as_str(), floor.fills.as_str()), ("Customer list", "customer-list-2"));
    assert_eq!((floor.source.kind.as_str(), floor.sync.when.as_str()), ("file", "once"));
    let fields: Vec<(&str, &str, &str, &str)> = floor
        .fields
        .iter()
        .map(|one| (one.from.as_str(), one.to.as_str(), one.kind.as_str(), one.change.as_str()))
        .collect();
    assert_eq!(
        fields,
        [
            ("Name", "name", "text", ""),
            ("Joined", "joined", "date", "date:%d/%m/%Y"),
            ("ID", "file_id", "number", "")
        ]
    );
    // Written and read again it is the same: a contract like any.
    let text = contract::render(&floor);
    assert!(text.contains("kind = \"file\"\npath = \"exports/customer_list.csv\"\nformat = \"csv\"\nencoding = \"utf-8\"\nseparator = \",\"\nheader = true\n"), "{text}");
    assert_eq!(read(&text).unwrap(), floor);
}

#[test]
fn a_contract_for_a_file_is_read_once_from_a_file_of_the_project_and_names_no_other_table() {
    let base = contract::render(&floor(&customers(), &[], &[]));
    let cases: &[(&str, &str, &str)] = &[
        ("when = \"once\"", "when = \"each\"", "not yet: a file is read once"),
        ("when = \"once\"", "when = \"asked\"", "a file kept in sync knows each row by a key"),
        (
            "path = \"exports/customer_list.csv\"",
            "path = \"../secrets.csv\"",
            "is not a file of the project's folder",
        ),
        (
            "format = \"csv\"",
            "format = \"xls\"",
            "`[source] format` is `xls`, which is none of csv, json, jsonl",
        ),
        ("separator = \",\"", "separator = \"#\"", "`[source] separator` is what parts a line"),
        (
            "kind = \"number\"",
            "kind = \"record\"\nof = \"board\"",
            "not yet: the field `file_id` names rows of another table",
        ),
    ];
    for (from, to, says) in cases {
        let wrong = read(&base.replace(from, to)).unwrap_err();
        assert!(wrong.iter().any(|one| one.contains(says)), "{to}: {wrong:?}");
    }
    // Every other source but an event and a file is still to come.
    let wrong = read(&base.replace("kind = \"file\"", "kind = \"sqlite\"")).unwrap_err();
    assert!(wrong.iter().any(|one| one.starts_with("not yet")), "{wrong:?}");
}

#[test]
fn a_contract_is_held_to_the_file_as_it_was_read_and_to_names_the_project_has_not_got() {
    let read_as = customers();
    let mut contract = floor(&read_as, &[], &[]);
    assert!(for_file(&contract, &read_as, &[], &[]).is_empty());
    contract.fields[0].from = "Surname".into();
    contract.source.path = "other.csv".into();
    let wrong = for_file(&contract, &read_as, &["customer-list".to_string()], &["Customer list".to_string()]);
    assert_eq!(
        wrong,
        [
            "its `[source]` is the file as it was read, and stays so: kind \"file\", path \"exports/customer_list.csv\", format \"csv\"",
            "the field `name` is read from `Surname`, which is no column of the file",
            "the project has a table called `customer-list` already: fill another (`fills = \"...\"`)",
            "the project has a pipeline called `Customer list` already: call this one something else",
        ]
    );
}

#[test]
fn an_agents_answer_is_its_block_of_toml_and_its_source_is_the_files_whatever_it_says() {
    assert_eq!(
        in_answer("Here.\n```toml\nname = \"A\"\n```\nThat is all."),
        Some("name = \"A\"\n".to_string())
    );
    assert_eq!(in_answer("```\nname = \"B\"\n```"), Some("name = \"B\"\n".to_string()));
    assert_eq!(in_answer("name = \"C\""), Some("name = \"C\"\n".to_string()));
    assert_eq!(in_answer("  "), None);
    let read_as = customers();
    let answer = "name = \"Clients\"\nfills = \"clients\"\n[source]\nkind = \"event\"\ntopic = \"x.y\"\n[sync]\nwhen = \"each\"\n[[fields]]\nfrom = \"Name\"\nto = \"name\"\nkind = \"text\"\n";
    let held: Contract = read_held(answer, Some((&read_as.source(), "once"))).unwrap();
    assert_eq!((held.source, held.sync.when.as_str()), (read_as.source(), "once"));
}

#[test]
fn what_an_agent_changed_of_the_guess_is_said_a_sentence_each() {
    let was = floor(&customers(), &[], &[]);
    let mut now = was.clone();
    now.name = "Clients".into();
    now.sync.key = "file_id".into();
    now.fields[0].to = "full_name".into();
    now.fields[2].kind = "text".into();
    now.fields.remove(1);
    now.fields.push(guessed_field("Name", "initial", "text", "first:1"));
    assert_eq!(
        changed(&was, &now),
        [
            "Called it Clients (the guess was Customer list).",
            "Knows a row by `file_id`.",
            "Writes `Name` to `full_name` (the guess was `name`).",
            "Also writes `Name` to `initial`, as text.",
            "Leaves out the column `Joined`.",
            "Takes `ID` as a text (the guess was number).",
        ]
    );
}

fn guessed_field(from: &str, to: &str, kind: &str, change: &str) -> contract::Filled {
    contract::Filled {
        from: from.into(),
        to: to.into(),
        kind: kind.into(),
        of: Vec::new(),
        change: change.into(),
        colours: Default::default(),
    }
}

#[test]
fn a_file_s_source_says_its_parts_only_where_said_so_an_event_contract_is_written_as_before() {
    let event = "name = \"B\"\nfills = \"b\"\n\n[source]\nkind = \"event\"\ntopic = \"build.ran\"\n";
    let text = contract::render(
        &read(&format!(
            "{event}\n[sync]\nwhen = \"each\"\n\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"text\"\n"
        ))
        .unwrap(),
    );
    assert!(text.starts_with(event), "{text}");
    let _ = guessed::FORMATS;
}
