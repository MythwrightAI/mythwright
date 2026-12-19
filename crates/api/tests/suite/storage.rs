//! Storage (card 1629, `storage`, decision 0053): what each project takes on disk, counted when somebody asks as
//! one whole count, each byte once and in one of five parts, said with when it was counted and whether
//! work ran since; a project's figures to whoever opens it, what is kept from some readers said once as `kept`, the
//! factory's own and the disks to `admin` alone; and the settings of the counts, held to `admin`.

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

/// A part's line of a project as it is listed, if it is.
fn listed<'a>(project: &'a Value, part: &str, line: &str) -> Option<&'a Value> {
    let part = project["parts"].as_array().unwrap().iter().find(|one| one["part"] == part).unwrap();
    part["lines"].as_array().unwrap().iter().find(|one| one["line"] == line)
}

/// The data folder of the rig's factory.
fn data(rig: &Rig) -> std::path::PathBuf {
    rig.config.data_dir.clone()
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
async fn a_count_walks_every_project_once_and_says_each_part_in_plain_words_each_byte_once() {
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
    assert_eq!(parts, ["Your files", "Media", "Versions", "Can likely be made again", "The Trash"]);
    // Each file written is one more file of its line, and of no other.
    let more = |part: &str, name: &str| line(shop, part, name).0 - line(was, part, name).0;
    assert_eq!(more("files", "folder"), 1, "the plan alone: {shop}");
    assert_eq!(more("files", "kept"), 1, "what the factory keeps for it");
    assert_eq!(more("files", "lanes"), 1, "a card's copy is a line of Your files");
    assert_eq!(more("media", "pictures"), 1);
    assert_eq!(more("made_again", "built"), 1);
    assert_eq!(more("made_again", "built_in_lanes"), 1);
    // Its journal is its records, pages and what happened; kept in the factory's, it is said to be, and counted there.
    match rig.kept_in("shop").ends_with("journal.db") {
        true => {
            assert_eq!(line(shop, "versions", "records"), (0, 0), "{shop}");
            assert!(
                shop["records"].as_str().unwrap().contains("kept in the factory's own journal"),
                "{shop}"
            );
        }
        false => {
            assert!(
                line(shop, "versions", "records").1 > 0,
                "its journal is its records, pages and what happened"
            );
            assert_eq!(shop["records"], Value::Null, "{shop}");
        }
    }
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
    assert_eq!(
        keys,
        ["began", "by", "ended", "took_ms"],
        "how many projects the factory has is nobody's to hear: {:?}",
        event.data
    );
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
    assert!(listed(a, "media", "posted").is_none(), "a line all of which is kept is not listed: {a}");
    assert_eq!((a["kept"]["files"].as_u64(), a["kept"]["bytes"].as_u64()), (Some(1), Some(bytes)), "{a}");
    assert_eq!(a["kept"]["says"], "kept from some readers", "{a}");
    assert_eq!(a["bytes"], project(&owners, "a")["bytes"], "the same whole, one line folded");
}

#[tokio::test]
async fn a_count_cut_as_the_factory_stops_keeps_nothing_and_the_last_stays_with_its_age() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    floor(&rig, 0).await;
    let first = counted(&rig, &rig.token).await;
    rig.node().app.storage.cut();
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{said}");
    assert_eq!(rig.read("/api/storage").await["counted"], first["counted"]);

    // Kept across a start, with its age; whether work ran meanwhile is not known, until a run of the project's ends
    // after the start, which says it changed. It is never said to stand as it was.
    rig.restart().await;
    let after = rig.read("/api/storage").await;
    assert_eq!(after["counted"], first["counted"], "{after}");
    assert_ne!(project(&after, "shop")["changed"], json!(false), "{after}");
}

