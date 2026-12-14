//! What the factory starts for a project starts from a clean environment
//! (card 1182): a service, its health check, a step's command, a
//! pipeline's and a builder's are handed what any program needs, what the
//! application tells it, and what its environment hands it, and nothing
//! else of the environment the daemon was started in, where whoever started
//! it may have kept a session's token. A package's program run for one of
//! its actions (card 1188) is handed the same, and of the daemon's own only
//! the variables its manifest declares.
//!
//! Something has to be planted in the daemon's environment for its absence
//! to mean anything, and a test cannot set a variable of its own process
//! (`std::env::set_var` is `unsafe`, which the workspace forbids). So the
//! test here starts this suite's program again with one planted, playing
//! only the tests of `planted`; played anywhere else, those say nothing.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::lanes::git;
use crate::{Rig, STANDIN};

/// The variable planted in the daemon's environment, as a shell's token is.
const PLANTED: &str = "SOMEBODYS_SESSION_TOKEN";
const PLANTED_VALUE: &str = "planted-in-the-daemons-own-environment";
/// A variable planted beside it that a package's manifest declares.
const DECLARED: &str = "SOMEBODYS_DECLARED_HOST";
const DECLARED_VALUE: &str = "declared-by-the-packages-manifest";

#[tokio::test]
async fn nothing_of_the_daemons_own_environment_reaches_what_it_starts_for_a_project() {
    let only = format!("{}::planted::", module_path!().split_once("::").map_or("", |(_, rest)| rest));
    let mut again = tokio::process::Command::new(std::env::current_exe().unwrap());
    again.args([only.as_str(), "--test-threads=4"]).env(PLANTED, PLANTED_VALUE).env(DECLARED, DECLARED_VALUE);
    again.kill_on_drop(true);
    let ran = again.output().await.unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr));
    assert!(ran.status.success(), "with `{PLANTED}` planted, {only} failed:\n{said}");
    // Played, not passed over for want of a match.
    assert!(said.contains("test result: ok. 4 passed"), "{said}");
}

mod planted {
    use super::*;

    /// Whether this process is the one the test above started.
    fn here() -> bool {
        std::env::var(PLANTED).as_deref() == Ok(PLANTED_VALUE)
    }

    /// `shop`, with an environment `prod` that has a variable and a secret.
    async fn shop(rig: &Rig) -> PathBuf {
        let project = rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
        let dir = PathBuf::from(project["path"].as_str().unwrap());
        rig.send("/api/projects/shop/environments", json!({ "name": "prod" })).await;
        let token = Some(rig.token.as_str());
        let var = "/api/projects/shop/environments/prod/vars/api";
        let (status, set) =
            rig.call(Method::PUT, var, token, Some(json!({ "value": "https://shop.example" }))).await;
        assert_eq!(status, StatusCode::OK, "{set}");
        let secret = "/api/projects/shop/environments/prod/secrets/stripe";
        let (status, set) =
            rig.call(Method::PUT, secret, token, Some(json!({ "value": "sk_prod_value_22" }))).await;
        assert_eq!(status, StatusCode::OK, "{set}");
        dir
    }

    /// What the stand-in says of each variable asked about, `%NAME%` being
    /// what it holds and nothing where it is not set. Not the secret: what a
    /// program prints of it is written as its name, what it writes to a
    /// file of its own is not.
    fn told(what: &str) -> String {
        format!("{what} planted=[%{PLANTED}%] api=[%API%] env=[%FACTORY_ENVIRONMENT%]")
    }

