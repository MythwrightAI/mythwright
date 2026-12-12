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

/// A logs table called `name`, keeping logs at `level` and above, or what the project keeps where it says none.
fn logs_table(name: &str, level: Option<&str>) -> String {
    let fills = name.to_lowercase().replace(' ', "-");
    let level = level.map_or(String::new(), |level| {
        format!("where = [{{ field = \"severity\", at_least = \"{level}\" }}]\n")
    });
    format!(
        "name = \"{name}\"\nfills = \"{fills}\"\n\n[source]\nkind = \"event\"\ntopic = \"otel.logs.shop\"\nitems = \
         \"items\"\n{level}\n[sync]\nwhen = \"each\"\nkey = \"id\"\nhistory = false\n\n[[fields]]\nfrom = \
         \"body\"\nto = \"body\"\nkind = \"text\"\n\n[[fields]]\nfrom = \"id\"\nto = \"id\"\nkind = \"text\"\n\n\
         [[fields]]\nfrom = \"severity\"\nto = \"severity\"\nkind = \"text\"\n"
    )
}

/// Records of each severity number, their bodies saying which.
fn logged(severities: &[(i64, &str)]) -> Value {
    let records: Vec<Value> = severities
        .iter()
        .enumerate()
        .map(|(nth, (severity, body))| {
            json!({ "timeUnixNano": format!("{}", 1_700_000_000_000_000_000u64 + nth as u64), "severityNumber": severity,
                    "body": { "stringValue": body } })
        })
        .collect();
    json!({ "resourceLogs": [{ "resource": { "attributes": [] }, "scopeLogs": [{ "scope": { "name": "app" }, "logRecords": records }] }] })
}

fn bodies(rows: &[Value]) -> Vec<String> {
    let mut said: Vec<String> =
        rows.iter().filter_map(|row| row["body"].as_str().map(str::to_string)).collect();
    said.sort();
    said
}

#[tokio::test]
async fn a_logs_table_at_info_lowers_the_floor_and_one_at_warn_keeps_no_info() {
    let (rig, token) = shop(Rig::new().await).await;
    for (name, level) in [("Warnings", Some("warn")), ("Everything", None)] {
        let (status, made) = set(&rig, &logs_table(name, level)).await;
        assert_eq!(status, StatusCode::OK, "{made}");
    }
    // Nothing asks lower than warn: info is left out as it comes, as before.
    let floor = |said: Value| said["floor"].clone();
    assert_eq!(floor(rig.read("/api/otlp/shop").await), json!("WARN"));
    let body = logged(&[(9, "info one"), (13, "warn one"), (17, "error one")]);
    let mark = rig.mark();
    assert_eq!(sent(&rig, &token, "logs", &body).await, StatusCode::OK);
    for table in ["warnings", "everything"] {
        rig.event("project.fill.items", |event| event.seq > mark && event.data["table"] == table).await;
    }
    assert_eq!(bodies(&rows(&rig, "warnings").await), ["error one", "warn one"]);
    assert_eq!(bodies(&rows(&rig, "everything").await), ["error one", "warn one"]);
    // A table at info lowers the floor; Warnings keeps no info, Everything (no level of its own) and Info do; and it is
    // said that Everything keeps info from now.
    let (status, made) = set(&rig, &logs_table("Info", Some("info"))).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(made["said"].to_string().contains("Everything"), "{made}");
    assert_eq!(floor(rig.read("/api/otlp/shop").await), json!("INFO"));
    let body = logged(&[(9, "info two"), (5, "debug two"), (13, "warn two")]);
    let mark = rig.mark();
    assert_eq!(sent(&rig, &token, "logs", &body).await, StatusCode::OK);
    for table in ["warnings", "everything", "info"] {
        rig.event("project.fill.items", |event| event.seq > mark && event.data["table"] == table).await;
    }
    assert_eq!(bodies(&rows(&rig, "warnings").await), ["error one", "warn one", "warn two"]);
    assert_eq!(bodies(&rows(&rig, "everything").await), ["error one", "info two", "warn one", "warn two"]);
    assert_eq!(bodies(&rows(&rig, "info").await), ["info two", "warn two"]);
    // The project's own level is a floor no table goes under, and may be let go of again.
    let (status, set_level) = rig
        .call(reqwest::Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "level": "warn" })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set_level}");
    assert_eq!(floor(rig.read("/api/otlp/shop").await), json!("WARN"));
    let (status, _) = rig
        .call(reqwest::Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "level": null })))
        .await;
    assert_eq!(status, StatusCode::OK);
    let said = rig.read("/api/otlp/shop").await;
    assert_eq!((&said["setting"]["level"], &floor(said.clone())), (&Value::Null, &json!("INFO")), "{said}");
}

