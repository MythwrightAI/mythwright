//! An environment's builders: the project's blueprints that take a branch,
//! and New, which writes one of a shape as a blueprint of the project's own,
//! loaded as any is, chosen as the environment's builder; Run then checks
//! the branch out as a worktree and does what the shape does there, played
//! here with the stand-in for the command; and what a static site's and a
//! container image's builders would run, asked of them with nothing run.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::held::said;
use crate::lanes::git;
use crate::{Rig, STANDIN};

/// A project that is a repository: `main`, and `feature`, which has a file `main` has not.
async fn shop(rig: &Rig) -> PathBuf {
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    git(&dir, &["checkout", "--quiet", "-b", "feature"]);
    std::fs::write(dir.join("hello.txt"), "hello\n").unwrap();
    git(&dir, &["add", "hello.txt"]);
    git(&dir, &["commit", "--quiet", "-m", "hello"]);
    git(&dir, &["checkout", "--quiet", "main"]);
    rig.send("/api/projects/shop/environments", json!({ "name": "dev" })).await;
    dir
}

/// Runs `dev` from `branch` and waits for its run to end: how it ended, as the run says.
async fn ran(rig: &Rig, branch: &str) -> Value {
    run_environment(rig, "dev", branch).await
}

async fn run_environment(rig: &Rig, environment: &str, branch: &str) -> Value {
    let path = format!("/api/projects/shop/environments/{environment}/run");
    let ran = rig.send(&path, json!({ "branch": branch })).await;
    let run = ran["applied"]["run"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| event.source.run.as_deref() == Some(run.as_str())).await;
    rig.read(&format!("/api/runs/{run}")).await
}

#[cfg(unix)]
#[tokio::test]
async fn two_environments_of_one_project_build_at_once_behind_their_walls() {
    if !crate::fenced::holds_walls() {
        return;
    }
    let (rig, _) = crate::fenced::walled("api-builds").await;
    let dir = shop(&rig).await;
    rig.send("/api/projects/shop/environments", json!({ "name": "review" })).await;
    for environment in ["dev", "review"] {
        let builder = json!({
            "shape": "command", "name": format!("build-{environment}"), "environment": environment,
            "fields": { "command": "git rev-parse HEAD" }
        });
        rig.send("/api/projects/shop/builders", builder).await;
    }
    let (dev, review) = tokio::join!(ran(&rig, "main"), run_environment(&rig, "review", "feature"));
    for (run, branch) in [(dev, "main"), (review, "feature")] {
        assert_eq!(run["status"], "ok", "{run}");
        let head = step(&run, "ran")["output"]["stdout"].as_str().unwrap();
        assert_eq!(head.trim(), git(&dir, &["rev-parse", branch]).trim());
    }
}

fn step<'a>(run: &'a Value, key: &str) -> &'a Value {
    let steps = run["steps"].as_array().unwrap();
    steps.iter().find(|one| one["step"] == key).unwrap_or_else(|| panic!("no step `{key}` in {run}"))
}

#[tokio::test]
async fn new_writes_a_builder_of_the_project_s_own_that_checks_the_branch_out_and_runs_its_command() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;

    // None yet, and the shapes New offers.
    let listed = rig.read("/api/projects/shop/builders").await;
    assert_eq!(listed["builders"], json!([]), "{listed}");
    let shapes: Vec<&str> =
        listed["shapes"].as_array().unwrap().iter().map(|one| one["shape"].as_str().unwrap()).collect();
    assert_eq!(shapes, ["command", "service", "site", "image"]);

    // Made for `dev`: loaded as the project's own, and chosen as how it is built.
    let command = format!("\"{STANDIN}\" has hello.txt say \"built %BRANCH%\"");
    let asked = json!({ "shape": "command", "name": "tests", "fields": { "command": command }, "environment": "dev" });
    let made = rig.send("/api/projects/shop/builders", asked.clone()).await;
    assert_eq!((&made["name"], &made["environment"]["deploy"]), (&json!("tests"), &json!("tests")), "{made}");
    let listed = rig.read("/api/projects/shop/builders").await;
    assert_eq!(listed["builders"][0]["name"], "tests", "{listed}");
    assert_eq!(listed["builders"][0]["own"], true);
    assert!(listed["builders"][0]["description"].as_str().unwrap().starts_with("Runs `"), "{listed}");
    let own = rig.read("/api/blueprints?project=shop").await;
    assert_eq!(own["own"][0]["name"], "tests", "{own}");

    // Its name is the project's now, and New does not write over it; a shape there is not is said.
    let (status, again) = rig.post("/api/projects/shop/builders", asked).await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
    let wrong = json!({ "shape": "rocket", "name": "fly" });
    let (status, refused) = rig.post("/api/projects/shop/builders", wrong).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("is no shape of builder"), "{refused}");

    // Run from `feature`: checked out in `.builds/dev`, which git is told to leave out, and the command run there.
    let run = ran(&rig, "feature").await;
    assert_eq!(run["status"], "ok", "{run}");
    assert!(step(&run, "ran")["output"]["stdout"].as_str().unwrap().contains("built feature"), "{run}");
    assert!(dir.join(".builds/dev/hello.txt").is_file());
    // Checked out by the daemon, in its turn among the project's worktrees (card 914): it says the commit.
    let feature = git(&dir, &["rev-parse", "feature"]);
    assert_eq!(step(&run, "checked-out")["output"]["commit"].as_str(), Some(feature.trim()), "{run}");
    assert_eq!(std::fs::read_to_string(dir.join(".builds/.gitignore")).unwrap(), "*\n");
    let status = git(&dir, &["status", "--porcelain"]);
    assert!(!status.contains(".builds"), "nothing of it is untracked in the project: {status}");

    // From `main`, which has no such file: checked out again in its place, and the command fails, as the run says.
    let run = ran(&rig, "main").await;
    assert_eq!(run["status"], "failed", "{run}");
    assert!(!dir.join(".builds/dev/hello.txt").exists());
    let kept = rig.read("/api/projects/shop/environments/dev").await;
    assert_eq!(
        (&kept["ran"]["blueprint"], &kept["ran"]["status"]),
        (&json!("tests"), &json!("failed")),
        "{kept}"
    );
}

