//! What a stop by name is told to leave be (`runs::unless`), case by
//! case: what it reads, and which instances it leaves.

use behaviour::Labels;
use runs::unless::Unless;
use serde_json::{Value, json};

fn said(params: Value, labels: &[(&str, &str)]) -> (kernel::Fields, Labels) {
    let labels = labels.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect();
    (params.as_object().cloned().unwrap_or_default(), labels)
}

/// What a stop is told, what the instance was started with and its
/// labels, and whether it is left be.
type Case = (Value, Value, &'static [(&'static str, &'static str)], bool);

#[test]
fn an_instance_is_left_be_only_where_what_it_says_of_itself_compares_as_told() {
    let cases: &[Case] = &[
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": 5 }), &[], true),
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": 7 }), &[], true),
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": 4 }), &[], false),
        // Begun before it said which, or saying nothing: stopped.
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": -1 }), &[], false),
        (json!({ "param": "heard", "at_least": 5 }), json!({}), &[], false),
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": null }), &[], false),
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": "six" }), &[], false),
        (json!({ "param": "heard", "at_least": 5 }), json!({ "heard": "6" }), &[], true),
        (json!({ "param": "heard", "below": 5 }), json!({ "heard": 4 }), &[], true),
        (json!({ "param": "heard", "below": 5 }), json!({ "heard": 5 }), &[], false),
        (json!({ "param": "word", "is": "kid" }), json!({ "word": "kid" }), &[], true),
        (json!({ "param": "word", "is": "kid" }), json!({ "word": "other" }), &[], false),
        (json!({ "param": "count", "is": 2 }), json!({ "count": 2.0 }), &[], true),
        // A label is words, and is compared as them or as the number they say.
        (json!({ "label": "variant", "is": "b" }), json!({}), &[("variant", "b")], true),
        (json!({ "label": "variant", "is": "b" }), json!({ "variant": "b" }), &[], false),
        (json!({ "label": "round", "at_least": 3 }), json!({}), &[("round", "3")], true),
        (json!({ "label": "round", "at_least": 3 }), json!({}), &[("round", "2")], false),
    ];
    for (unless, params, labels, left) in cases {
        let (params, labels) = said(params.clone(), labels);
        let read = Unless::read(unless).unwrap_or_else(|why| panic!("{unless}: {why}"));
        assert_eq!(read.holds(&params, &labels), *left, "{unless} of {params:?} {labels:?}");
    }
}

#[test]
fn what_says_no_one_thing_to_compare_is_refused_saying_what_it_takes() {
    let cases = [
        (json!("heard"), "is a mapping"),
        (json!({ "at_least": 5 }), "names one param"),
        (json!({ "param": "a", "label": "b", "is": 1 }), "names one param"),
        (json!({ "param": "" , "is": 1 }), "names one param"),
        (json!({ "param": "heard" }), "compares with one value"),
        (json!({ "param": "heard", "is": 1, "below": 2 }), "compares with one value"),
        (json!({ "param": "heard", "below": "many" }), "compares `below` with a number"),
        (json!({ "param": "heard", "is": 1, "when": "now" }), "`when` is neither"),
    ];
    for (unless, why) in cases {
        let refused = Unless::read(&unless).expect_err(&unless.to_string());
        assert!(refused.contains(why), "{unless}: {refused}");
    }
}
