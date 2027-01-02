//! What is kept of a caller (`people::callers`), and whose what it sends
//! is: the project whoever describes it gave it to, whatever the service
//! writes, with every word the service wrote still there.

use people::callers::{Caller, Of, unplaced};
use serde_json::{Value, json};

/// A caller as a factory from before kept it, with every option said.
fn before() -> Value {
    json!({
        "topic": "shop.paid", "secret": "pay-signing", "header": "Pay-Signature", "prefix": "v1=",
        "encoding": "base64", "key": "hex", "signed": "{time}.{body}", "time_header": "Pay-Time",
        "time_prefix": "t=", "within": "1h", "not_before": 1700,
    })
}

fn read(kept: Value) -> Caller {
    serde_json::from_value(kept).unwrap()
}

#[test]
fn a_caller_kept_by_a_factory_from_before_is_read_and_is_kept_as_it_was_until_it_is_given_a_project() {
    let caller = read(before());
    assert_eq!(caller.of(None), Of::Unsaid);
    assert_eq!(caller.of(Some(7)), Of::Unsaid);
    // No word of a project is written where there is none, so that a program from before reads it still.
    assert_eq!(json!(caller), before());

    let given = caller.clone().given(Some(("shop".into(), 7)));
    let mut wanted = before();
    wanted["project"] = json!("shop");
    wanted["project_made"] = json!(7);
    assert_eq!(json!(given), wanted, "all the rest of it is as it was");
    assert_eq!(read(wanted), given);
    assert_eq!(given.given_to(), Some(("shop".into(), 7)));
    assert_eq!(json!(given.given(None)), before(), "taken away, nothing of it is left");
}

#[test]
fn what_a_caller_sends_is_its_projects_and_not_that_of_another_made_since_under_its_id() {
    let caller = read(before()).given(Some(("shop".into(), 7)));
    assert_eq!(caller.of(Some(7)), Of::Project("shop"));
    assert_eq!(caller.of(None), Of::Gone("shop"));
    assert_eq!(caller.of(Some(8)), Of::Gone("shop"));
}

#[test]
fn a_caller_is_unplaced_as_it_is_kept_whether_or_not_it_can_be_read() {
    let unread = |more: Value| {
        let mut kept = before();
        kept["of_a_later_program"] = json!(true);
        kept["project"] = more;
        assert!(serde_json::from_value::<Caller>(kept.clone()).is_err());
        kept
    };
    assert!(unplaced(&before()));
    assert!(unplaced(&unread(Value::Null)));
    assert!(unplaced(&unread(json!(""))));
    assert!(unplaced(&json!("no caller at all")));
    assert!(!unplaced(&unread(json!("shop"))));
}

#[test]
fn an_event_is_of_the_callers_project_and_what_the_service_wrote_is_still_there() {
    let shop = Of::Project("shop");
    for (sent, carries) in [
        (json!({ "order": 1 }), json!({ "order": 1, "project": "shop" })),
        // What it said rightly itself is as it was.
        (json!({ "project": "shop" }), json!({ "project": "shop" })),
        (json!({ "project": "yard" }), json!({ "project": "shop", "sent": { "project": "yard" } })),
        (json!({ "project": null }), json!({ "project": "shop", "sent": { "project": null } })),
        (
            json!({ "project": { "id": 9, "name": "yard" }, "place": "here", "workspace": "w1" }),
            json!({
                "project": "shop", "sent": { "project": { "id": 9, "name": "yard" } },
                "place": "here", "workspace": "w1",
            }),
        ),
        // A word of its own called as ours is, is kept beside what stood there, and is left alone otherwise.
        (
            json!({ "project": "yard", "sent": "today" }),
            json!({ "project": "shop", "sent": { "project": "yard", "sent": "today" } }),
        ),
        (json!({ "sent": "today" }), json!({ "project": "shop", "sent": "today" })),
    ] {
        assert_eq!(shop.placed(sent.clone()), carries, "{sent}");
        assert_eq!(Of::Unsaid.placed(sent.clone()), sent, "with no project it is as it came");
    }
}

#[test]
fn what_is_sent_for_a_project_that_is_not_there_names_none_whatever_the_service_wrote() {
    let place = json!({ "workspace": "w1" });
    for (sent, carries) in [
        (json!({}), json!({ "project": "@" })),
        (json!({ "project": "yard" }), json!({ "project": "@", "sent": { "project": "yard" } })),
        (
            json!({ "project": "@", "place": place, "order": 1 }),
            json!({ "project": "@", "sent": { "place": place }, "order": 1 }),
        ),
    ] {
        assert_eq!(Of::Gone("shop").placed(sent.clone()), carries, "{sent}");
    }
}
