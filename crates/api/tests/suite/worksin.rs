//! Which folder a project's command says that it works in (`cwd`) shows it
//! nothing of the machine: a member given `shell` who opens one project
//! reaches no other by naming its folder, nor the home or the factory's
//! data; a folder the project's setting names is worked in, as the setting
//! has it; and the owner's command is held the same, unless the owner said
//! that theirs run with no wall.
//!
//! Every way a folder can be written is the hosting suite's (`within.rs`).
//! The walls are the system's own, as in `fenced.rs`.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fenced::{given_shell, holds_walls, walled};
use crate::following::grace;

/// Reads what is there and leaves a file, for as much of that as it may.
const TAKES: &str = "cat secret; echo x 2>/dev/null > planted; true\n";

/// What `does` with the script that takes what it finds, working in `cwd`, as `token` applies it in the project `a`:
/// what it printed, or why it was not started. `more` is what else it is done with.
async fn ran(rig: &Rig, token: &str, does: &str, cwd: &Path, more: &str) -> Result<String, String> {
    let script = dir_of(rig, "a").join("takes.sh").display().to_string();
    let cwd = cwd.display().to_string();
    let source = format!(
        "blueprint: works\npermissions: [shell, fleet]\nsteps:\n  look: {{ do: {does}, with: {{ cmd: [sh, {script:?}], \
         cwd: {cwd:?}{more} }} }}\n"
    );
    let asked = json!({ "source": source, "project": "a", "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let step = &applied["finished"]["steps"][0];
    match step["error"].as_str() {
        Some(why) => Err(why.to_string()),
        None => Ok(step["output"]["stdout"].as_str().unwrap_or_default().trim().to_string()),
    }
}

async fn takes(rig: &Rig, token: &str, cwd: &Path) -> Result<String, String> {
    ran(rig, token, "shell", cwd, "").await
}

fn dir_of(rig: &Rig, project: &str) -> PathBuf {
    rig.node().app.studio.projects.dir_of(project).unwrap()
}

/// A folder of `at` with a secret in it.
fn secret_in(at: PathBuf) -> PathBuf {
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("secret"), "theirs\n").unwrap();
    at.canonicalize().unwrap()
}

/// Has the setting of `a` say `fields`, as its owner.
async fn says(rig: &Rig, fields: Value) {
    let given =
        |event: &kernel::Event| event.data["collection"] == "command-wall" && event.data["project"] == "a";
    rig.event("record.created", given).await;
    let rows = rig.read("/api/collections/a/command-wall/records").await;
    let row = format!("/api/records/{}", rows["records"][0]["id"].as_str().unwrap());
    let (status, changed) =
        rig.call(Method::PATCH, &row, Some(&rig.token), Some(json!({ "fields": fields }))).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}

#[tokio::test]
async fn a_member_given_shell_who_opens_one_project_reaches_no_other_by_saying_a_command_works_there() {
    if !holds_walls() {
        return;
    }
    let (rig, settings) = walled("api-worksin").await;
    let member = grace(&rig).await;
    let member = given_shell(&rig, member).await;
    let a = dir_of(&rig, "a");
    std::fs::write(a.join("takes.sh"), TAKES).unwrap();
    let b = secret_in(dir_of(&rig, "b"));
    let key = secret_in(rig.dir.join("home/.ssh"));
    let journals = secret_in(rig.config.data_dir.join("journals"));
    let settings = secret_in(settings);
    std::os::unix::fs::symlink(&b, a.join("led")).unwrap();

    // She does not open it, and her command does in her own.
    let (status, _) = rig.call(Method::GET, "/api/projects/b", Some(&member), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    secret_in(a.join("src"));
    assert_eq!(takes(&rig, &member, Path::new("src")).await, Ok("theirs".into()));
    assert!(a.join("src/planted").is_file());

    let up = a.join("../b");
    let elsewhere = [(&b, &b), (&up, &b), (&a.join("led"), &b), (&key, &key)];
    for (cwd, whole) in elsewhere.into_iter().chain([(&journals, &journals), (&settings, &settings)]) {
        if !cwd.exists() {
            continue; // Projects are not kept beside one another here.
        }
        for token in [&member, &rig.token] {
            let why = takes(&rig, token, cwd).await.unwrap_err();
            assert!(why.contains(" is not started: "), "{}: {why}", cwd.display());
            assert!(why.contains(&format!("`{}`", whole.display())), "{}: {why}", cwd.display());
        }
        let why = ran(&rig, &member, "service.start", cwd, ", name: web, restart: never").await.unwrap_err();
        assert!(why.contains(" is not started: "), "{}: {why}", cwd.display());
        assert!(!whole.join("planted").exists(), "{}", cwd.display());
    }
}

#[tokio::test]
async fn a_command_works_in_a_folder_its_projects_setting_names_and_the_owners_anywhere_once_they_say_no_wall()
 {
    if !holds_walls() {
        return;
    }
    let (rig, _) = walled("api-worksin-named").await;
    let member = grace(&rig).await;
    let member = given_shell(&rig, member).await;
    std::fs::write(dir_of(&rig, "a").join("takes.sh"), TAKES).unwrap();
    let named = secret_in(rig.dir.join("named"));
    let other = secret_in(rig.dir.join("other"));
    let planted = named.join("planted");

    // Told what to do, it is done, and then it is started.
    let why = takes(&rig, &member, &named).await.unwrap_err();
    assert!(why.contains("What its commands are shown") && why.contains("`shell`"), "{why}");
    says(&rig, json!({ "reads": [named.display().to_string()] })).await;
    assert_eq!(takes(&rig, &member, &named).await, Ok("theirs".into()));
    assert!(!planted.exists(), "one under `reads` is only read");
    says(&rig, json!({ "reads": [], "changes": [named.display().to_string()] })).await;
    assert_eq!(takes(&rig, &member, &named).await, Ok("theirs".into()));
    assert!(planted.is_file());
    assert!(takes(&rig, &member, &other).await.is_err());

    // The owner's is walled like anybody's, until they say that it is not; and then only theirs.
    assert!(takes(&rig, &rig.token, &other).await.is_err());
    says(&rig, json!({ "wall": "off" })).await;
    assert_eq!(takes(&rig, &rig.token, &other).await, Ok("theirs".into()));
    assert!(other.join("planted").is_file());
    assert!(takes(&rig, &member, &other).await.is_err());
}
