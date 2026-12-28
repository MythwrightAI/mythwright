//! The names a view may say, through both doors that take one (`POST
//! …/views` and `PUT …/views/{view}/draft`): every kind of view is taken
//! back just as it was handed out, whoever sends it knowing its names or
//! not; a name no view has is refused in a sentence with nothing saved; and
//! a view kept with such a name is still read.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::forms::let_in;

const WORK: &str = "blueprint: work
steps:
  work:
    do: collection.ensure
    with:
      name: work
      fields:
        title: { type: text, required: true }
        points: { type: number }
        due: { type: date }
        began: { type: text }
        answer: { type: text }
        state: { type: choice, of: [todo, doing, done] }
        before: { type: list }
        labels: { type: list }
      views:
        older: { kind: table, only: { labels: [ui], created: [week] } }
";
const VIEWS: &str = "/api/collections/shop/work/views";
/// The names the client sends as `null` to say none.
const NULLS: [&str; 8] = ["by", "group", "sorts", "figures", "freezes", "widths", "columns", "colours"];

/// A view of each kind there is, and each with all it can say.
fn every() -> Vec<Value> {
    vec![
        json!({
            "name": "Rows", "kind": "table", "group": "state", "hides": ["answer"], "stamps": ["created", "edited_by"],
            "columns": ["title", "due", "points"], "freezes": "title", "widths": { "title": 320 },
            "figures": { "points": "sum" }, "unheaded": ["began"], "pages": 25,
            "sorts": [{ "field": "due" }, { "field": "points", "down": true }],
            "filter": [
                { "field": "due", "is": "on_or_before", "value": "today" },
                { "any": [
                    { "field": "labels", "is": "any", "value": ["ui"] },
                    { "all": [{ "field": "points", "is": "gt", "value": 5 }, { "field": "began", "is": "filled" }] },
                ] },
            ],
            "colours": [{ "field": "state", "is": "any", "value": ["done"], "colour": "green", "cell": "state" }],
        }),
        json!({
            "name": "Columns", "kind": "board", "by": "state", "group": "labels", "sort": "newest",
            "only": { "labels": ["ui"] }, "filter": [{ "field": "points", "is": "filled" }],
            "lanes": { "todo": { "only": { "labels": ["ui"] }, "text": "quay", "sort": "due" }, "done": { "sort": "newest" } },
        }),
        json!({ "name": "First", "kind": "order", "by": "before", "done": "state", "group": "state" }),
        json!({ "name": "Days", "kind": "calendar", "by": "due" }),
        json!({ "name": "Asked", "kind": "study", "by": "answer" }),
        json!({ "name": "Lines", "kind": "list", "group": "labels" }),
        json!({ "name": "Tiles", "kind": "gallery", "sorts": [{ "field": "title" }] }),
        json!({ "name": "Nodes", "kind": "graph" }),
        json!({ "name": "Drawn", "kind": "chart", "chart": {
            "kind": "scatter", "x": "due", "time": "began", "y": ["points"], "colour": "state", "log": true,
            "y_from": 1, "y_to": 150, "x_from": "2026-11-22", "x_to": "2026-11-23T09:30",
        } }),
        json!({ "name": "Counted", "kind": "chart", "chart": { "kind": "bars", "x": "state", "count": true, "order": "value" } }),
        json!({ "name": "Talk", "kind": "form", "form": {
            "title": "Talk to us", "lead": "We write back.", "thanks": "Thank you.",
            "questions": [{ "field": "title", "ask": "What", "help": "In a line", "required": true }, { "field": "points" }],
            "limit": { "count": 3, "per": "day", "each": true },
        } }),
    ]
}

/// A project with the table, a view of each kind saved, and its form shared and let in to.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": WORK, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    for view in every() {
        rig.send(VIEWS, view).await;
    }
    rig.send(&format!("{VIEWS}/Talk/share"), json!({})).await;
    let id =
        found(&rig, "views", "Talk").await["form"]["id"].as_str().expect("an id once shared").to_string();
    let (status, said) = let_in(&rig, &rig.token, "work", &id, &["members"]).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    rig
}

/// The views the owner is handed out, or their drafts (`of`), and the one called `name`.
async fn all(rig: &Rig, of: &str) -> Vec<Value> {
    rig.read(VIEWS).await[of].as_array().unwrap().clone()
}
async fn found(rig: &Rig, of: &str, name: &str) -> Value {
    all(rig, of)
        .await
        .into_iter()
        .find(|view| view["name"] == name)
        .unwrap_or_else(|| panic!("{name} of {of}"))
}

async fn drafts(rig: &Rig, name: &str, body: &Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("{VIEWS}/{name}/draft"), Some(&rig.token), Some(body.clone())).await
}

/// A view without what saving it says of it for the first time: that somebody saved it, and that it leaves out nothing.
fn read_as(mut view: Value) -> Value {
    let said = view.as_object_mut().unwrap();
    said.remove("saved");
    if said.get("hides").is_none_or(|hides| hides.is_null() || hides == &json!([])) {
        said.remove("hides");
    }
    view
}

/// A view as a draft of it is kept: a draft's form is no form anybody sends.
fn as_drafted(view: &Value) -> Value {
    let mut view = read_as(view.clone());
    if let Some(form) = view.get_mut("form").and_then(Value::as_object_mut) {
        for daemons in ["id", "senders", "granted_by"] {
            form.remove(daemons);
        }
    }
    view
}

