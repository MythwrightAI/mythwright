//! Who beside the factory's owner is told where the factory's conductor fails: its setting `told_also`.

use conducting::answer::told_also;
use serde_json::json;

#[test]
fn the_factorys_conductor_tells_beside_its_owner_each_person_or_agent_its_setting_names_once() {
    let params =
        |also: serde_json::Value| json!({ "project": "", "told_also": also }).as_object().unwrap().clone();
    assert!(told_also(&params(json!([]))).is_empty(), "nobody else, where it names nobody");
    assert!(
        told_also(&json!({}).as_object().unwrap().clone()).is_empty(),
        "nobody else, where it says nothing"
    );
    let named = params(json!(["agent:keeper", " user:u-2 ", "user:u-2", "#ops", "keeper", 7]));
    assert_eq!(told_also(&named), vec!["agent:keeper".to_string(), "user:u-2".to_string()]);
}
