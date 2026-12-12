//! A project's pages, served live: any `.html` file of a project, with
//! its scripts and modules from anywhere in the project's folder, through
//! a way in that is its reader's (`served::pages`), held to what they may
//! read and to what the project lists, and in a place of its own that
//! reaches nothing of the daemon's API.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode, header};
use serde_json::{Value, json};

use crate::Rig;

const PAGE: &str = "<!doctype html>\n<html><head><title>The simulator</title><link rel=\"stylesheet\" href=\"style.css\"></head>\n<body><canvas id=\"drawn\"></canvas><script type=\"module\" src=\"main.js\"></script></body></html>\n";

/// A table whose folder is kept to those who hold `private:journal`.
const PRIVATE: &str = r#"
blueprint: private-notes
permissions: [projects]
steps:
  days:
    do: collection.ensure
    with:
      name: days
      store: documents
      at: notes/days
      reads: private:journal
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
"#;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// The project `sim`, holding a page in `web/` that imports its engine
/// from `sim/` beside it, and where its folder is.
async fn sim(rig: &Rig) -> PathBuf {
    let made = rig.send("/api/projects", json!({ "name": "Sim", "set_up": false })).await;
    let dir = PathBuf::from(made["path"].as_str().unwrap());
    write(&dir, "web/index.html", PAGE);
    write(&dir, "web/style.css", "canvas { width: 100%; }\n");
    write(&dir, "web/main.js", "import { step } from '../sim/engine.js';\nstep();\n");
    write(&dir, "sim/engine.mjs", "export const twice = (n) => n * 2;\n");
    write(&dir, "sim/engine.js", "export function step() { return 1; }\n");
    write(&dir, "sim/data/servers.json", "{ \"servers\": 4 }\n");
    write(&dir, "sim/wasm/core.wasm", "\0asm");
    write(&dir, "README.md", "# Sim\n");
    dir
}

/// A way in to the project's pages for `token`, for the page at `path`: the status, and what was said.
async fn way(rig: &Rig, token: Option<&str>, path: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/livepages/way", token, Some(json!({ "project": "sim", "path": path }))).await
}

/// The page's address under a way in, for the rig's owner.
async fn opened(rig: &Rig, path: &str) -> String {
    let (status, said) = way(rig, Some(&rig.token), path).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["path"].as_str().unwrap().to_string()
}

/// Asks for something with no credential at all, following nothing.
async fn fetch(rig: &Rig, path: &str) -> reqwest::Response {
    let plain = crate::client_builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    plain.get(format!("{}{path}", rig.url)).send().await.unwrap()
}

/// What is at `path` under the way in whose page is `page`: its status and body.
async fn beside(rig: &Rig, page: &str, path: &str) -> (StatusCode, String) {
    let root = page.trim_end_matches("web/index.html");
    let got = fetch(rig, &format!("{root}{path}")).await;
    (got.status(), got.text().await.unwrap())
}

