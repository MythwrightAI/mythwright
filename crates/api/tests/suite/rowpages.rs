//! A row's page (card 1114, decision 0022): as Notion's database rows are pages, every row of a table the journal
//! keeps has a page of writing under its properties, kept in the row as its `page` (`typed::paged`). It is written
//! as a page of a wiki is, in place and together (`PATCH /api/pages/{id}` and its live room, by the row's id), and
//! at any door that writes the row's fields; it is read with the row, found by search, a line of the row's history
//! with its earlier text, and goes into the Trash and comes back with the row. Whoever may not write the row may not
//! write its page, a pipeline's table offers it read only, and a table kept outside the factory has none.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

const NOTES: &str = "blueprint: notes
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields:
        title: { type: text, required: true }
        status: { type: choice, of: [idea, draft] }
      history:
        record.updated: \"{actor} changed its {changed}\"
";

const FIRST: &str = "# Nephilim\n\nThe watchers came down on Hermon.\n\nThey taught the making of mirrors.";
const MINE: &str =
    "# Nephilim\n\nThe watchers came down on Mount Hermon.\n\nThey taught the making of mirrors.";
const THEIRS: &str =
    "# Nephilim\n\nThe watchers came down on Hermon.\n\nThey taught the making of swords and mirrors.";

/// A project `shop` with a `notes` table, and a row of it: the row's id.
async fn noted(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let row = rig
        .send(
            "/api/collections/shop/notes/records",
            json!({ "fields": { "title": "Nephilim Anthology Ideas", "status": "idea" } }),
        )
        .await;
    row["id"].as_str().unwrap().to_string()
}

/// Saves a row's page as its page in the client saves itself: what it says, what it began from, its sitting.
async fn save(
    rig: &Rig,
    token: &str,
    id: &str,
    text: &str,
    base: &str,
    sitting: &str,
) -> (StatusCode, Value) {
    let body = json!({ "fields": { "page": text }, "base": { "page": base }, "sitting": sitting });
    rig.call(Method::PATCH, &format!("/api/pages/{id}"), Some(token), Some(body)).await
}

/// What a row's page says as the row is read.
async fn page_of(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/records/{id}")).await["data"]["page"].clone()
}

#[tokio::test]
async fn a_rows_page_is_written_read_put_together_with_a_change_made_elsewhere_and_never_shown_in_its_tables_window()
 {
    let rig = Rig::new().await;
    let id = noted(&rig).await;
    // Nothing yet, and the row's other fields as they were.
    assert_eq!(page_of(&rig, &id).await, Value::Null);

    let (status, saved) = save(&rig, &rig.token, &id, FIRST, "", "s-one").await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["page"]["data"]["page"], FIRST, "{saved}");
    let row = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!((&row["data"]["page"], &row["data"]["status"]), (&json!(FIRST), &json!("idea")), "{row}");

    // Changed elsewhere meanwhile (any door that writes the row), and saved from what it began from: both are kept.
    let (status, changed) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&rig.token),
            Some(json!({ "fields": { "page": THEIRS } })),
        )
        .await;
    assert!(status.is_success(), "{changed}");
    let (status, saved) = save(&rig, &rig.token, &id, MINE, FIRST, "s-two").await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let both = "# Nephilim\n\nThe watchers came down on Mount Hermon.\n\nThey taught the making of swords and mirrors.";
    assert_eq!(page_of(&rig, &id).await, both);

    // A table's window says that the row has a page, and never what it says.
    let window = rig.read("/api/collections/shop/notes/rows").await;
    let line =
        window["rows"].as_array().unwrap().iter().find(|one| one["id"] == id.as_str()).cloned().unwrap();
    assert_eq!((&line["paged"], &line["data"]["page"]), (&json!(true), &Value::Null), "{line}");

    // Its other fields are changed as any row's, never through its page's door.
    let body = json!({ "fields": { "title": "Other" }, "base": {}, "sitting": "s-three" });
    let (status, refused) =
        rig.call(Method::PATCH, &format!("/api/pages/{id}"), Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("`title` is another field of the row"), "{refused}");
}

