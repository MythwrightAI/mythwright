//! The program a static site's builder hosts: a folder served as plain
//! files (`site serve`), run for real as a process of its own.
//!
//! Unix's alone: it is stopped by a signal, as whatever hosts it stops it.
#![cfg(unix)]

use std::process::Stdio;

use reqwest::StatusCode;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::daemon::signal;
use crate::{BINARY, scratch, soon};

async fn got(url: &str) -> (StatusCode, String, String) {
    let answer = soon(url, crate::client().get(url).send()).await.unwrap();
    let kind = answer
        .headers()
        .get("content-type")
        .map(|kind| kind.to_str().unwrap().to_string())
        .unwrap_or_default();
    (answer.status(), kind, answer.text().await.unwrap())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_folder_is_served_as_plain_files_its_pages_by_their_folders_and_nothing_outside_it() {
    let dir = scratch("sited");
    let site = dir.join("dist");
    std::fs::create_dir_all(site.join("blog")).unwrap();
    std::fs::write(site.join("index.html"), "<h1>Shop</h1>").unwrap();
    std::fs::write(site.join("blog/index.html"), "<h1>Blog</h1>").unwrap();
    std::fs::write(site.join("site.css"), "h1 { color: teal }").unwrap();
    std::fs::write(site.join("404.html"), "<h1>Not here</h1>").unwrap();
    std::fs::write(dir.join("secret.txt"), "not served").unwrap();

    let mut child = tokio::process::Command::new(BINARY)
        .args(["site", "serve", "dist", "--listen", "127.0.0.1:0"])
        .current_dir(&dir)
        .env_clear()
        .envs(crate::kept_on_windows())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let said = soon("the site to say where it is", lines.next_line()).await.unwrap().unwrap();
    let (serving, url) = said.split_once(" at ").unwrap_or_else(|| panic!("it said: {said}"));
    assert!(serving.starts_with("serving ") && serving.ends_with("dist"), "{said}");

    let (status, kind, text) = got(&format!("{url}/")).await;
    assert_eq!(
        (status, kind.as_str(), text.as_str()),
        (StatusCode::OK, "text/html; charset=utf-8", "<h1>Shop</h1>")
    );
    assert_eq!(got(&format!("{url}/blog/")).await.2, "<h1>Blog</h1>");
    assert_eq!(got(&format!("{url}/blog")).await.2, "<h1>Blog</h1>");
    let (status, kind, _) = got(&format!("{url}/site.css")).await;
    assert_eq!((status, kind.as_str()), (StatusCode::OK, "text/css; charset=utf-8"));
    let (status, _, text) = got(&format!("{url}/nowhere")).await;
    assert_eq!((status, text.as_str()), (StatusCode::NOT_FOUND, "<h1>Not here</h1>"));
    let (status, _, text) = got(&format!("{url}/%2e%2e/secret.txt")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
    assert!(!text.contains("not served"));

    signal(child.id().unwrap(), "-TERM");
    assert!(soon("the site to exit", child.wait()).await.unwrap().success());
    let _ = std::fs::remove_dir_all(dir);
}