#[tokio::test]
async fn a_page_of_a_project_is_served_with_its_modules_from_anywhere_in_the_project_and_their_kinds() {
    let rig = Rig::new().await;
    sim(&rig).await;
    let page = opened(&rig, "web/index.html").await;
    assert!(page.starts_with("/pages/in/") && page.ends_with("/web/index.html"), "{page}");
    assert_eq!(opened(&rig, "web/index.html").await, page, "asked for again, the same way in is given");

    let got = fetch(&rig, &page).await;
    assert_eq!(got.status(), StatusCode::OK);
    assert!(got.headers()[header::CONTENT_TYPE].to_str().unwrap().starts_with("text/html"));
    // Given the one import map that names three (card 910), and otherwise as it was written.
    assert_eq!(kernel::importmap::unmapped(&got.text().await.unwrap()), PAGE);
    // What it imports, from the folder beside its own as a browser asks for it, each the kind it is.
    for (file, kind) in [
        ("web/style.css", "text/css"),
        ("web/main.js", "text/javascript"),
        ("sim/engine.js", "text/javascript"),
        ("sim/engine.mjs", "text/javascript"),
        ("sim/data/servers.json", "application/json"),
        ("sim/wasm/core.wasm", "application/wasm"),
    ] {
        let root = page.trim_end_matches("web/index.html");
        let got = fetch(&rig, &format!("{root}{file}")).await;
        assert_eq!(got.status(), StatusCode::OK, "{file}");
        assert!(got.headers()[header::CONTENT_TYPE].to_str().unwrap().starts_with(kind), "{file}");
        assert_eq!(got.headers()[header::X_CONTENT_TYPE_OPTIONS], "nosniff", "{file}");
        // A module is asked for by a page that belongs to nowhere: it is let through to it.
        assert_eq!(got.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*", "{file}");
    }
    // The answer says where it was put and what it opens at by itself.
    let (_, said) = way(&rig, Some(&rig.token), "web/index.html").await;
    assert_eq!(said["address"], "/pages/sim/web/index.html");
    // A file that is no page is not opened as one, and one that is not there is not either.
    for (path, status) in
        [("sim/engine.js", StatusCode::BAD_REQUEST), ("web/gone.html", StatusCode::NOT_FOUND)]
    {
        let (got, said) = way(&rig, Some(&rig.token), path).await;
        assert_eq!(got, status, "{path}: {said}");
    }
}

#[tokio::test]
async fn a_page_is_held_to_its_project_folder_and_to_what_the_project_lists() {
    let rig = Rig::new().await;
    let dir = sim(&rig).await;
    let outside = dir.parent().unwrap().join("beside-sim.txt");
    std::fs::write(&outside, "another project's own\n").unwrap();
    write(&dir, "node_modules/left/index.js", "export const pad = 1;\n");
    write(&dir, "target/debug/built.js", "export const built = 1;\n");
    write(&dir, "dist/bundle.js", "export const bundled = 1;\n");
    write(&dir, ".env", "SECRET=the project's own\n");
    write(&dir, ".hidden/index.html", "<p>hidden</p>\n");
    let page = opened(&rig, "web/index.html").await;

    // Nothing past the project's folder, however it is asked for.
    for out in [
        "../beside-sim.txt",
        "..%2Fbeside-sim.txt",
        "sim/../../beside-sim.txt",
        "%2e%2e/%2e%2e/beside-sim.txt",
        "/etc/hostname",
        "%2Fetc%2Fhostname",
        "sim%5C..%5C..%5Cbeside-sim.txt",
        "C:%5Cbeside-sim.txt",
    ] {
        let (_, body) = beside(&rig, &page, out).await;
        // Refused as it is asked, or not there; and one that a client takes
        // up out of the way in before asking is asked as an address of the
        // daemon's own (the client's page, a way in there is none of).
        assert!(!body.contains("another project's own"), "{out}: {body}");
    }
    // Nothing a project never lists, nor anything hidden.
    for never in [
        "node_modules/left/index.js",
        "target/debug/built.js",
        "dist/bundle.js",
        ".env",
        ".hidden/index.html",
        ".git/config",
    ] {
        let (status, body) = beside(&rig, &page, never).await;
        assert!(
            [StatusCode::FORBIDDEN, StatusCode::BAD_REQUEST].contains(&status),
            "{never} answered {status}: {body}"
        );
        assert!(!body.contains("export const") && !body.contains("SECRET"), "{never}: {body}");
    }
    // Nor is a page there opened.
    for never in ["node_modules/left/index.html", ".hidden/index.html"] {
        let (status, said) = way(&rig, Some(&rig.token), never).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{never}: {said}");
    }
    #[cfg(unix)]
    {
        // A link that leads out of the folder, or into one nothing lists, is not followed.
        std::os::unix::fs::symlink(&outside, dir.join("sim/leak.txt")).unwrap();
        std::os::unix::fs::symlink(dir.parent().unwrap(), dir.join("sim/up")).unwrap();
        std::os::unix::fs::symlink(dir.join("node_modules"), dir.join("sim/vendored")).unwrap();
        for through in ["sim/leak.txt", "sim/up/beside-sim.txt", "sim/vendored/left/index.js"] {
            let (status, body) = beside(&rig, &page, through).await;
            assert_ne!(status, StatusCode::OK, "{through} was followed: {body}");
            assert!(
                !body.contains("another project's own") && !body.contains("export const"),
                "{through}: {body}"
            );
        }
    }
    std::fs::remove_file(&outside).unwrap();
}

#[tokio::test]
async fn a_page_is_read_only_by_whoever_may_read_the_projects_files_and_what_a_table_keeps_private() {
    let rig = Rig::new().await;
    let dir = sim(&rig).await;
    let applied = rig.send("/api/apply", json!({ "source": PRIVATE, "project": "sim", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    write(&dir, "notes/days/today.html", "<p>kept apart</p>\n");
    write(&dir, "notes/days/today.json", "{ \"kept\": \"apart\" }\n");

    // Nobody, and a key that may not read the project's files, are given none.
    let (status, _) = way(&rig, None, "web/index.html").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let narrow = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["search"] })).await;
    let (status, refused) = way(&rig, narrow["token"].as_str(), "web/index.html").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");

    // One who reads the project but not the days is given a way in that reads no day either.
    let made = rig
        .send("/api/credentials", json!({ "name": "helper", "scopes": kernel::principal::AGENT_SCOPES }))
        .await;
    let helper = made["token"].as_str().unwrap().to_string();
    let (status, said) = way(&rig, Some(&helper), "notes/days/today.html").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    let (status, said) = way(&rig, Some(&helper), "web/index.html").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let theirs = said["path"].as_str().unwrap().to_string();
    let (status, body) = beside(&rig, &theirs, "notes/days/today.json").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert!(body.contains("kept private"), "{body}");
    // The owner's way in is the owner's, and reads it.
    let mine = opened(&rig, "web/index.html").await;
    assert_ne!(mine, theirs, "two readers are given two ways in");
    let (status, body) = beside(&rig, &mine, "notes/days/today.json").await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Its own address sends whoever is signed in to the page under a way in, and nobody else.
    let nobody = fetch(&rig, "/pages/sim/web/index.html").await;
    assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);
    let plain = crate::client_builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let signed_in = plain
        .get(format!("{}/pages/sim/web/index.html", rig.url))
        .bearer_auth(&rig.token)
        .send()
        .await
        .unwrap();
    assert_eq!(signed_in.status(), StatusCode::SEE_OTHER);
    let to = signed_in.headers()[header::LOCATION].to_str().unwrap().to_string();
    assert_eq!(to, mine);
    assert_eq!(kernel::importmap::unmapped(&fetch(&rig, &to).await.text().await.unwrap()), PAGE);
}

