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

/// The project's Telemetry as its switch says it.
async fn telemetry(rig: &Rig) -> Value {
    rig.read("/api/projects/shop/telemetry").await
}

#[tokio::test]
async fn a_tables_contract_changed_as_its_pipeline_shows_it_holds_from_the_next_event() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    // Its gear reads the contract as its pipeline shows it, and sends it back whole with a filter and a keep of its own.
    let shown = rig.read("/api/fills/shop/Spans").await;
    let mut contract = shown["contract"].clone();
    assert_eq!(contract["source"]["topic"], "otel.spans.shop", "{shown}");
    contract["source"]["where"] = json!([{ "field": "status", "is": "error" }]);
    contract["keep"]["days"] = json!(30);
    let (status, made) = rig
        .call(
            reqwest::Method::PUT,
            "/api/fills/shop",
            Some(&rig.token),
            Some(json!({ "contract": contract })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let listed = telemetry(&rig).await;
    let spans =
        listed["tables"].as_array().unwrap().iter().find(|one| one["pipeline"] == "Spans").unwrap().clone();
    assert_eq!(
        (&spans["keeps"], &spans["days"], &spans["on"]),
        (&json!(["status is error"]), &json!(30), &json!(true)),
        "{listed}"
    );
    // Written as its TOML, as a contract set by hand would be.
    let text = rig.read("/api/fills/shop/Spans").await;
    assert_eq!(text["contract"]["source"]["where"], json!([{ "field": "status", "is": "error" }]), "{text}");
    let run = round(
        &rig,
        &token,
        "traces",
        &traces(
            "storefront",
            vec![span(1, "GET /", "/", false, &[]), span(2, "POST /pay", "/pay", true, &[])],
        ),
    )
    .await;
    assert_eq!((&run["outputs"]["added"], &run["outputs"]["filtered"]), (&json!(1), &json!(1)), "{run}");
    let names: Vec<Value> = rows(&rig, "spans").await.into_iter().map(|row| row["name"].clone()).collect();
    assert_eq!(names, [json!("POST /pay")]);
}

/// A contract like the example's, called `name`, filling `fills`.
fn another(name: &str, fills: &str) -> String {
    CHECKOUT
        .replace("name = \"Checkout errors\"", &format!("name = \"{name}\""))
        .replace("fills = \"checkout-errors\"", &format!("fills = \"{fills}\""))
}

#[tokio::test]
async fn a_project_fills_at_most_so_many_tables_from_a_signal_and_its_telemetry_may_say_more() {
    let (rig, _) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    // Spans and four more on spans: five, the most unless said.
    for nth in 1..=4 {
        let (status, made) = set(&rig, &another(&format!("Errors {nth}"), &format!("errors-{nth}"))).await;
        assert_eq!(status, StatusCode::OK, "{nth}: {made}");
    }
    let listed = telemetry(&rig).await;
    assert_eq!(listed["tables_per_signal"], 5, "{listed}");
    let tables = listed["tables"].as_array().unwrap();
    assert_eq!(tables.len(), 7, "the three, then the four: {listed}");
    assert_eq!(
        (&tables[3]["pipeline"], &tables[3]["table"], &tables[3]["shipped"]),
        (&json!("Errors 1"), &json!("errors-1"), &json!(false))
    );
    assert_eq!(
        tables[3]["keeps"],
        json!(["service in storefront", "status is error", "route starts /checkout"]),
        "{listed}"
    );
    let (status, refused) = set(&rig, &another("Errors 5", "errors-5")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(
        said.contains("5 tables fill from `shop`'s spans already") && said.contains("tables_per_signal"),
        "{refused}"
    );
    // One set again is no table more; one of another signal is counted apart.
    let (status, made) = set(&rig, &another("Errors 4", "errors-4").replace("days = 30", "days = 14")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let logs = another("Log errors", "log-errors")
        .replace("otel.spans.shop", "otel.logs.shop")
        .replace("{ field = \"route\", starts = \"/checkout\" },\n", "");
    let (status, made) = set(&rig, &logs).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // Raised by whoever may change the project's telemetry, the sixth is let in.
    let (status, answer) = rig
        .call(
            reqwest::Method::PUT,
            "/api/otlp/shop",
            Some(&rig.token),
            Some(json!({ "tables_per_signal": 6 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["setting"]["tables_per_signal"], 6);
    let (status, made) = set(&rig, &another("Errors 5", "errors-5")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let (status, refused) = rig
        .call(
            reqwest::Method::PUT,
            "/api/otlp/shop",
            Some(&rig.token),
            Some(json!({ "tables_per_signal": 0 })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn a_table_people_write_by_hand_is_not_filled_from_telemetry() {
    let (rig, _) = shop(Rig::new().await).await;
    // A table of the person's own, made from the side panel.
    let params = json!({ "name": "notes", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-notes", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    let (status, refused) = set(&rig, &another("Into notes", "notes")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap_or_default().contains("`notes` is written by hand"),
        "{refused}"
    );
}

#[tokio::test]
async fn an_attribute_is_a_column_by_its_key_and_what_the_redaction_masked_is_never_its_value() {
    let (rig, token) = shop(Rig::new().await).await;
    let contract = CHECKOUT.replace(
        "[[fields]]\nfrom = \"error\"",
        "[[fields]]\nfrom = \"attributes.customer.tier\"\nto = \"tier\"\nkind = \"text\"\n\n[[fields]]\nfrom = \
         \"attributes.http.method\"\nto = \"method\"\nkind = \"text\"\n\n[[fields]]\nfrom = \
         \"attributes.customer.email\"\nto = \"customer\"\nkind = \"text\"\n\n[[fields]]\nfrom = \"error\"",
    );
    let (status, made) = set(&rig, &contract).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let attrs = [("customer.tier", "gold"), ("http.method", "POST"), ("customer.email", "ada@example.com")];
    round(
        &rig,
        &token,
        "traces",
        &traces("storefront", vec![span(1, "POST /checkout", "/checkout", true, &attrs)]),
    )
    .await;
    let kept = rows(&rig, "checkout-errors").await;
    assert_eq!(
        (&kept[0]["tier"], &kept[0]["method"], &kept[0]["customer"]),
        (&json!("gold"), &json!("POST"), &json!("‹email›")),
        "{kept:?}"
    );
    assert!(!serde_json::to_string(&kept).unwrap().contains("ada@example.com"));
    // Which keys came is kept as the signal's last request is, for a table's Telemetry to offer: keys, never values.
    let last = rig.read("/api/otlp/shop").await;
    assert_eq!(
        last["redacted"]["spans"]["keys"],
        json!(["customer.email", "customer.tier", "http.method", "http.route"]),
        "{last}"
    );
    assert!(!last.to_string().contains("ada@example.com"));
}
