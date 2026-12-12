//! A command run for anybody but the factory's owner is run behind a wall:
//! a blueprint's `shell` step and a pipeline's find neither the factory's
//! data (the installation's secret, which signs in as the owner) nor the
//! settings home of whoever runs the daemon, and nor does the owner's own
//! (card 759); a key made with no scopes said cannot run
//! commands; and where no wall can be held, nobody but the owner runs one.
//!
//! The walls here are the system's own, as a factory's are when nobody
//! says otherwise; where the system holds none, a test that needs one
//! says so and holds nothing to it. Unix's alone: what the steps run are
//! lines of its shell, and nothing holds a wall on Windows.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::person;

/// What a step runs to say what it finds: the installation's secret and
/// the journal in the data folder (`$1`), the session in the settings
/// home (`$2`), and where its home is. It leaves a file where it works.
pub(crate) const PEEK: &str = "for file in \"$1/installation.secret\" \"$1/journal.db\" \"$2/session.json\"; do \
  if [ -e \"$file\" ]; then echo \"found $file\"; else echo \"none $file\"; fi; done; \
  echo \"home $HOME\"; echo made > made-here\n";

/// A factory holding the system's walls, with a settings home of its own
/// that has a session in it, as the owner's terminal keeps one.
pub(crate) async fn walled(label: &str) -> (Rig, PathBuf) {
    let rig = Rig::with(label, |config, dir| {
        config.walls = None;
        config.user_home = Some(dir.join("home"));
    })
    .await;
    let settings = rig.dir.join("home/.config").join(brand::ID);
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(settings.join("session.json"), "{\"token\":\"the owner's\"}").unwrap();
    (Rig::owned(rig).await, settings)
}

/// A shop whose folder has the script that peeks: its folder.
pub(crate) async fn shop(rig: &Rig) -> PathBuf {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    std::fs::write(dir.join("peek.sh"), PEEK).unwrap();
    dir
}

