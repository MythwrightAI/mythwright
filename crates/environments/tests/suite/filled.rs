//! `{{name}}` filled from an environment as something is sent: each name
//! a variable's value or a secret's, a secret shown as its name, what is
//! not named refused, and a secret's value hidden in what came back.

use environments::filled::{Filling, as_if_filled, fill, hidden, names, plain, unfilled};
use serde_json::json;

fn of(name: &str) -> Option<Filling> {
    match name {
        "card" => Some(Filling::Plain("shop-1".to_string())),
        "count" => Some(Filling::Plain("3".to_string())),
        "token" => Some(Filling::Secret("s3cret value".to_string())),
        _ => None,
    }
}

fn as_it_is(value: &str) -> String {
    value.to_string()
}

#[test]
fn each_name_is_found_once_in_the_order_it_first_comes_and_what_is_no_name_is_left() {
    let text = "/api/{{ card }}/{{count}}?{{card}}&{{}}&{{a b}}&{x}&{{token}}";
    assert_eq!(names(text), ["card", "count", "token"]);
    assert!(names("nothing to fill, {not one}, {{ }}").is_empty());
    assert_eq!(names("{{{{card}}}}"), ["card"], "braces around a name are its own");
}

#[test]
fn a_variable_is_filled_where_it_is_and_shown_so_and_a_secret_is_sent_and_shown_as_its_name() {
    let filled =
        fill(r#"{"card": "{{card}}", "n": {{count}}, "with": "{{ token }}"}"#, &of, &as_it_is).unwrap();
    assert_eq!(filled.sent, r#"{"card": "shop-1", "n": 3, "with": "s3cret value"}"#);
    assert_eq!(filled.shown, r#"{"card": "shop-1", "n": 3, "with": "{{token}}"}"#);
    // Each value written as the place it goes writes one: in a path, encoded.
    let encoded = fill("/api/x/{{token}}", &of, &|value| value.replace(' ', "%20")).unwrap();
    assert_eq!(
        (encoded.sent.as_str(), encoded.shown.as_str()),
        ("/api/x/s3cret%20value", "/api/x/{{token}}")
    );
}

#[test]
fn what_no_variable_or_secret_is_called_is_refused_by_name_and_nothing_is_filled() {
    let missing = fill("{{card}} {{nowhere}} {{else}} {{nowhere}}", &of, &as_it_is).unwrap_err();
    assert_eq!(missing, ["nowhere", "else"]);
    let said = unfilled(&missing, Some("dev"));
    assert!(said.contains("`{{nowhere}}`, `{{else}}`") && said.contains("environment `dev`"), "{said}");
    assert!(unfilled(&missing, None).contains("choose one to send it under"));
}

#[test]
fn a_body_is_read_as_json_with_each_name_taken_as_nothing_but_a_number() {
    let body = r#"{"n": {{count}}, "card": "{{card}}"}"#;
    assert_eq!(as_if_filled(body), r#"{"n": 0, "card": "0"}"#);
    assert!(serde_json::from_str::<serde_json::Value>(&as_if_filled(body)).is_ok());
}

#[test]
fn a_secrets_value_in_what_came_back_is_written_as_its_name_the_longest_first() {
    let secrets = vec![
        ("short".to_string(), "abc".to_string()),
        ("long".to_string(), "abcdef".to_string()),
        ("empty".to_string(), String::new()),
    ];
    assert_eq!(hidden("it said abcdef and abc and ab", &secrets), "it said {{long}} and {{short}} and ab");
    assert_eq!(hidden("nothing of them", &secrets), "nothing of them");
}

#[test]
fn a_variables_value_is_written_as_text_whatever_it_is() {
    assert_eq!(plain(&json!("https://x")), "https://x");
    assert_eq!(plain(&json!(3)), "3");
    assert_eq!(plain(&json!(true)), "true");
}
