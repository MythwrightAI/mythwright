//! What a file's table is declared as (`sources::actions::declared`): a
//! row known by the contract's first field where that is text, and by
//! nothing said where it is not.

use serde_json::{Value, json};
use sources::actions::declared;
use typed::contract::{Contract, Filled, Source};

fn contract(fields: &[(&str, &str)]) -> Contract {
    Contract {
        name: "Customers".into(),
        fills: "customers".into(),
        source: Source { kind: "file".into(), path: "data/customers.csv".into(), ..Source::default() },
        fields: fields
            .iter()
            .map(|(to, kind)| Filled {
                from: to.to_string(),
                to: to.to_string(),
                kind: kind.to_string(),
                ..Filled::default()
            })
            .collect(),
        ..Contract::default()
    }
}

/// Which fields say they call a row, and where among those that do.
fn calling(declared: &Value) -> Vec<(String, Value)> {
    let fields = declared["fields"].as_object().unwrap();
    fields
        .iter()
        .filter(|(_, about)| about.get("calls").is_some())
        .map(|(name, about)| (name.clone(), about["calls"].clone()))
        .collect()
}

#[test]
fn a_row_is_known_by_the_contracts_first_field_where_that_is_text() {
    type Case<'a> = (&'a [(&'a str, &'a str)], &'a [(&'a str, i64)]);
    let cases: &[Case] = &[
        // Its first column, whatever the names of the others: not the first text by name.
        (&[("name", "text"), ("email", "text"), ("age", "number")], &[("name", 1)]),
        (&[("title", "text"), ("author", "text")], &[("title", 1)]),
        // A first field that is no text says nothing: the table is known as any other is.
        (&[("joined", "date"), ("name", "text")], &[]),
        (&[("age", "number"), ("email", "text")], &[]),
        (&[("plan", "choice"), ("name", "text")], &[]),
    ];
    for (fields, want) in cases {
        let declared = declared(&contract(fields), None);
        let want: Vec<(String, Value)> =
            want.iter().map(|(name, at)| (name.to_string(), json!(at))).collect();
        assert_eq!(calling(&declared), want, "{fields:?}");
    }
}
