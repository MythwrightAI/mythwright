//! A view laid out as a chart (`kind: chart`, as Notion's chart views):
//! what it draws (`chart`: its kind, its x axis and the time of day read
//! beside a date there, what goes up its y axis, what colours its points)
//! is kept with the view, the reader's own until saved for everybody as any
//! change to a shared view is, refused in a sentence where it names what
//! cannot be drawn so, and let go of what names a column taken away.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A table of builds as a blueprint keeping one declares it, with a chart of its own among its views.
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
        date: { type: date }
        began: { type: text }
        seconds: { type: number }
        kind: { type: choice, of: [build, check, install] }
      views:
        all: { kind: table }
        timed: { kind: chart, chart: { kind: scatter, x: date, time: began, y: [seconds], colour: kind } }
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
async fn what_a_chart_draws_is_kept_with_its_view_drafted_until_saved_for_everybody() {
    let rig = shop().await;
    let table = rig.read(VIEWS).await;
    let declared = named(&table, "views", "timed");
    assert_eq!(declared["kind"], "chart", "{table}");
    assert_eq!(
        declared["chart"],
        json!({ "kind": "scatter", "x": "date", "time": "began", "y": ["seconds"], "colour": "kind" }),
        "a blueprint's chart as it declared it: {table}"
    );

    let chart = json!({ "kind": "lines", "x": "date", "time": "began", "y": ["seconds"], "colour": "kind", "log": true });
    let (status, saved) =
        rig.post(VIEWS, json!({ "name": "over time", "kind": "chart", "chart": chart })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(named(&saved, "views", "over time")["chart"], chart, "{saved}");
    let (status, shared) = rig.post(&format!("{VIEWS}/over%20time/share"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{shared}");

    // Coloured by nothing and counted by the day, it is the reader's own until they save it.
    let mine = json!({ "kind": "bars", "x": "date", "count": true });
    let drafted = rig
        .call(
            Method::PUT,
            &format!("{VIEWS}/over%20time/draft"),
            Some(&rig.token),
            Some(json!({ "name": "over time", "kind": "chart", "chart": mine })),
        )
        .await;
    assert_eq!(drafted.0, StatusCode::OK, "{}", drafted.1);
    assert_eq!(named(&drafted.1, "drafts", "over time")["chart"], mine, "{}", drafted.1);
    assert_eq!(named(&drafted.1, "views", "over time")["chart"], chart, "the view as everybody sees it");
    let (status, kept) = rig.post(&format!("{VIEWS}/over%20time/draft/save"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(named(&kept, "views", "over time")["chart"], mine, "{kept}");

    // Laid out as a table it keeps what it draws as a chart, as a table keeps what a board went by.
    let (_, tabled) = rig.post(VIEWS, json!({ "name": "over time", "kind": "table", "chart": mine })).await;
    assert_eq!(named(&tabled, "views", "over time")["chart"], mine, "{tabled}");
}

#[tokio::test]
async fn a_chart_that_names_what_cannot_be_drawn_so_is_refused_in_a_sentence() {
    let rig = shop().await;
    let wrong = [
        (json!({ "kind": "pie" }), "no kind of chart"),
        (json!({ "x": "nowhere" }), "no column a chart can be drawn along"),
        (json!({ "x": "seconds", "time": "began" }), "for an x axis that is a date"),
        (json!({ "x": "date", "time": "seconds" }), "names a text column that says the time"),
        (json!({ "x": "date", "y": ["kind"] }), "no column of numbers"),
        (json!({ "x": "date", "colour": "seconds" }), "no column that says one of a few things"),
        (json!({ "x": "date", "wobble": true }), "what it draws as a chart"),
        (json!("scatter"), "what it draws as a chart"),
        (json!({ "x": "date", "y_from": "high" }), "which is no number"),
        (json!({ "x": "date", "y_from": 150, "y_to": 75 }), "where it starts is under where it ends"),
        (json!({ "x": "date", "log": true, "y_from": 0 }), "on a log scale"),
        (json!({ "x": "kind", "count": true, "x_from": 1 }), "an x axis of words is held to none"),
        (json!({ "x": "date", "x_from": 5 }), "to what is no day"),
        (
            json!({ "x": "date", "x_from": "2026-11-25", "x_to": "2026-11-22T09:00" }),
            "where it starts is under",
        ),
        (
            json!({ "x": "seconds", "kind": "scatter", "x_to": "2026-11-22" }),
            "which is numbers, to what is no number",
        ),
        (json!({ "x": "kind", "count": true, "order": "random" }), "in the order `random`, which is none"),
    ];
    for (chart, says) in wrong {
        let (status, refused) =
            rig.post(VIEWS, json!({ "name": "odd", "kind": "chart", "chart": chart })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{chart}: {refused}");
        assert!(refused.to_string().contains(says), "{chart} is refused saying {says}: {refused}");
    }
    // Bars along words are drawn in an order of the chart's own (card 1060), kept with it.
    let (status, ordered) = rig
        .post(VIEWS, json!({ "name": "most", "kind": "chart", "chart": { "x": "kind", "count": true, "order": "value" } }))
        .await;
    assert_eq!(status, StatusCode::OK, "{ordered}");
    assert_eq!(named(&ordered, "views", "most")["chart"]["order"], "value", "{ordered}");
    // What every row has is a time too: when it was made.
    let (status, made) = rig
        .post(VIEWS, json!({ "name": "made", "kind": "chart", "chart": { "x": "created", "count": true } }))
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
}

#[tokio::test]
async fn the_range_an_axis_is_held_to_is_kept_with_the_view_so_that_it_opens_zoomed() {
    let rig = shop().await;
    let chart = json!({
        "kind": "scatter", "x": "date", "time": "began", "y": ["seconds"], "log": true,
        "y_from": 75, "y_to": 150, "x_from": "2026-11-22", "x_to": "2026-11-25T18:00"
    });
    let (status, saved) = rig.post(VIEWS, json!({ "name": "held", "kind": "chart", "chart": chart })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(named(&saved, "views", "held")["chart"], chart, "{saved}");
    // Held at one end alone, the other is where its rows take it; said as nothing, it is held no more.
    let one = json!({ "x": "date", "y": ["seconds"], "y_from": 75, "y_to": null });
    let (status, saved) = rig.post(VIEWS, json!({ "name": "held", "kind": "chart", "chart": one })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(
        named(&saved, "views", "held")["chart"],
        json!({ "x": "date", "y": ["seconds"], "y_from": 75 }),
        "{saved}"
    );
}

#[tokio::test]
async fn a_column_taken_away_is_taken_out_of_what_a_chart_draws_and_the_chart_stays() {
    let rig = shop().await;
    let fields = "/api/collections/shop/builds/fields";
    rig.send(fields, json!({ "label": "Host", "kind": "text" })).await;
    let host = "host";
    let chart = json!({ "kind": "scatter", "x": "date", "time": "began", "y": ["seconds"], "colour": host });
    let (status, saved) = rig.post(VIEWS, json!({ "name": "hosts", "kind": "chart", "chart": chart })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, gone) = rig.call(Method::DELETE, &format!("{fields}/{host}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let table = rig.read(VIEWS).await;
    assert_eq!(
        named(&table, "views", "hosts")["chart"],
        json!({ "kind": "scatter", "x": "date", "time": "began", "y": ["seconds"] }),
        "{table}"
    );
}