#[tokio::test]
async fn a_rows_page_is_found_by_search_kept_in_its_history_with_its_earlier_text_and_comes_back_from_the_trash()
 {
    let rig = Rig::new().await;
    let id = noted(&rig).await;
    assert_eq!(save(&rig, &rig.token, &id, FIRST, "", "s-one").await.0, StatusCode::OK);
    assert_eq!(save(&rig, &rig.token, &id, THEIRS, FIRST, "s-two").await.0, StatusCode::OK);

    // Found by what its page says, as the row it is.
    rig.node().app.studio.search.catch_up().await.unwrap();
    let hits = rig.read("/api/search?q=watchers").await;
    let found = hits["hits"].as_array().unwrap();
    assert!(found.iter().any(|hit| hit["link"]["id"] == id.as_str()), "{hits:#}");

    // Its history says the page changed, and keeps what it said before.
    let lines = crate::soon("the page's changes in the row's history", async {
        let mut written = rig.follow("collection.history");
        loop {
            let kept = rig.read(&format!("/api/records/{id}/history")).await;
            let lines: Vec<Value> = kept["history"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|line| line["data"]["changed"] == json!(["page"]))
                .cloned()
                .collect();
            if lines.len() >= 2 {
                return lines;
            }
            written.next().await.unwrap();
        }
    })
    .await;
    let kept = lines.iter().filter(|line| line["data"]["earlier"] == json!(["page"]));
    let later = kept.max_by_key(|line| line["seq"].as_u64()).unwrap();
    assert!(later["said"].as_str().unwrap().contains("changed its page"), "{later:#}");
    let seq = later["seq"].as_u64().unwrap();
    let earlier = rig.read(&format!("/api/records/{id}/earlier/{seq}")).await;
    assert_eq!(earlier["fields"], json!([{ "field": "page", "was": FIRST, "now": THEIRS }]), "{earlier:#}");

    // Into the Trash with the row, and back with it.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/records/{id}"), Some(&rig.token), None).await;
    assert!(status.is_success(), "{gone}");
    let (status, _) = rig.call(Method::GET, &format!("/api/records/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let trash = gone["trash"].as_str().unwrap();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(page_of(&rig, &id).await, THEIRS);
}

#[tokio::test]
async fn a_rows_page_is_refused_to_whoever_may_not_write_the_row_and_read_only_where_a_pipeline_keeps_the_table()
 {
    let rig = crate::filled::shop().await;
    rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    let row =
        rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Ideas" } })).await;
    let id = row["id"].as_str().unwrap().to_string();
    assert_eq!(save(&rig, &rig.token, &id, FIRST, "", "s-one").await.0, StatusCode::OK);

    // A key that reads and does not write: it reads the page, and neither saves it nor writes in it together.
    let reader = key(&rig, &["projects:read", "records:read"]).await;
    let (status, read) = rig.call(Method::GET, &format!("/api/records/{id}"), Some(&reader), None).await;
    assert_eq!((status, &read["data"]["page"]), (StatusCode::OK, &json!(FIRST)), "{read}");
    let (status, refused) = save(&rig, &reader, &id, MINE, FIRST, "s-two").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let joined = rig
        .call(
            Method::POST,
            &format!("/api/pages/{id}/live"),
            Some(&reader),
            Some(json!({ "field": "page", "client": "c-r" })),
        )
        .await;
    assert_eq!(joined.0, StatusCode::OK, "{}", joined.1);
    let steps =
        json!({ "field": "page", "client": "c-r", "room": joined.1["room"], "version": 0, "steps": [{}] });
    let (status, refused) =
        rig.call(Method::POST, &format!("/api/pages/{id}/live/steps"), Some(&reader), Some(steps)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(page_of(&rig, &id).await, FIRST);

    // A row of a pipeline's table has a page, read only: nobody writes it by hand, at any door.
    crate::filled::set(&rig, crate::filled::BUILDS).await;
    let token = crate::filled::key(&rig, "build.ran").await;
    let round =
        crate::filled::said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 9 })).await;
    let built = round["outputs"]["diff"]["added"][0]["id"].as_str().unwrap().to_string();
    let (status, refused) = save(&rig, &rig.token, &built, FIRST, "", "s-three").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(said(&refused).contains("the pipeline `Builds`"), "{refused}");
    let joined = rig
        .call(
            Method::POST,
            &format!("/api/pages/{built}/live"),
            Some(&rig.token),
            Some(json!({ "field": "page", "client": "c-o" })),
        )
        .await;
    let steps =
        json!({ "field": "page", "client": "c-o", "room": joined.1["room"], "version": 0, "steps": [{}] });
    let (status, refused) = rig
        .call(Method::POST, &format!("/api/pages/{built}/live/steps"), Some(&rig.token), Some(steps))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(page_of(&rig, &built).await, Value::Null);
}

#[tokio::test]
async fn a_rows_page_is_written_together_and_its_steps_are_heard_by_whoever_reads_the_row() {
    let rig = Rig::new().await;
    let id = noted(&rig).await;
    let join = |client: &'static str| {
        let (rig, id) = (&rig, id.clone());
        async move {
            let body = json!({ "field": "page", "client": client });
            rig.send(&format!("/api/pages/{id}/live"), body).await
        }
    };
    let first = join("c-one").await;
    assert_eq!((&first["field"], &first["version"]), (&json!("page"), &json!(0)), "{first}");
    let mut heard = rig.follow("topic.live.steps");
    let step = json!({ "stepType": "replace", "from": 1, "to": 1 });
    let body =
        json!({ "field": "page", "client": "c-one", "room": first["room"], "version": 0, "steps": [step] });
    let sent = rig.send(&format!("/api/pages/{id}/live/steps"), body).await;
    assert_eq!((&sent["taken"], &sent["version"]), (&json!(true), &json!(1)), "{sent}");
    let told = heard.next().await.unwrap();
    assert_eq!((&told.data["record"], &told.data["field"]), (&json!(id), &json!("page")), "{:#}", told.data);
    // Another page joining is handed the step it has not seen.
    let second = join("c-two").await;
    assert_eq!(second["steps"].as_array().unwrap().len(), 1, "{second}");
    // A field that is not the row's page is no room of it.
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{id}/live"),
            Some(&rig.token),
            Some(json!({ "field": "body", "client": "c-x" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