#[tokio::test]
async fn a_page_belongs_to_nowhere_and_its_way_in_opens_nothing_of_the_api() {
    let rig = Rig::new().await;
    sim(&rig).await;
    let page = opened(&rig, "web/index.html").await;
    let name = page.trim_start_matches("/pages/in/").split('/').next().unwrap().to_string();
    // Written with its scheme, which WebKit needs where a page in a sandbox has no origin to take one from.
    let own = format!("http://127.0.0.1:{}/pages/in/{name}/", rig.node().addr.port());

    // Every file is sent in a sandbox that is no place of this daemon's, fetching only from its own way in.
    for file in ["web/index.html", "sim/engine.js", "sim/data/servers.json"] {
        let (root, got) = (page.trim_end_matches("web/index.html"), file);
        let answer = fetch(&rig, &format!("{root}{got}")).await;
        let policy = answer.headers()[header::CONTENT_SECURITY_POLICY].to_str().unwrap().to_string();
        assert!(policy.starts_with("sandbox allow-scripts"), "{file}: {policy}");
        assert!(
            !policy.contains("allow-same-origin"),
            "{file} is given a place among this daemon's own pages"
        );
        assert!(policy.contains(&format!("connect-src {own};")), "{file}: {policy}");
        assert!(policy.contains(&format!("script-src {own} ")), "{file}: {policy}");
        assert!(policy.contains("frame-ancestors 'self'"), "{file}: {policy}");
        assert_eq!(answer.headers()[header::REFERRER_POLICY], "no-referrer");
        assert!(answer.headers().get(header::SET_COOKIE).is_none(), "{file} set a cookie");
    }
    // The way in is no credential: what a page asks of the API with it, it asks as nobody.
    for route in ["/api/me", "/api/projects", "/api/projects/sim/tree"] {
        let (status, _) = rig.call(Method::GET, route, Some(&name), None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{route} took a way in for a credential");
        let asked = fetch(&rig, &format!("{route}?by={name}")).await;
        assert_eq!(asked.status(), StatusCode::UNAUTHORIZED, "{route} took a way in said beside the address");
    }
    // Asked from inside the page, as a browser asks from a sandbox, with nothing of the session.
    let plain = crate::client();
    let from_the_page = plain
        .get(format!("{}/api/me", rig.url))
        .header(header::ORIGIN, "null")
        .header("sec-fetch-site", "cross-site")
        .send()
        .await
        .unwrap();
    assert_eq!(from_the_page.status(), StatusCode::UNAUTHORIZED);
    // A way in to pages is no way in to a mockup, and one nobody was given leads nowhere.
    assert_eq!(fetch(&rig, &format!("/mockups/in/{name}/")).await.status(), StatusCode::NOT_FOUND);
    assert_eq!(fetch(&rig, "/pages/in/not-a-way-in/web/index.html").await.status(), StatusCode::NOT_FOUND);
    // Its own folder's address is its page, with `/` at its end.
    let bare = fetch(&rig, &format!("/pages/in/{name}")).await;
    assert_eq!(bare.headers()[header::LOCATION], format!("/pages/in/{name}/"));
}

#[tokio::test]
async fn a_pages_own_address_lands_on_its_way_in_with_what_was_asked_after_its_question_mark_as_it_came() {
    // A page that reads its own address (an engine opened at a frame, a
    // simulation at a step) is opened by it in a tab or on a phone: what is
    // after the `?` goes with it, byte for byte, and nothing where nothing was.
    let rig = Rig::new().await;
    sim(&rig).await;
    let mine = opened(&rig, "web/index.html").await;
    let plain = crate::client_builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let sent = |asked: &'static str| {
        let (plain, rig) = (&plain, &rig);
        async move {
            let answer =
                plain.get(format!("{}{asked}", rig.url)).bearer_auth(&rig.token).send().await.unwrap();
            assert_eq!(answer.status(), StatusCode::SEE_OTHER, "{asked}");
            answer.headers()[header::LOCATION].to_str().unwrap().to_string()
        }
    };
    let cases = [
        ("/pages/sim/web/index.html?frame=40", "?frame=40"),
        (
            "/pages/sim/web/index.html?q=a%26b&at=%23here&say=a+b&x=%2B%20",
            "?q=a%26b&at=%23here&say=a+b&x=%2B%20",
        ),
        ("/pages/sim/web/index.html", ""),
        ("/pages/sim/web/index.html?", ""),
        // What a page of the client says beside the cookie (`by`) is the
        // factory's, and is told to no page under a way in.
        ("/pages/sim/web/index.html?frame=40&by=0123abcd", "?frame=40"),
        ("/pages/sim/web/index.html?by=0123abcd", ""),
    ];
    for (asked, kept) in cases {
        assert_eq!(sent(asked).await, format!("{mine}{kept}"), "{asked}");
    }
    // And a way in's own folder, asked without its `/`, keeps it as well.
    let name = mine.trim_start_matches("/pages/in/").split('/').next().unwrap().to_string();
    let bare = fetch(&rig, &format!("/pages/in/{name}?frame=40&say=a+b")).await;
    assert_eq!(bare.headers()[header::LOCATION], format!("/pages/in/{name}/?frame=40&say=a+b"));
    let bare = fetch(&rig, &format!("/pages/in/{name}?")).await;
    assert_eq!(bare.headers()[header::LOCATION], format!("/pages/in/{name}/"));
}