#[tokio::test]
async fn a_column_kept_masked_or_hashed_holds_the_mask_or_the_keyed_hash_after_the_projects_own_masking() {
    let (rig, token) = shop(Rig::new().await).await;
    let contract = CHECKOUT.replace(
        "[[fields]]\nfrom = \"error\"",
        "[[fields]]\nfrom = \"attributes.customer.email\"\nto = \"customer\"\nkind = \"text\"\nchange = \"hash\"\n\n\
         [[fields]]\nfrom = \"attributes.customer.tier\"\nto = \"tier\"\nkind = \"text\"\nchange = \"mask\"\n\n\
         [[fields]]\nfrom = \"error\"",
    );
    let (status, made) = set(&rig, &contract).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let sent_as = |nth: u8, email: &'static str| {
        span(
            nth,
            "POST /checkout",
            "/checkout",
            true,
            &[("customer.email", email), ("customer.tier", "gold")],
        )
    };
    round(
        &rig,
        &token,
        "traces",
        &traces("storefront", vec![sent_as(1, "ada@example.com"), sent_as(2, "bo@example.com")]),
    )
    .await;
    let kept = rows(&rig, "checkout-errors").await;
    let said = serde_json::to_string(&kept).unwrap();
    assert!(!said.contains("example.com") && !said.contains("gold"), "{said}");
    assert!(kept.iter().all(|row| row["tier"] == "‹masked›"), "{kept:?}");
    let hash = |row: &Value| row["customer"].as_str().unwrap_or_default().to_string();
    assert!(hash(&kept[0]).starts_with("hash:"), "{kept:?}");
    // The project's masking came first: both emails were `‹email›` before the table hashed them.
    assert_eq!(hash(&kept[0]), hash(&kept[1]), "{kept:?}");
    // With the project's emails let through, each is a hash of its own, and still never the email.
    let redaction = json!({ "redaction": { "patterns": { "emails": false } } });
    let (status, answer) =
        rig.call(reqwest::Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(redaction)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    round(
        &rig,
        &token,
        "traces",
        &traces("storefront", vec![sent_as(3, "ada@example.com"), sent_as(4, "bo@example.com")]),
    )
    .await;
    let kept = rows(&rig, "checkout-errors").await;
    let said = serde_json::to_string(&kept).unwrap();
    assert!(!said.contains("example.com"), "{said}");
    assert_eq!(kept.len(), 4);
    assert_ne!(hash(&kept[2]), hash(&kept[3]), "{kept:?}");
    assert_ne!(hash(&kept[2]), hash(&kept[0]), "{kept:?}");
}

#[tokio::test]
async fn what_the_release_kept_of_a_projects_telemetry_is_read_as_it_was_and_its_tables_fill_as_before() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    // The project's setting as the release's client kept it: its rates and its level saved together, and nothing of
    // how many tables a signal may fill.
    let kept = json!({ "written_per_minute": 262_144, "received_per_minute": 8_388_608, "events_per_minute": 120, "level": "INFO",
                       "redaction": Value::Null, "capture": { "on": false, "days": 7, "bytes_per_day": 67_108_864 } });
    rig.node()
        .app
        .journal
        .records_of(Some("shop"))
        .write(move |writing| writing.keep(received::setting::KEPT_AS, "shop", &kept))
        .await
        .unwrap();
    let said = rig.read("/api/otlp/shop").await;
    assert_eq!(
        (
            &said["setting"]["level"],
            &said["floor"],
            &said["setting"]["events_per_minute"],
            &said["setting"]["tables_per_signal"]
        ),
        (&json!("INFO"), &json!("INFO"), &json!(120), &json!(5)),
        "{said}"
    );
    // The Logs that ships asks no level of its own, so it keeps what the project's own says, as before.
    let body = json!({ "resourceLogs": [{ "scopeLogs": [{ "logRecords": [
        { "timeUnixNano": "1", "severityNumber": 9, "body": { "stringValue": "info" } },
        { "timeUnixNano": "2", "severityNumber": 5, "body": { "stringValue": "debug" } },
    ] }] }] });
    round(&rig, &token, "logs", &body).await;
    assert_eq!(bodies(&rows(&rig, "logs").await), ["info"]);
    // Each contract the switch set reads as it did: no where, no masking, the same text written back.
    for name in ["Spans", "Metrics", "Logs"] {
        let shown = rig.read(&format!("/api/fills/shop/{name}")).await;
        assert!(shown["contract"]["source"].get("where").is_none(), "{shown}");
        let text = shaped::insights::for_project(
            shaped::telemetry::TELEMETRY
                .iter()
                .find(|one| one.2.contains(&format!("name = \"{name}\"")))
                .unwrap()
                .2,
            "shop",
        );
        assert_eq!(
            typed::contract::read(&text).unwrap(),
            serde_json::from_value(shown["contract"].clone()).unwrap()
        );
    }
}

