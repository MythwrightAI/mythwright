//! Telemetry set where it is kept (card 1206; `docs/design/telemetry-tables.md`): any table may fill from a signal,
//! each its own pipeline keeping what its contract picks (`[source] where`, T1), so Spans keeps every span while
//! Checkout errors keeps the failed checkout spans with columns Spans has not got.

use reqwest::StatusCode;
use serde_json::{Value, json};

use super::{round, rows, sent, shop, turned_on};
use crate::Rig;
use crate::filled::set;

/// A server's span, its ids made of `nth`, called `name`, at `route`, failed where it says so, with `attrs` beside.
pub(crate) fn span(nth: u8, name: &str, route: &str, failed: bool, attrs: &[(&str, &str)]) -> Value {
    let hex = |byte: u8, count: usize| format!("{byte:02x}").repeat(count);
    let mut attributes = vec![json!({ "key": "http.route", "value": { "stringValue": route } })];
    attributes
        .extend(attrs.iter().map(|(key, value)| json!({ "key": key, "value": { "stringValue": value } })));
    let mut span = json!({
        "traceId": hex(nth, 16), "spanId": hex(nth, 8), "name": name, "kind": 2,
        "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000",
        "attributes": attributes,
    });
    if failed {
        span["status"] = json!({ "code": 2, "message": "card declined" });
    }
    span
}

/// The spans of one service, as an exporter sends them.
pub(crate) fn traces(service: &str, spans: Vec<Value>) -> Value {
    let resource = json!({ "attributes": [{ "key": "service.name", "value": { "stringValue": service } }] });
    json!({ "resourceSpans": [{ "resource": resource, "scopeSpans": [{ "scope": { "name": "web" }, "spans": spans }] }] })
}

/// The design's example (§3): the storefront's failed checkout spans.
pub(crate) const CHECKOUT: &str = r#"
name = "Checkout errors"
fills = "checkout-errors"

[source]
kind = "event"
topic = "otel.spans.shop"
items = "items"
where = [
  { field = "service", in = ["storefront"] },
  { field = "status", is = "error" },
  { field = "route", starts = "/checkout" },
]

[sync]
when = "each"
key = "id"
history = false

[keep]
days = 30

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "id"
to = "id"
kind = "text"

[[fields]]
from = "error"
to = "error"
kind = "text"
"#;

#[tokio::test]
async fn a_table_keeps_only_the_items_its_where_picks_and_an_event_with_none_writes_nothing() {
    let (rig, token) = shop(Rig::new().await).await;
    let (status, made) = set(&rig, CHECKOUT).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let run = round(
        &rig,
        &token,
        "traces",
        &traces(
            "storefront",
            vec![
                span(1, "POST /checkout", "/checkout", true, &[]),
                span(2, "POST /checkout", "/checkout", false, &[]),
                span(3, "GET /cart", "/cart", true, &[]),
            ],
        ),
    )
    .await;
    let outputs = &run["outputs"];
    assert_eq!(
        (&outputs["added"], &outputs["filtered"], &outputs["items"]),
        (&json!(1), &json!(2), &json!(3)),
        "{outputs}"
    );
    let kept = rows(&rig, "checkout-errors").await;
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!((&kept[0]["name"], &kept[0]["error"]), (&json!("POST /checkout"), &json!("card declined")));

    // Another service's failed checkout, and one that did not fail: none passes, and nothing is written.
    let before = rig.count_of("project.fill.items").await;
    let run = round(
        &rig,
        &token,
        "traces",
        &traces("payments", vec![span(4, "POST /checkout", "/checkout", true, &[])]),
    )
    .await;
    assert_eq!((&run["outputs"]["added"], &run["outputs"]["filtered"]), (&json!(0), &json!(1)), "{run}");
    assert_eq!(rig.count_of("project.fill.items").await, before, "an event with none passing writes nothing");
    assert_eq!(rows(&rig, "checkout-errors").await.len(), 1);
}

#[tokio::test]
async fn spans_keeps_every_span_beside_a_table_that_keeps_a_few_of_them() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    let (status, made) = set(&rig, CHECKOUT).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mark = rig.mark();
    let body = traces(
        "storefront",
        vec![span(1, "POST /checkout", "/checkout", true, &[]), span(2, "GET /cart", "/cart", false, &[])],
    );
    assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
    // Each table its own round of the one event, each writing what it keeps.
    for table in ["spans", "checkout-errors"] {
        rig.event("project.fill.items", |event| event.seq > mark && event.data["table"] == table).await;
    }
    assert_eq!(rows(&rig, "spans").await.len(), 2);
    assert_eq!(rows(&rig, "checkout-errors").await.len(), 1);
}