#[tokio::test]
async fn a_way_in_says_how_long_it_has_left_and_one_asked_for_past_half_of_it_is_new_while_the_old_runs_out()
{
    // A factory told its ways in last eight seconds (`--way-lasts 8`), on a clock the test moves.
    let clock = kernel::ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(
        Rig::with("api-wayslast", |config, _| {
            config.clock = Some(std::sync::Arc::new(moved));
            config.way_lasts_ms = Some(8_000);
        })
        .await,
    )
    .await;
    sim(&rig).await;
    let (status, first) = way(&rig, Some(&rig.token), "web/index.html").await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["left"], 8_000, "{first}");
    let first = first["path"].as_str().unwrap().to_string();
    assert_eq!(beside(&rig, &first, "web/style.css").await.0, StatusCode::OK);

    // Asked again with more than half left, it is the same one, with what it has left.
    clock.advance(std::time::Duration::from_secs(3));
    let (_, again) = way(&rig, Some(&rig.token), "web/index.html").await;
    assert_eq!(again["path"], first.as_str(), "{again}");
    assert_eq!(again["left"], 5_000, "{again}");

    // Asked as a page shown under it asks, past half of it: a new one, lasting as long, and the old still serving.
    clock.advance(std::time::Duration::from_secs(3));
    let (_, renewed) = way(&rig, Some(&rig.token), "web/index.html").await;
    let renewed_path = renewed["path"].as_str().unwrap().to_string();
    assert_ne!(renewed_path, first, "a new way in, past half of the old one");
    assert_eq!(renewed["left"], 8_000, "{renewed}");
    assert_eq!(
        beside(&rig, &first, "web/main.js").await.0,
        StatusCode::OK,
        "the old one serves until it runs out"
    );

    // Once the old has run out its page and every file of it are refused, and the new one serves them all.
    clock.advance(std::time::Duration::from_secs(3));
    for file in ["web/index.html", "web/style.css", "web/main.js", "sim/engine.js"] {
        assert_eq!(
            beside(&rig, &first, file).await.0,
            StatusCode::NOT_FOUND,
            "{file} under the way in that ran out"
        );
        assert_eq!(beside(&rig, &renewed_path, file).await.0, StatusCode::OK, "{file} under the new way in");
    }
    // The page itself is never kept by the browser, so a way in that ran out is never drawn from its cache.
    let page = fetch(&rig, &renewed_path).await;
    assert_eq!(page.headers()[header::CACHE_CONTROL], "no-store");
}

