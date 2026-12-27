//! Every way to write a list reads JSON before sending a change.
use crate::{Rig, formed::api};
use serde_json::{Value, json};

async fn sprints() -> Rig {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, crate::records::PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig
}

async fn read(rig: &Rig, args: &[&str]) -> Value {
    serde_json::from_str(&rig.run(&[args, &["--json"]].concat()).await.ok()).unwrap()
}

async fn held(rig: &Rig, id: &str) -> Value {
    read(rig, &["record", "show", id]).await["data"].clone()
}

async fn refused(rig: &Rig, table: &str, args: &[&str], field: &str) {
    let rows = async || read(rig, &["record", "list", "shop", table]).await["records"].clone();
    let before = rows().await;
    let half = format!(r#"{field}=["a","b""#);
    let result = rig.run(&[args, &[&half]].concat()).await;
    assert_ne!(result.code, 0, "{args:?}");
    assert!(
        result.err.contains(&format!("{field}=/a,/b"))
            && result.err.contains(&format!(r#"{field}=["/a","/b"]"#)),
        "{}",
        result.err
    );
    assert_eq!(rows().await, before);
}

const ROW: &str = "shop-sprints-1";
const GOALS: &str = r#"goals=["ship, then rest","test"]"#;

#[tokio::test]
async fn record_add_reads_a_list() {
    let rig = sprints().await;
    let add = ["record", "add", "shop", "sprints", "title=First"];
    rig.run(&[&add[..], &[GOALS]].concat()).await.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["ship, then rest", "test"]));
    refused(&rig, "sprints", &add, "goals").await;
}

#[tokio::test]
async fn record_set_reads_a_list_and_keeps_literal_items() {
    let rig = sprints().await;
    rig.run(&["record", "add", "shop", "sprints", "title=First"]).await.ok();
    rig.run(&["record", "set", ROW, GOALS]).await.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["ship, then rest", "test"]));
    refused(&rig, "sprints", &["record", "set", ROW, "title=Other"], "goals").await;
    rig.run(&["record", "set", ROW, GOALS, "--literal"]).await.ok();
    rig.run(&["record", "set", ROW, "goals+=[1,2]"]).await.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!([r#"["ship, then rest","test"]"#, "[1,2]"]));
}

#[tokio::test]
async fn record_batch_reads_a_list() {
    let rig = sprints().await;
    rig.run(&["record", "add", "shop", "sprints", "title=First"]).await.ok();
    let batch = ["record", "batch", "shop", "sprints", ROW];
    rig.run(&[&batch[..], &[GOALS]].concat()).await.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["ship, then rest", "test"]));
    refused(&rig, "sprints", &batch, "goals").await;
}

#[tokio::test]
async fn files_and_standard_input_supply_lists() {
    let rig = sprints().await;
    let file = rig.dir.join("goals.json");
    std::fs::write(&file, "[\"a,b\",\"c\"]\n").unwrap();
    rig.run(&[
        "record",
        "add",
        "shop",
        "sprints",
        "title=First",
        "--file",
        &format!("goals={}", file.display()),
    ])
    .await
    .ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["a,b", "c"]));
    crate::filed::fed(&rig.dir, &rig.url, &["record", "set", ROW, "goals=-"], b"[1,2]\n").await.0.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["1", "2"]));
}

#[tokio::test]
async fn ask_reads_a_list() {
    let rig = sprints().await;
    rig.run(&["record", "add", "shop", "sprints", "title=First"]).await.ok();
    rig.run(&["ask", ROW, GOALS]).await.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["ship, then rest", "test"]));
    refused(&rig, "sprints", &["ask", ROW], "goals").await;
}

#[tokio::test]
async fn board_add_reads_several_record_ids() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    for title in ["One", "Two"] {
        rig.run(&["board", "add", "shop", title]).await.ok();
    }
    let add = ["board", "add", "shop", "Three", "--field"];
    rig.run(&[&add[..], &[r#"after=["shop-1","shop-2"]"#]].concat()).await.ok();
    assert_eq!(held(&rig, "shop-3").await["after"], json!(["shop-1", "shop-2"]));
    refused(&rig, "board", &add, "after").await;
}

#[tokio::test]
async fn board_set_reads_labels() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "One"]).await.ok();
    rig.run(&["board", "set", "shop-1", r#"labels=["a,b","c"]"#]).await.ok();
    assert_eq!(held(&rig, "shop-1").await["labels"], json!(["a,b", "c"]));
    refused(&rig, "board", &["board", "set", "shop-1", "title=Other"], "labels").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn form_send_reads_a_list() {
    let rig = sprints().await;
    let form = json!({"title":"Plan","questions":[{"field":"title","required":true},{"field":"goals"}]});
    api(
        &rig,
        "POST",
        "/api/collections/shop/sprints/views",
        json!({"name":"Plan","kind":"form","form":form}),
    )
    .await;
    let shared = api(&rig, "POST", "/api/collections/shop/sprints/views/Plan/share", json!({})).await;
    let view = shared["views"].as_array().unwrap().iter().find(|v| v["name"] == "Plan").unwrap();
    let id = view["form"]["id"].as_str().unwrap();
    rig.run(&["form", "senders", "shop", id, "members"]).await.ok();
    let send = ["form", "send", "shop", id, "title=First"];
    rig.run(&[&send[..], &[GOALS]].concat()).await.ok();
    assert_eq!(held(&rig, ROW).await["goals"], json!(["ship, then rest", "test"]));
    refused(&rig, "sprints", &send, "goals").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_fleet_takes_reads_as_a_list() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    let row = "shop-agents-2";
    crate::fleets::set(&rig, row, &[r#"reads=["/opt/a","/opt/b"]"#]).await;
    assert_eq!(held(&rig, row).await["reads"], json!(["/opt/a", "/opt/b"]));
}
