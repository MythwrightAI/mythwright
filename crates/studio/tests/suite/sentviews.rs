//! The names a view may say where a page or a command sends it
//! (`typed::sent`): one it does not have is refused, saying which, where
//! and what the names are; whatever a view is handed out with is taken when
//! it is sent back; and a view that is kept, or that a behaviour declares,
//! is read with whatever is in it.

use std::collections::BTreeSet;

use kernel::columns::Columns;
use serde_json::{Value, json};
use studio::View;
use studio::views::{Clause, Condition, Group, Lane, Sorted, Visibility};
use typed::charted::Chart;
use typed::coloured::Colouring;
use typed::forms::{Form, Limit, Question};
use typed::sent;

/// The sentence `body` is refused with, sent as the view `rows`.
fn refused(body: Value) -> String {
    View::sent(&body, "rows").expect_err(&format!("refused: {body}")).message
}

/// Fails unless `said` holds each of `parts`.
fn says(said: &str, parts: &[&str]) {
    for part in parts {
        assert!(said.contains(part), "expected `{part}` in: {said}");
    }
}

fn condition(field: &str) -> Clause {
    Clause::One(Condition { field: field.into(), is: "any".into(), value: Some(json!(["ui"])) })
}

/// A view that says everything a view can. Every field of every part is written out, none left to a default: a field
/// added is said here with something in it, and `typed::sent` is to know its name.
fn full() -> View {
    let only = || Some([("labels".to_string(), vec!["ui".to_string()])].into());
    View {
        name: "rows".into(),
        kind: "board".into(),
        by: Some("status".into()),
        group: Some("part_of".into()),
        done: Some("status".into()),
        only: only(),
        filter: Some(vec![
            condition("labels"),
            Clause::Group(Group::Any(vec![
                condition("labels"),
                Clause::Group(Group::All(vec![condition("kind")])),
            ])),
        ]),
        sorts: Some(vec![Sorted { field: "due".into(), down: true }]),
        saved: true,
        hides: Some(vec!["notes".into()]),
        shown: Columns {
            order: Some(vec!["title".into(), "due".into()]),
            freezes: Some("title".into()),
            figures: Some([("points".to_string(), "sum".to_string())].into()),
            widths: Some([("title".to_string(), 320)].into()),
            unheaded: Some(vec!["actions".into()]),
        },
        lanes: Some(
            [(
                "ready".to_string(),
                Lane { only: only(), text: Some("quay".into()), sort: Some("newest".into()) },
            )]
            .into(),
        ),
        sort: Some("priority".into()),
        stamps: Some(vec!["created".into()]),
        pages: Some(25),
        chart: Some(Chart {
            kind: Some("bars".into()),
            x: Some("due".into()),
            time: Some("began".into()),
            y: Some(vec!["points".into()]),
            colour: Some("status".into()),
            count: true,
            log: true,
            y_from: Some(json!(1)),
            y_to: Some(json!(9)),
            x_from: Some(json!("2026-11-22")),
            x_to: Some(json!("2026-11-23")),
            order: Some("value".into()),
        }),
        colours: Some(vec![Colouring {
            field: "status".into(),
            is: "any".into(),
            value: Some(json!(["done"])),
            colour: "green".into(),
            cell: Some("status".into()),
        }]),
        visibility: Visibility::Private,
        owner: Some("user:mira".into()),
        form: Some(Form {
            title: "Talk to us".into(),
            lead: "We write back.".into(),
            questions: vec![Question {
                field: "name".into(),
                ask: "Your name".into(),
                help: "As you say it".into(),
                required: true,
            }],
            thanks: "Thank you.".into(),
            limit: Some(Limit { count: 3, per: "day".into(), each: true }),
            id: Some("form_1".into()),
            senders: vec!["members".into()],
            granted_by: Some("user:mira".into()),
        }),
    }
}

/// The names of a map, and `more`.
fn keys(of: &Value, more: &[&str]) -> BTreeSet<String> {
    let map = of.as_object().unwrap_or_else(|| panic!("a map: {of}"));
    map.keys().cloned().chain(more.iter().map(|name| name.to_string())).collect()
}

fn set(says: &[&str], back: &[&str]) -> BTreeSet<String> {
    says.iter().chain(back).map(|name| name.to_string()).collect()
}

#[test]
fn a_name_a_view_does_not_have_is_refused_with_the_names_there_are() {
    let said = refused(json!({ "kind": "table", "filters": [{ "field": "due", "is": "filled" }] }));
    says(&said, &["the view `rows` says `filters`", "no part of a view", "`filter`", "`sorts`", "`lanes`"]);
    // What it is handed out with and nobody may say is not offered.
    for daemons in sent::VIEW_BACK {
        assert!(!said.contains(&format!("`{daemons}`")), "{said}");
    }
    // Whatever it holds, and where the view is sent with no name.
    says(&refused(json!({ "sort_by": null })), &["`sort_by`"]);
    let unnamed = View::sent(&json!({ "nmae": "Mine" }), "").expect_err("refused").message;
    says(&unnamed, &["the view says `nmae`", "`name`"]);
}

