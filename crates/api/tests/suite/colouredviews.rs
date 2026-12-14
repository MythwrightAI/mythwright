//! What colours a view's rows and cells (`colours`, as Notion's
//! conditional colour): rules in order, each a condition as a filter has, a
//! colour of the theme's own set and, for a cell, its column, kept with the
//! view, the reader's own until saved for everybody as any change to a
//! shared view is, declarable by a blueprint, refused in a sentence where
//! it names what cannot be, and let go of with a column taken away.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A table of builds as a blueprint keeping one declares it, its failed builds coloured red.
const BUILDS: &str = r"
blueprint: builds
permissions: [projects]
steps:
  builds:
    do: collection.ensure
    with:
      name: builds
      fields:
        title: { type: text, required: true }
        seconds: { type: number }
        result: { type: choice, of: [passed, failed] }
      views:
        all:
          kind: table
          colours:
            - { field: result, is: any, value: [failed], colour: red }
            - { field: seconds, is: gt, value: 300, colour: amber, cell: seconds }
";

async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": BUILDS, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig
}

fn named<'a>(table: &'a Value, list: &str, name: &str) -> &'a Value {
    table[list].as_array().unwrap().iter().find(|one| one["name"] == name).unwrap_or(&Value::Null)
}

const VIEWS: &str = "/api/collections/shop/builds/views";

