//! What the program writes out of itself (`api::documented`): which pages
//! there are, held to a kept list (`contract/docs.txt`) as the other
//! contract files are; and the action that writes them into a project.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The pages a kept list says there are.
fn pages_of(listed: &str) -> BTreeSet<String> {
    listed.lines().filter_map(|line| line.strip_prefix("page ")).map(str::to_string).collect()
}

/// The head of a kept list: what it says of every page.
fn head_of(listed: &str) -> Option<String> {
    listed.lines().find_map(|line| line.strip_prefix("head ")).map(str::to_string)
}

/// The gate. What the program writes out now is listed as the kept file
/// lists it, and compared: a page added is written down by asking
/// (`WRITE_DOCS=1`), and one taken away, which somebody may link to, or a
/// head that says otherwise, only by saying why (`BREAK_DOCS="why"`), which
/// is kept in `docs-broken.txt`.
#[tokio::test]
async fn the_docs_kept_with_the_code_are_the_pages_this_program_writes_out() {
    let rig = Rig::fresh().await;
    let pages = api::documented::pages(rig.node().app.engine.registry());
    let now = manual::pages::listed(&pages);
    let file = repo().join("contract").join("docs.txt");
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    let (was, is) = (pages_of(&kept), pages_of(&now));
    let mut broken: Vec<String> =
        was.difference(&is).map(|page| format!("page {page} is no longer written")).collect();
    if !kept.is_empty() && head_of(&kept) != head_of(&now) {
        broken.push(format!(
            "every page's head said `{}` and says `{}`",
            head_of(&kept).unwrap_or_default(),
            head_of(&now).unwrap_or_default()
        ));
    }
    let added: Vec<&String> = is.difference(&was).collect();
    match (std::env::var("BREAK_DOCS"), std::env::var_os("WRITE_DOCS")) {
        (Ok(why), _) => {
            let now_ms =
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
            let day = crate::steps::day(now_ms as i64);
            let mut kept_broken = std::fs::read_to_string(repo().join("contract/docs-broken.txt")).unwrap_or_else(|_| {
                "# Every page the program writes out of itself that was taken away, or a head that came to say\n\
                 # something else: the day, what, and why. A test adds to this when asked\n\
                 # (BREAK_DOCS=\"why\" cargo test -p api the_docs); nothing is taken off it.\n"
                    .to_string()
            });
            for line in &broken {
                kept_broken.push_str(&format!("{day}\t{line}\t{why}\n"));
            }
            std::fs::write(repo().join("contract/docs-broken.txt"), kept_broken).unwrap();
            std::fs::write(&file, now).unwrap();
        }
        (_, Some(_)) => {
            assert!(
                broken.is_empty(),
                "{}\nthat breaks what a reader may link to: BREAK_DOCS=\"why\" cargo test -p api the_docs",
                broken.join("\n")
            );
            std::fs::write(&file, now).unwrap();
        }
        _ => {
            assert!(
                broken.is_empty(),
                "the pages the program writes out are not those kept in contract/docs.txt:\n{}\nsomebody may link to it: where it is meant, BREAK_DOCS=\"why\" cargo test -p api the_docs",
                broken.join("\n")
            );
            assert!(
                added.is_empty() && kept == now,
                "pages the program writes out that contract/docs.txt does not list:\n{}\nwrite them down with WRITE_DOCS=1 cargo test -p api the_docs",
                added.iter().map(|page| format!("page {page}")).collect::<Vec<_>>().join("\n")
            );
        }
    }
}

/// What the action the pages are written with says of what it is: every
/// action and event there is has its page, and the index links each.
#[tokio::test]
async fn every_action_event_and_blueprint_that_ships_has_a_page_the_index_links() {
    let rig = Rig::fresh().await;
    let registry = rig.node().app.engine.registry();
    let pages = api::documented::pages(registry);
    let index = &pages["index.md"];
    let head = format!("---\npublic: true\nversion: {}\n---\n", manual::VERSION);
    for (page, text) in &pages {
        assert!(text.starts_with(&head), "{page} says it is public and the version first");
        if page != "index.md" {
            assert!(index.contains(&format!("]({page})")), "the index links {page}");
        }
    }
    let mut actions = behaviour::intrinsics();
    actions.extend(registry.specs().specs().iter().cloned());
    for action in &actions {
        let page = &pages[&manual::pages::action_page(&action.name)];
        assert!(page.contains(&action.summary), "{} says what it does", action.name);
    }
    for event in registry.events().specs() {
        assert!(pages[&manual::pages::event_page(&event.topic)].contains(&event.summary), "{}", event.topic);
    }
    for page in ["releases.md", "index.md"] {
        assert!(pages.contains_key(page), "{page}");
    }
}

