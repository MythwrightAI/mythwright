//! A behaviour written as JavaScript: loaded, asked, and refused.

use behaviour::{Answer, Decision};
use serde_json::json;

use crate::{REVIEW_JS, asked, got, js};

#[test]
fn a_javascript_next_meets_the_behaviour_interface_and_decides_from_the_view_alone() {
    let review = modules::script(REVIEW_JS, modules::script::FUEL).unwrap();
    let meta = review.meta();
    assert_eq!(meta.name, "review");
    assert_eq!(meta.does, ["board.get"]);
    assert_eq!(meta.version.len(), 16, "its version is its text's hash: {}", meta.version);
    assert_eq!(meta.version, modules::hash(REVIEW_JS.as_bytes())[..16]);
    assert_eq!(
        asked(&*review, &json!({})),
        Answer::Do(vec![Decision {
            key: "card".into(),
            does: "board.get".into(),
            with: Default::default(),
            device: None
        }])
    );
    let in_hand = json!({ "done": [{ "key": "card", "do": "board.get", "status": "in hand" }] });
    assert_eq!(asked(&*review, &in_hand), Answer::Do(vec![]));
    assert_eq!(
        asked(&*review, &got("good")),
        Answer::End { outcome: "passed".into(), said: json!({ "title": "good" }) }
    );
    assert_eq!(
        asked(&*review, &got("bad")),
        Answer::End { outcome: "failed".into(), said: json!({ "title": "bad" }) }
    );
}

#[test]
fn a_version_its_meta_says_is_its_version() {
    let said = REVIEW_JS.replace("name: \"review\",", "name: \"review\", version: 12,");
    assert_eq!(modules::script(&said, modules::script::FUEL).unwrap().meta().version, "12");
}

#[test]
fn every_call_is_a_fresh_instance_and_nothing_one_leaves_is_there_for_the_next() {
    let counts = "var meta = { name: \"counts\", ends: [\"passed\"] };
        var asked = 0;
        function next(view) { asked += 1; globalThis.left = (globalThis.left || 0) + 1;
          return { end: \"passed\", said: { asked: asked, left: globalThis.left } } }";
    let behaviour = modules::script(counts, modules::script::FUEL).unwrap();
    for _ in 0..3 {
        assert_eq!(
            behaviour.next(&json!({})).unwrap(),
            json!({ "end": "passed", "said": { "asked": 1, "left": 1 } })
        );
    }
}

#[test]
fn a_script_is_refused_at_load_with_what_is_wrong_with_it() {
    let cases: &[(String, &str)] = &[
        ("function next(view) { return {".into(), "it is not JavaScript the engine reads"),
        ("var meta = { name: \"x\" };".into(), "it does not define the function `next`"),
        ("function next(view) { return {} }".into(), "it does not say its meta"),
        (
            "var meta = { name: \"two words\" }; function next(v) {}".into(),
            "its name `two words` is not a name",
        ),
        ("var meta = 3; function next(v) {}".into(), "where it is an object that says its name"),
        (
            "throw new Error(\"at the top\"); function next(v) {}".into(),
            "its `meta` threw: Error: at the top",
        ),
        (
            REVIEW_JS.replace(
                "key: \"card\", do: \"board.get\", with: {} }] } }",
                "key: \"other\", do: \"board.get\", with: {} }] } }",
            ),
            "answers the case `the first asking` with",
        ),
    ];
    for (source, says) in cases {
        let refused = modules::script(source, modules::script::FUEL).err().unwrap();
        assert!(refused.contains(says), "{source}: {refused}");
    }
}

#[test]
fn an_answer_that_is_not_one_is_read_by_the_runner_and_refused_with_a_sentence() {
    let behaviour =
        modules::script(&js("return { do: [{ key: \"r2\", do: \"agent.tsk\" }] }"), modules::script::FUEL)
            .unwrap();
    let answer = behaviour.next(&json!({})).unwrap();
    let refused = behaviour::read(behaviour.meta(), &behaviour::View::default(), &answer).unwrap_err();
    assert!(refused.contains("`agent.tsk` is no action `probe` may decide"), "{refused}");
    let nothing = modules::script(&js("return undefined"), modules::script::FUEL).unwrap();
    assert_eq!(nothing.next(&json!({})).unwrap(), json!(null));
}

#[test]
fn typescript_is_refused_with_a_sentence_until_it_is_read() {
    use behaviour::{Kind, Loads};
    let refused = modules::Loader::new().load(Kind::TypeScript, "var meta = {}").err().unwrap();
    assert!(refused.contains("not read here yet"), "{refused}");
    let loaded = modules::Loader::new().load(Kind::Script, REVIEW_JS).unwrap();
    assert_eq!(loaded.meta().name, "review");
}
