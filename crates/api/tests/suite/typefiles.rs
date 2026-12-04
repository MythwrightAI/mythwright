//! A type as a file of the application project (card 865, G4): written as the type is kept, read back where a person
//! or an agent writes it, taken where it reads and refused by its line where it does not; and a factory with no
//! application project keeps its types all the same.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

/// A new factory that gives its workspace, signed in as its owner.
async fn new_factory() -> Rig {
    let mut rig = Rig::with("api-typefiles", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig
}

async fn write(rig: &Rig, application: &str, path: &str, text: &str) {
    let body = json!({ "path": path, "content": text });
    let at = format!("/api/projects/{application}/file");
    let (status, answer) = rig.call(Method::PUT, &at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

fn experiment(version: i64) -> serde_json::Value {
    json!({
        "name": "experiment", "version": version,
        "fields": { "title": { "type": "text", "required": true } },
    })
}

#[tokio::test]
async fn a_type_is_its_file_in_the_application_project_and_a_file_written_there_is_read_back_or_refused_by_its_line()
 {
    let rig = new_factory().await;
    let application =
        rig.read("/api/parts").await["application"].as_str().expect("an application").to_string();
    let folder = std::path::PathBuf::from(
        rig.read(&format!("/api/projects/{application}")).await["path"].as_str().unwrap(),
    );
    let (status, saved) =
        rig.call(Method::PUT, "/api/types/experiment", Some(&rig.token), Some(experiment(1))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let file = folder.join("types/experiment.toml");
    let text = std::fs::read_to_string(&file).expect("the type's file");
    assert!(
        text.contains("name = \"experiment\"\nversion = 1\n") && text.contains("[fields.title]\n"),
        "{text}"
    );

    // Written by hand at its next version, with a field more, it is taken.
    let mark = rig.mark();
    let more = text.replace("version = 1", "version = 2") + "\n[fields.result]\ntype = \"text\"\n";
    write(&rig, &application, "types/experiment.toml", &more).await;
    let taken = rig.event("type.saved", |event| event.seq > mark && event.data["version"] == 2).await;
    assert_eq!(taken.data["name"], "experiment");
    let kept = rig.read("/api/types/experiment").await;
    assert_eq!(kept["type"]["fields"]["result"], json!({ "type": "text" }), "{kept}");

    // A wrong line is refused by its line, and the kept type stands.
    let mark = rig.mark();
    let wrong = more.replace("version = 2", "version = 3").replace("type = \"text\"\n", "type = \"texts\"\n");
    write(&rig, &application, "types/experiment.toml", &wrong).await;
    let refused = rig.event("type.refused", |event| event.seq > mark).await;
    let why = refused.data["why"].as_str().unwrap().to_string();
    let line = wrong.lines().position(|line| line.starts_with("[fields.result]")).unwrap() + 1;
    assert!(why.starts_with(&format!("line {line}: the field `result` is a `texts`")), "{why}");
    assert_eq!(rig.read("/api/types/experiment").await["type"]["version"], 2);
}

#[tokio::test]
async fn a_factory_with_no_application_project_keeps_its_types_alone() {
    let rig = Rig::new().await;
    assert!(rig.read("/api/parts").await["application"].is_null());
    let (status, saved) =
        rig.call(Method::PUT, "/api/types/experiment", Some(&rig.token), Some(experiment(1))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(rig.read("/api/types").await["types"][0]["name"], "experiment");
}
