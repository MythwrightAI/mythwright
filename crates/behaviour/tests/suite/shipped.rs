//! The program's own behaviours, found by name and version.

use std::sync::Arc;

use behaviour::{Among, Behaviour, Behaviours, Case, Failed, Meta, Shipped};
use serde_json::{Value, json};

struct Says(Meta, Value);

impl Behaviour for Says {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, _: &Value) -> Result<Value, Failed> {
        Ok(self.1.clone())
    }
}

fn one(name: &str, version: &str) -> Arc<dyn Behaviour> {
    let meta =
        Meta { name: name.into(), version: version.into(), ends: vec!["on".into()], ..Meta::default() };
    Arc::new(Says(meta, json!({ "end": "on" })))
}

#[test]
fn a_behaviour_is_found_at_the_version_named_or_the_latest_and_otherwise_said_not_to_be() {
    let mut shipped = Shipped::new();
    for version in ["2", "10", "9"] {
        shipped.add(one("std/look", version));
    }
    assert_eq!(shipped.find("std/look", Some("9")).unwrap().meta().version, "9");
    assert_eq!(shipped.find("std/look", None).unwrap().meta().version, "10");
    let missing = shipped.find("std/look", Some("3")).err().unwrap();
    assert_eq!(missing, "there is no version 3 of the blueprint `std/look`; there is 10, 2, 9");
    assert_eq!(shipped.find("std/other", None).err().unwrap(), "there is no blueprint called `std/other`");
    assert_eq!(shipped.all().count(), 3);
}

#[test]
fn a_behaviours_cases_are_its_answers_or_the_first_that_differs_is_said() {
    let mut meta = Meta { name: "std/look".into(), version: "1".into(), ..Meta::default() };
    meta.cases = vec![
        Case { name: "".into(), view: json!({}), answer: json!({ "end": "on" }) },
        Case { name: "a second".into(), view: json!({}), answer: json!({ "wait": true }) },
    ];
    let says = Says(meta.clone(), json!({ "end": "on" }));
    let said = meta.check_cases(&says).unwrap_err();
    assert_eq!(
        said,
        r#"`std/look` answers the case `a second` with {"end":"on"}, and the case says {"wait":true}"#
    );
    meta.cases.truncate(1);
    assert_eq!(meta.check_cases(&says), Ok(()));
}

#[test]
fn behaviours_found_among_several_are_the_first_that_has_the_name_and_otherwise_the_one_that_knows_it() {
    let (mut ours, mut kept) = (Shipped::new(), Shipped::new());
    ours.add(one("std/look", "12"));
    kept.add(one("council", "4a1c"));
    let among = Among(vec![Arc::new(ours), Arc::new(kept)]);
    assert_eq!(among.find("std/look", None).unwrap().meta().version, "12");
    assert_eq!(among.find("council", None).unwrap().meta().version, "4a1c");
    // The one that has the name says which versions it has, wherever it is.
    let missing = among.find("std/look", Some("11")).err().unwrap();
    assert_eq!(missing, "there is no version 11 of the blueprint `std/look`; there is 12");
    assert_eq!(among.find("nobody", None).err().unwrap(), "there is no blueprint called `nobody`");
}
