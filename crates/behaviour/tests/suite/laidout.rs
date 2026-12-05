//! A behaviour's steps laid out are held to its cases as it is loaded
//! (`behaviour::laidout::check`, card 904): a table of metas, each with
//! what its check says.

use behaviour::laidout::{LaidOut, check, stands_for};
use behaviour::{Case, Hears, Meta};
use serde_json::{Value, json};

fn case(name: &str, view: Value, answer: Value) -> Case {
    Case { name: name.into(), view, answer }
}

fn hears(names: &[&str]) -> Vec<Hears> {
    names
        .iter()
        .map(|name| serde_json::from_value(json!({ "name": name, "on": "x.said" })).unwrap())
        .collect()
}

fn laid(flow: &str, keys: &[&str]) -> std::collections::BTreeMap<String, Vec<LaidOut>> {
    let steps = keys.iter().map(|key| LaidOut { key: key.to_string(), says: String::new() }).collect();
    [(flow.to_string(), steps)].into_iter().collect()
}

fn decides(keys: &[&str]) -> Value {
    json!({ "do": keys.iter().map(|key| json!({ "key": key, "do": "noop" })).collect::<Vec<_>>() })
}

#[test]
fn a_layout_is_held_to_what_the_cases_of_its_flow_decide() {
    let heard = json!({ "heard": { "topic": "x.said" } });
    let done = |keys: &[&str]| json!({ "heard": { "topic": "x.said" }, "done": keys.iter().map(|key| json!({ "key": key, "do": "noop", "status": "ended" })).collect::<Vec<_>>() });
    let cases: Vec<(&str, Meta, Result<(), &str>)> = vec![
        (
            "every step decided in an answer of a case of its flow",
            Meta {
                hears: hears(&["heard"]),
                steps: laid("heard", &["read", "write"]),
                cases: vec![case("one", heard.clone(), decides(&["read", "write"]))],
                ..Meta::default()
            },
            Ok(()),
        ),
        (
            "a step decided only as done in a case's view counts as decided",
            Meta {
                hears: hears(&["heard"]),
                steps: laid("heard", &["read", "write"]),
                cases: vec![case("one", done(&["read"]), decides(&["write"]))],
                ..Meta::default()
            },
            Ok(()),
        ),
        (
            "a step no case of its flow decides is refused, by name",
            Meta {
                name: "mine".into(),
                hears: hears(&["heard"]),
                steps: laid("heard", &["read", "write"]),
                cases: vec![case("one", heard.clone(), decides(&["read"]))],
                ..Meta::default()
            },
            Err("lays out the step `write` of `heard`, which no case of `heard` decides"),
        ),
        (
            "a step decided only by a case of another flow is refused",
            Meta {
                hears: hears(&["heard"]),
                steps: laid("heard", &["write"]),
                cases: vec![case("main", json!({}), decides(&["write"]))],
                ..Meta::default()
            },
            Err("no case of `heard` decides"),
        ),
        (
            "a flow that is neither its own steps nor anything it hears is refused",
            Meta {
                hears: hears(&["heard"]),
                steps: laid("listened", &["write"]),
                cases: vec![],
                ..Meta::default()
            },
            Err("neither its own steps (`main`) nor anything it hears (heard)"),
        ),
        (
            "a key ending in a dash stands for those that begin with it",
            Meta {
                steps: laid("main", &["run-"]),
                cases: vec![case("main", json!({}), decides(&["run-shop-fills-1"]))],
                ..Meta::default()
            },
            Ok(()),
        ),
        (
            "one that hears two things says which in a case given something heard",
            Meta {
                hears: hears(&["a", "b"]),
                steps: laid("a", &["read"]),
                cases: vec![case("unsaid", heard.clone(), decides(&["read"]))],
                ..Meta::default()
            },
            Err("its case `unsaid` is given something heard and says not which"),
        ),
        (
            "and is held by the flow its case says",
            Meta {
                hears: hears(&["a", "b"]),
                steps: laid("a", &["read"]),
                cases: vec![case("said", json!({ "by": "a", "heard": {} }), decides(&["read"]))],
                ..Meta::default()
            },
            Ok(()),
        ),
        ("a behaviour that lays out nothing is not held", Meta::default(), Ok(())),
    ];
    for (name, meta, says) in cases {
        match (check(&meta), says) {
            (Ok(()), Ok(())) => {}
            (Err(said), Err(part)) => assert!(said.contains(part), "{name}: {said}"),
            (got, wanted) => panic!("{name}: {got:?}, where {wanted:?}"),
        }
    }
}

#[test]
fn a_key_stands_for_itself_or_with_a_dash_for_those_it_begins() {
    assert!(stands_for("row", "row") && !stands_for("row", "rows"));
    assert!(stands_for("run-", "run-shop-fills-1") && !stands_for("run-", "stop-shop-fills-1"));
}