    /// A text of the project's own, applied under `prod`: a step's command
    /// and a service, each handed the environment's variable and secret,
    /// and the service's health check, each writing what it was handed.
    fn served() -> String {
        let check = format!("check planted=[%{PLANTED}%] port=[%PORT%]");
        // Between single quotation marks, as a behaviour takes a word whatever is in it.
        // Healthy only once the service has written what it was handed: under load the check could pass before the
        // service wrote its file, and the test read a file not there yet (train 180's offline gate).
        let check = crate::standin::line(&["has", "served", "write", "checked", &check]).replace('\'', "''");
        let service = crate::standin::cmd(&["given", "KEY", "write", "served", &told("service"), "idle"]);
        let step = crate::standin::cmd(&["say", &format!("{} key=[%KEY%]", told("step"))]);
        format!(
            "
blueprint: served
permissions: [shell, secrets, fleet]
steps:
  said: {{ do: shell, env: {{ API: \"${{ environment.vars.api }}\", KEY: {{ secret: stripe }} }}, with: {{ cmd: {step} }} }}
  up:
    do: service.start
    env: {{ API: \"${{ environment.vars.api }}\", KEY: {{ secret: stripe }} }}
    with: {{ name: served, cmd: {service}, restart: never, health: {{ cmd: '{check}', interval: 100ms }} }}
  well:
    needs: [up]
    do: service.wait_healthy
    with: {{ service: served, timeout: 30s }}
outputs:
  said: ${{ steps.said.out.stdout }}
"
        )
    }

    #[tokio::test]
    async fn a_step_a_service_and_its_health_check_are_handed_their_environment_and_nothing_of_the_daemons() {
        if !here() {
            return;
        }
        let rig = Rig::new().await;
        let dir = shop(&rig).await;
        let asked = json!({ "source": served(), "project": "shop", "environment": "prod", "wait": true });
        let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&rig.token), Some(asked)).await;
        assert_eq!(status, StatusCode::OK, "{applied}");
        let finished = &applied["finished"];
        rig.send(&format!("/api/processes/{}/stop", applied["instance"].as_str().unwrap()), json!({})).await;
        assert_eq!(finished["status"], "ok", "{finished}");

        let step = finished["outputs"]["said"].as_str().unwrap();
        assert!(step.contains("planted=[]"), "the step was handed the daemon's own: {step}");
        assert!(step.contains("api=[https://shop.example]") && step.contains("env=[prod]"), "{step}");
        assert!(step.contains("key=[[the secret `stripe` of the `prod` environment]]"), "{step}");

        let service = std::fs::read_to_string(dir.join("served")).unwrap();
        assert!(service.contains("planted=[]"), "the service was handed the daemon's own: {service}");
        assert!(
            service.contains("api=[https://shop.example]") && service.contains("env=[prod]"),
            "{service}"
        );

        let check = std::fs::read_to_string(dir.join("checked")).unwrap();
        assert!(check.contains("planted=[]"), "its health check was handed the daemon's own: {check}");
        assert!(!check.contains("port=[]"), "{check}");
    }

    /// A pipeline of the project's own whose command says what it was handed.
    fn pipeline() -> String {
        let step = crate::standin::cmd(&["say", &told("pipeline")]);
        format!(
            "
blueprint: pipelines-clean
description: Say what its command was handed.
permissions: [shell, projects:read]
steps:
  ran: {{ do: shell, env: {{ API: \"${{ environment.vars.api }}\" }}, with: {{ cmd: {step} }} }}
  said:
    needs: [ran]
    do: emit
    with: {{ topic: clean.ran, out: \"${{ steps.ran.out.stdout }}\" }}
"
        )
    }

    #[tokio::test]
    async fn a_pipelines_command_is_handed_its_environment_and_nothing_of_the_daemons() {
        if !here() {
            return;
        }
        let rig = Rig::new().await;
        crate::pipelines::shop(&rig, None).await;
        let token = Some(rig.token.as_str());
        let saved = json!({ "path": format!("@blueprints/pipelines/{}", brand::text_file("clean")), "content": pipeline() });
        let (status, answer) = rig.call(Method::PUT, "/api/projects/shop/file", token, Some(saved)).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        rig.send("/api/projects/shop/environments", json!({ "name": "prod" })).await;
        let var = "/api/projects/shop/environments/prod/vars/api";
        rig.call(Method::PUT, var, token, Some(json!({ "value": "https://shop.example" }))).await;
        crate::pipelines::row(
            &rig,
            json!({ "pipeline": "pipelines-clean", "on": "hand", "environment": "prod" }),
        )
        .await;

        let mark = rig.mark();
        rig.send("/api/emit/pipeline.asked", json!({ "project": "shop", "pipeline": "pipelines-clean" }))
            .await;
        let ran = rig.event("clean.ran", |event| event.seq > mark).await;
        let out = ran.data["out"].as_str().unwrap();
        assert!(out.contains("planted=[]"), "the pipeline's command was handed the daemon's own: {out}");
        assert!(out.contains("api=[https://shop.example]") && out.contains("env=[prod]"), "{out}");
    }

    #[tokio::test]
    async fn a_builders_command_and_the_service_it_starts_are_handed_nothing_of_the_daemons() {
        if !here() {
            return;
        }
        let rig = Rig::new().await;
        let dir = shop(&rig).await;
        git(&dir, &["init", "--quiet", "-b", "main", "."]);
        git(&dir, &["config", "user.name", "Ada"]);
        git(&dir, &["config", "user.email", "ada@example.com"]);
        git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
        let say =
            |what: &str| format!("\"{STANDIN}\" say \"{what} planted=[%{PLANTED}%] branch=[%BRANCH%]\"");
        let fields = json!({ "build": say("build"), "start": say("service") });
        let asked = json!({ "shape": "service", "name": "serve", "fields": fields, "environment": "prod" });
        rig.send("/api/projects/shop/builders", asked).await;

        let ran = rig.send("/api/projects/shop/environments/prod/run", json!({ "branch": "main" })).await;
        let run = ran["applied"]["run"].as_str().unwrap().to_string();
        rig.event("run.finished", |event| event.source.run.as_deref() == Some(run.as_str())).await;
        let run = rig.read(&format!("/api/runs/{run}")).await;
        let built = run["steps"].as_array().unwrap().iter().find(|one| one["step"] == "built");
        let built = built.map(|one| one["output"]["stdout"].to_string()).unwrap_or_default();
        assert!(built.contains("branch=[main]"), "{run}");
        assert!(built.contains("planted=[]"), "the builder's command was handed the daemon's own: {built}");

        // The service says what it was handed and ends: its log is whole once it is said to have.
        rig.event("service.exited", |event| event.data["service"] == "shop-serve-prod").await;
        let log = rig.read("/api/services/shop-serve-prod/log").await;
        let lines: Vec<String> =
            log["lines"].as_array().unwrap().iter().map(|line| line.to_string()).collect();
        let lines = lines.join("\n");
        assert!(lines.contains("branch=[main]"), "{log}");
        assert!(
            lines.contains("planted=[]"),
            "the service a builder started was handed the daemon's own: {lines}"
        );
        let kept = rig.read("/api/projects/shop/environments/prod").await;
        if let Some(instance) = kept["ran"]["instance"].as_str() {
            rig.send(&format!("/api/processes/{instance}/stop"), json!({})).await;
        }
    }

    /// A package whose program says what it was handed, declaring one
    /// variable of the person's environment, and where it is offered.
    fn package(dir: &std::path::Path) -> PathBuf {
        let offered = dir.join("offered");
        std::fs::create_dir_all(offered.join("example")).unwrap();
        let said = format!("planted=[%{PLANTED}%] declared=[%{DECLARED}%] key=[%KEY%] url=[%FACTORY_URL%]");
        let manifest = format!(
            r#"
extension: example
title: Example
description: Not a real product.
program: {STANDIN}
variables: [{DECLARED}]
actions:
  said:
    description: Say what it was handed.
    args: ["say", "{said}"]
    out:
      said: ${{ trim(answer) }}
"#
        );
        std::fs::write(offered.join("example").join("extension.yaml"), manifest).unwrap();
        offered
    }

    #[tokio::test]
    async fn a_packages_program_is_handed_what_its_manifest_declares_and_its_key_and_nothing_else_of_the_daemons()
     {
        if !here() {
            return;
        }
        let rig =
            Rig::with("api-cleanstart-package", |config, dir| config.packages_dir = Some(package(dir))).await;
        let rig = Rig::owned(rig).await;
        let added = rig.send("/api/packages", json!({ "name": "example" })).await;
        assert_eq!(added["variables"], json!([DECLARED]), "{added}");
        shop(&rig).await;
        let source = "
blueprint: told
permissions: [extensions:example, secrets]
steps:
  said: { do: example.said, env: { KEY: { secret: stripe } } }
outputs:
  said: ${ steps.said.out.said }
";
        let asked = json!({ "source": source, "project": "shop", "environment": "prod", "wait": true });
        let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&rig.token), Some(asked)).await;
        assert_eq!(status, StatusCode::OK, "{applied}");
        let finished = &applied["finished"];
        assert_eq!(finished["status"], "ok", "{finished}");
        let said = finished["outputs"]["said"].as_str().unwrap();
        assert!(said.contains("planted=[]"), "the package's program was handed the daemon's own: {said}");
        assert!(said.contains(&format!("declared=[{DECLARED_VALUE}]")), "{said}");
        assert!(said.contains("key=[[the secret `stripe` of the `prod` environment]]"), "{said}");
        assert!(said.contains(&format!("url=[{}]", rig.url)), "{said}");
    }
}
