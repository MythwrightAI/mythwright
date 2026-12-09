//! The telemetry tables' contracts as they ship (card 951, O3): each hears the topic the OpenTelemetry routes say its
//! signal on, makes each of an event's items a row known by its `id`, and keeps no diff of a round.

use shaped::catalog::{self, Kind};
use shaped::insights::for_project;
use shaped::telemetry::{TELEMETRY, path_of};

#[test]
fn each_telemetry_table_hears_the_topic_its_signal_is_said_on_and_knows_a_row_by_its_id() {
    assert_eq!(TELEMETRY.len(), received::way::Signal::ALL.len());
    for (signal, table, text) in TELEMETRY {
        let contract = typed::contract::read(&for_project(text, "shop"))
            .unwrap_or_else(|wrong| panic!("{table}: {}", wrong.join("; ")));
        assert_eq!(contract.source.topic, received::way::topic(*signal, "shop"), "{table}");
        assert_eq!(contract.fills, *table);
        assert_eq!(contract.source.items, "items", "{table}");
        assert_eq!(contract.sync.key, "id", "{table}");
        assert!(!contract.sync.history, "{table} keeps no diff of a round");
        assert!(shaped::insights::wrong(text).is_none(), "{table}");
    }
}

#[test]
fn the_telemetry_tables_ship_as_parts_apart_from_the_insights() {
    let all = catalog::shipped(None);
    for (_, table, text) in TELEMETRY {
        let path = path_of(table);
        let part = all.iter().find(|part| part.path == path).unwrap_or_else(|| panic!("{path}"));
        assert_eq!((part.kind, part.text.as_str()), (Kind::Insight, *text));
        assert!(!shaped::insights::is_insight(&path), "{path} is not switched on with the insights");
    }
}

/// What a row of each is called, the table's first column, which a view cannot move (card 1183: Spans opened at its
/// Error column, the first of its words by their letters): a span and a metric's point by their name, a log by what it
/// says; and the insights' by their name, as before by whichever words came first (Builds by its branch).
#[test]
fn a_telemetry_table_calls_a_row_by_its_name_or_what_it_says_never_by_its_first_words_by_letters() {
    let calls = |text: &str| {
        let contract = typed::contract::read(&for_project(text, "shop")).unwrap();
        let declared = settings::fills::declared(&contract);
        let fields = declared["fields"].as_object().unwrap();
        let calling: Vec<&String> =
            fields.iter().filter(|(_, about)| about["calls"] == 1).map(|(name, _)| name).collect();
        calling.into_iter().cloned().collect::<Vec<_>>()
    };
    let called: Vec<(&str, Vec<String>)> =
        TELEMETRY.iter().map(|(_, table, text)| (*table, calls(text))).collect();
    assert_eq!(
        called,
        [
            ("spans", vec!["name".to_string()]),
            ("metrics", vec!["name".to_string()]),
            ("logs", vec!["body".to_string()])
        ]
    );
    for (name, _, _, text) in shaped::insights::SHIPPED {
        assert_eq!(calls(text), ["name"], "{name}");
    }
}
