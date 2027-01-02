//! Labels: what is said about the work something starts, so that one lot
//! of measurements can be told from another.

use behaviour::labels::{self, Labels, MAX_VALUE, TAKEN};
use serde_json::{Value, json};

fn carried(pairs: &[(&str, &str)]) -> Labels {
    pairs.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect()
}

#[test]
fn a_name_a_measurement_uses_for_itself_is_refused_with_what_is_taken() {
    for taken in TAKEN {
        let message = labels::refused(taken).unwrap();
        assert!(message.contains(&format!("`{taken}` cannot be a label")), "{message}");
        assert!(message.contains("measurements already say that of themselves"), "{message}");
        assert!(message.contains(&format!("Taken are: {}", TAKEN.join(", "))), "{message}");
        assert!(message.contains("such as `variant` or `experiment`"), "{message}");
    }
    // What the product measures by today, each of which would be taken for a label.
    for name in
        ["action", "step", "blueprint", "project", "flow", "handler", "slot", "kind", "model", "route"]
    {
        assert!(TAKEN.contains(&name), "`{name}` is what a measurement says of itself");
    }
}

#[test]
fn a_labels_name_is_a_lowercase_word() {
    for name in ["variant", "model_2", "a"] {
        assert_eq!(labels::refused(name), None, "{name}");
    }
    for name in ["Variant", "the-variant", "2nd", "_hidden", "which.one"] {
        let message = labels::refused(name).unwrap();
        assert!(message.contains(&format!("`{name}` cannot be a label's name")), "{message}");
        assert!(message.contains("a lowercase word, of letters, digits and `_`"), "{message}");
    }
}

#[test]
fn a_value_that_is_not_text_or_a_number_is_refused() {
    for (value, what) in [
        (json!(["a", "b"]), "a list"),
        (json!({ "of": "a" }), "a mapping"),
        (json!(true), "true or false"),
        (Value::Null, "nothing"),
    ] {
        let message = labels::value("variant", &value).unwrap_err();
        assert!(
            message
                .contains(&format!("the label `variant` must be text or a number, and came out as {what}")),
            "{message}"
        );
    }
    for (fine, said) in [(json!("a"), "a"), (json!(2), "2"), (json!(1.5), "1.5")] {
        assert_eq!(labels::value("variant", &fine).unwrap(), said, "{fine}");
    }
    let long = json!("x".repeat(MAX_VALUE + 1));
    let message = labels::value("variant", &long).unwrap_err();
    assert!(message.contains("at most 100 characters"), "{message}");
}

#[test]
fn labels_given_from_outside_are_held_to_what_a_name_and_a_value_are_held_to() {
    let given = |labels: Value| labels::given(labels.as_object().unwrap());
    assert_eq!(
        given(json!({ "experiment": "cart", "round": 3, "none": "" })).unwrap(),
        carried(&[("experiment", "cart"), ("round", "3")])
    );
    assert!(given(json!({ "step": "a" })).unwrap_err().contains("`step` cannot be a label"));
    assert!(given(json!({ "Which": "a" })).unwrap_err().contains("cannot be a label's name"));
    assert!(given(json!({ "variant": ["a"] })).unwrap_err().contains("must be text or a number"));
}

#[test]
fn private_labels_stay_out_of_measurements() {
    let labels = behaviour::Labels::from([
        ("_shipped_only".into(), "loan".into()),
        ("_internal".into(), "secret".into()),
        ("group".into(), "public".into()),
    ]);
    assert_eq!(behaviour::labels::beside(&[], &labels), vec![("group", "public")]);
}
