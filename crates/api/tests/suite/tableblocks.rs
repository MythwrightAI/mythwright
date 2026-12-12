//! A table on a page (card 905, B2), over HTTP: the doors from a part's row to its part and back, each answering
//! "nothing there", as a page that is not there, to whoever may not read the table, for a private table (which has no
//! row), a part gone and an id that is no part's row.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{PATIENCE, Rig};

async fn table(rig: &Rig, project: &str, name: &str, more: &str) {
    let text = format!(
        "blueprint: {name}-table\nsteps:\n  made:\n    do: collection.ensure\n    with: {{ name: {name}{more}, fields: {{ title: {{ type: text, required: true }} }} }}\n"
    );
    let applied = rig.send("/api/apply", json!({ "source": text, "project": project, "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// The row of `project`'s table `name`, once the keeper made it.
async fn row_of(rig: &Rig, project: &str, name: &str) -> String {
    let mut heard = rig.follow("record.created");
    let waited = tokio::time::timeout(PATIENCE, async {
        loop {
            let (status, found) = rig.get(&format!("/api/collections/{project}/{name}/page")).await;
            if status == StatusCode::OK {
                return found["page"].as_str().unwrap().to_string();
            }
            heard.next().await.unwrap();
        }
    });
    waited.await.unwrap_or_else(|_| panic!("no row for {project}/{name}"))
}

async fn as_key(rig: &Rig, token: &str, path: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, path, Some(token), None).await
}

#[tokio::test]
async fn a_tables_row_and_its_part_are_found_both_ways_by_whoever_may_read_the_table_and_by_nobody_else() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    table(&rig, "shop", "customers", "").await;
    table(&rig, "shop", "secrets", ", reads: private:shop").await;
    let first = rig.send("/api/pages", json!({ "title": "Notes" })).await["id"].as_str().unwrap().to_string();
    let row = row_of(&rig, "shop", "customers").await;
    let part = rig.read(&format!("/api/pages/{row}/part")).await;
    assert_eq!(
        (part["page"].clone(), part["project"].clone(), part["table"].clone(), part["name"].clone()),
        (json!(row), json!("shop"), json!("customers"), json!("customers")),
        "{part}"
    );
    // A private table has no row: nothing there.
    let (status, _) = rig.get("/api/collections/shop/secrets/page").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A page that is no part's row is no part.
    let (status, none) = rig.get(&format!("/api/pages/{first}/part")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{none}");
    let (status, nothing) = rig.get("/api/pages/@-topics-999/part").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{nothing}");
    for said in [&none, &nothing] {
        assert!(
            said["error"]["message"].as_str().is_some_and(|said| said.contains("there is no page")),
            "{said}"
        );
    }
    // A reader who may not read records is told nothing more of a row than of a page that is not there.
    let made = rig.send("/api/credentials", json!({ "name": "boarder", "scopes": ["board:read"] })).await;
    let token = made["token"].as_str().unwrap();
    let (status, kept) = as_key(&rig, token, &format!("/api/pages/{row}/part")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{kept}");
    assert!(!kept.to_string().contains("customers"), "{kept}");
    let (status, kept) = as_key(&rig, token, "/api/collections/shop/customers/page").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{kept}");
    // A reader who may: found.
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let (status, found) =
        as_key(&rig, made["token"].as_str().unwrap(), &format!("/api/pages/{row}/part")).await;
    assert_eq!((status, found["table"].clone()), (StatusCode::OK, json!("customers")), "{found}");
}