#[tokio::test]
async fn a_service_builder_starts_what_was_built_and_says_where_it_answers() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let fields =
        json!({ "build": format!("\"{STANDIN}\" say building"), "start": format!("\"{STANDIN}\" idle") });
    let asked = json!({ "shape": "service", "name": "serve", "fields": fields, "environment": "dev" });
    rig.send("/api/projects/shop/builders", asked).await;
    let run = ran(&rig, "feature").await;
    assert_eq!(run["status"], "ok", "{run}");
    assert!(step(&run, "built")["output"]["stdout"].as_str().unwrap().contains("building"), "{run}");
    let address = run["outputs"]["address"].as_str().unwrap();
    assert!(address.starts_with("http://127.0.0.1:"), "{run}");
    let ready = rig.event("project.environment.ready", |_| true).await;
    assert_eq!(ready.data["address"], address);
    // What it started is ended with it.
    let kept = rig.read("/api/projects/shop/environments/dev").await;
    rig.send(&format!("/api/processes/{}/stop", kept["ran"]["instance"].as_str().unwrap()), json!({})).await;
    rig.event("project.environment.down", |_| true).await;
}

#[tokio::test]
async fn a_static_site_and_a_container_image_say_what_they_would_run() {
    let rig = Rig::new().await;
    shop(&rig).await;
    for (shape, name, fields) in [
        ("site", "site", json!({ "build": "npm run build", "folder": "public" })),
        ("image", "image", json!({ "image": "shop" })),
    ] {
        rig.send("/api/projects/shop/builders", json!({ "shape": shape, "name": name, "fields": fields }))
            .await;
    }
    let ended = |key: &str| json!({ "key": key, "do": "shell", "status": "ended", "output": {} });
    let checked_out = vec![ended("ignored"), ended("checked-out")];
    let mut built = checked_out.clone();
    built.extend([ended("built"), ended("stopped")]);
    let ask = |name: &str, about: Value, done: Vec<Value>| {
        let view = json!({ "about": about, "environment": { "name": "dev" }, "done": done });
        json!({ "project": "shop", "view": view, "name": name })
    };

    let about =
        json!({ "branch": "main", "commit": "", "build": "npm run build", "folder": "public", "port": 0 });
    let (status, tried) = rig.post("/api/blueprints/site/try", ask("site", about, built)).await;
    assert_eq!(status, StatusCode::OK, "{tried}");
    let started = tried["answer"]["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(started["do"], "service.start", "{tried}");
    assert_eq!(started["with"]["cli"], json!(["site", "serve", "public"]), "{tried}");
    assert_eq!(
        (&started["with"]["cwd"], &started["with"]["name"]),
        (&json!(".builds/dev"), &json!("shop-site-dev"))
    );

    let about = json!({ "branch": "main", "commit": "0123456789abcdef", "dockerfile": "Dockerfile", "image": "shop", "program": "docker" });
    let (status, tried) = rig.post("/api/blueprints/image/try", ask("image", about, checked_out)).await;
    assert_eq!(status, StatusCode::OK, "{tried}");
    let build = tried["answer"]["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        build["with"]["cmd"],
        json!(["docker", "build", "-f", "Dockerfile", "-t", "shop:0123456789ab", "."]),
        "{tried}"
    );
    // The check-out it asks first is the daemon's, of the commit Run hands it, for the environment (card 914).
    let checkout = &tried["answer"]["do"][1];
    assert_eq!(
        (&checkout["do"], &checkout["with"]),
        (&json!("place.checkout"), &json!({ "item": "dev", "commit": "0123456789abcdef" })),
        "{tried}"
    );
}

/// What a builder hands what it runs (card 1183; decision 0027): the environment's variables, by their names, and
/// each of its secrets marked for its builder, as the variable it is marked with, never one that is not.
#[tokio::test]
async fn a_builder_hands_its_commands_and_its_service_the_environments_variables_and_the_secrets_marked_for_it()
 {
    let rig = Rig::new().await;
    shop(&rig).await;
    let token = Some(rig.token.as_str());
    let at = "/api/projects/shop/environments/dev";
    let (status, set) = rig
        .call(
            Method::PUT,
            &format!("{at}/vars/SHOP_API"),
            token,
            Some(json!({ "value": "https://shop.example" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    // Marked for the builder as it is set, in the form an exporter reads.
    let headers =
        json!({ "value": "Authorization=Bearer%20sealed-22", "builder": "OTEL_EXPORTER_OTLP_HEADERS" });
    let (status, set) = rig.call(Method::PUT, &format!("{at}/secrets/otel"), token, Some(headers)).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(set["environment"]["secrets"]["otel"]["builder"], "OTEL_EXPORTER_OTLP_HEADERS", "{set}");
    // Marked after it is set; and one not marked at all, handed to nothing.
    let (status, set) = rig
        .call(
            Method::PUT,
            &format!("{at}/secrets/deploy-key"),
            token,
            Some(json!({ "value": "dk_value_44" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let (status, marked) = rig
        .call(
            Method::PUT,
            &format!("{at}/secrets/deploy-key/builder"),
            token,
            Some(json!({ "builder": "DEPLOY_KEY" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{marked}");
    assert_eq!(marked["changed"]["secrets_marked"], json!(["deploy-key"]), "{marked}");
    let (status, set) = rig
        .call(Method::PUT, &format!("{at}/secrets/stripe"), token, Some(json!({ "value": "sk_55" })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");

    let told = |what: &str| {
        format!(
            "\"{STANDIN}\" say \"{what} api=[%SHOP_API%] otel=[%OTEL_EXPORTER_OTLP_HEADERS%] deploy=[%DEPLOY_KEY%] \
             stripe=[%STRIPE%] branch=[%BRANCH%]\""
        )
    };
    let fields = json!({ "build": told("built"), "start": told("serving") });
    let asked = json!({ "shape": "service", "name": "serve", "fields": fields, "environment": "dev" });
    rig.send("/api/projects/shop/builders", asked).await;
    let run = ran(&rig, "feature").await;
    assert_eq!(run["status"], "ok", "{run}");
    let built = step(&run, "built")["output"]["stdout"].as_str().unwrap().to_string();
    assert!(
        built.contains("api=[https://shop.example]"),
        "the builder's command was not handed the variable: {built}"
    );
    assert!(built.contains("branch=[feature]"), "{built}");
    // What a program prints of a secret is written as its name: so it was handed.
    assert!(built.contains("otel=[[the secret `otel` of the `dev` environment]]"), "{built}");
    assert!(built.contains("deploy=[[the secret `deploy-key` of the `dev` environment]]"), "{built}");
    assert!(built.contains("stripe=[]"), "a secret not marked for the builder was handed: {built}");
    assert!(!built.contains("sealed-22") && !built.contains("sk_55"), "{built}");

    // The service it starts is handed the same.
    rig.event("service.exited", |event| event.data["service"] == "shop-serve-dev").await;
    let log = rig.read("/api/services/shop-serve-dev/log").await;
    let lines: Vec<String> = log["lines"].as_array().unwrap().iter().map(|line| line.to_string()).collect();
    let lines = lines.join("\n");
    assert!(lines.contains("api=[https://shop.example]"), "{log}");
    assert!(lines.contains("otel=[[the secret `otel` of the `dev` environment]]"), "{log}");
    assert!(lines.contains("stripe=[]"), "{log}");
    let kept = rig.read(at).await;
    if let Some(instance) = kept["ran"]["instance"].as_str() {
        rig.send(&format!("/api/processes/{instance}/stop"), json!({})).await;
    }
}
