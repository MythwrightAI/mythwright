//! What you sent (card 1028, F9): a sender reads their own sends of a form, from the `form.sent` said to them alone,
//! and nobody else reads anything of them there: not another sender, not the owner who may read every row, not an
//! agent and not a key.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::forms::{let_in, missed, rows, salaries_form, send, shop, talk};
use crate::kept::{key, person};

async fn sent(rig: &Rig, token: &str, table: &str, id: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, &format!("/api/forms/shop/{table}/{id}/sent"), Some(token), None).await
}

/// Each send's answers, newest first.
fn answers((status, said): (StatusCode, Value)) -> Vec<Value> {
    assert_eq!(status, StatusCode::OK, "{said}");
    said["sent"].as_array().unwrap().iter().map(|one| one["answers"].clone()).collect()
}

#[tokio::test]
async fn a_sender_reads_what_they_sent_and_nobody_else_reads_any_of_it() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let (theo, mira) = (person(&rig, "Theo").await, person(&rig, "Mira").await);
    let_in(&rig, &rig.token, "leads", &id, &["members"]).await;
    for answers in
        [json!({ "name": "Ada", "budget": 1200 }), json!({ "name": "Bo", "email": "bo@example.com" })]
    {
        let (status, said) = send(&rig, &theo.token, "leads", &id, answers).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let (status, said) = send(&rig, &mira.token, "leads", &id, json!({ "name": "Cy" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Theo reads his two, newest first, as he sent them, each with when.
    let (status, his) = sent(&rig, &theo.token, "leads", &id).await;
    assert_eq!(
        answers((status, his.clone())),
        [json!({ "name": "Bo", "email": "bo@example.com" }), json!({ "name": "Ada", "budget": 1200 })]
    );
    assert!(his["sent"][0]["at"].as_i64().unwrap() >= his["sent"][1]["at"].as_i64().unwrap(), "{his}");
    assert_eq!(his["more"], false, "{his}");
    // Mira reads hers alone; the owner, who may read every row and sent none, reads none.
    assert_eq!(answers(sent(&rig, &mira.token, "leads", &id).await), [json!({ "name": "Cy" })]);
    assert!(answers(sent(&rig, &rig.token, "leads", &id).await).is_empty());
    // Nor is the owner told anybody's `form.sent` as events: what is here is no more than they could read there.
    let (_, heard) =
        rig.call(Method::GET, "/api/events/recent?topics=form.sent", Some(&rig.token), None).await;
    assert_eq!(heard["events"], json!([]), "{heard}");
    // A row changed since is not what was sent: what is read is the send, never the row.
    let row = rig.read("/api/collections/shop/leads/records").await["records"][0]["id"].clone();
    let path = format!("/api/records/{}", row.as_str().unwrap());
    let (status, said) = rig
        .call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": { "name": "Changed" } })))
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(rows(&rig, "leads").await.iter().filter(|row| row["name"] == "Changed").count(), 1);
    let again = answers(sent(&rig, &theo.token, "leads", &id).await);
    assert!(!json!(again).to_string().contains("Changed"), "{again:?}");
    // A key of Theo's, an agent, and a form or table not there are the form's one miss.
    missed(sent(&rig, &key(&rig, &theo.token, &["records"]).await, "leads", &id).await);
    let invited = rig
        .send("/api/agent/invite", json!({ "name": "walls", "project": "shop", "template": "helper" }))
        .await;
    let (_, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    missed(sent(&rig, joined["token"].as_str().unwrap(), "leads", &id).await);
    missed(sent(&rig, &theo.token, "leads", "form_none").await);
    missed(sent(&rig, &theo.token, "nothing", &id).await);
}

#[tokio::test]
async fn a_sender_who_may_not_read_a_private_table_reads_what_they_sent_and_one_the_form_lets_in_no_longer_reads_none()
 {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = salaries_form(&rig).await;
    let (theo, mira) = (person(&rig, "Theo").await, person(&rig, "Mira").await);
    let_in(&rig, &rig.token, "salaries", &id, &[&theo.actor]).await;
    let (status, said) =
        send(&rig, &theo.token, "salaries", &id, json!({ "name": "Ada", "figure": 9 })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, said) =
        rig.call(Method::GET, "/api/collections/shop/salaries/records", Some(&theo.token), None).await;
    assert_ne!(status, StatusCode::OK, "{said}");
    let (status, read) = sent(&rig, &theo.token, "salaries", &id).await;
    assert_eq!(answers((status, read.clone())), [json!({ "name": "Ada", "figure": 9 })]);
    let mut keys: Vec<&String> = read["sent"][0].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["answers", "at", "seq"], "nothing of the row: {read}");
    // Somebody the form does not let in is told the one sentence, as a send is.
    missed(sent(&rig, &mira.token, "salaries", &id).await);
    let_in(&rig, &rig.token, "salaries", &id, &[&mira.actor]).await;
    missed(sent(&rig, &theo.token, "salaries", &id).await);
}

#[tokio::test]
async fn what_was_sent_is_read_a_page_at_a_time_from_before_a_place() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let id = talk(&rig).await;
    let most = 50;
    for nth in 0..=most {
        let (status, said) =
            send(&rig, &rig.token, "leads", &id, json!({ "name": format!("Lead {nth}") })).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let (status, first) = sent(&rig, &rig.token, "leads", &id).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let page = first["sent"].as_array().unwrap();
    assert_eq!(
        (page.len(), &first["more"], &page[0]["answers"]["name"]),
        (most, &json!(true), &json!("Lead 50"))
    );
    let last = page[most - 1]["seq"].as_u64().unwrap();
    let path = format!("/api/forms/shop/leads/{id}/sent?before={last}");
    let (status, older) = rig.call(Method::GET, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{older}");
    assert_eq!(answers((status, older.clone())), [json!({ "name": "Lead 0" })]);
    assert_eq!(older["more"], false, "{older}");
}