/// The way in to the project's pages for `token`, asked by a page shown under `holds` to be kept on.
async fn keep(rig: &Rig, token: &str, holds: &str) -> (StatusCode, Value) {
    let body = json!({ "project": "sim", "path": "web/index.html", "holds": holds });
    rig.call(Method::POST, "/api/livepages/way", Some(token), Some(body)).await
}

#[tokio::test]
async fn a_way_in_a_page_holds_is_kept_on_while_it_lasts_for_its_reader_alone_and_never_brought_back() {
    // A factory told its ways in last eight seconds (`--way-lasts 8`), on a clock the test moves.
    let clock = kernel::ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(
        Rig::with("api-wayskept", |config, _| {
            config.clock = Some(std::sync::Arc::new(moved));
            config.way_lasts_ms = Some(8_000);
        })
        .await,
    )
    .await;
    sim(&rig).await;
    let held = opened(&rig, "web/index.html").await;

    // Asked to be kept on by the page shown under it, past half of it: the same, lasting as long again from now,
    // and serving past where it would have run out. Kept on again, and again it serves.
    for first in [6, 2] {
        clock.advance(std::time::Duration::from_secs(first));
        let (status, kept) = keep(&rig, &rig.token, &held).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        assert_eq!(kept["path"], held.as_str(), "the way in the page holds is kept on: {kept}");
        assert_eq!(kept["left"], 8_000, "{kept}");
        clock.advance(std::time::Duration::from_secs(4));
        assert_eq!(
            beside(&rig, &held, "web/style.css").await.0,
            StatusCode::OK,
            "kept on, it serves past its end"
        );
    }

    // Somebody else holding its address is given a way in of their own, and keeps nothing of this one on.
    let made = rig
        .send("/api/credentials", json!({ "name": "helper", "scopes": kernel::principal::AGENT_SCOPES }))
        .await;
    let helper = made["token"].as_str().unwrap().to_string();
    let (status, theirs) = keep(&rig, &helper, &held).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert_ne!(theirs["path"], held.as_str(), "another reader is never handed this way in: {theirs}");

    // A page of the same project under it keeps it on too: a way in leads to the project's pages.
    let (_, other) = rig
        .call(
            Method::POST,
            "/api/livepages/way",
            Some(&rig.token),
            Some(json!({ "project": "sim", "path": "web/index.html", "holds": held.replace("web/index.html", "sim/engine.js") })),
        )
        .await;
    assert_eq!(other["path"], held.as_str(), "{other}");

    // Once it has run out it is never brought back: a new one is given, and the old refuses everything.
    clock.advance(std::time::Duration::from_secs(9));
    assert_eq!(beside(&rig, &held, "web/style.css").await.0, StatusCode::NOT_FOUND);
    let (_, after) = keep(&rig, &rig.token, &held).await;
    let renewed = after["path"].as_str().unwrap().to_string();
    assert_ne!(renewed, held, "a way in that ran out is not kept on");
    assert_eq!(beside(&rig, &held, "web/index.html").await.0, StatusCode::NOT_FOUND);
    assert_eq!(beside(&rig, &renewed, "web/index.html").await.0, StatusCode::OK);

    // What names no way in, or one of another kind, keeps nothing on.
    for holds in ["/pages/in/not-a-way-in/web/index.html", "/mockups/in/x/", "", "web/index.html"] {
        let (status, said) = keep(&rig, &rig.token, holds).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        assert_eq!(said["path"], renewed.as_str(), "{holds}: the way in there is, asked for as ever: {said}");
    }
}
