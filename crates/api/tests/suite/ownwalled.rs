//! The owner's own commands run behind the wall too (card 759): code that
//! others wrote into a project (a `build.rs`, a Makefile, a test) runs in
//! them. A step the owner applied, and a pipeline's, finds neither the
//! factory's data nor the settings home; it builds with the toolchains
//! found as the factory started, and with what the project's setting
//! (`command-wall`) shows it besides; where the owner said so, the
//! project's owner's commands run with no wall, and the step's log says
//! so; and where no wall can be held, the owner's step runs and says so.
//!
//! The walls are the system's own; where it holds none, a test that needs
//! one says so and holds nothing to it. Unix's alone, as `fenced.rs`.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fenced::{PIPELINE, given_shell, holds_walls, shop};
use crate::kept::person;

/// A stand-in toolchain under the home of whoever runs the factory, where
/// rustup keeps its own: a program that builds by writing what it built
/// where it is run.
const BUILD: &str =
    "echo built > built; if touch \"$HOME/.rustup/written\" 2>/dev/null; then echo wrote-the-toolchain; fi\n";

/// A factory holding the system's walls, whose home has a toolchain in it
/// and a settings home with a session, as the owner's terminal keeps one.
async fn walled(label: &str) -> (Rig, PathBuf) {
    let rig = Rig::with(label, |config, dir| {
        config.walls = None;
        config.user_home = Some(dir.join("home"));
        // Found as the factory starts, as a toolchain of the owner's is.
        let bin = dir.join("home/.rustup/toolchains/stable/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("build"), BUILD).unwrap();
        std::fs::write(dir.join("home/.rustup/credentials.toml"), "token = \"the owner's\"").unwrap();
    })
    .await;
    let settings = rig.dir.join("home/.config").join(brand::ID);
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(settings.join("session.json"), "{\"token\":\"the owner's\"}").unwrap();
    (Rig::owned(rig).await, settings)
}

/// What a step that runs `cmd` in the shop, applied as `token`, finished as.
async fn ran(rig: &Rig, token: &str, cmd: &[String]) -> Value {
    let cmd = cmd.iter().map(|word| format!("{word:?}")).collect::<Vec<_>>().join(", ");
    let source = format!(
        "blueprint: ran\npermissions: [shell]\nsteps:\n  look: {{ do: shell, with: {{ cmd: [{cmd}] }} }}\n"
    );
    let asked = json!({ "source": source, "project": "shop", "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    applied["finished"].clone()
}

/// What the step printed, or why it did not run.
fn printed(finished: &Value) -> Result<String, String> {
    let step = &finished["steps"][0];
    match step["error"].as_str() {
        Some(why) => Err(why.to_string()),
        None => Ok(step["output"]["stdout"].as_str().unwrap_or_default().to_string()),
    }
}

/// What the step's log says of it, as the runner keeps it.
async fn logged(rig: &Rig, finished: &Value) -> String {
    let run = finished["id"].as_str().expect("the run it started");
    let log = rig.read(&format!("/api/runs/{run}/steps/look/log")).await;
    let lines = log["lines"].as_array().cloned().unwrap_or_default();
    lines.iter().filter_map(|line| line["text"].as_str()).collect::<Vec<_>>().join("\n")
}

/// The peek of `fenced.rs`, as `token` runs it in the shop.
async fn peek(rig: &Rig, token: &str, settings: &Path) -> (Value, String) {
    let data = rig.config.data_dir.display().to_string();
    let words = ["sh".into(), "peek.sh".into(), data, settings.display().to_string()];
    let finished = ran(rig, token, &words).await;
    let said = printed(&finished).unwrap_or_else(|why| panic!("{why}"));
    (finished, said)
}

/// The shop's row of what its commands are shown, once it is given.
async fn setting(rig: &Rig) -> String {
    // Given beside a board.
    rig.board("shop").await;
    let given =
        |event: &kernel::Event| event.data["collection"] == "command-wall" && event.data["project"] == "shop";
    rig.event("record.created", given).await;
    let rows = rig.read("/api/collections/shop/command-wall/records").await;
    let row = rows["records"][0].clone();
    assert_eq!(row["data"]["title"], "What its commands are shown", "{rows}");
    assert_eq!((row["data"]["wall"].clone(), row["data"]["toolchains"].clone()), (json!("on"), json!(true)));
    row["id"].as_str().unwrap().to_string()
}

/// Changes the shop's setting as `token`: what was answered.
async fn set(rig: &Rig, token: &str, row: &str, fields: Value) -> (StatusCode, Value) {
    let body = json!({ "fields": fields });
    rig.call(Method::PATCH, &format!("/api/records/{row}"), Some(token), Some(body)).await
}

#[tokio::test]
async fn the_owners_step_runs_behind_the_wall_and_finds_neither_the_data_folder_nor_the_settings_home_but_builds_with_a_toolchain_found()
 {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-ownwalled").await;
    let dir = shop(&rig).await;
    let data = &rig.config.data_dir;

    let (finished, said) = peek(&rig, &rig.token, &settings).await;
    for file in [data.join("installation.secret"), data.join("journal.db"), settings.join("session.json")] {
        assert!(said.contains(&format!("none {}", file.display())), "{said}");
    }
    assert!(said.contains(&format!("home {}", rig.dir.join("home").display())), "{said}");
    assert_eq!(std::fs::read_to_string(dir.join("made-here")).unwrap(), "made\n");
    assert!(!logged(&rig, &finished).await.contains("no wall"));

    // The toolchain found in the home is there, to read: it builds, and
    // writes nothing into it; and the credential beside it is not shown.
    let home = rig.dir.join("home");
    let tool = home.join(".rustup/toolchains/stable/bin/build").display().to_string();
    let built = ran(&rig, &rig.token, &["sh".into(), tool]).await;
    assert_eq!(printed(&built).unwrap(), "", "it could not write the toolchain");
    assert_eq!(std::fs::read_to_string(dir.join("built")).unwrap(), "built\n");
    assert!(!home.join(".rustup/written").exists());
    let credential = home.join(".rustup/credentials.toml").display().to_string();
    let read = ran(&rig, &rig.token, &["cat".into(), credential]).await;
    assert!(!read.to_string().contains("the owner's"), "{read}");

    // Not shown where the setting says not.
    let row = setting(&rig).await;
    let (status, changed) = set(&rig, &rig.token, &row, json!({ "toolchains": false })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let tool = home.join(".rustup/toolchains/stable/bin/build").display().to_string();
    let unbuilt = ran(&rig, &rig.token, &["sh".into(), tool]).await;
    assert!(printed(&unbuilt).is_err(), "{unbuilt}");
}

#[tokio::test]
async fn the_owners_pipeline_runs_its_steps_behind_the_wall() {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-ownwalled-pipeline").await;
    shop(&rig).await;
    let data = &rig.config.data_dir;
    let text = PIPELINE
        .replace("DATA", &data.display().to_string())
        .replace("SETTINGS", &settings.display().to_string());
    let saved =
        json!({ "path": format!("@blueprints/pipelines/{}", brand::text_file("peek")), "content": text });
    rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    let applied = json!({ "blueprint": "std/pipeline", "project": "shop", "params": { "project": "shop" }, "wait": true });
    rig.send("/api/apply", applied).await;
    let row = json!({ "fields": { "pipeline": "pipelines-peek", "on": "hand" } });
    rig.send("/api/collections/shop/triggers/records", row).await;

    let mark = rig.mark();
    rig.send("/api/emit/pipeline.asked", json!({ "project": "shop", "pipeline": "pipelines-peek" })).await;
    let ran = rig.event("peek.ran", |event| event.seq > mark).await;
    let said = ran.data["out"].as_str().unwrap();
    for file in [data.join("installation.secret"), data.join("journal.db"), settings.join("session.json")] {
        assert!(said.contains(&format!("none {}", file.display())), "{said}");
    }
}

#[tokio::test]
async fn a_folder_the_projects_setting_adds_is_shown_to_its_commands_and_one_of_the_factorys_own_is_refused()
{
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-ownwalled-added").await;
    let dir = shop(&rig).await;
    let home = rig.dir.join("home");
    std::fs::create_dir_all(home.join("tools")).unwrap();
    std::fs::write(home.join("tools/version"), "1.2\n").unwrap();
    let cache = rig.dir.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    let script = format!(
        "cat \"$HOME/tools/version\" 2>/dev/null || echo unread; echo cached > {}/kept 2>/dev/null || echo unwritten\n",
        cache.display()
    );
    std::fs::write(dir.join("tools.sh"), script).unwrap();
    let tools = ["sh".to_string(), "tools.sh".to_string()];
    assert_eq!(printed(&ran(&rig, &rig.token, &tools).await).unwrap().trim(), "unread\nunwritten");

    let row = setting(&rig).await;
    let fields = json!({ "reads": ["~/tools"], "changes": [cache.display().to_string()] });
    let (status, changed) = set(&rig, &rig.token, &row, fields).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(printed(&ran(&rig, &rig.token, &tools).await).unwrap().trim(), "1.2");
    assert_eq!(std::fs::read_to_string(cache.join("kept")).unwrap(), "cached\n");

    // A folder is written from the top or from `~`, and never climbs.
    let (status, refused) = set(&rig, &rig.token, &row, json!({ "reads": ["tools"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) = set(&rig, &rig.token, &row, json!({ "reads": ["~/tools/../.config"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // And what is in the factory's own data or the settings home is never shown.
    for kept in [rig.config.data_dir.join("installation.secret"), settings.clone()] {
        let (status, _) = set(&rig, &rig.token, &row, json!({ "reads": [kept.display().to_string()] })).await;
        assert_eq!(status, StatusCode::OK);
        let why = printed(&ran(&rig, &rig.token, &tools).await).unwrap_err();
        assert!(why.contains("never shown to a command"), "{why}");
    }

    // Showing more of the machine takes `shell`: a member who may change
    // the project, and not run commands, cannot.
    let grace = person(&rig, "Grace").await;
    let (status, refused) = set(&rig, &grace.token, &row, json!({ "reads": ["~/tools"] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn where_the_owner_says_a_projects_commands_run_with_no_wall_the_owners_do_and_the_log_says_so_and_nobody_elses()
 {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-ownwalled-open").await;
    shop(&rig).await;
    let data = &rig.config.data_dir;
    let secret = format!("found {}", data.join("installation.secret").display());
    let row = setting(&rig).await;
    let grace = given_shell(&rig, person(&rig, "Grace").await).await;

    // Said by a member who runs commands, it is not the owner's word: the
    // owner's command is walled still, and its log says why.
    let (status, changed) = set(&rig, &grace, &row, json!({ "wall": "off" })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let (finished, said) = peek(&rig, &rig.token, &settings).await;
    assert!(!said.contains(&secret), "{said}");
    let log = logged(&rig, &finished).await;
    assert!(log.contains("run behind its wall: the project's setting") && !log.contains("no wall"), "{log}");

    // Said by the owner, the owner's runs with none, and its log says why.
    for wall in ["on", "off"] {
        let (status, changed) = set(&rig, &rig.token, &row, json!({ "wall": wall })).await;
        assert_eq!(status, StatusCode::OK, "{changed}");
    }
    let (finished, said) = peek(&rig, &rig.token, &settings).await;
    assert!(said.contains(&secret), "{said}");
    let log = logged(&rig, &finished).await;
    assert!(log.contains("run with no wall: the project's setting \"What its commands are shown\""), "{log}");

    // Anybody else's is walled whatever it says.
    let (_, said) = peek(&rig, &grace, &settings).await;
    assert!(!said.contains(&secret), "{said}");

    // On again, the owner's is walled again.
    let (status, changed) = set(&rig, &rig.token, &row, json!({ "wall": "on" })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let (_, said) = peek(&rig, &rig.token, &settings).await;
    assert!(!said.contains(&secret), "{said}");
}

#[tokio::test]
async fn where_no_wall_can_be_held_the_owners_step_runs_with_none_and_its_log_says_so() {
    let rig = Rig::with("api-ownwalled-none", |config, dir| {
        config.walls = Some(api::Walls::Held(dir.join("no-such-holder")));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let dir = shop(&rig).await;
    let (finished, said) = peek(&rig, &rig.token, &rig.dir).await;
    assert!(said.contains(&format!("found {}", rig.config.data_dir.join("installation.secret").display())));
    assert!(dir.join("made-here").exists());
    let log = logged(&rig, &finished).await;
    assert!(log.contains("run with no wall: none can be held here"), "{log}");
}
