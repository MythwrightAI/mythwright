//! A percentage flag started as a comparison (`comparisons::flagged`):
//! the two ways it is given and what is refused, a case for each.

use comparisons::flagged::{Compared, compared};
use serde_json::{Value, json};

#[test]
fn a_percentage_flag_is_started_as_two_ways_given_its_part_and_the_rest_and_nothing_else_is() {
    let asked = |percentage: Value, param: &'static str| Compared {
        flag: "New checkout",
        environment: "prod",
        percentage: Box::leak(Box::new(percentage)),
        project: "shop",
        behaviour: "std/work",
        per: "item",
        param,
        counts: Vec::new(),
    };
    let compare = compared(asked(json!(25), "flag")).unwrap();
    assert_eq!(compare.name, "flag-new-checkout-prod");
    assert_eq!(
        (compare.of.as_str(), compare.per.as_deref(), compare.project.as_deref()),
        ("std/work", Some("item"), Some("shop"))
    );
    let ways: Vec<(String, u32, Value)> =
        compare.ways.iter().map(|way| (way.name.clone(), way.share, json!(way.with))).collect();
    assert_eq!(
        ways,
        [("on".to_string(), 25, json!({ "flag": "on" })), ("off".to_string(), 75, json!({ "flag": "off" }))]
    );
    for (percentage, param, why) in [
        (json!("on"), "flag", "no percentage"),
        (json!(0), "flag", "nothing to put beside it"),
        (json!(100), "flag", "nothing to put beside it"),
        (json!(30), "", "`param`"),
    ] {
        let refused = compared(asked(percentage, param)).map(|_| ()).unwrap_err();
        assert!(refused.contains(why), "{refused}");
    }
}