/// A step that peeks, as `token` applies it in the shop: what it printed,
/// or why it did not run.
async fn peek(rig: &Rig, token: &str, settings: &Path) -> Result<String, String> {
    let source = format!(
        "blueprint: peek\npermissions: [shell]\nsteps:\n  look: {{ do: shell, with: {{ cmd: [sh, peek.sh, {}, {}] }} }}\n",
        rig.config.data_dir.display(),
        settings.display()
    );
    let asked = json!({ "source": source, "project": "shop", "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let step = &applied["finished"]["steps"][0];
    match step["error"].as_str() {
        Some(why) => Err(why.to_string()),
        None => Ok(step["output"]["stdout"].as_str().unwrap_or_default().to_string()),
    }
}

pub(crate) fn holds_walls() -> bool {
    match api::Walls::system().can() {
        Ok(()) => true,
        Err(why) => {
            println!("skipped: this system holds no wall ({why})");
            false
        }
    }
}

/// Grace, a member, given `shell` by the owner.
pub(crate) async fn grace_with_shell(rig: &Rig) -> String {
    given_shell(rig, person(rig, "Grace").await).await
}

/// `who` given `shell` by the owner: their session.
pub(crate) async fn given_shell(rig: &Rig, who: crate::kept::Person) -> String {
    let grace = who;
    let id = grace.actor.trim_start_matches("user:");
    let given = format!("/api/accounts/{id}/given/shell");
    let (status, answer) = rig.call(Method::PUT, &given, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    grace.token
}

#[tokio::test]
async fn a_members_shell_step_runs_behind_a_wall_and_finds_neither_the_factorys_data_nor_the_settings_home() {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-fenced").await;
    let dir = shop(&rig).await;
    let data = &rig.config.data_dir;

    // A member does not run commands until the owner gives her that.
    let grace = person(&rig, "Grace").await;
    let refused = peek(&rig, &grace.token, &settings).await.unwrap_err();
    assert!(refused.contains("may not use `shell`"), "{refused}");
    let grace = given_shell(&rig, grace).await;

    let said = peek(&rig, &grace, &settings).await.unwrap();
    for file in [data.join("installation.secret"), data.join("journal.db"), settings.join("session.json")] {
        assert!(said.contains(&format!("none {}", file.display())), "{said}");
    }
    assert!(said.contains(&format!("home {}", rig.dir.join("home").display())), "{said}");
    // It worked where it was to: in its project's folder.
    assert_eq!(std::fs::read_to_string(dir.join("made-here")).unwrap(), "made\n");
    // And left nothing in the home of whoever runs the daemon.
    assert!(!rig.dir.join("home/made-here").exists());

    // The owner's own step is walled too (card 759, `ownwalled.rs`): code
    // that others wrote into the project runs in it.
    let said = peek(&rig, &rig.token, &settings).await.unwrap();
    assert!(said.contains(&format!("none {}", data.join("installation.secret").display())), "{said}");
    assert!(said.contains(&format!("none {}", settings.join("session.json").display())), "{said}");
}

/// A pipeline of the project's own that peeks, and says what it found.
pub(crate) const PIPELINE: &str = "blueprint: pipelines-peek
description: Say what it finds.
permissions: [shell, projects:read]

steps:
  look:
    do: shell
    with: { cmd: [sh, peek.sh, DATA, SETTINGS] }

  said:
    needs: [look]
    do: emit
    with: { topic: peek.ran, out: \"${steps.look.out.stdout}\" }
";

#[tokio::test]
async fn a_members_pipeline_runs_its_steps_behind_a_wall_that_shows_nothing_of_the_factorys_own() {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-fenced-pipeline").await;
    shop(&rig).await;
    let data = &rig.config.data_dir;
    let grace = grace_with_shell(&rig).await;
    let as_grace = |method: Method, path: &str, body: Value| {
        let (rig, grace, path) = (&rig, grace.clone(), path.to_string());
        async move {
            let (status, answer) = rig.call(method, &path, Some(&grace), Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{path}: {answer}");
            answer
        }
    };
    let text = PIPELINE
        .replace("DATA", &data.display().to_string())
        .replace("SETTINGS", &settings.display().to_string());
    let saved =
        json!({ "path": format!("@blueprints/pipelines/{}", brand::text_file("peek")), "content": text });
    as_grace(Method::PUT, "/api/projects/shop/file", saved).await;
    let applied = json!({ "blueprint": "std/pipeline", "project": "shop", "params": { "project": "shop" }, "wait": true });
    as_grace(Method::POST, "/api/apply", applied).await;
    let row = json!({ "fields": { "pipeline": "pipelines-peek", "on": "hand" } });
    as_grace(Method::POST, "/api/collections/shop/triggers/records", row).await;

    let mark = rig.mark();
    as_grace(
        Method::POST,
        "/api/emit/pipeline.asked",
        json!({ "project": "shop", "pipeline": "pipelines-peek" }),
    )
    .await;
    let ran = rig.event("peek.ran", |event| event.seq > mark).await;
    let said = ran.data["out"].as_str().unwrap();
    for file in [data.join("installation.secret"), data.join("journal.db"), settings.join("session.json")] {
        assert!(said.contains(&format!("none {}", file.display())), "{said}");
    }
}

#[tokio::test]
async fn a_key_made_with_no_scopes_does_not_run_commands_and_one_asked_for_shell_by_name_does() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let unsaid = rig.send("/api/credentials", json!({ "name": "script" })).await;
    let scopes: Vec<&str> = unsaid["scopes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(!scopes.contains(&"shell") && scopes.contains(&"blueprints"), "{unsaid}");
    let token = unsaid["token"].as_str().unwrap();
    let refused = peek(&rig, token, &rig.dir).await.unwrap_err();
    assert!(refused.contains("may not use `shell`"), "{refused}");

    let asked = json!({ "name": "builds", "scopes": ["shell", "blueprints", "projects"] });
    let named = rig.send("/api/credentials", asked).await;
    let said = peek(&rig, named["token"].as_str().unwrap(), &rig.dir).await.unwrap();
    assert!(said.contains("home "), "{said}");
}

#[tokio::test]
async fn where_no_wall_can_be_held_a_members_command_is_not_run_and_the_owners_is() {
    let rig = Rig::with("api-fenced-none", |config, dir| {
        config.walls = Some(api::Walls::Held(dir.join("no-such-holder")));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let dir = shop(&rig).await;
    let grace = grace_with_shell(&rig).await;

    let refused = peek(&rig, &grace, &rig.dir).await.unwrap_err();
    assert!(refused.starts_with("A command run for Grace is run behind a wall"), "{refused}");
    assert!(refused.contains(&format!("{} up --walls off", brand::CLI)), "{refused}");
    assert!(!dir.join("made-here").exists());

    peek(&rig, &rig.token, &rig.dir).await.unwrap();
    assert!(dir.join("made-here").exists());
}

/// A service that peeks as it starts and then idles, and is healthy only
/// while the installation's secret is not there for its check to find.
const SERVED: &str = "blueprint: peek-served
permissions: [shell, fleet]
steps:
  up:
    do: service.start
    with: { name: peeking, cmd: [sh, -c, \"sh peek.sh DATA SETTINGS > seen; exec sleep 600\"], restart: never, health: { cmd: \"test ! -e DATA/installation.secret\", interval: 100ms } }
  well:
    needs: [up]
    do: service.wait_healthy
    with: { service: peeking, timeout: 30s }
";

#[tokio::test]
async fn a_members_service_and_its_health_check_run_behind_a_wall() {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-fenced-served").await;
    let dir = shop(&rig).await;
    let data = &rig.config.data_dir;
    let grace = grace_with_shell(&rig).await;
    let source = SERVED
        .replace("DATA", &data.display().to_string())
        .replace("SETTINGS", &settings.display().to_string());
    let asked = json!({ "source": source, "project": "shop", "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&grace), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    let finished = applied["finished"].clone();
    rig.send(&format!("/api/processes/{instance}/stop"), json!({})).await;
    // Healthy: its check found no secret, which is there for the owner.
    assert_eq!(finished["status"], "ok", "{finished}");
    let seen = std::fs::read_to_string(dir.join("seen")).unwrap();
    for file in [data.join("installation.secret"), settings.join("session.json")] {
        assert!(seen.contains(&format!("none {}", file.display())), "{seen}");
    }
}
