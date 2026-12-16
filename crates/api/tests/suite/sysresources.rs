//! System resources under each Measurements page (card 852; `GET /api/metrics/resources`, followed at
//! `…/follow`): what each part of the factory spends of the machine, a project's only to whoever opens it, and sampled
//! on a timer only while a page follows it. Read from `/proc`, so on Linux.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

use kernel::spent::{Owner, Part};
use reqwest::{Method, StatusCode};
use serde_json::Value;

use crate::{Rig, soon};

/// A program that waits on what it is handed, started by a shell that waits for it: two processes, the second the
/// first's. Ended however the test ends: handed nothing more, it ends, and its shell is ended.
struct Waiting(Child);

impl Waiting {
    fn new() -> Waiting {
        let child = Command::new("sh")
            .args(["-c", "cat; true"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("a shell to start");
        let mut waiting = Waiting(child);
        // The shell is there before the program it starts is, and on a busy machine it was counted alone: the program
        // is there once it says back what it is handed.
        waiting.0.stdin.as_mut().expect("its input").write_all(b"there\n").expect("the shell to take a line");
        let mut said = String::new();
        BufReader::new(waiting.0.stdout.as_mut().expect("its output"))
            .read_line(&mut said)
            .expect("a line back");
        assert_eq!(said, "there\n", "the program the shell waits for is there");
        waiting
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The rows of what was handed, each as `part project what`.
fn rows(said: &Value) -> Vec<(String, String, String)> {
    said["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("{said}"))
        .iter()
        .map(|row| {
            let text = |key: &str| row[key].as_str().unwrap_or_default().to_string();
            (text("part"), text("project"), text("what"))
        })
        .collect()
}

async fn asked(rig: &Rig, token: &str, path: &str) -> Value {
    let (status, said) = rig.call(Method::GET, path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
    said
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_projects_resources_go_only_to_whoever_opens_it_and_the_daemons_only_to_the_factorys_page() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    // A step of `a` and one of `b`, each a shell and the program it waits for.
    let (of_a, of_b) = (Waiting::new(), Waiting::new());
    let hosting = &rig.node().app.hosting;
    hosting.owns(of_a.0.id(), Owner::new(Part::Step, "build", Some("a")));
    hosting.owns(of_b.0.id(), Owner::new(Part::Step, "build", Some("b")));

    // The owner, on the factory's page: both steps, each with its two programs, the daemon's own parts, and the
    // daemon and the machine as a whole.
    let all = asked(&rig, &rig.token, "/api/metrics/resources").await;
    assert_eq!(all["given"], true, "{all}");
    let listed = rows(&all);
    for project in ["a", "b"] {
        let step = all["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["part"] == "step" && row["project"] == project);
        let step = step.unwrap_or_else(|| panic!("the step of {project}: {listed:?}"));
        assert_eq!(step["what"], "build");
        assert_eq!(step["processes"], 2, "the shell and what it started: {step}");
        assert_eq!(step["state"], "flight", "{step}");
        assert_eq!(step["part_said"], "Step");
        assert!(step["memory_mb"].as_f64().is_some_and(|mb| mb > 0.0), "{step}");
    }
    assert!(listed.iter().any(|(part, _, _)| part == "daemon"), "{listed:?}");
    assert!(all["daemon"]["threads"].as_u64().is_some_and(|threads| threads > 0), "{all}");
    assert!(all["machine"]["cpus"].as_u64().is_some_and(|cpus| cpus > 0), "{all}");

    // Grace opens `a` alone: nothing of `b` or `c`, on any page.
    let hers = asked(&rig, &grace, "/api/metrics/resources").await;
    let listed = rows(&hers);
    assert!(listed.iter().any(|(part, project, _)| part == "step" && project == "a"), "{listed:?}");
    assert!(!listed.iter().any(|(_, project, _)| project == "b" || project == "c"), "{listed:?}");
    let narrowed = asked(&rig, &grace, "/api/metrics/resources?projects=b,c").await;
    assert_eq!(rows(&narrowed), vec![], "{narrowed}");

    // A project's page, or a workspace's: its projects' rows alone, with nothing of the daemon or the machine.
    let of_b_only = asked(&rig, &rig.token, "/api/metrics/resources?projects=b").await;
    let listed = rows(&of_b_only);
    assert!(listed.iter().all(|(_, project, _)| project == "b"), "{listed:?}");
    assert!(listed.iter().any(|(part, _, _)| part == "step"), "{listed:?}");
    assert!(of_b_only["daemon"].is_null() && of_b_only["machine"].is_null(), "{of_b_only}");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn nothing_is_sampled_until_a_page_follows_and_sampling_stops_as_the_last_goes() {
    let rig = Rig::new().await;
    let mut sampling = rig.node().app.hosting.spent_sampling();
    assert!(!*sampling.borrow(), "nothing follows yet");
    // Asked once, it is sampled once, and no timer is left behind.
    asked(&rig, &rig.token, "/api/metrics/resources").await;
    assert!(!*sampling.borrow_and_update());

    let address = format!("{}/api/metrics/resources/follow", rig.url);
    let mut following = crate::client().get(address).bearer_auth(&rig.token).send().await.unwrap();
    assert_eq!(following.status(), StatusCode::OK);
    let mut text = String::new();
    let first = loop {
        if let Some(data) =
            text.split("\n\n").find_map(|frame| frame.lines().find_map(|line| line.strip_prefix("data:")))
        {
            break serde_json::from_str::<Value>(data.trim()).unwrap();
        }
        let chunk = soon("the first table", following.chunk()).await.unwrap().expect("the stream ended");
        text.push_str(&String::from_utf8_lossy(&chunk));
    };
    assert_eq!(first["given"], true, "{first}");
    assert!(first["every_ms"].as_u64().is_some_and(|every| every > 0), "{first}");
    assert!(*sampling.borrow_and_update(), "sampled while it is followed");

    drop(following);
    soon("sampling to stop as the page goes", sampling.wait_for(|on| !*on)).await.unwrap();
}

#[tokio::test]
async fn whoever_reads_no_measurements_is_handed_no_resources() {
    let rig = Rig::new().await;
    let (status, said) = rig.call(Method::GET, "/api/metrics/resources", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{said}");
}

#[tokio::test]
async fn a_browsers_page_follows_them_with_its_cookie_by_saying_in_the_address_which_page_it_is() {
    let rig = Rig::new().await;
    let right = serde_json::json!({ "email": "ada@example.com", "password": "correct horse", "page": true });
    let signed =
        crate::client().post(format!("{}/api/auth/login", rig.url)).json(&right).send().await.unwrap();
    assert_eq!(signed.status(), StatusCode::OK);
    let cookie = signed.headers()[reqwest::header::SET_COOKIE].to_str().unwrap().to_string();
    let session = cookie.split(';').next().unwrap().to_string();
    let shows = signed.json::<Value>().await.unwrap()["shows"].as_str().unwrap().to_string();
    let follow = |by: &str| {
        let address = format!("{}/api/metrics/resources/follow{by}", rig.url);
        crate::client().get(address).header(reqwest::header::COOKIE, &session).send()
    };
    let followed = follow(&format!("?by={shows}")).await.unwrap();
    assert_eq!(followed.status(), StatusCode::OK);
    assert_eq!(followed.headers()[reqwest::header::CONTENT_TYPE], "text/event-stream");
    drop(followed);
    // Not saying which page, the cookie alone is no way in: a page anywhere could point at the address.
    assert_eq!(follow("").await.unwrap().status(), StatusCode::UNAUTHORIZED);
}
