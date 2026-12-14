//! Reading a form (card 926, F5): by its address, and through the page of its table, as a page's form block does.
//! Whoever may send it reads its questions and nothing else of the table; whoever may change the table is also told
//! why it cannot be sent; every miss of both doors is the one sentence a send's miss is.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::forms::{SENT, let_in, salaries_form, shop, talk};
use crate::kept::{elevated, key, person};

async fn read(rig: &Rig, token: &str, path: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, path, Some(token), None).await
}

/// That a read was the one sentence of a miss.
fn missed((status, said): (StatusCode, Value)) {
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert!(said.to_string().contains(SENT), "{said}");
}

#[tokio::test]
async fn a_sender_reads_the_forms_questions_and_nothing_else_of_its_table() {
    let rig = Rig::new().await;
    shop(&rig).await;
    // A choice asked shows what can be chosen.
    let form = json!({
        "title": "Talk to us", "lead": "We write back.", "thanks": "Thank you.",
        "questions": [
            { "field": "name", "ask": "Your name", "help": "As you like to be called", "required": true },
            { "field": "status" }
        ],
        "limit": { "count": 2, "per": "day", "each": true },
    });
    rig.send("/api/collections/shop/leads/views", json!({ "name": "Talk", "kind": "form", "form": form }))
        .await;
    let shared = rig.send("/api/collections/shop/leads/views/Talk/share", json!({})).await;
    let view =
        shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap().clone();
    let id = view["form"]["id"].as_str().unwrap().to_string();
    let theo = person(&rig, "Theo").await;
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    let (status, read) = read(&rig, &theo.token, &format!("/api/forms/shop/leads/{id}")).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let mut keys: Vec<&String> = read.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        ["form", "lead", "left", "limit", "project", "questions", "table", "thanks", "title"],
        "nothing else of the table: {read}"
    );
    assert_eq!(read["left"], 2, "{read}");
    assert_eq!(
        read["questions"],
        json!([
            { "field": "name", "ask": "Your name", "help": "As you like to be called", "required": true, "kind": "text" },
            { "field": "status", "ask": "", "help": "", "required": false, "kind": "choice", "of": ["new", "called", "won"] }
        ]),
        "{read}"
    );
    for word in ["email", "budget", "approved", "senders", "granted_by", "broken", "lapsed"] {
        assert!(!read.to_string().contains(word), "{word} in {read}");
    }
}

#[tokio::test]
async fn why_a_form_cannot_be_sent_is_told_only_to_whoever_may_change_its_table() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = salaries_form(&rig).await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    elevated(&rig).await;
    let mira_id = mira.actor.trim_start_matches("user:").to_string();
    rig.call(Method::PUT, &format!("/api/accounts/{mira_id}/given/private:hr"), Some(&rig.token), None).await;
    let_in(&rig, &mira.token, "salaries", &id, &["members"]).await;
    let path = format!("/api/forms/shop/salaries/{id}");
    let (status, as_theo) = read(&rig, &theo.token, &path).await;
    assert_eq!((status, as_theo.get("lapsed")), (StatusCode::OK, None), "{as_theo}");
    // Mira may no longer read the table: her leave lapses, which the owner is told and Theo is not.
    rig.call(Method::DELETE, &format!("/api/accounts/{mira_id}/given/private:hr"), Some(&rig.token), None)
        .await;
    missed(read(&rig, &theo.token, &path).await);
    let (status, as_owner) = read(&rig, &rig.token, &path).await;
    assert_eq!((status, &as_owner["lapsed"]), (StatusCode::OK, &json!(true)), "{as_owner}");
    // A field it does not ask comes to take more than writing a row: broken, said to the owner with why.
    let guarded = r#"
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
        approved: { type: flag, takes: [admin] }
"#;
    let made = rig.send("/api/apply", json!({ "source": guarded, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let_in(&rig, &rig.token, "salaries", &id, &["members"]).await;
    let (status, as_owner) = read(&rig, &rig.token, &path).await;
    assert_eq!(status, StatusCode::OK, "{as_owner}");
    assert!(as_owner["broken"].as_str().unwrap().contains("`approved`"), "{as_owner}");
    missed(read(&rig, &theo.token, &path).await);
}

#[tokio::test]
async fn a_form_is_read_by_its_id_among_its_projects_tables_by_whoever_it_lets_in_and_is_the_same_miss_to_anybody_else()
 {
    let rig = Rig::new().await;
    shop(&rig).await;
    // A private table, which has no page row: its form is named by its id, which no other form of the project has.
    let id = salaries_form(&rig).await;
    let other = talk(&rig).await;
    assert_ne!(id, other);
    let (theo, uma) = (person(&rig, "Theo").await, person(&rig, "Uma").await);
    let_in(&rig, &rig.token, "salaries", &id, &[&theo.actor]).await;
    let at = format!("/api/forms/shop/{id}");
    let (status, read_by_theo) = read(&rig, &theo.token, &at).await;
    assert_eq!((status, &read_by_theo["table"]), (StatusCode::OK, &json!("salaries")), "{read_by_theo}");
    let (status, _) =
        rig.call(Method::GET, "/api/collections/shop/salaries/records", Some(&theo.token), None).await;
    assert_ne!(status, StatusCode::OK, "the table itself still kept from him");
    // Uma is not let in, a key is nobody a form lets in: the same miss as a form not there, of another project, or
    // of no project, and nothing of the table's name.
    let (status, said) = read(&rig, &uma.token, &at).await;
    assert!(status == StatusCode::NOT_FOUND && !said.to_string().contains("salaries"), "{said}");
    let made = key(&rig, &theo.token, &["records"]).await;
    missed(read(&rig, &made, &at).await);
    missed(read(&rig, &theo.token, "/api/forms/shop/form_none").await);
    missed(read(&rig, &theo.token, &format!("/api/forms/nothing/{id}")).await);
}

#[tokio::test]
async fn a_project_called_at_reads_and_sends_its_forms() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.send("/api/projects", json!({ "name": "At", "set_up": false })).await;
    let leads = r#"
blueprint: leads-at
steps:
  leads:
    do: collection.ensure
    with: { name: leads, fields: { name: { type: text, required: true } } }
"#;
    let made = rig.send("/api/apply", json!({ "source": leads, "project": "at", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let form = json!({ "questions": [{ "field": "name", "required": true }] });
    rig.send("/api/collections/at/leads/views", json!({ "name": "Ask", "kind": "form", "form": form })).await;
    let shared = rig.send("/api/collections/at/leads/views/Ask/share", json!({})).await;
    let view = shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Ask").unwrap().clone();
    let id = view["form"]["id"].as_str().unwrap().to_string();
    let path = format!("/api/forms/at/leads/{id}");
    let (status, read) = read(&rig, &rig.token, &path).await;
    assert_eq!((status, &read["project"]), (StatusCode::OK, &json!("at")), "{read}");
    let (status, sent) =
        rig.call(Method::POST, &path, Some(&rig.token), Some(json!({ "answers": { "name": "Ada" } }))).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
}