#[tokio::test]
async fn a_project_made_again_under_its_id_is_not_shown_the_figures_of_the_one_before() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let first = counted(&rig, &rig.token).await;
    assert_eq!(project(&first, "shop")["counted"], true);
    let (status, said) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Deleted for good, so that its name is free.
    crate::kept::elevated(&rig).await;
    let entry = said["trash"].as_str().unwrap_or_else(|| panic!("{said}")).to_string();
    let (status, said) =
        rig.call(Method::DELETE, &format!("/api/trash/{entry}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let elsewhere = rig.dir.join("shop-again");
    std::fs::create_dir_all(&elsewhere).unwrap();
    rig.send("/api/projects", json!({ "name": "Shop", "path": elsewhere, "set_up": false })).await;
    // Within the floor of the count, which was of the project before.
    let said = rig.read("/api/storage").await;
    let again = project(&said, "shop");
    assert_eq!(again["counted"], false, "another project under the same id: {again}");
    assert!(again["said"].as_str().unwrap().contains("not counted"), "{again}");

    // And a project whose folder moved since its count is not shown the figures of where it was.
    floor(&rig, 0).await;
    counted(&rig, &rig.token).await;
    let to = rig.dir.join("shop-moved");
    let (status, said) =
        rig.call(Method::POST, "/api/projects/shop/move", Some(&rig.token), Some(json!({ "to": to }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(project(&rig.read("/api/storage").await, "shop")["counted"], false);
}

#[tokio::test]
async fn a_count_sorted_by_other_names_of_build_output_is_not_shown_and_the_next_ask_walks() {
    let rig = Rig::new().await;
    shop(&rig).await;
    counted(&rig, &rig.token).await;
    let body = json!({ "built": ["out"] });
    let (status, said) = rig.call(Method::PUT, "/api/storage/settings", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let said = rig.read("/api/storage").await;
    assert_eq!(said["counted"], Value::Null, "counted by the names before: {said}");
    assert!(said["said"].as_str().unwrap().contains("names"), "says why: {said}");
    assert_eq!(project(&said, "shop")["counted"], false);
    let walked = counted(&rig, &rig.token).await;
    assert_eq!(walked["walked"], true, "within the floor, but of other names: {walked}");
}

#[cfg(unix)]
#[tokio::test]
async fn a_try_that_could_not_read_everything_keeps_the_last_count_and_says_it_was_incomplete() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    floor(&rig, 0).await;
    write(&at, "locked/plan.md", 5_000);
    let first = counted(&rig, &rig.token).await;
    std::fs::set_permissions(at.join("locked"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({}))).await;
    std::fs::set_permissions(at.join("locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(said["error"]["message"].as_str().unwrap().contains("could not read"), "{said}");
    let failed = rig.event("storage.failed", |_| true).await;
    assert!(failed.data["why"].as_str().unwrap().contains("could not read"), "{:?}", failed.data);
    let after = rig.read("/api/storage").await;
    assert_eq!(after["counted"], first["counted"], "the last whole count stays: {after}");
    assert_eq!(after["tried"]["whole"], false, "{after}");
    assert!(after["tried"]["unread"].to_string().contains("locked"), "the owner is told where: {after}");

    // A project's folder gone is no count of it either.
    std::fs::rename(&at, rig.dir.join("shop-gone")).unwrap();
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({}))).await;
    std::fs::rename(rig.dir.join("shop-gone"), &at).unwrap();
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert_eq!(rig.read("/api/storage").await["counted"], first["counted"]);
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_inside_a_project_brings_in_nothing_of_what_it_points_to() {
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    floor(&rig, 0).await;
    let before = counted(&rig, &rig.token).await;
    let outside = rig.dir.join("outside");
    write(&outside, "big/blob.bin", 3_000_000);
    std::os::unix::fs::symlink(outside.join("big"), at.join("big")).unwrap();
    std::os::unix::fs::symlink(outside.join("big/blob.bin"), at.join("blob.bin")).unwrap();
    let after = counted(&rig, &rig.token).await;
    let (was, now) =
        (line(project(&before, "shop"), "files", "folder"), line(project(&after, "shop"), "files", "folder"));
    assert_eq!(now.0 - was.0, 2, "the two links, as links: {after}");
    assert!(now.1 - was.1 < 100_000, "nothing of what they point to: {} bytes more", now.1 - was.1);
}

#[cfg(unix)]
#[tokio::test]
async fn a_projects_folder_reached_by_a_link_is_walked_once_under_its_project() {
    let rig = Rig::new().await;
    shop(&rig).await;
    floor(&rig, 0).await;
    // Its folder is in the data folder, and the project is given it by a link from outside.
    let real = data(&rig).join("projects").join("yard-real");
    write(&real, "notes/plan.md", 50_000);
    let link = rig.dir.join("yard-link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    rig.send("/api/projects", json!({ "name": "Yard", "path": link, "set_up": false })).await;
    let said = counted(&rig, &rig.token).await;
    let yard = project(&said, "yard");
    assert!(line(yard, "files", "folder").1 >= 50_000, "{yard}");
    let other =
        said["factory"]["lines"].as_array().unwrap().iter().find(|one| one["line"] == "other").cloned();
    let other = other.map_or(0, |one| one["bytes"].as_u64().unwrap());
    assert!(other < 50_000, "not counted a second time as the factory's: {other} bytes: {said}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_counts_asked_at_once_at_floor_zero_are_answered_by_one_walk_each_or_by_its_own() {
    let rig = Rig::new().await;
    shop(&rig).await;
    floor(&rig, 0).await;
    let (one, two) = tokio::join!(counted(&rig, &rig.token), counted(&rig, &rig.token));
    let walked = [&one, &two].iter().filter(|said| said["walked"] == true).count();
    assert_eq!(
        rig.count_of("storage.counted").await,
        walked,
        "each walk said once, and only a walk: {one} {two}"
    );
    let distinct: std::collections::BTreeSet<String> =
        [&one, &two].iter().map(|said| said["counted"].to_string()).collect();
    assert_eq!(distinct.len(), walked, "an answer is the walk it waited for, or its own: {one} {two}");
    // An answer that walked is the very count it walked, as its event says it.
    for said in [&one, &two].iter().filter(|said| said["walked"] == true) {
        let ended = said["counted"]["ended"].clone();
        rig.event("storage.counted", |event| event.data["ended"] == ended).await;
    }
    let kept = rig.read("/api/storage").await["counted"].clone();
    let latest =
        [&one, &two].iter().map(|said| said["counted"].clone()).max_by_key(|c| c["ended"].as_i64()).unwrap();
    assert_eq!(kept, latest, "the last kept is the last ended");
}

#[tokio::test]
async fn a_count_asked_without_waiting_says_counting_only_where_it_walks() {
    let rig = Rig::new().await;
    shop(&rig).await;
    counted(&rig, &rig.token).await;
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({ "wait": false }))).await;
    assert_eq!(status, StatusCode::OK, "answered by the last, within the floor: {said}");
    assert_eq!(said["walked"], false, "{said}");
    floor(&rig, 0).await;
    let mark = rig.mark();
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({ "wait": false }))).await;
    assert_eq!((status, &said["counting"]), (StatusCode::ACCEPTED, &json!(true)), "{said}");
    rig.follow_after(mark, "storage.counted").next().await.unwrap();
}

#[tokio::test]
async fn a_count_is_stamped_when_it_ended_after_what_it_read_and_walked() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let asked =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let said = counted(&rig, &rig.token).await;
    let answered =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let counted = &said["counted"];
    let (began, ended, took) = (
        counted["began"].as_i64().unwrap(),
        counted["ended"].as_i64().unwrap(),
        counted["took_ms"].as_i64().unwrap(),
    );
    assert!(asked <= began && began <= ended && ended <= answered, "{asked} {began} {ended} {answered}");
    assert_eq!(ended - began, took, "what it took is from its beginning to its end: {counted}");
}

#[cfg(unix)]
#[tokio::test]
async fn a_folder_whose_files_cannot_be_looked_at_makes_the_try_incomplete_and_never_a_count_of_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    floor(&rig, 0).await;
    write(&at, "closed/plan.md", 8_000);
    let first = counted(&rig, &rig.token).await;
    // Listed, but nothing in it may be looked at: its files are there, and what they hold is not known.
    std::fs::set_permissions(at.join("closed"), std::fs::Permissions::from_mode(0o644)).unwrap();
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({}))).await;
    std::fs::set_permissions(at.join("closed"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(status, StatusCode::CONFLICT, "not a count with the folder as nothing: {said}");
    let after = rig.read("/api/storage").await;
    assert_eq!(after["counted"], first["counted"], "{after}");
    assert!(after["tried"]["unread"].to_string().contains("closed"), "{after}");
}

#[cfg(unix)]
#[tokio::test]
async fn a_try_that_failed_says_it_was_tried_and_why_and_never_that_nothing_was_counted() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let at = std::path::PathBuf::from(rig.read("/api/projects/a").await["path"].as_str().unwrap());
    write(&at, "locked/plan.md", 5_000);
    std::fs::set_permissions(at.join("locked"), std::fs::Permissions::from_mode(0o000)).unwrap();
    // Asked first by a reader: what she is answered, what is said and what is kept name no folder of the machine.
    let (status, first) = rig.call(Method::POST, "/api/storage/count", Some(&grace), Some(json!({}))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{first}");
    assert!(first.to_string().contains("could not read everything"), "{first}");
    assert!(!first.to_string().contains("locked"), "{first}");
    let failed = rig.event("storage.failed", |_| true).await;
    assert!(!failed.data.to_string().contains("locked"), "{:?}", failed.data);

    let owners = rig.read("/api/storage").await;
    let said = owners["said"].as_str().unwrap();
    assert!(!said.contains("nothing has been counted"), "{owners}");
    assert!(said.contains("tried") && said.contains("could not read"), "{owners}");
    assert!(owners["tried"]["unread"].to_string().contains("locked"), "the owner is told which: {owners}");

    let (_, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
    let said = hers["said"].as_str().unwrap();
    assert!(said.contains("only whoever manages the factory can mend"), "{hers}");
    assert!(!hers.to_string().contains("locked"), "where is the machine's, not hers: {hers}");

    // Asked again within the floor, the try that failed answers, and nothing walks.
    let tries = rig.count_of("storage.failed").await;
    let (status, again) = rig.call(Method::POST, "/api/storage/count", Some(&grace), Some(json!({}))).await;
    std::fs::set_permissions(at.join("locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
    assert!(!again.to_string().contains("locked"), "{again}");
    assert_eq!(rig.count_of("storage.failed").await, tries, "no second walk within the floor");
}

#[tokio::test]
async fn a_try_that_failed_inside_tells_a_reader_so_in_plain_words_and_the_owner_what_failed() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    // What says whose each entry of the Trash is cannot be read: something inside, not the disk.
    let db = rig.node().app.journal.records_of(Some("a")).db().clone();
    db.call(|connection| connection.execute("ALTER TABLE trash RENAME TO trash_away", [])).await.unwrap();
    let inside = "no such table";

    let (status, first) = rig.call(Method::POST, "/api/storage/count", Some(&grace), Some(json!({}))).await;
    assert!(!status.is_success(), "{first}");
    assert!(!first.to_string().contains(inside), "the error's own words are not hers: {first}");
    assert!(first.to_string().contains("something inside the factory failed"), "{first}");
    let failed = rig.event("storage.failed", |_| true).await;
    assert!(!failed.data.to_string().contains(inside), "{:?}", failed.data);
    let (_, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
    assert!(!hers.to_string().contains(inside), "{hers}");
    assert!(hers["said"].as_str().unwrap().contains("only whoever manages the factory can mend"), "{hers}");
    let (status, again) = rig.call(Method::POST, "/api/storage/count", Some(&grace), Some(json!({}))).await;
    assert!(
        !status.is_success() && !again.to_string().contains(inside),
        "the refusal kept for the floor: {again}"
    );

    // Whoever manages the factory is told what failed, in its own words.
    let owners = rig.read("/api/storage").await;
    assert!(owners["tried"]["detail"].to_string().contains(inside), "{owners}");
    db.call(|connection| connection.execute("ALTER TABLE trash_away RENAME TO trash", [])).await.unwrap();
}

#[tokio::test]
async fn what_was_kept_from_some_readers_since_the_count_is_held_back_until_it_is_counted_again() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let made = json!({ "name": "a-talk", "project": "a" });
    let channel = rig.send("/api/channels", made).await["id"].as_str().unwrap().to_string();
    let to = format!("{}/api/channels/{channel}/attachments?name=plan.pdf", rig.url);
    let sent = crate::client().post(to).bearer_auth(&rig.token).body(vec![1u8; 9_000]);
    assert!(sent.send().await.unwrap().status().is_success());
    counted(&rig, &rig.token).await;
    let (_, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
    assert_eq!(line(project(&hers, "a"), "media", "posted").0, 1, "open when counted: {hers}");

    rig.send(&format!("/api/channels/{channel}/keep"), json!({})).await;
    let (_, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
    let a = project(&hers, "a");
    assert!(listed(a, "media", "posted").is_none(), "kept since: not shown in its line: {a}");
    assert!(a["held"].as_str().unwrap().contains("since the count"), "{a}");
    let owners = rig.read("/api/storage").await;
    assert_eq!(line(project(&owners, "a"), "media", "posted").0, 1, "whoever manages the factory reads it");
}

/// Attaches `bytes` bytes to `record`, as the rig's owner: the id the file is kept under.
async fn attach(rig: &Rig, record: &str, name: &str, bytes: usize) -> String {
    let to = format!("{}/api/records/{record}/attachments?name={name}", rig.url);
    let sent = crate::client().post(to).bearer_auth(&rig.token).body(vec![1u8; bytes]).send().await.unwrap();
    assert!(sent.status().is_success(), "{}", sent.status());
    sent.json::<Value>().await.unwrap()["id"].as_str().unwrap().to_string()
}

/// What the factory deletes at `path`, as the rig's owner.
async fn deleted(rig: &Rig, path: &str) {
    let (status, said) = rig.call(Method::DELETE, path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

#[tokio::test]
async fn what_is_deleted_of_a_project_is_in_the_trash_and_no_longer_in_its_line_while_it_is_kept() {
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    floor(&rig, 0).await;
    write(&at, "notes/plan.md", 50_000);
    rig.send("/api/board/shop/items", json!({ "title": "Fix the till" })).await;
    let first = counted(&rig, &rig.token).await;
    let was = project(&first, "shop");
    assert_eq!(line(was, "trash", "trashed"), (0, 0), "nothing is deleted yet: {was}");

    deleted(&rig, "/api/projects/shop/file?path=notes/plan.md").await;
    let second = counted(&rig, &rig.token).await;
    let with_the_file = project(&second, "shop");
    let (files, bytes) = line(with_the_file, "trash", "trashed");
    assert_eq!(files, 2, "the file, and the factory's note of where it was: {with_the_file}");
    let (before, after) = (line(was, "files", "folder"), line(with_the_file, "files", "folder"));
    assert_eq!(before.0 - after.0, 1, "no longer in its folder: {with_the_file}");
    let held = before.1 - after.1;
    assert!(held >= 50_000 && bytes >= held, "what it held is held still: {held} of {bytes}");

    // A card is rows, and so is what is kept of it in the Trash: it adds no file there, and is counted with the
    // project's records, as it was.
    deleted(&rig, "/api/board/items/shop-1").await;
    assert_eq!(rig.read("/api/trash").await["trash"].as_array().map(Vec::len), Some(2));
    let third = counted(&rig, &rig.token).await;
    assert_eq!(line(project(&third, "shop"), "trash", "trashed"), (files, bytes), "{third}");
}

#[tokio::test]
async fn what_is_attached_to_a_card_is_in_its_line_and_in_the_trash_once_it_is_taken_away() {
    let rig = Rig::new().await;
    shop(&rig).await;
    floor(&rig, 0).await;
    rig.send("/api/board/shop/items", json!({ "title": "Fix the till" })).await;
    let file = attach(&rig, "shop-1", "till.log", 20_000).await;
    let said = counted(&rig, &rig.token).await;
    let (files, bytes) = line(project(&said, "shop"), "media", "attached");
    assert_eq!(files, 1, "{said}");
    assert!(bytes >= 20_000, "{bytes}");
    let of_the_factory = |said: &Value| {
        said["factory"]["lines"].as_array().unwrap().iter().any(|one| one["line"] == "attached")
    };
    assert!(!of_the_factory(&said), "it is the project's, not the factory's: {said}");

    deleted(&rig, &format!("/api/records/shop-1/attachments/{file}")).await;
    let said = counted(&rig, &rig.token).await;
    let shop = project(&said, "shop");
    assert_eq!(line(shop, "media", "attached"), (0, 0), "{shop}");
    assert_eq!(line(shop, "trash", "trashed"), (files, bytes), "{shop}");
}

#[tokio::test]
async fn what_is_attached_to_a_row_of_a_private_table_is_said_to_a_member_as_kept_also_once_the_row_is_deleted()
 {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    floor(&rig, 0).await;
    let table = "blueprint: ledger\npermissions: [projects, records]\nsteps:\n  ledger:\n    do: collection.ensure\n    \
                 with: { name: ledger, reads: \"private:ledger\", fields: { title: { type: text, required: true } } }\n";
    let applied = rig.send("/api/apply", json!({ "source": table, "project": "a", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig.send("/api/collections/a/ledger/records", json!({ "fields": { "title": "Who owes what" } })).await;
    attach(&rig, "a-ledger-1", "owed.txt", 20_000).await;
    // And a card of the same project, which whoever opens it reads.
    rig.send("/api/board/a/items", json!({ "title": "Fix the till" })).await;
    attach(&rig, "a-1", "till.log", 40_000).await;

    for row in ["there", "in the Trash"] {
        let owners = counted(&rig, &rig.token).await;
        let (files, bytes) = line(project(&owners, "a"), "media", "attached");
        assert_eq!(files, 2, "whoever manages the factory sees both in the line, the rows {row}: {owners}");
        let (status, hers) = rig.call(Method::GET, "/api/storage", Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK, "{hers}");
        let a = project(&hers, "a");
        assert!(a["held"].is_null(), "nothing changed since the count: {a}");
        let (hers, of_hers) = line(a, "media", "attached");
        assert_eq!(hers, 1, "the rows {row}, a member is told of the card's file in its line alone: {a}");
        let kept = (a["kept"]["files"].as_u64(), a["kept"]["bytes"].as_u64());
        assert_eq!(kept, (Some(1), Some(bytes - of_hers)), "{a}");
        assert!(of_hers >= 40_000 && bytes - of_hers < 40_000, "which is which: {a}");
        if row == "there" {
            deleted(&rig, "/api/records/a-ledger-1").await;
            deleted(&rig, "/api/board/items/a-1").await;
        }
    }
}

#[tokio::test]
async fn what_a_project_commits_is_in_the_history_of_its_files() {
    let rig = Rig::new().await;
    let at = shop(&rig).await;
    floor(&rig, 0).await;
    let first = counted(&rig, &rig.token).await;
    // Bytes git cannot make smaller, so that what its history holds is at least what was committed.
    let mut next = 1u64;
    let noise: Vec<u8> = (0..60_000)
        .map(|_| {
            next = next.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (next >> 33) as u8
        })
        .collect();
    std::fs::write(at.join("plan.bin"), noise).unwrap();
    if !at.join(".git").exists() {
        crate::lanes::git(&at, &["init", "--quiet", "."]);
    }
    crate::lanes::git(&at, &["add", "plan.bin"]);
    let who = ["-c", "user.name=Ada", "-c", "user.email=ada@example.com"];
    crate::lanes::git(&at, &[&who[..], &["commit", "--quiet", "-m", "A plan"]].concat());

    let said = counted(&rig, &rig.token).await;
    let (was, now) = (project(&first, "shop"), project(&said, "shop"));
    let more = line(now, "versions", "history").1 - line(was, "versions", "history").1;
    assert!(more >= 60_000, "what was committed is in its history: {more} bytes more: {now}");
    let in_folder = line(now, "files", "folder").0 - line(was, "files", "folder").0;
    assert_eq!(in_folder, 1, "and the file itself in its folder, once: {now}");
}

/// The machine's clock, which fails the walk of a count that reads it while `fails` is said, and nothing else.
struct Failing {
    fails: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl kernel::Clock for Failing {
    fn now_ms(&self) -> i64 {
        if self.fails.load(std::sync::atomic::Ordering::SeqCst) {
            // The walk is a task of its own: the counts' crate is on its stack, and the route that asked is not.
            let from = std::backtrace::Backtrace::force_capture().to_string().replace('\\', "/");
            let walks = from.contains("storage/src/lib.rs") && !from.contains("routes/storage.rs");
            assert!(!walks, "the walk of a count failed, as this test asked");
        }
        kernel::SystemClock.now_ms()
    }

    fn sleep(&self, duration: std::time::Duration) -> kernel::BoxFut<'static, ()> {
        kernel::SystemClock.sleep(duration)
    }
}

#[tokio::test]
async fn a_walk_that_panicked_is_over_and_the_next_count_asked_walks() {
    let fails = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let clock = std::sync::Arc::new(Failing { fails: fails.clone() });
    let rig =
        Rig::owned(Rig::with("api-storage-panicked", |config, _| config.clock = Some(clock)).await).await;
    shop(&rig).await;
    fails.store(true, std::sync::atomic::Ordering::SeqCst);
    let (status, said) =
        rig.call(Method::POST, "/api/storage/count", Some(&rig.token), Some(json!({}))).await;
    fails.store(false, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{said}");
    assert!(said["error"]["message"].as_str().unwrap().contains("stopped before its end"), "{said}");
    let again = counted(&rig, &rig.token).await;
    assert_eq!(again["walked"], true, "{again}");
}

async fn followed_count(rig: &Rig, token: &str) -> Vec<Value> {
    let response = crate::client()
        .post(format!("{}/api/storage/count", rig.url))
        .bearer_auth(token)
        .json(&json!({"progress": true}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.headers()["content-type"], "application/x-ndjson");
    let body = response.text().await.unwrap();
    body.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

#[tokio::test]
async fn following_a_count_names_the_project_before_the_figures() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let lines = followed_count(&rig, &rig.token).await;
    assert!(lines.iter().any(|line| line == &json!({"counting": "shop"})), "{lines:?}");
    assert_eq!(lines.last().unwrap()["walked"], true);
}

#[tokio::test]
async fn following_a_count_names_only_open_projects_and_ends_with_the_answer() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let mut lines = followed_count(&rig, &grace).await;
    let answer = lines.pop().unwrap();
    assert_eq!(answer["walked"], true, "{answer}");
    assert_eq!(answer["projects"].as_array().unwrap().len(), 1);
    assert_eq!(answer["projects"][0]["id"], "a");
    for line in lines {
        assert!(line == json!({"counting":"a"}) || line == json!({"counting":null}), "{line}");
    }
}