#[test]
fn a_name_a_thing_inside_a_view_does_not_have_is_refused_saying_where() {
    let said = refused(json!({ "sorts": [{ "field": "points" }, { "field": "due", "direction": "desc" }] }));
    says(&said, &["`direction` in sort 2 of its `sorts`", "`field` and `down`"]);

    let one = json!({ "field": "due", "is": "before", "value": "today", "zone": "UTC" });
    says(
        &refused(json!({ "filter": [one] })),
        &["`zone` in part 1 of its `filter`", "`field`, `is` and `value`"],
    );
    // In a group inside a group, and a group that says a word too many itself.
    let deep = json!([
        { "field": "points", "is": "filled" },
        { "any": [{ "all": [{ "field": "points", "is": "filled" }, one] }] },
    ]);
    says(
        &refused(json!({ "filter": deep })),
        &["`zone` in part 2 of `all` in part 1 of `any` in part 2 of its `filter`"],
    );
    says(
        &refused(json!({ "filter": [{ "any": [], "not": true }] })),
        &["`not` in part 1 of its `filter`", "a group of conditions says `any` and `all`: one of the two"],
    );
    // One that is neither is told how a group is written.
    says(&refused(json!({ "filter": [{ "or": [] }] })), &["`or`", "{ any: [...] }", "{ all: [...] }"]);
    says(
        &refused(json!({ "filter": [{ "field": "due", "is": "filled", "any": [] }] })),
        &["`any` in part 1"],
    );

    let said = refused(json!({ "lanes": { "ready": { "sort": "newest" }, "doing": { "filter": [] } } }));
    says(&said, &["`filter` in its column `doing`", "`only`, `text` and `sort`"]);

    says(&refused(json!({ "form": { "titel": "Talk" } })), &["`titel` in its `form`", "`title`"]);
    let asked =
        json!({ "form": { "questions": [{ "field": "name" }, { "field": "email", "needed": true }] } });
    says(&refused(asked), &["`needed` in question 2 of its `form`", "`required`"]);
    let limited =
        json!({ "form": { "questions": [], "limit": { "count": 1, "per": "day", "every": true } } });
    says(&refused(limited), &["`every` in the `limit` of its `form`", "`count`, `per` and `each`"]);
}

#[test]
fn a_view_that_says_everything_is_taken_when_it_is_sent_back_and_is_the_same_view() {
    let view = full();
    assert!(!format!("{view:?}").contains("None"), "every field of a full view says something: {view:?}");
    let read = View::sent(&json!(view), "rows").expect("taken as it was handed out");
    // Whose it is, who sees it and a form's three are the daemon's, and count for nothing where they are sent.
    let form = view.form.clone().map(|form| Form { id: None, senders: Vec::new(), granted_by: None, ..form });
    assert_eq!(read, View { visibility: Visibility::Shared, owner: None, form, ..view });
}

#[test]
fn the_names_a_sent_view_may_say_are_the_fields_it_has_and_no_other() {
    let view = json!(full());
    // `was` is the name it had until now: said as it is renamed, and no field of it.
    assert_eq!(set(&sent::names(), sent::VIEW_BACK), keys(&view, &["was"]), "a view");
    let form = &view["form"];
    for (of, said) in [
        (sent::SORT, &view["sorts"][0]),
        (sent::CONDITION, &view["filter"][0]),
        (sent::LANE, &view["lanes"]["ready"]),
        (sent::FORM, form),
        (sent::QUESTION, &form["questions"][0]),
        (sent::LIMIT, &form["limit"]),
    ] {
        assert_eq!(set(of.says, of.back), keys(said, &[]), "{said}");
    }
    let group = &view["filter"][1];
    assert_eq!(set(sent::GROUP.says, &[]), &keys(group, &[]) | &keys(&group["any"][1], &[]), "{group}");
}

#[test]
fn a_known_name_that_says_nothing_is_taken_as_nothing_said() {
    let mut body = json!({ "kind": "form", "form": { "questions": [{ "field": "name" }], "limit": null } });
    for name in sent::names().into_iter().filter(|name| !["kind", "form"].contains(name)) {
        body[name] = Value::Null;
    }
    let read = View::sent(&body, "rows").expect("taken");
    assert_eq!((read.filter, read.sorts, read.only, read.by), (None, None, None, None));
    assert_eq!(read.form.and_then(|form| form.limit), None);
}

#[test]
fn a_view_that_is_kept_or_declared_is_read_with_whatever_is_in_it() {
    // A table's views are read together, and a draft is read as one: a name nobody knows loses neither.
    let mut kept = json!(full());
    kept["shade"] = json!("dusk");
    kept["sorts"][0]["direction"] = json!("desc");
    kept["filter"][0]["zone"] = json!("UTC");
    kept["lanes"]["ready"]["filter"] = json!([]);
    kept["form"]["questions"][0]["needed"] = json!(true);
    let views: Vec<View> = serde_json::from_str(&json!([kept]).to_string()).expect("kept views are read");
    assert_eq!(views, [full()]);
    // A behaviour that has run for months goes on.
    let fields = json!({ "title": { "type": "text", "required": true } });
    let views = json!({ "all": { "kind": "table", "filters": [], "sorts": [{ "field": "title", "direction": "desc" }] } });
    let spec = typed::declared::Spec::read(&fields, &views, None).expect("declared as before");
    assert_eq!(spec.views[0].sorts, Some(vec![Sorted { field: "title".into(), down: false }]));
}

#[test]
fn the_api_s_page_names_everything_a_sent_view_says() {
    let page = format!("{}/../../docs/api/routes.md", env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(&page).unwrap_or_else(|err| panic!("{page}: {err}"));
    let part = page.split("### What a view says").nth(1).expect("the page says what a view says");
    let part = part.split("\n#").next().unwrap_or_default();
    let inside =
        [sent::SORT, sent::CONDITION, sent::GROUP, sent::LANE, sent::FORM, sent::QUESTION, sent::LIMIT];
    let inside = inside.iter().flat_map(|of| of.says.iter().chain(of.back));
    for name in sent::names().iter().chain(sent::VIEW_BACK).chain(inside) {
        assert!(part.contains(&format!("`{name}`")), "`{name}` is not on the page docs/api/routes.md");
    }
}
