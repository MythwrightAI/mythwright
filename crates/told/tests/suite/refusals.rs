//! An ask distinguishes a bad value, no readers and no eligible writer.
use crate::{Rig, agent};
use kernel::{ErrorKind, Principal};
use serde_json::{Value, json};
use studio::collections::Spec;
use told::{Asks, Came};

async fn workers(private: bool) -> (Rig, String) {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &rig.ada).await.unwrap();
    rig.studio.identity.name_member("shop", &rig.grace.actor(), &rig.ada).await.unwrap();
    let fields = json!({"holds":{"type":"list","takes":"each"}});
    let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
    spec.takes = Some("agents:write".into());
    spec.reads = private.then(|| "private:staff".into());
    rig.studio.collections.ensure("shop", "workers", spec, None, &rig.ada).await.unwrap();
    let data = json!({"holds":["board:read"]}).as_object().unwrap().clone();
    let row = rig.studio.records.add("shop", "workers", data, &rig.ada, None).await.unwrap();
    (rig, row.id)
}

async fn ask(rig: &Rig, row: &str, by: &Principal, holds: Value) -> kernel::Result<Came> {
    let fields = json!({"holds":holds}).as_object().unwrap().clone();
    Asks::new(&rig.journal, &rig.studio).ask(by, row, fields, "", None, Value::Null).await
}

#[tokio::test]
async fn an_unknown_scope_is_invalid_for_both_an_ask_and_a_direct_edit() {
    let (rig, row) = workers(true).await;
    let holds = json!(["board:raed"]);
    let refused = ask(&rig, &row, &reader(&rig), holds.clone()).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid, "{refused:?}");
    assert!(
        refused.message.contains("`board:raed` is not a scope")
            && refused.message.contains("api GET /api/meta")
    );
    let fields = json!({"holds":holds}).as_object().unwrap().clone();
    let edit = rig.studio.records.update(&row, fields, &rig.ada, None).await.unwrap_err();
    assert_eq!(edit.kind, ErrorKind::Invalid);
    assert_eq!(edit.message, refused.message);
}

#[tokio::test]
async fn the_nearest_readers_missing_scope_is_named_without_saying_who_or_what_they_hold() {
    let (rig, row) = workers(false).await;
    let by = agent("helper", &["records"]);
    // Only the owner holds shell. Even the owner has http:send, not the whole area.
    let refused = ask(&rig, &row, &by, json!(["shell", "http"])).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied);
    assert!(
        refused.message.contains("nobody here may make this change") && refused.message.contains("`http`"),
        "{refused:?}"
    );
    for hidden in ["Ada", "Grace", "shell", "http:send", "read the record"] {
        assert!(!refused.message.contains(hidden), "{refused:?}");
    }
    assert!(rig.events("record.asked").await.is_empty());
}

// Ada asking through a key that can read the table but cannot change agents.
fn reader(rig: &Rig) -> Principal {
    let mut by = rig.ada.clone();
    by.scopes.retain(|s| s != "agents");
    by
}

#[tokio::test]
async fn nobody_else_can_read_the_private_table() {
    let (rig, row) = workers(true).await;
    let refused = ask(&rig, &row, &reader(&rig), json!(["projects:read"])).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied);
    assert!(refused.message.contains("nobody else here may read the record"), "{refused:?}");
    assert!(!refused.message.contains("Grace"));
}

#[tokio::test]
async fn a_member_who_opens_the_project_can_be_asked() {
    let (rig, row) = workers(false).await;
    let came = ask(&rig, &row, &reader(&rig), json!(["projects:read"])).await.unwrap();
    let Came::Asked(ask) = came else { panic!("{came:?}") };
    assert_eq!(ask.named, [rig.grace.actor()]);
}

#[tokio::test]
async fn a_refusal_does_not_describe_a_private_table_the_change_points_to() {
    let (rig, worker) = workers(true).await;
    let fields = json!({
        "title": {"type": "text"},
        "worker": {"type": "record", "of": "workers"}
    });
    let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
    spec.takes = Some("agents:write".into());
    rig.studio.collections.ensure("shop", "jobs", spec, None, &rig.ada).await.unwrap();
    let data = json!({"title":"Task"}).as_object().unwrap().clone();
    let row = rig.studio.records.add("shop", "jobs", data, &rig.ada, None).await.unwrap();
    let fields = json!({"worker":worker}).as_object().unwrap().clone();
    let mut by = reader(&rig);
    by.scopes.retain(|scope| scope != "private");
    let refused = Asks::new(&rig.journal, &rig.studio)
        .ask(&by, &row.id, fields, "", None, Value::Null)
        .await
        .unwrap_err();
    assert!(refused.message.contains("read the record it names"), "{refused:?}");
    for hidden in ["workers", "private:staff", "Ada", "Grace"] {
        assert!(!refused.message.contains(hidden), "{refused:?}");
    }
}
