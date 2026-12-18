//! Storage (card 1629, `weighed`, decision 0053): what each project takes on disk, counted when somebody asks as
//! one whole count, each byte once and in one of the owner's five parts, said with when it was counted and whether
//! work ran since; a project's figures to whoever opens it, what is kept from some readers said once as `kept`, the
//! factory's own and the disks to `admin` alone; and the settings of the counts, the owner's to change.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

async fn shop(rig: &Rig) -> std::path::PathBuf {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    std::path::PathBuf::from(rig.read("/api/projects/shop").await["path"].as_str().unwrap())
}

fn write(at: &std::path::Path, path: &str, bytes: usize) {
    let file = at.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, vec![7u8; bytes]).unwrap();
}

async fn counted(rig: &Rig, token: &str) -> Value {
    let (status, said) = rig.call(Method::POST, "/api/storage/count", Some(token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said
}

fn project<'a>(said: &'a Value, id: &str) -> &'a Value {
    said["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == id)
        .unwrap_or_else(|| panic!("{said}"))
}

/// A part's line of a project as said: its files, and its bytes.
fn line(project: &Value, part: &str, line: &str) -> (u64, u64) {
    let part = project["parts"].as_array().unwrap().iter().find(|one| one["part"] == part).unwrap();
    let found = part["lines"].as_array().unwrap().iter().find(|one| one["line"] == line);
    found.map_or((0, 0), |one| (one["files"].as_u64().unwrap(), one["bytes"].as_u64().unwrap()))
}

async fn floor(rig: &Rig, seconds: u64) {
    let (status, said) = rig
        .call(
            Method::PUT,
            "/api/storage/settings",
            Some(&rig.token),
            Some(json!({ "floor_seconds": seconds })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

#[tokio::test]
async fn nothing_is_counted_until_somebody_asks_and_the_answer_says_so() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let said = rig.read("/api/storage").await;
    assert_eq!(said["counted"], Value::Null, "{said}");
    assert!(said["said"].as_str().unwrap().contains("storage count"), "says how to count: {said}");
    assert_eq!(project(&said, "shop")["counted"], false);
    assert_eq!(rig.count_of("storage.counted").await, 0, "asking what was counted counts nothing");
}

#[tokio::test]
async fn a_count_walks_every_project_once_and_says_each_part_in_the_owners_words_each_byte_once() {
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    floor(&rig, 0).await;
    let before = counted(&rig, &rig.token).await;
    write(&at, "notes/plan.md", 5_000);
    write(&at, "assets/hero.png", 20_000);
    write(&at, "target/debug/shop", 40_000);
    write(&at, ".lanes/shop-1/README.md", 3_000);
    write(&at, ".lanes/shop-1/target/debug/shop", 30_000);
    write(&rig.placed("shop"), "prompts/worker.md", 1_000);

    let said = counted(&rig, &rig.token).await;
    assert_eq!(said["walked"], true, "{said}");
    let (was, shop) = (project(&before, "shop"), project(&said, "shop"));
    let parts: Vec<&str> =
        shop["parts"].as_array().unwrap().iter().map(|one| one["says"].as_str().unwrap()).collect();
    assert_eq!(parts, ["Your files", "Media", "Versions", "Can be made again", "The Trash"]);
    // Each file written is one more file of its line, and of no other.
    let more = |part: &str, name: &str| line(shop, part, name).0 - line(was, part, name).0;
    assert_eq!(more("files", "folder"), 1, "the plan alone: {shop}");
    assert_eq!(more("files", "kept"), 1, "what the factory keeps for it");
    assert_eq!(more("files", "lanes"), 1, "a card's copy is a line of Your files");
    assert_eq!(more("media", "pictures"), 1);
    assert_eq!(more("made_again", "built"), 1);
    assert_eq!(more("made_again", "built_in_lanes"), 1);
    assert!(line(shop, "versions", "records").1 > 0, "its journal is its records, pages and what happened");
    let (_, built) = line(shop, "made_again", "built");
    assert!(built >= 40_000, "what the disk holds, at least its length: {built}");

    // Each byte once: the parts come to the whole, and every line to its part.
    let mut sum = 0;
    for part in shop["parts"].as_array().unwrap() {
        let lines: u64 =
            part["lines"].as_array().unwrap().iter().map(|one| one["bytes"].as_u64().unwrap()).sum();
        assert_eq!(part["bytes"].as_u64().unwrap(), lines, "{part}");
        sum += lines;
    }
    assert_eq!(shop["bytes"].as_u64().unwrap(), sum, "{shop}");
    // What it said is nothing of what it found: the route says that to each reader.
    let event = rig.event("storage.counted", |_| true).await;
    let mut keys: Vec<&String> = event.data.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["began", "by", "ended", "projects", "took_ms"], "{:?}", event.data);
}

#[cfg(unix)]
#[tokio::test]
async fn a_file_linked_twice_is_counted_once() {
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    write(&at, "target/debug/shop", 40_000);
    std::fs::hard_link(at.join("target/debug/shop"), at.join("target/debug/deps-shop")).unwrap();
    let said = counted(&rig, &rig.token).await;
    assert_eq!(line(project(&said, "shop"), "made_again", "built").0, 1, "{said}");
}

#[tokio::test]
async fn which_folders_count_as_build_output_is_a_setting_the_owner_changes() {
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    write(&at, "out/app.js", 4_000);
    let usual = rig.read("/api/storage/settings").await;
    assert_eq!(usual["built"], usual["usual"]["built"], "{usual}");
    assert!(usual["built"].as_array().unwrap().contains(&json!("target")));
    let first = counted(&rig, &rig.token).await;
    let (folder, built) = (
        line(project(&first, "shop"), "files", "folder").0,
        line(project(&first, "shop"), "made_again", "built").0,
    );

    let (status, said) = rig
        .call(
            Method::PUT,
            "/api/storage/settings",
            Some(&rig.token),
            Some(json!({ "built": ["out"], "floor_seconds": 0 })),
        )
        .await;
    assert_eq!((status, &said["built"]), (StatusCode::OK, &json!(["out"])), "{said}");
    rig.event("storage.set", |event| event.data["built"] == json!(["out"])).await;
    let again = counted(&rig, &rig.token).await;
    assert_eq!(
        line(project(&again, "shop"), "made_again", "built").0,
        built + 1,
        "named, it is build output: {again}"
    );
    assert_eq!(
        line(project(&again, "shop"), "files", "folder").0,
        folder - 1,
        "and no longer the project's file"
    );

    let (status, said) = rig
        .call(Method::PUT, "/api/storage/settings", Some(&rig.token), Some(json!({ "built": ["a/b"] })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
}

#[tokio::test]
async fn a_count_asked_within_the_floor_of_the_last_is_answered_by_it_and_walks_nothing() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let first = counted(&rig, &rig.token).await;
    let again = counted(&rig, &rig.token).await;
    assert_eq!(again["walked"], false, "{again}");
    assert_eq!(again["counted"], first["counted"]);
    assert_eq!(rig.count_of("storage.counted").await, 1);
    floor(&rig, 0).await;
    let walked = counted(&rig, &rig.token).await;
    assert_eq!(walked["walked"], true, "{walked}");
    assert_eq!(rig.count_of("storage.counted").await, 2);
}

#[tokio::test]
async fn a_run_that_ends_marks_its_project_changed_since_its_count_and_walks_nothing() {
    let rig = Rig::new().await;
    shop(&rig).await;
    floor(&rig, 0).await;
    // Counted until a count begins after the last of what setting the project up ran: then nothing ran since.
    let first = crate::soon("a count that nothing ran after", async {
        loop {
            let said = counted(&rig, &rig.token).await;
            if project(&said, "shop")["changed"] == false {
                break said;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    let walks = rig.count_of("storage.counted").await;
    let applied = rig
        .send("/api/apply", json!({ "source": "blueprint: tick\nsteps:\n  one: { do: noop }\n", "project": "shop", "wait": true }))
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // Heard as it is said, by what follows every run that ends; asked again until it is.
    let after = crate::soon("the project said changed since its count", async {
        loop {
            let said = rig.read("/api/storage").await;
            if project(&said, "shop")["changed"] == true {
                break said;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(after["counted"], first["counted"], "nothing walked: the count is the one it was");
    assert_eq!(rig.count_of("storage.counted").await, walks);
}

#[tokio::test]
async fn a_member_sees_only_the_projects_they_open_and_neither_the_factorys_own_nor_the_disks() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let owners = counted(&rig, &rig.token).await;
    assert!(owners["factory"]["bytes"].as_u64().unwrap() > 0, "{owners}");
    assert!(!owners["disks"].as_array().unwrap().is_empty(), "{owners}");
    let ids = |said: &Value| -> Vec<String> {
        said["projects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert!(ids(&owners).contains(&"b".to_string()));

    let (status, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK, "{hers}");
    assert_eq!(ids(&hers), ["a"]);
    assert_eq!((&hers["factory"], &hers["disks"]), (&Value::Null, &Value::Null), "{hers}");
    let (status, _) = rig.call(Method::GET, "/api/storage?project=b", Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a project not opened is not there");
    let (status, _) = rig
        .call(Method::PUT, "/api/storage/settings", Some(&grace), Some(json!({ "floor_seconds": 0 })))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "the settings are the owner's");
}

#[tokio::test]
async fn what_is_kept_from_some_readers_is_said_once_as_kept_and_never_in_its_line() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let made = json!({ "name": "a-ledger", "kept": true, "project": "a" });
    let channel = rig.send("/api/channels", made).await["id"].as_str().unwrap().to_string();
    let to = format!("{}/api/channels/{channel}/attachments?name=ledger.pdf", rig.url);
    let sent = crate::client().post(to).bearer_auth(&rig.token).body(vec![1u8; 9_000]);
    assert!(sent.send().await.unwrap().status().is_success());

    let owners = counted(&rig, &rig.token).await;
    let (files, bytes) = line(project(&owners, "a"), "media", "posted");
    assert_eq!(files, 1, "whoever manages the factory sees it in its line: {owners}");
    assert_eq!(project(&owners, "a")["kept"], Value::Null);

    let (_, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
    let a = project(&hers, "a");
    assert_eq!(line(a, "media", "posted"), (0, 0), "{a}");
    assert_eq!((a["kept"]["files"].as_u64(), a["kept"]["bytes"].as_u64()), (Some(1), Some(bytes)), "{a}");
    assert_eq!(a["bytes"], project(&owners, "a")["bytes"], "the same whole, one line folded");
}

#[tokio::test]
async fn a_count_cut_as_the_factory_stops_keeps_nothing_and_the_last_stays_with_its_age() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    floor(&rig, 0).await;
    let first = counted(&rig, &rig.token).await;
    rig.node().app.weighed.cut();
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{said}");
    assert_eq!(rig.read("/api/storage").await["counted"], first["counted"]);

    // Kept across a start, with its age; whether work ran meanwhile is not known.
    rig.restart().await;
    let after = rig.read("/api/storage").await;
    assert_eq!(after["counted"], first["counted"], "{after}");
    assert_eq!(project(&after, "shop")["changed"], Value::Null, "{after}");
}
