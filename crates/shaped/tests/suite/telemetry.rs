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
