//! A contract's `[source] where` (card 1206, T1; `docs/design/telemetry-tables.md` §2.3): which of an event's items
//! become rows, each condition a field and one word (`is`, `in`, `not`, `starts`, `at_least`, `at_most`), every one to
//! hold.
//! Read, written back, refused a sentence each, and each word's cases. Plain values, with no database.

use serde_json::{Value, json};
use typed::contract::{self, read, render};

const CHECKOUT: &str = r#"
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

[[fields]]
from = "id"
to = "id"
kind = "text"
"#;

fn with_where(conditions: &str) -> Result<contract::Contract, Vec<String>> {
    read(&CHECKOUT.replace(
        "where = [\n  { field = \"service\", in = [\"storefront\"] },\n  { field = \"status\", is = \"error\" },\n  { field = \"route\", starts = \"/checkout\" },\n]",
        &format!("where = [{conditions}]"),
    ))
}

fn item(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn a_where_is_read_written_back_in_one_order_and_read_the_same() {
    let contract = read(CHECKOUT).unwrap();
    let conditions = &contract.source.r#where;
    assert_eq!(conditions.len(), 3);
    assert_eq!(
        serde_json::to_value(&conditions[0]).unwrap(),
        json!({ "field": "service", "in": ["storefront"] })
    );
    assert_eq!(serde_json::to_value(&conditions[1]).unwrap(), json!({ "field": "status", "is": "error" }));
    let written = render(&contract);
    assert!(
        written.contains(
            "items = \"items\"\nwhere = [\n  { field = \"service\", in = [\"storefront\"] },\n  { field = \"status\", is = \
             \"error\" },\n  { field = \"route\", starts = \"/checkout\" },\n]\n"
        ),
        "{written}"
    );
    let again = read(&written).unwrap();
    assert_eq!(again, contract);
    assert_eq!(render(&again), written);
    // Handed to the step that writes as JSON, and read back the same.
    let handed: contract::Contract =
        serde_json::from_value(serde_json::to_value(&contract).unwrap()).unwrap();
    assert_eq!(handed, contract);
    // A contract that says none writes none, and takes every item.
    let none = read(&CHECKOUT.replace("where = [\n  { field = \"service\", in = [\"storefront\"] },\n  { field = \"status\", is = \"error\" },\n  { field = \"route\", starts = \"/checkout\" },\n]\n", "")).unwrap();
    assert!(!render(&none).contains("where"), "{}", render(&none));
    assert!(contract::picks(&none.source, &item(json!({ "id": "a" }))));
}

#[test]
fn each_word_of_a_where_takes_the_items_it_says_and_every_condition_must_hold() {
    let span = |service: &str, status: &str, route: &str| {
        item(
            json!({ "id": "a", "service": service, "status": status, "route": route, "ms": 250, "severity": "WARN" }),
        )
    };
    let cases: &[(&str, Value, bool)] = &[
        // is: the value as text, whole.
        (r#"{ field = "status", is = "error" }"#, json!(span("storefront", "error", "/checkout")), true),
        (r#"{ field = "status", is = "error" }"#, json!(span("storefront", "ok", "/checkout")), false),
        (r#"{ field = "status", is = "error" }"#, json!(span("storefront", "errors", "/checkout")), false),
        // A number is said as its text.
        (r#"{ field = "ms", is = 250 }"#, json!(span("a", "ok", "/")), true),
        // in: any of a list.
        (
            r#"{ field = "service", in = ["storefront", "payments"] }"#,
            json!(span("payments", "ok", "/")),
            true,
        ),
        (
            r#"{ field = "service", in = ["storefront", "payments"] }"#,
            json!(span("search", "ok", "/")),
            false,
        ),
        // not: none of what it says; an item that says nothing of it is not it.
        (r#"{ field = "service", not = "search" }"#, json!(span("storefront", "ok", "/")), true),
        (r#"{ field = "service", not = "search" }"#, json!(span("search", "ok", "/")), false),
        (r#"{ field = "service", not = ["search", "health"] }"#, json!(span("health", "ok", "/")), false),
        (r#"{ field = "nothing", not = "search" }"#, json!(span("search", "ok", "/")), true),
        // starts: the text begins with it.
        (r#"{ field = "route", starts = "/checkout" }"#, json!(span("a", "ok", "/checkout/pay")), true),
        (r#"{ field = "route", starts = "/checkout" }"#, json!(span("a", "ok", "/cart")), false),
        // at_least: a number, or a log level by how severe it is.
        (r#"{ field = "ms", at_least = 100 }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "ms", at_least = 250.5 }"#, json!(span("a", "ok", "/")), false),
        (r#"{ field = "severity", at_least = "info" }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "severity", at_least = "WARN" }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "severity", at_least = "error" }"#, json!(span("a", "ok", "/")), false),
        // at_most: a number, or a log level by how severe it is, the value itself among them (card 1219).
        (r#"{ field = "ms", at_most = 250 }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "ms", at_most = 300 }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "ms", at_most = 249.5 }"#, json!(span("a", "ok", "/")), false),
        (r#"{ field = "ms", at_least = 250 }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "severity", at_most = "warn" }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "severity", at_most = "ERROR" }"#, json!(span("a", "ok", "/")), true),
        (r#"{ field = "severity", at_most = "info" }"#, json!(span("a", "ok", "/")), false),
        // Between: at least one and at most another.
        (
            r#"{ field = "ms", at_least = 100 }, { field = "ms", at_most = 200 }"#,
            json!(span("a", "ok", "/")),
            false,
        ),
        (
            r#"{ field = "ms", at_least = 200 }, { field = "ms", at_most = 300 }"#,
            json!(span("a", "ok", "/")),
            true,
        ),
        // A value that is no number is at most nothing.
        (r#"{ field = "status", at_most = 5 }"#, json!(span("a", "ok", "/")), false),
        // A field the item does not say holds for no word but `not`.
        (r#"{ field = "nothing", is = "a" }"#, json!(span("a", "ok", "/")), false),
        (r#"{ field = "nothing", starts = "" }"#, json!(span("a", "ok", "/")), false),
        (r#"{ field = "nothing", at_least = 1 }"#, json!(span("a", "ok", "/")), false),
        (r#"{ field = "nothing", at_most = 1 }"#, json!(span("a", "ok", "/")), false),
        // Every condition must hold.
        (
            r#"{ field = "service", in = ["storefront"] }, { field = "status", is = "error" }"#,
            json!(span("storefront", "ok", "/")),
            false,
        ),
        (
            r#"{ field = "service", in = ["storefront"] }, { field = "status", is = "error" }"#,
            json!(span("storefront", "error", "/")),
            true,
        ),
    ];
    for (conditions, one, holds) in cases {
        let contract = with_where(conditions).unwrap_or_else(|wrong| panic!("{conditions}: {wrong:?}"));
        assert_eq!(
            contract::picks(&contract.source, one.as_object().unwrap()),
            *holds,
            "{conditions} of {one}"
        );
    }
    // A field inside another, as `from` names it.
    let contract = with_where(r#"{ field = "attrs.tier", is = "gold" }"#).unwrap();
    assert!(contract::picks(&contract.source, &item(json!({ "attrs": { "tier": "gold" } }))));
    assert!(!contract::picks(&contract.source, &item(json!({ "attrs": { "tier": "free" } }))));
}

#[test]
fn a_where_that_cannot_be_is_refused_a_sentence_each() {
    let cases: &[(&str, &str)] = &[
        (r#"{ field = "status" }"#, "says no word"),
        (r#"{ field = "status", is = "a", in = ["b"] }"#, "says one word"),
        (r#"{ is = "error" }"#, "names no field"),
        (r#"{ field = "status", like = "err" }"#, "`like` is no word of a condition"),
        (r#"{ field = "status", in = [] }"#, "`in` is a list of at least one value"),
        (r#"{ field = "status", in = "error" }"#, "`in` is a list of at least one value"),
        (r#"{ field = "severity", at_least = "loud" }"#, "`at_least` is a number, or a log level"),
        (r#"{ field = "severity", at_most = "loud" }"#, "`at_most` is a number, or a log level"),
        (r#"{ field = "ms", at_most = [1, 2] }"#, "`at_most` is a number, or a log level"),
        (r#"{ field = "ms", at_least = 1, at_most = 2 }"#, "says one word"),
        (r#"{ field = "status", starts = 3 }"#, "`starts` is words"),
        (r#""status""#, "condition 1 of `[source] where` is written"),
    ];
    for (conditions, says) in cases {
        let wrong = with_where(conditions).expect_err(conditions);
        assert!(wrong.iter().any(|one| one.contains(says)), "{conditions}: {wrong:?}");
    }
    // A where picks among an event's items: a contract whose event is the one row says none.
    let one_row = CHECKOUT.replace("items = \"items\"\n", "");
    let wrong = read(&one_row).expect_err("no items");
    assert!(
        wrong.iter().any(|one| one.contains("`[source] where` picks among an event's items")),
        "{wrong:?}"
    );
    // Not as words.
    let wrong = read(&CHECKOUT.replace("where = [", "where = \"status\"\nwas = [")).expect_err("words");
    assert!(wrong.iter().any(|one| one.contains("`[source] where` is a list of conditions")), "{wrong:?}");
    // At most so many.
    let many = (0..=contract::MOST_CONDITIONS)
        .map(|_| r#"{ field = "status", is = "error" }"#)
        .collect::<Vec<_>>()
        .join(", ");
    let wrong = with_where(&many).expect_err("too many");
    assert!(
        wrong.iter().any(|one| one.contains(&format!("at most {}", contract::MOST_CONDITIONS))),
        "{wrong:?}"
    );
}

#[test]
fn at_least_and_at_most_are_written_back_and_a_number_column_is_held_to_a_number() {
    let contract =
        with_where(r#"{ field = "ms", at_least = 20 }, { field = "severity", at_most = "warn" }"#).unwrap();
    let written = render(&contract);
    assert!(
        written.contains(
            "  { field = \"ms\", at_least = 20 },\n  { field = \"severity\", at_most = \"warn\" },\n"
        ),
        "{written}"
    );
    assert_eq!(read(&written).unwrap(), contract);
    assert_eq!(contract::picked::said(&contract.source.r#where[1]), "severity at most warn");
    assert_eq!(contract::picked::said(&contract.source.r#where[0]), "ms at least 20");
    // A field the contract reads into a number column is compared as a number: a log level for it is refused.
    let timed = |conditions: &str| {
        read(
            &CHECKOUT
                .replace(
                    "where = [\n  { field = \"service\", in = [\"storefront\"] },\n  { field = \"status\", is = \"error\" },\n  { field = \"route\", starts = \"/checkout\" },\n]",
                    &format!("where = [{conditions}]"),
                )
                .replace("[[fields]]\nfrom = \"id\"", "[[fields]]\nfrom = \"ms\"\nto = \"ms\"\nkind = \"number\"\n\n[[fields]]\nfrom = \"id\""),
        )
    };
    assert!(timed(r#"{ field = "ms", at_least = 20 }"#).is_ok());
    for word in ["at_least", "at_most"] {
        let wrong = timed(&format!(r#"{{ field = "ms", {word} = "warn" }}"#)).expect_err(word);
        assert!(
            wrong.iter().any(|one| one.contains(&format!(
                "condition 1 of `[source] where`: `ms` is a number column, so `{word}` is a number, as `{word} = 20`"
            ))),
            "{word}: {wrong:?}"
        );
    }
}

#[test]
fn a_from_names_an_attribute_whose_key_has_dots_inside_the_object_it_is_in() {
    let contract = read(&CHECKOUT.replace(
        "[[fields]]\nfrom = \"id\"",
        "[[fields]]\nfrom = \"attributes.http.method\"\nto = \"method\"\nkind = \"text\"\n\n[[fields]]\nfrom = \
         \"attributes.customer.tier\"\nto = \"tier\"\nkind = \"text\"\n\n[[fields]]\nfrom = \"id\"",
    ))
    .unwrap();
    let span = item(json!({
        "id": "a",
        "attributes": { "http.method": "GET", "customer.tier": "gold", "customer": { "tier": "never this" } },
    }));
    let shaped = contract::shape(&contract, &span);
    // The key whole inside `attributes` first; then each dot a step in.
    assert_eq!(
        (&shaped.fields["method"], &shaped.fields["tier"]),
        (&json!("GET"), &json!("gold")),
        "{shaped:?}"
    );
    let nested = item(json!({ "id": "a", "attributes": { "customer": { "tier": "silver" } } }));
    assert_eq!(contract::shape(&contract, &nested).fields["tier"], json!("silver"));
    // A name with a dot at the top is read whole, as before.
    let top = item(json!({ "id": "a", "attributes.http.method": "PUT" }));
    assert_eq!(contract::shape(&contract, &top).fields["method"], json!("PUT"));
    // And a filter goes by the same names.
    let filtered = with_where(r#"{ field = "attributes.http.method", is = "GET" }"#).unwrap();
    assert!(contract::picks(&filtered.source, &span));
}

#[test]
fn a_column_kept_masked_or_hashed_holds_the_mask_or_the_keyed_hash_and_never_the_value() {
    let contract = read(&CHECKOUT.replace(
        "[[fields]]\nfrom = \"id\"",
        "[[fields]]\nfrom = \"email\"\nto = \"customer\"\nkind = \"text\"\nchange = \"hash\"\n\n[[fields]]\nfrom = \
         \"card\"\nto = \"card\"\nkind = \"text\"\nchange = \"mask\"\n\n[[fields]]\nfrom = \"id\"",
    ))
    .unwrap();
    assert!(
        render(&contract).contains("change = \"hash\"") && render(&contract).contains("change = \"mask\"")
    );
    let span = item(json!({ "id": "a", "email": "ada@example.com", "card": "4111" }));
    let keyed = contract::shape_keyed(&contract, &span, Some(b"project-one"));
    let hashed = keyed.fields["customer"].as_str().unwrap().to_string();
    assert!(hashed.starts_with("hash:") && hashed.len() == "hash:".len() + 16, "{hashed}");
    assert_eq!(keyed.fields["card"], json!(contract::MASKED));
    assert!(!serde_json::to_string(&keyed).unwrap().contains("ada@example.com"));
    // The same value is the same hash with the same key, as the project's own hashing makes it; another key another.
    assert_eq!(
        contract::shape_keyed(&contract, &span, Some(b"project-one")).fields["customer"],
        json!(hashed)
    );
    assert_ne!(
        contract::shape_keyed(&contract, &span, Some(b"project-two")).fields["customer"],
        json!(hashed)
    );
    assert_eq!(received::redact::hashed(b"project-one", "ada@example.com"), hashed);
    // With no key to hash with, the value is left out and said, never written as it came.
    let unkeyed = contract::shape(&contract, &span);
    assert!(unkeyed.fields.get("customer").is_none(), "{unkeyed:?}");
    assert!(
        unkeyed.refused.iter().any(|one| one.field == "customer" && one.why.contains("key")),
        "{unkeyed:?}"
    );
    assert_eq!(unkeyed.fields["card"], json!(contract::MASKED));
    // A hash is a text: a column of another kind is refused it.
    let wrong = read(&CHECKOUT.replace(
        "[[fields]]\nfrom = \"id\"\nto = \"id\"\nkind = \"text\"",
        "[[fields]]\nfrom = \"id\"\nto = \"id\"\nkind = \"number\"\nchange = \"hash\"",
    ))
    .expect_err("a number hashed");
    assert!(wrong.iter().any(|one| one.contains("is kept masked or hashed, so it is a text")), "{wrong:?}");
}

#[test]
fn conditions_joined_by_or_in_groups_pick_an_item_that_meets_any_and_are_written_back_and_read_the_same() {
    let span = |service: &str, status: &str, ms: i64| {
        item(json!({ "id": "a", "service": service, "status": status, "ms": ms, "route": "/checkout" }))
    };
    let cases: &[(&str, Value, bool)] = &[
        // Any of: one is enough.
        (
            r#"{ any = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("s", "error", 10)),
            true,
        ),
        (
            r#"{ any = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("s", "ok", 2500)),
            true,
        ),
        (
            r#"{ any = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("s", "ok", 10)),
            false,
        ),
        // All of: every one, as conditions side by side.
        (
            r#"{ all = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("s", "error", 10)),
            false,
        ),
        (
            r#"{ all = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("s", "error", 2500)),
            true,
        ),
        // A group beside a condition: both hold.
        (
            r#"{ field = "service", is = "storefront" }, { any = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("payments", "error", 10)),
            false,
        ),
        (
            r#"{ field = "service", is = "storefront" }, { any = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#,
            json!(span("storefront", "error", 10)),
            true,
        ),
        // Groups in groups.
        (
            r#"{ any = [{ all = [{ field = "service", is = "payments" }, { field = "ms", at_least = 100 }] }, { field = "status", is = "error" }] }"#,
            json!(span("payments", "ok", 150)),
            true,
        ),
        (
            r#"{ any = [{ all = [{ field = "service", is = "payments" }, { field = "ms", at_least = 100 }] }, { field = "status", is = "error" }] }"#,
            json!(span("payments", "ok", 50)),
            false,
        ),
    ];
    for (parts, one, holds) in cases {
        let contract = with_where(parts).unwrap_or_else(|wrong| panic!("{parts}: {wrong:?}"));
        assert_eq!(contract::picks(&contract.source, one.as_object().unwrap()), *holds, "{parts} of {one}");
        // Written back a part a line, a group whole on its line, and read the same; and the same as JSON.
        let written = render(&contract);
        assert_eq!(read(&written).unwrap(), contract, "{written}");
        let handed: contract::Contract =
            serde_json::from_value(serde_json::to_value(&contract).unwrap()).unwrap();
        assert_eq!(handed, contract);
    }
    let contract =
        with_where(r#"{ field = "service", is = "storefront" }, { any = [{ field = "status", is = "error" }, { field = "ms", at_least = 2000 }] }"#)
            .unwrap();
    assert!(
        render(&contract).contains(
            "where = [\n  { field = \"service\", is = \"storefront\" },\n  { any = [{ field = \"status\", is = \"error\" }, \
             { field = \"ms\", at_least = 2000 }] },\n]\n"
        ),
        "{}",
        render(&contract)
    );
    assert_eq!(
        serde_json::to_value(&contract.source.r#where[1]).unwrap(),
        json!({ "any": [{ "field": "status", "is": "error" }, { "field": "ms", "at_least": 2000 }] })
    );
    assert_eq!(
        contract::picked::said(&contract.source.r#where[1]),
        "any of (status is error; ms at least 2000)"
    );
}

#[test]
fn a_group_that_cannot_be_is_refused_naming_where_it_stands() {
    let cases: &[(&str, &str)] = &[
        (r#"{ any = [] }"#, "condition 1 of `[source] where` is a group of no conditions"),
        (r#"{ any = "status" }"#, "condition 1 of `[source] where`: `any` is a list of conditions"),
        (r#"{ any = [{ field = "status" }] }"#, "condition 1.1 of `[source] where` says no word"),
        (
            r#"{ field = "ms", at_least = 1 }, { all = [{ field = "a", is = "b" }, { is = "c" }] }"#,
            "condition 2.2 of `[source] where` names no field",
        ),
        (
            r#"{ any = [{ field = "a", is = "b" }], field = "c" }"#,
            "is a group, which says `any` and nothing else",
        ),
        (
            r#"{ any = [{ all = [{ any = [{ all = [{ field = "a", is = "b" }] }] }] }] }"#,
            "holds groups in groups at most 3 deep",
        ),
    ];
    for (parts, says) in cases {
        let wrong = with_where(parts).expect_err(parts);
        assert!(wrong.iter().any(|one| one.contains(says)), "{parts}: {wrong:?}");
    }
    // The most conditions are counted in every group together.
    let many = (0..=contract::MOST_CONDITIONS)
        .map(|_| r#"{ field = "status", is = "error" }"#)
        .collect::<Vec<_>>()
        .join(", ");
    let wrong = with_where(&format!("{{ any = [{many}] }}")).expect_err("too many");
    assert!(wrong.iter().any(|one| one.contains("at most 20 conditions")), "{wrong:?}");
}