#[test]
fn every_setting_of_a_behaviour_that_ships_in_rust_says_what_it_is() {
    let shipped = behaviours::shipped();
    let mut unsaid = Vec::new();
    for meta in shipped.all().map(|one| one.meta()) {
        for setting in &meta.takes {
            if setting.sentence.trim().is_empty() {
                unsaid.push(format!("{}: `{}`", meta.named(), setting.name));
            }
        }
    }
    assert!(
        unsaid.is_empty(),
        "settings of blueprints that ship that say nothing of what they are:\n{}",
        unsaid.join("\n")
    );
}

/// Applies a behaviour of one step that writes the pages into `with`'s
/// folder of `shop`, as `token`.
async fn export(rig: &Rig, token: &str, to: &str) -> (StatusCode, Value) {
    let source = format!(
        "blueprint: reference\npermissions: [projects]\nsteps:\n  written:\n    do: docs.export\n    with: {{ to: \"{to}\" }}\noutputs:\n  written: ${{ steps.written.out }}\n"
    );
    let asked = json!({ "source": source, "project": "shop", "wait": true, "force": true });
    rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await
}

#[tokio::test]
async fn docs_export_writes_the_pages_into_a_folder_of_the_project_and_replaces_only_what_it_wrote() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();

    let (status, applied) = export(&rig, &rig.token, "docs/reference").await;
    assert_eq!((status, &applied["finished"]["status"]), (StatusCode::OK, &json!("ok")), "{applied}");
    let written = &applied["finished"]["outputs"]["written"];
    assert_eq!(written["changed"], true, "{written}");
    assert_eq!(written["version"], manual::VERSION);
    assert_eq!(written["to"], "docs/reference");
    let made = api::documented::pages(rig.node().app.engine.registry());
    assert_eq!(written["pages"], made.len());
    for (page, text) in &made {
        assert_eq!(&std::fs::read_to_string(dir.join("docs/reference").join(page)).unwrap(), text, "{page}");
    }

    // Again, with nothing changed: nothing is written.
    let (_, again) = export(&rig, &rig.token, "docs/reference").await;
    assert_eq!(again["finished"]["outputs"]["written"]["changed"], false, "{again}");

    // A folder that holds what no export wrote is left as it is.
    std::fs::write(dir.join("docs/reference/mine.md"), "mine").unwrap();
    let (_, refused) = export(&rig, &rig.token, "docs/reference").await;
    assert_eq!(refused["finished"]["status"], "failed", "{refused}");
    assert!(refused.to_string().contains("which no export put there"), "{refused}");
    assert_eq!(std::fs::read_to_string(dir.join("docs/reference/mine.md")).unwrap(), "mine");

    // Nowhere but a folder of the project.
    for elsewhere in ["../outside", "", "@blueprints/reference"] {
        let (_, refused) = export(&rig, &rig.token, elsewhere).await;
        assert_eq!(refused["finished"]["status"], "failed", "`{elsewhere}`: {refused}");
    }
    assert!(!dir.join("../outside").exists());

    // Writing the project's files is what it takes, and no more.
    let made = rig
        .send("/api/credentials", json!({ "name": "reader", "scopes": ["blueprints", "projects:read"] }))
        .await;
    let reader = made["token"].as_str().unwrap().to_string();
    let (status, answer) = export(&rig, &reader, "docs/other").await;
    assert!(status != StatusCode::OK || answer["finished"]["status"] == "failed", "{answer}");
    assert!(answer.to_string().contains("projects:write"), "{answer}");
    assert!(!dir.join("docs/other").exists());
    let made =
        rig.send("/api/credentials", json!({ "name": "writer", "scopes": ["blueprints", "projects"] })).await;
    let writer = made["token"].as_str().unwrap().to_string();
    let (_, answer) = export(&rig, &writer, "docs/other").await;
    assert_eq!(answer["finished"]["status"], "ok", "{answer}");
    assert!(dir.join("docs/other/index.md").is_file());
}

