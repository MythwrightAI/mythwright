//! A number a table says is at least and at most so many (`least`,
//! `most`), with what to do for more (`beyond`): refused where it is
//! written past either, in a sentence that says what it may be.

use kernel::ErrorKind;
use serde_json::{Map, Value, json};
use studio::collections::Spec;

use crate::{Rig, ada};

fn data(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

fn declared(fields: Value) -> Result<Spec, String> {
    Spec::read(&fields, &json!(null), None).map_err(|err| err.to_string())
}

#[tokio::test]
async fn a_number_past_what_its_table_says_it_may_be_is_refused_saying_what_it_may_be_and_what_to_do() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let fields = json!({
        "title": { "type": "text", "required": true },
        "seats": { "type": "number", "least": 1, "most": 12, "beyond": "for more, book a second table" },
        "tip": { "type": "number", "most": 30 },
    });
    rig.studio.collections.ensure("shop", "tables", declared(fields).unwrap(), None, &ada()).await.unwrap();
    let (records, ada) = (&rig.studio.records, ada());
    let refused = |made: kernel::Result<studio::Record>| {
        let err = made.unwrap_err();
        assert_eq!(err.kind, ErrorKind::Invalid, "{err}");
        err.to_string()
    };
    let made =
        records.add("shop", "tables", data(json!({ "title": "By the window", "seats": 13 })), &ada, None);
    assert_eq!(
        refused(made.await),
        "`seats` is from 1 to 12, and 13 was given: for more, book a second table"
    );
    let made =
        records.add("shop", "tables", data(json!({ "title": "By the window", "seats": 0 })), &ada, None);
    assert_eq!(refused(made.await), "`seats` is from 1 to 12, and 0 was given");
    let made = records.add("shop", "tables", data(json!({ "title": "Out", "tip": 30.5 })), &ada, None);
    assert_eq!(refused(made.await), "`tip` is at most 30, and 30.5 was given");
    // What it may be at either end is taken, and nothing said is no number.
    let window = json!({ "title": "By the window", "seats": 12, "tip": 30 });
    let window = records.add("shop", "tables", data(window), &ada, None).await.unwrap();
    let corner = records.add("shop", "tables", data(json!({ "title": "Corner", "seats": 1 })), &ada, None);
    corner.await.unwrap();
    // Changed past it, the record is as it was.
    let changed = records.update(&window.id, data(json!({ "seats": 40 })), &ada, None).await;
    assert!(refused(changed).starts_with("`seats` is from 1 to 12, and 40 was given"));
    let kept = records.get(&window.id, &ada).await.unwrap();
    assert_eq!(kept.data["seats"], 12, "{kept:?}");
}

#[test]
fn a_bound_is_said_of_a_number_as_whole_numbers_with_what_to_do_for_more_only_beside_a_most() {
    let cases = [
        (
            json!({ "type": "text", "most": 3 }),
            "the field `n` is a `text` and says `least`, `most` or `beyond`",
        ),
        (
            json!({ "type": "number", "most": "many" }),
            "the field `n` says `most: \"many\"`, and it is a whole number",
        ),
        (
            json!({ "type": "number", "least": 1.5 }),
            "the field `n` says `least: 1.5`, and it is a whole number",
        ),
        (
            json!({ "type": "number", "least": 5, "most": 4 }),
            "the field `n` says it is at least 5 and at most 4",
        ),
        (
            json!({ "type": "number", "beyond": "ask" }),
            "the field `n` says `beyond`, which is what to do for more",
        ),
        (json!({ "type": "number", "most": 3, "beyond": 4 }), "the field `n` says `beyond`"),
    ];
    for (field, said) in cases {
        let refused = declared(json!({ "n": field })).unwrap_err();
        assert!(refused.contains(said), "{field} said {refused}");
    }
    for field in [json!({ "type": "number", "least": 0 }), json!({ "type": "number", "least": 2, "most": 2 })]
    {
        assert!(declared(json!({ "n": field })).is_ok(), "{field}");
    }
}