#[tokio::test]
async fn every_view_is_taken_back_by_both_doors_just_as_it_was_handed_out_and_reads_the_same() {
    let rig = shop().await;
    let handed = all(&rig, "views").await;
    assert_eq!(handed.len(), every().len() + 1, "each kind, and the one declared: {handed:?}");
    for view in &handed {
        let name = view["name"].as_str().unwrap();
        let (status, said) = rig.post(VIEWS, view.clone()).await;
        assert_eq!(status, StatusCode::OK, "{name}, saved as it was read: {said}");
        assert_eq!(read_as(found(&rig, "views", name).await), read_as(view.clone()), "{name}");
        let (status, said) = drafts(&rig, name, view).await;
        assert_eq!(status, StatusCode::OK, "{name}, kept as it was read: {said}");
        let draft = found(&rig, "drafts", name).await;
        assert_eq!(read_as(draft.clone()), as_drafted(view), "{name}, as a draft");
        // The draft itself, sent back as it was read, and saved as one.
        let (status, said) = drafts(&rig, name, &draft).await;
        assert_eq!(status, StatusCode::OK, "{name}, its draft: {said}");
        assert_eq!(found(&rig, "drafts", name).await, draft, "{name}");
    }
    // The older filter is handed out as it was kept, never as a `filter`.
    let older = found(&rig, "views", "older").await;
    assert_eq!(
        (&older["only"], older.get("filter")),
        (&json!({ "labels": ["ui"], "created": ["week"] }), None)
    );
}

#[tokio::test]
async fn every_view_is_taken_with_what_it_does_not_say_sent_as_null() {
    let rig = shop().await;
    for view in all(&rig, "views").await {
        let mut sent = view.clone();
        for name in NULLS {
            if sent.get(name).is_none() {
                sent[name] = Value::Null;
            }
        }
        if sent["kind"] == "form" {
            sent["form"]["limit"] = Value::Null;
        }
        let name = view["name"].as_str().unwrap();
        let (status, said) = rig.post(VIEWS, sent.clone()).await;
        assert_eq!(status, StatusCode::OK, "{name}: {said}");
        let (status, said) = drafts(&rig, name, &sent).await;
        assert_eq!(status, StatusCode::OK, "{name}, a draft: {said}");
    }
    assert_eq!(found(&rig, "views", "Talk").await["form"].get("limit"), None);
}

#[tokio::test]
async fn a_form_sent_with_anothers_id_and_senders_is_taken_and_who_may_send_it_is_as_it_was() {
    let rig = shop().await;
    let was = found(&rig, "views", "Talk").await;
    assert_eq!(was["form"]["senders"], json!(["members"]), "{was}");
    let mut sent = was.clone();
    sent["form"]["id"] = json!("form_mine");
    sent["form"]["senders"] = json!(["user:eve"]);
    sent["form"]["granted_by"] = json!("user:eve");
    let (status, said) = rig.post(VIEWS, sent).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(found(&rig, "views", "Talk").await, was);
}

#[tokio::test]
async fn a_name_no_view_has_is_refused_by_both_doors_and_nothing_is_saved() {
    let rig = shop().await;
    let (status, said) = drafts(&rig, "Rows", &json!({ "kind": "list" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let was = rig.read(VIEWS).await;
    let asks =
        |question: Value| json!({ "name": "Talk", "kind": "form", "form": { "questions": [question] } });
    for (name, body, parts) in [
        (
            "Rows",
            json!({ "name": "Rows", "kind": "table", "filters": [{ "field": "points", "is": "gt", "value": 5 }] }),
            vec!["`Rows`", "`filters`", "`filter`"],
        ),
        (
            "Rows",
            json!({ "name": "Rows", "kind": "table", "sorts": [{ "field": "due", "direction": "desc" }] }),
            vec!["`direction`", "sort 1", "`down`"],
        ),
        (
            "Columns",
            json!({ "name": "Columns", "kind": "board", "by": "state", "lanes": { "todo": { "filter": [] } } }),
            vec!["`filter`", "`todo`", "`only`"],
        ),
        (
            "Talk",
            asks(json!({ "field": "title", "required": true, "hint": "In a line" })),
            vec!["`hint`", "question 1", "`help`"],
        ),
    ] {
        for (status, said) in [rig.post(VIEWS, body.clone()).await, drafts(&rig, name, &body).await] {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {said}");
            for part in &parts {
                assert!(said.to_string().contains(part), "expected {part} in: {said}");
            }
        }
    }
    let now = rig.read(VIEWS).await;
    assert_eq!((&now["views"], &now["drafts"]), (&was["views"], &was["drafts"]), "as they were");
}

#[tokio::test]
async fn a_view_kept_with_a_name_nobody_knows_is_read_with_the_views_beside_it() {
    let mut rig = shop().await;
    let was = all(&rig, "views").await;
    let file = rig.kept_in("shop");
    rig.stop().await;
    // As another program, or one from before, may have kept it.
    let database = rusqlite::Connection::open(&file).unwrap();
    let changed = database
        .execute(
            "UPDATE collections SET views = json_set(views, '$[0].shade', 'dusk') WHERE name = 'work'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    drop(database);
    rig.start().await;
    assert_eq!(all(&rig, "views").await, was, "every view is there, as it was");
    let (status, said) = rig.post(VIEWS, was[0].clone()).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}