/// A server's span of `ms` milliseconds, its ids made of `nth`.
pub(crate) fn timed(nth: u8, name: &str, ms: u64) -> Value {
    let mut one = span(nth, name, "/batch", false, &[]);
    one["endTimeUnixNano"] = json!(format!("{}", 1_700_000_000_000_000_000u64 + ms * 1_000_000));
    one
}

/// A spans table called `name`, its name and how long each took as columns, keeping what `conditions` pick.
pub(crate) fn spans_table(name: &str, conditions: &str) -> String {
    let fills = name.to_lowercase().replace(' ', "-");
    format!(
        "name = \"{name}\"\nfills = \"{fills}\"\n\n[source]\nkind = \"event\"\ntopic = \"otel.spans.shop\"\nitems = \
         \"items\"\nwhere = [{conditions}]\n\n[sync]\nwhen = \"each\"\nkey = \"id\"\nhistory = false\n\n[[fields]]\n\
         from = \"name\"\nto = \"name\"\nkind = \"text\"\n\n[[fields]]\nfrom = \"id\"\nto = \"id\"\nkind = \
         \"text\"\n\n[[fields]]\nfrom = \"ms\"\nto = \"ms\"\nkind = \"number\"\n"
    )
}

#[tokio::test]
async fn a_table_of_spans_at_least_so_long_receives_only_those_and_one_at_most_so_long_only_the_rest() {
    let (rig, token) = shop(Rig::new().await).await;
    for (name, conditions) in [
        ("Slow batches", r#"{ field = "ms", at_least = 20 }"#),
        ("Quick batches", r#"{ field = "ms", at_most = 20 }"#),
    ] {
        let (status, made) = set(&rig, &spans_table(name, conditions)).await;
        assert_eq!(status, StatusCode::OK, "{made}");
    }
    let mark = rig.mark();
    let body = traces(
        "worker",
        vec![
            timed(1, "batch 5", 5),
            timed(2, "batch 19", 19),
            timed(3, "batch 20", 20),
            timed(4, "batch 300", 300),
        ],
    );
    assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
    for table in ["slow-batches", "quick-batches"] {
        rig.event("project.fill.items", |event| event.seq > mark && event.data["table"] == table).await;
    }
    let names = |rows: Vec<Value>| {
        let mut said: Vec<String> =
            rows.iter().map(|row| row["name"].as_str().unwrap().to_string()).collect();
        said.sort();
        said
    };
    assert_eq!(names(rows(&rig, "slow-batches").await), ["batch 20", "batch 300"]);
    assert_eq!(names(rows(&rig, "quick-batches").await), ["batch 19", "batch 20", "batch 5"]);
    // Each row of Slow batches says how long it took, 20 ms or more.
    assert!(rows(&rig, "slow-batches").await.iter().all(|row| row["ms"].as_f64().unwrap() >= 20.0));

    // A number column held to a log level is refused, a sentence that says what it takes.
    let (status, said) =
        set(&rig, &spans_table("Loud batches", r#"{ field = "ms", at_least = "warn" }"#)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(
        said.to_string().contains("`ms` is a number column, so `at_least` is a number, as `at_least = 20`"),
        "{said}"
    );
}