/// Every behaviour a public guide writes out whole (a block of JavaScript
/// that says its meta), and the guide it is in.
fn behaviours_written_out() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (guide, text) in manual::guides::GUIDES {
        for block in text.split("```js\n").skip(1) {
            let block = block.split("```").next().unwrap_or_default();
            if block.contains("var meta = {") && block.contains("function next(") {
                found.push((guide.to_string(), block.to_string()));
            }
        }
    }
    found
}

/// What a guide shows a person to write is what the factory loads: each
/// such behaviour is loaded as one of the factory's own, its meta read,
/// what it may decide checked and its cases run, as `mw behaviour load`
/// loads one.
#[tokio::test]
async fn every_behaviour_a_guide_writes_out_loads_as_it_is_written() {
    let rig = Rig::new().await;
    let all = behaviours_written_out();
    assert!(all.len() >= 10, "the guides write out {} blueprints", all.len());
    let catalog = rig.read("/api/actions").await;
    let actions: BTreeSet<&str> =
        catalog["actions"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    for (guide, source) in all {
        let (status, loaded) =
            rig.post("/api/blueprints", json!({ "source": source, "file": "guide.js" })).await;
        assert_eq!(status, StatusCode::OK, "a blueprint docs/{guide}.md writes out does not load: {loaded}");
        let shown = rig.read(&format!("/api/blueprints/{}", loaded["name"].as_str().unwrap())).await;
        let meta = &shown["versions"].as_array().unwrap().last().unwrap()["meta"];
        for does in meta["does"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            assert!(
                actions.contains(does),
                "docs/{guide}.md: `{}` may decide `{does}`, which is no action",
                loaded["name"]
            );
        }
    }
}

/// Whether `text` calls something by the word a project was once to be read as (`resource group`), however it is
/// spaced or capitalised: the word is put together here, so that this file does not say it either.
fn says_the_old_word(text: &str) -> bool {
    let words: String =
        text.to_lowercase().replace(['-', '_'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    words.contains(&["resource", "group"].join(" "))
}

/// Every file under `dir` whose name ends in one of `endings`.
fn files_under(dir: &Path, endings: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if endings.iter().any(|ending| path.to_string_lossy().ends_with(ending)) {
                found.push(path);
            }
        }
    }
    found
}

/// One language (cards 900 and 940; the owner, 2026-12-04, by DDD): a project is a project wherever it is read. No
/// page the program writes out of itself (its help, guides and every action's and event's page) calls one by the
/// word people were once to read for it, and nor does any sentence of its own: every crate's source, the blueprints
/// that ship and their words, and the packages. The client is held to the same by the classic client's `src/oneword.test.ts`.
#[tokio::test]
async fn nothing_the_program_writes_or_says_calls_a_project_by_another_word() {
    let rig = Rig::fresh().await;
    let pages = api::documented::pages(rig.node().app.engine.registry());
    assert!(pages.len() > 100, "the pages are written, got {}", pages.len());
    let paged: Vec<&String> =
        pages.iter().filter(|(_, text)| says_the_old_word(text)).map(|(page, _)| page).collect();
    assert!(paged.is_empty(), "pages the program writes that call a project by another word: {paged:?}");
    let top = repo();
    let mut sources: Vec<PathBuf> = std::fs::read_dir(top.join("crates"))
        .unwrap()
        .flatten()
        .flat_map(|krate| files_under(&krate.path().join("src"), &[".rs", ".md", ".txt", ".json", ".toml"]))
        .collect();
    sources.extend(files_under(&top.join("behaviours"), &[".js", ".md", ".json", ".toml"]));
    sources.extend(files_under(&top.join("extensions"), &[".bp", ".md", ".js", ".json", ".toml"]));
    sources.push(top.join("contract").join("docs.txt"));
    assert!(sources.len() > 500, "the program's own files are read, got {}", sources.len());
    let saying: Vec<String> = sources
        .iter()
        .filter(|path| std::fs::read_to_string(path).is_ok_and(|text| says_the_old_word(&text)))
        .map(|path| path.strip_prefix(&top).unwrap_or(path).display().to_string())
        .collect();
    assert!(saying.is_empty(), "files of the program that call a project by another word: {saying:?}");
}
