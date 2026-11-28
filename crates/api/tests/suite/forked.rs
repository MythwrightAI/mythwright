//! A project's fork of a blueprint that ships, over HTTP: what it was
//! forked from is kept as it is made and forgotten as it is taken away,
//! each said; its summary says what it was forked from, where it differs
//! and how the default has moved since, whatever the program ships by
//! then; one an earlier program made says only what its texts show; and
//! none of it is handed to whoever may not read the project's files.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const OWN: &str = "/api/projects/shop/own";

/// A package whose blueprint says its version, with `more` among its steps.
fn package(version: u32, more: &str) -> String {
    format!(
        "extension: reach\ntitle: Reach\nblueprints:\n  round: |\n    blueprint: reach/round\n    version: {version}\n    \
         params:\n      tone: {{ type: string, default: plain }}\n    steps:\n      made: {{ do: noop }}\n{more}"
    )
}

/// A factory with the package's first version installed and a project.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/extensions", json!({ "source": package(1, "") })).await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig
}

/// Every line of a summary's part of this kind, those under others among them.
fn lines(summary: &Value, kind: &str) -> Vec<String> {
    fn all(lines: &Value, found: &mut Vec<String>) {
        for line in lines.as_array().into_iter().flatten() {
            found.push(line["text"].as_str().unwrap_or_default().to_string());
            all(&line["under"], found);
        }
    }
    let parts = summary["parts"].as_array().cloned().unwrap_or_default();
    let mut found = Vec::new();
    for part in parts.iter().filter(|part| part["kind"] == kind) {
        all(&part["lines"], &mut found);
    }
    found
}

async fn write(rig: &Rig, path: &str, text: &str) {
    let body = json!({ "path": path, "content": text });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn words_a_blueprint_links_are_forked_under_their_own_name_where_they_are_read_and_said_as_words() {
    let rig = shop().await;
    let name = "std/prompts/lane-round.md";
    let ships = rig.node().app.engine.library().shipped(name, Some("shop")).unwrap();
    let made = rig.send(OWN, json!({ "blueprint": name })).await;
    // Under its own name, which is where a project's own words are read: never as a blueprint's file.
    let file = format!("@blueprints/{name}");
    assert_eq!(made["path"], json!(file), "{made}");
    let place = rig.placed("shop");
    assert_eq!(std::fs::read_to_string(place.join(name)).unwrap(), ships);
    assert!(!place.join(brand::blueprint_file(name)).exists());
    // Words say no version, whatever a line of them looks like, and are the same as what ships.
    assert!(made["version"].is_null() && made["origin"]["version"].is_null(), "{made}");
    assert_eq!(made["differs"]["same"], true, "{made}");
    assert_eq!(made["differs"]["changed"], json!([]), "{made}");
    let said = rig.event("project.forked", |event| event.data["blueprint"] == name).await;
    assert_eq!(said.data["path"], json!(file));

    // Changed: what runs in the project reads the project's words, and the fork says that they changed.
    let text = ships.replace("${why}", "${why} Be brief.\n\n${tone}");
    write(&rig, &file, &text).await;
    assert_eq!(rig.node().app.engine.library().load(name, Some("shop")).as_deref(), Some(text.as_str()));
    let say = rig.send(OWN, json!({ "blueprint": name, "say": true })).await;
    assert_eq!(say["path"], json!(file), "{say}");
    assert_eq!(say["differs"]["same"], false, "{say}");
    // The fork set against what ships, as its summary sets it against what it was forked from.
    assert_eq!(say["differs"]["changed"], json!(["its words changed", "the blank `${tone}` is new"]));
    assert!(say["differs"]["was"].is_null() && say["differs"]["now"].is_null(), "{say}");
    let parts = json!({ "parts": say["said"] });
    assert_eq!(lines(&parts, "differs"), ["Its words changed.", "The blank `${tone}` is new."], "{say}");
    assert!(lines(&parts, "moved").is_empty(), "what ships is what it was forked from: {say}");
    assert!(lines(&parts, "back")[0].contains("What the fork's text says is then gone"), "{say}");

    // A line laid out another way is other words, not the same text laid out.
    write(&rig, &file, &ships.replacen("\n\n", "\n", 1)).await;
    let say = rig.send(OWN, json!({ "blueprint": name, "say": true })).await;
    assert_eq!(say["differs"]["same"], false, "{say}");
    assert_eq!(lines(&json!({ "parts": say["said"] }), "differs"), ["Its words changed."], "{say}");

    // Given back as a blueprint's fork is: refused while it says other words, then taken away.
    let asked = json!({ "blueprint": name, "back": true });
    let (status, kept) = rig.call(Method::POST, OWN, Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{kept}");
    let back = rig.send(OWN, json!({ "blueprint": name, "back": true, "force": true })).await;
    assert_eq!(back["removed"], json!(file), "{back}");
    assert!(!place.join(name).exists());
    assert!(rig.node().app.engine.forked_from("shop", name).await.is_none());
    assert_eq!(rig.node().app.engine.library().load(name, Some("shop")), Some(ships));
}