#[tokio::test]
async fn colour_rules_are_kept_with_their_view_in_order_drafted_until_saved_for_everybody() {
    let rig = shop().await;
    let table = rig.read(VIEWS).await;
    assert_eq!(
        named(&table, "views", "all")["colours"],
        json!([
            { "field": "result", "is": "any", "value": ["failed"], "colour": "red" },
            { "field": "seconds", "is": "gt", "value": 300, "colour": "amber", "cell": "seconds" },
        ]),
        "a blueprint's rules as it declared them, in order: {table}"
    );

    // One's own view keeps its rules at once, in the order they were said.
    let rules = json!([
        { "field": "seconds", "is": "gt", "value": 600, "colour": "red" },
        { "field": "result", "is": "any", "value": ["passed"], "colour": "green", "cell": "result" },
    ]);
    let (status, saved) = rig.post(VIEWS, json!({ "name": "slow", "kind": "table", "colours": rules })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(named(&saved, "views", "slow")["colours"], rules, "{saved}");

    // A change to a shared view's rules is the reader's own until they save it.
    let (status, shared) = rig.post(&format!("{VIEWS}/slow/share"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    let mine = json!([{ "field": "result", "is": "any", "value": ["failed"], "colour": "rose" }]);
    let drafted = rig
        .call(
            Method::PUT,
            &format!("{VIEWS}/slow/draft"),
            Some(&rig.token),
            Some(json!({ "name": "slow", "kind": "table", "colours": mine })),
        )
        .await;
    assert_eq!(drafted.0, StatusCode::OK, "{}", drafted.1);
    assert_eq!(named(&drafted.1, "drafts", "slow")["colours"], mine, "{}", drafted.1);
    assert_eq!(named(&drafted.1, "views", "slow")["colours"], rules, "the view as everybody sees it");
    let (status, kept) = rig.post(&format!("{VIEWS}/slow/draft/save"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(named(&kept, "views", "slow")["colours"], mine, "{kept}");

    // Laid out as a list it keeps them, and none said empty is none at all.
    let (_, listed) = rig.post(VIEWS, json!({ "name": "slow", "kind": "list", "colours": mine })).await;
    assert_eq!(named(&listed, "views", "slow")["colours"], mine, "{listed}");
    let (_, none) = rig.post(VIEWS, json!({ "name": "slow", "kind": "list", "colours": [] })).await;
    assert_eq!(named(&none, "views", "slow").get("colours"), None, "{none}");
}

#[tokio::test]
async fn a_colour_rule_that_cannot_be_is_refused_in_a_sentence() {
    let rig = shop().await;
    let rule = |more: Value| {
        let mut one = json!({ "field": "result", "is": "any", "value": ["failed"], "colour": "red" });
        one.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        one
    };
    let wrong = [
        (json!([rule(json!({ "field": "nowhere" }))]), "colours by `nowhere`, which is no column"),
        (json!([rule(json!({ "is": "gt", "value": 3 }))]), "has a colour rule that cannot be"),
        (
            json!([rule(json!({ "field": "seconds", "is": "gt", "value": "slow" }))]),
            "has a colour rule that cannot be",
        ),
        (json!([rule(json!({ "colour": "orange" }))]), "no colour of the theme's own"),
        (json!([rule(json!({ "colour": "accent" }))]), "no colour of the theme's own"),
        (json!([rule(json!({ "cell": "nowhere" }))]), "colours the cell of `nowhere`"),
        (json!([rule(json!({ "wobble": true }))]), "which is a list of rules"),
        (json!([{ "field": "result", "is": "any" }]), "which is a list of rules"),
        (json!("red"), "which is a list of rules"),
        (Value::Array(vec![rule(json!({})); 21]), "at most 20"),
    ];
    for (colours, says) in wrong {
        let (status, refused) =
            rig.post(VIEWS, json!({ "name": "odd", "kind": "table", "colours": colours })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{colours}: {refused}");
        assert!(refused.to_string().contains(says), "{colours} is refused saying {says}: {refused}");
    }
    // What every row has is a column too: when it was made.
    let made = json!([{ "field": "created", "is": "since", "value": "day", "colour": "blue" }]);
    let (status, kept) = rig.post(VIEWS, json!({ "name": "new", "kind": "table", "colours": made })).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
}

#[tokio::test]
async fn a_column_taken_away_takes_its_colour_rules_and_an_option_renamed_or_taken_away_is_followed() {
    let rig = shop().await;
    let fields = "/api/collections/shop/builds/fields";
    rig.send(fields, json!({ "label": "Host", "kind": "text" })).await;
    let rules = json!([
        { "field": "host", "is": "contains", "value": "ci", "colour": "blue" },
        { "field": "seconds", "is": "gt", "value": 300, "colour": "amber", "cell": "host" },
        { "field": "result", "is": "any", "value": ["failed"], "colour": "red" },
    ]);
    let (status, saved) =
        rig.post(VIEWS, json!({ "name": "hosts", "kind": "table", "colours": rules })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, gone) = rig.call(Method::DELETE, &format!("{fields}/host"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let table = rig.read(VIEWS).await;
    assert_eq!(
        named(&table, "views", "hosts")["colours"],
        json!([{ "field": "result", "is": "any", "value": ["failed"], "colour": "red" }]),
        "{table}"
    );

    // An option called something else is what the rules that go by it say, and one taken away is not.
    rig.send(fields, json!({ "label": "Stage", "kind": "choice", "of": ["early", "late", "never"] })).await;
    let staged = json!([{ "field": "stage", "is": "any", "value": ["late", "never"], "colour": "purple" }]);
    let (status, saved) =
        rig.post(VIEWS, json!({ "name": "staged", "kind": "table", "colours": staged })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let stage = format!("{fields}/stage");
    let rename = json!({ "rename": { "from": "late", "to": "slow" } });
    let (status, renamed) = rig.call(Method::PATCH, &stage, Some(&rig.token), Some(rename)).await;
    assert_eq!(status, StatusCode::OK, "{renamed}");
    let fewer = json!({ "of": ["early", "slow"] });
    let (status, fewer) = rig.call(Method::PATCH, &stage, Some(&rig.token), Some(fewer)).await;
    assert_eq!(status, StatusCode::OK, "{fewer}");
    let table = rig.read(VIEWS).await;
    assert_eq!(named(&table, "views", "staged")["colours"][0]["value"], json!(["slow"]), "{table}");
}
