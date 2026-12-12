//! A run read alone says of each of its steps whether it wrote anything
//! to its log (`logged`), so that a run's page offers a step's log only
//! where there is one and reads none to learn so (card 899); and a step
//! that wrote a row hands back the row, which the page names and links.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

/// A table made, a line said to the log, and a row added to the table.
const WRITES: &str = r#"
blueprint: writes
permissions: [projects, records]
steps:
  notes:
    do: collection.ensure
    with: { name: notes, fields: { title: { type: text, required: true } } }
  said: { do: log, with: { message: "one line, said" } }
  row: { needs: [notes], do: record.add, with: { collection: notes, fields: { title: First } } }
"#;

#[tokio::test]
async fn a_run_read_alone_says_which_of_its_steps_wrote_to_their_logs_and_the_row_a_step_wrote() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": WRITES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let run = applied["finished"]["id"].as_str().unwrap().to_string();

    let (status, read) = rig.call(Method::GET, &format!("/api/runs/{run}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let step = |name: &str| {
        read["steps"].as_array().unwrap().iter().find(|one| one["step"] == name).cloned().unwrap()
    };
    assert_eq!(step("said")["logged"], json!(true), "{read}");
    for quiet in ["notes", "row"] {
        assert_eq!(step(quiet)["logged"], json!(false), "{quiet}: {read}");
    }
    // What the row step gave is the row it wrote: its id, project and table, and when it was made.
    let row = step("row")["output"].clone();
    assert_eq!(
        (&row["project"], &row["collection"], &row["data"]["title"]),
        (&json!("shop"), &json!("notes"), &json!("First")),
        "{read}"
    );
    assert!(row["id"].as_str().is_some_and(|id| id.starts_with("shop-notes-")), "{read}");
    assert!(row["created"].as_i64().unwrap() >= step("row")["started"].as_i64().unwrap(), "{read}");

    // Listed, a run's steps say nothing of their logs: only a run read alone looks.
    let (_, listed) = rig
        .call(
            Method::GET,
            &format!("/api/runs?instance={}", applied["instance"].as_str().unwrap()),
            Some(&rig.token),
            None,
        )
        .await;
    let listed =
        listed["runs"].as_array().unwrap().iter().find(|one| one["id"] == run.as_str()).cloned().unwrap();
    assert!(
        listed["steps"].as_array().is_none_or(|steps| steps.iter().all(|one| one.get("logged").is_none())),
        "{listed}"
    );
}
