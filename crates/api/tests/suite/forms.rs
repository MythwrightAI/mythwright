//! Forms (card 926): a view of a table that others fill in, each send one
//! row as whoever sent it. F0: a table's views are changed one at a time,
//! each in the write that says it, since a view now holds who may send a
//! form.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// How often a form may be sent (F4).
mod limit;
/// Reading a form (F5).
mod read;
/// What you sent (F9).
mod sent;

/// A project `shop` with a table `leads` written by hand: a name it must have, an email and a budget asked of
/// whoever sends, and an `approved` flag and a `status` nobody outside is to set.
const LEADS: &str = r#"
blueprint: leads
permissions: [projects, records]
steps:
  leads:
    do: collection.ensure
    with:
      name: leads
      fields:
        name: { type: text, required: true }
        email: { type: text }
        budget: { type: number }
        approved: { type: flag }
        status: { type: choice, of: [new, called, won] }
"#;

pub(crate) async fn shop(rig: &Rig) {
    // People are invited onto a team's tier.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": LEADS, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
}

/// The views of `leads` its owner sees, by name.
async fn view_names(rig: &Rig) -> Vec<String> {
    let listed = rig.read("/api/collections/shop/leads/views").await;
    let mut names: Vec<String> = listed["views"]
        .as_array()
        .unwrap()
        .iter()
        .map(|view| view["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn views_saved_at_once_are_each_kept_and_each_said() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let mark = rig.mark();
    let save = |name: &str| {
        let body = json!({ "name": name, "kind": "table" });
        rig.call(Method::POST, "/api/collections/shop/leads/views", Some(&rig.token), Some(body))
    };
    let names: Vec<String> = (1..=8).map(|nth| format!("Mine {nth}")).collect();
    let saved = futures_util::future::join_all(names.iter().map(|name| save(name))).await;
    for (status, said) in &saved {
        assert_eq!(*status, StatusCode::OK, "{said}");
    }
    let now = view_names(&rig).await;
    for name in &names {
        assert!(now.contains(name), "{name} kept, among {now:?}");
    }
    let query = journal::EventQuery {
        after: mark,
        topics: "collection.views".into(),
        limit: 100,
        ..Default::default()
    };
    let said: Vec<Value> = rig.said(query).await.iter().map(|event| event.data["view"].clone()).collect();
    for name in &names {
        assert!(said.contains(&json!(name)), "{name} said, among {said:?}");
    }
}

/// The form `Talk` of `leads`, asking a name (needed), an email and a budget, saved and shared by the owner: its id.
pub(crate) async fn talk(rig: &Rig) -> String {
    let form = json!({
        "title": "Talk to us",
        "questions": [
            { "field": "name", "ask": "Your name", "required": true },
            { "field": "email", "ask": "Where we write back" },
            { "field": "budget" }
        ],
        "thanks": "Thank you."
    });
    let body = json!({ "name": "Talk", "kind": "form", "form": form });
    rig.send("/api/collections/shop/leads/views", body).await;
    let shared = rig.send("/api/collections/shop/leads/views/Talk/share", json!({})).await;
    let view =
        shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap().clone();
    view["form"]["id"].as_str().expect("an id once shared").to_string()
}

#[tokio::test]
async fn a_form_is_saved_as_a_view_given_an_id_as_it_is_shared_and_refused_in_its_sentence_where_it_cannot_be()
 {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    assert!(id.starts_with("form_"), "{id}");
    // Saved again with an id and senders of its own: neither is kept.
    let body = json!({ "name": "Talk", "kind": "form", "form": {
        "id": "form_mine", "senders": ["members"], "questions": [{ "field": "name", "required": true }]
    } });
    let saved = rig.send("/api/collections/shop/leads/views", body).await;
    let view = saved["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap().clone();
    assert_eq!((&view["form"]["id"], view["form"].get("senders")), (&json!(id), None), "{view}");
    // One that does not ask what the table needs is refused, naming it.
    let body = json!({ "name": "Short", "kind": "form", "form": { "questions": [{ "field": "email" }] } });
    let (status, said) =
        rig.call(Method::POST, "/api/collections/shop/leads/views", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("does not ask `name` as needed"), "{said}");
}

// ---- F3: sending a form, and who may ----------------------------------------------------------------------

use crate::kept::{elevated, key, person};

/// A table `salaries` kept to whoever holds `private:hr`, asking a name and a figure.
const SALARIES: &str = r#"
blueprint: salaries
permissions: [projects, records, private]
steps:
  salaries:
    do: collection.ensure
    with:
      name: salaries
      reads: private:hr
      fields:
        name: { type: text, required: true }
        figure: { type: number }
        approved: { type: flag }
"#;

pub(crate) const SENT: &str = "is not yours to send";

/// `salaries` declared, with a form `Ask` of it asking a name (needed) and a figure, shared by the owner: its id.
pub(crate) async fn salaries_form(rig: &Rig) -> String {
    let made = rig.send("/api/apply", json!({ "source": SALARIES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let form = json!({ "questions": [{ "field": "name", "required": true }, { "field": "figure" }] });
    rig.send("/api/collections/shop/salaries/views", json!({ "name": "Ask", "kind": "form", "form": form }))
        .await;
    let shared = rig.send("/api/collections/shop/salaries/views/Ask/share", json!({})).await;
    let view = shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Ask").unwrap().clone();
    view["form"]["id"].as_str().unwrap().to_string()
}

/// Sends the form `id` of `table` as `token`: its status and answer.
pub(crate) async fn send(
    rig: &Rig,
    token: &str,
    table: &str,
    id: &str,
    answers: Value,
) -> (StatusCode, Value) {
    let path = format!("/api/forms/shop/{table}/{id}");
    rig.call(Method::POST, &path, Some(token), Some(json!({ "answers": answers }))).await
}

/// Says who may send the form `id` of `table`, as `token`.
pub(crate) async fn let_in(
    rig: &Rig,
    token: &str,
    table: &str,
    id: &str,
    senders: &[&str],
) -> (StatusCode, Value) {
    let path = format!("/api/forms/shop/{table}/{id}/senders");
    rig.call(Method::PUT, &path, Some(token), Some(json!({ "senders": senders }))).await
}

/// The rows of `table`, as the owner reads them.
pub(crate) async fn rows(rig: &Rig, table: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    read["records"].as_array().unwrap().iter().map(|row| row["data"].clone()).collect()
}

/// That a send was refused in the one sentence a miss is told in.
pub(crate) fn missed((status, said): (StatusCode, Value)) {
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert!(said.to_string().contains(SENT), "{said}");
}

#[tokio::test]
async fn a_member_sends_a_form_and_one_row_is_added_as_them_holding_only_what_it_asks() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let theo = person(&rig, "Theo").await;
    // Nobody is let in until somebody who may change the table says so; then every member is.
    let (status, said) = let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(said["view"]["form"]["senders"], json!(["members"]), "{said}");
    let mark = rig.mark();
    let answers = json!({ "name": "Ada", "email": "ada@example.com", "budget": 1200 });
    let (status, sent) = send(&rig, &theo.token, "leads", &id, answers.clone()).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!((&sent["sent"], &sent["answers"]), (&json!(true), &answers), "{sent}");
    assert!(sent.get("id").is_none() && !sent.to_string().contains("shop-leads-"), "no row's id: {sent}");
    let rows = rows(&rig, "leads").await;
    assert_eq!(rows.len(), 1);
    assert_eq!((&rows[0]["name"], &rows[0]["approved"]), (&json!("Ada"), &Value::Null), "{:?}", rows[0]);
    // Its row is said marked with the form, as theirs; what they sent is said to them alone.
    let query = journal::EventQuery {
        after: mark,
        topics: "record.created,form.sent".into(),
        limit: 10,
        ..Default::default()
    };
    let said = rig.said(query).await;
    let created = said.iter().find(|event| event.topic == "record.created").unwrap();
    assert_eq!(
        (&created.data["form"], created.source.actor.as_deref()),
        (&json!(id), Some(theo.actor.as_str()))
    );
    let told = said.iter().find(|event| event.topic == "form.sent").unwrap();
    assert_eq!(told.source.takes.as_deref(), Some(format!("member:own:{}", theo.actor).as_str()));
    assert!(told.data.get("id").is_none() && told.data["answers"] == answers, "{}", told.data);
}

#[tokio::test]
async fn an_answer_to_a_field_the_form_does_not_ask_is_refused_and_nothing_is_written() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    for unasked in [json!({ "name": "Ada", "approved": true }), json!({ "name": "Ada", "status": "won" })] {
        let (status, said) = send(&rig, &theo.token, "leads", &id, unasked).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
        let words = said.to_string();
        assert!(words.contains("asks name, email, budget and nothing else"), "{said}");
        assert!(!words.contains("approved") && !words.contains("status"), "names only what it asks: {said}");
    }
    // A field no table has is refused the same, never with the table's other fields.
    let (status, said) =
        send(&rig, &theo.token, "leads", &id, json!({ "name": "Ada", "colour": "red" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(!said.to_string().contains("approved"), "{said}");
    assert!(rows(&rig, "leads").await.is_empty(), "nothing written");
    // What it needs answered is asked for by its question.
    let (status, said) = send(&rig, &theo.token, "leads", &id, json!({ "email": "a@b.c" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("`Your name` is to be answered"), "{said}");
}

#[tokio::test]
async fn a_key_an_agent_and_a_sender_the_form_does_not_name_are_each_told_the_one_sentence_a_miss_is() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let (theo, mira) = (person(&rig, "Theo").await, person(&rig, "Mira").await);
    let_in(&rig, &rig.token, "leads", &id, &[&theo.actor]).await;
    let answers = json!({ "name": "Ada" });
    // A key of theirs, however much it holds, and one that holds only saying an event, send nothing.
    for scopes in [&["records"][..], &["emit:form.sent"][..]] {
        let made = key(&rig, &theo.token, scopes).await;
        missed(send(&rig, &made, "leads", &id, answers.clone()).await);
    }
    // Nor does an agent.
    let invited = rig
        .send("/api/agent/invite", json!({ "name": "walls", "project": "shop", "template": "helper" }))
        .await;
    let (_, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    missed(send(&rig, joined["token"].as_str().unwrap(), "leads", &id, answers.clone()).await);
    // A form not there and a table not there are the same miss.
    missed(send(&rig, &theo.token, "leads", "form_none", answers.clone()).await);
    missed(send(&rig, &theo.token, "nothing", &id, answers.clone()).await);
    let (status, _) = send(&rig, &theo.token, "leads", &id, answers.clone()).await;
    assert_eq!(status, StatusCode::OK, "the person it names sends it");
    // On a table every member may change they are let in by the table itself (S1); on a private one only by the
    // form: the person it names, or a group it names.
    let id = salaries_form(&rig).await;
    let answers = json!({ "name": "Ada" });
    let_in(&rig, &rig.token, "salaries", &id, &[&theo.actor]).await;
    missed(send(&rig, &mira.token, "salaries", &id, answers.clone()).await);
    let (status, said) = send(&rig, &theo.token, "salaries", &id, answers.clone()).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let group = rig.send("/api/groups", json!({ "name": "Sales", "holds": [] })).await;
    let group = group["group"]["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/groups/{group}/members"), json!({ "who": "mira@example.com" })).await;
    let_in(&rig, &rig.token, "salaries", &id, &[&format!("group:{group}")]).await;
    let (status, said) = send(&rig, &mira.token, "salaries", &id, answers.clone()).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    missed(send(&rig, &theo.token, "salaries", &id, answers).await);
    // Somebody nobody knows is nobody to let in.
    let (status, said) = let_in(&rig, &rig.token, "salaries", &id, &["user:nobody"]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
}

#[tokio::test]
async fn a_member_who_may_not_read_a_private_table_sends_its_form_and_reads_nothing_of_it() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = salaries_form(&rig).await;
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "salaries", &id, &["members"]).await;
    let mark = rig.mark();
    let (status, sent) =
        send(&rig, &theo.token, "salaries", &id, json!({ "name": "Ada", "figure": 9 })).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(rows(&rig, "salaries").await.len(), 1);
    // They read none of it, and its row's event is kept to whoever may read the table.
    let (status, said) =
        rig.call(Method::GET, "/api/collections/shop/salaries/records", Some(&theo.token), None).await;
    assert_ne!(status, StatusCode::OK, "{said}");
    let query =
        journal::EventQuery { after: mark, topics: "record.created".into(), limit: 10, ..Default::default() };
    let created = rig.said(query).await;
    assert_eq!(created[0].source.takes.as_deref(), Some("private:hr"));
    // Nor may they say who may send it.
    missed(let_in(&rig, &theo.token, "salaries", &id, &["members"]).await);
}

#[tokio::test]
async fn a_form_lets_nobody_in_once_whoever_let_them_in_may_not_change_the_table_or_once_it_cannot_be_sent() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = salaries_form(&rig).await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    elevated(&rig).await;
    let mira_id = mira.actor.trim_start_matches("user:").to_string();
    rig.call(Method::PUT, &format!("/api/accounts/{mira_id}/given/private:hr"), Some(&rig.token), None).await;
    let (status, said) = let_in(&rig, &mira.token, "salaries", &id, &["members"]).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(said["view"]["form"]["granted_by"], json!(mira.actor), "{said}");
    let (status, _) = send(&rig, &theo.token, "salaries", &id, json!({ "name": "Ada" })).await;
    assert_eq!(status, StatusCode::OK);
    // Mira may no longer read the table, so her leave lapses.
    rig.call(Method::DELETE, &format!("/api/accounts/{mira_id}/given/private:hr"), Some(&rig.token), None)
        .await;
    missed(send(&rig, &theo.token, "salaries", &id, json!({ "name": "Bo" })).await);
    // Let in again by the owner; then a field the form does not ask comes to take more than writing a row.
    let_in(&rig, &rig.token, "salaries", &id, &["members"]).await;
    let (status, _) = send(&rig, &theo.token, "salaries", &id, json!({ "name": "Cy" })).await;
    assert_eq!(status, StatusCode::OK);
    let guarded = SALARIES.replace("approved: { type: flag }", "approved: { type: flag, takes: [admin] }");
    let made = rig.send("/api/apply", json!({ "source": guarded, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    missed(send(&rig, &theo.token, "salaries", &id, json!({ "name": "Di" })).await);
    assert_eq!(rows(&rig, "salaries").await.len(), 2, "nothing written by a send refused");
}
