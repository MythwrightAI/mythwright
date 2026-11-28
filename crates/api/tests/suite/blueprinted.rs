//! Where a project keeps blueprints of its own, over HTTP: where the
//! factory keeps them, in its own data folder and never the project's,
//! named by paths that begin `@blueprints/`; and before that, where it
//! says one, a folder of its repository, a name with a file in both being
//! refused; or none. One that keeps none runs what ships whatever there is
//! and has no fork; one that said nothing reads nothing of its repository,
//! as every project of a factory from before that said nothing does from
//! this program on. What is running goes on with what was vouched for
//! when it was applied. The place goes into a copy, into the Trash with
//! its project and back, and away with it for good; and what a folder of
//! the repository holds is moved into it by one asking.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const KEPT: &str = "/api/projects/shop/blueprints";
/// A package whose one blueprint says its version, and goes on hearing
/// something once its steps have run, so that it is still there to be
/// said to be behind.
fn package(version: u32) -> String {
    format!(
        "extension: reach\ntitle: Reach\nblueprints:\n  round: |\n    blueprint: reach/round\n    version: {version}\n    \
         on:\n      poke:\n        event: reach.poke\n        steps:\n          heard: {{ do: noop }}\n    \
         steps:\n      made: {{ do: noop }}\n"
    )
}

/// What a project's own file of `reach/round` says: another version, with a step more.
fn forked() -> String {
    "blueprint: reach/round\nversion: 7\non:\n  poke:\n    event: reach.poke\n    steps:\n      heard: { do: noop }\n\
     steps:\n  made: { do: noop }\n  also: { do: noop }\n"
        .to_string()
}

/// A factory with the package installed and a project, Shop, the factory made.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/extensions", json!({ "source": package(1) })).await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig
}

/// Writes a file of Shop's through the daemon, as its owner: vouched for.
async fn write(rig: &Rig, path: &str, text: &str) {
    let body = json!({ "path": path, "content": text });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// The keys of the steps the main run of what `reach/round` applied for Shop ran.
async fn ran(rig: &Rig) -> Vec<String> {
    let body = json!({ "blueprint": "reach/round", "project": "shop", "wait": true });
    let applied = rig.send("/api/apply", body).await;
    let instance = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}")).to_string();
    let runs = rig.read(&format!("/api/runs?instance={instance}&limit=10")).await;
    let main = runs["runs"].as_array().unwrap().iter().find(|run| run["flow"] == "main").cloned();
    let main = main.unwrap_or_else(|| panic!("{applied} {runs}"));
    let run = rig.read(&format!("/api/runs/{}", main["id"].as_str().unwrap())).await;
    let steps = run["steps"].as_array().unwrap_or_else(|| panic!("{run}"));
    let mut keys: Vec<String> = steps
        .iter()
        .map(|step| step["step"].as_str().unwrap_or_else(|| panic!("{step}")).to_string())
        .collect();
    keys.sort();
    keys
}

/// Where a file `path` of Shop's own is on the disk: in the factory's place
/// for them, and the project's folder, as `(place, folder)`.
fn on_disk(rig: &Rig, path: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let projects = &rig.node().app.studio.projects;
    (projects.place_of("shop").join(path), projects.dir_of("shop").unwrap().join(path))
}

/// The file a project's own text of `reach/round` is, where the factory keeps it.
fn placed() -> String {
    format!("@blueprints/{}", brand::blueprint_file("reach/round"))
}

#[tokio::test]
async fn a_folder_is_said_within_the_project_and_by_whoever_may_take_one_up() {
    let rig = shop().await;
    for (asked, says) in [
        (json!({ "folder": "../elsewhere" }), "does not stay within the project"),
        (json!({ "folder": "/etc" }), "is not a path within the project"),
        (json!({ "folder": "@blueprints" }), "is not a path within the project"),
        (json!({ "folder": "." }), "is no folder of blueprints"),
        (json!({ "folder": "a", "none": true }), "say one of"),
        (json!({}), "say one of"),
    ] {
        let (status, refused) = rig.post(KEPT, asked.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{asked}: {refused}");
        assert!(
            refused["error"]["message"].as_str().unwrap_or_default().contains(says),
            "{asked}: {refused}"
        );
    }
    // A file, and a link that leads out of the project's folder.
    write(&rig, "notes.md", "words").await;
    let (status, refused) = rig.post(KEPT, json!({ "folder": "notes.md" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    #[cfg(unix)]
    {
        let dir = std::path::PathBuf::from(rig.read("/api/projects/shop").await["path"].as_str().unwrap());
        let outside = dir.parent().unwrap().join("elsewhere");
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("out")).unwrap();
        let (status, refused) = rig.post(KEPT, json!({ "folder": "out/bp" })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(
            refused["error"]["message"].as_str().unwrap_or_default().contains("leads out of"),
            "{refused}"
        );
    }
    // A path of the factory's place is no folder of the project's to leave by.
    let (status, refused) = rig
        .call(Method::GET, "/api/projects/shop/file?path=@blueprints/../../x", Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // A member may read where they are, and not change it.
    let made = rig
        .send("/api/credentials", json!({ "name": "member", "scopes": kernel::principal::MEMBER_SCOPES }))
        .await;
    let token = made["token"].as_str().unwrap().to_string();
    let (status, read) = rig.call(Method::GET, KEPT, Some(&token), None).await;
    assert_eq!((status, &read["blueprints"]["said"]), (StatusCode::OK, &json!("usual")), "{read}");
    let (status, refused) = rig.call(Method::POST, KEPT, Some(&token), Some(json!({ "none": true }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, refused) =
        rig.call(Method::POST, KEPT, Some(&token), Some(json!({ "move_in": true }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(rig.read(KEPT).await["blueprints"]["said"], "usual");
}

#[tokio::test]
async fn where_a_project_keeps_its_own_blueprints_and_what_the_factory_keeps_for_it_go_into_a_copy_of_the_factory()
 {
    let shared = crate::snapshots::Shared::new();
    let prod = shared.factory("prod").await;
    prod.send("/api/projects", json!({ "name": "Shop" })).await;
    prod.send(KEPT, json!({ "folder": "tools/bp" })).await;
    let body =
        json!({ "path": "@blueprints/kept.bp", "content": "blueprint: kept\nsteps:\n  one: { do: noop }\n" });
    let (status, answer) =
        prod.call(Method::PUT, "/api/projects/shop/file", Some(&prod.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let to = shared.snapshot("first");
    crate::snapshots::taken(&prod, &to).await;
    let copy = shared.copy("staging", &to).await;
    assert_eq!(
        copy.read(KEPT).await["blueprints"],
        json!({ "said": "folder", "folder": "tools/bp", "written": "@blueprints" })
    );
    let read = copy.read("/api/projects/shop/file?path=@blueprints/kept.bp").await;
    assert!(read["content"].as_str().unwrap_or_default().contains("blueprint: kept"), "{read}");
    assert!(copy.node().app.engine.library().is_own("kept", Some("shop")));
    // What the copy holds was looked at as it arrived, the place with the rest: a scan finds nothing new.
    let scanned = copy.send("/api/projects/shop/scan", json!({})).await;
    assert_eq!(scanned["changes"], json!([]), "{scanned}");
    crate::apart::held_to_the_lists(&copy.node().app.journal).await;
}

/// What the factory's journal keeps of where `project` keeps its own, and what is held of it in memory.
async fn kept_of(rig: &Rig, project: &str) -> (Option<Value>, Value) {
    let app = &rig.node().app;
    let kept = app.journal.kv_get(conductor::library::folders::NAMESPACE, project).await.unwrap();
    (kept, app.studio.projects.folders().of(project).shown())
}

/// What a project that said nothing is shown as.
fn usual() -> Value {
    json!({ "said": "usual", "folder": null, "written": "@blueprints" })
}

#[tokio::test]
async fn what_is_read_of_a_projects_own_where_the_factory_keeps_none_yet_makes_no_place_for_them() {
    let rig = shop().await;
    let place = rig.node().app.studio.projects.place_of("shop");
    assert!(!place.exists(), "nothing of its own is written yet");
    let (status, read) = rig
        .call(Method::GET, "/api/projects/shop/file?path=@blueprints/none.bp", Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{read}");
    let (status, refused) = rig
        .call(Method::GET, "/api/projects/shop/file?path=@blueprints/../up.bp", Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // A reading made it, and made it again under a project that had just gone into the Trash with it.
    assert!(!place.exists(), "a reading makes no folder");
    write(&rig, &placed(), &forked()).await;
    assert!(place.exists(), "what writes there makes it");
}

#[tokio::test]
async fn a_project_deleted_at_once_where_nothing_is_kept_in_the_trash_takes_what_it_said_and_what_is_kept_for_it()
 {
    let rig = shop().await;
    rig.send("/api/system/trash", json!({ "days": 0 })).await;
    write(&rig, &placed(), &forked()).await;
    rig.send(KEPT, json!({ "none": true })).await;
    let forgot = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await.1;
    assert!(forgot["trash"].is_null(), "{forgot}");
    assert_eq!(kept_of(&rig, "shop").await, (None, usual()));
    assert!(!rig.node().app.studio.projects.place_of("shop").exists());
}

#[tokio::test]
async fn a_project_made_by_the_assistant_that_is_built_in_begins_with_nothing_said_whatever_was_kept_under_its_name()
 {
    let rig = Rig::new().await;
    // Something said under its name before, as nothing this program writes leaves behind.
    let app = &rig.node().app;
    let stale = json!({ "folder": null });
    app.journal.kv_set(conductor::library::folders::NAMESPACE, "riverside-shop", &stale).await.unwrap();
    app.studio.projects.folders().put("riverside-shop", conductor::library::folders::Folder::Nowhere);
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "helper" })).await;
    rig.send(
        "/api/channels/general/messages",
        json!({ "body": "Please set up a new project Riverside Shop" }),
    )
    .await;
    rig.count("agent.turn.finished", 1).await;
    assert_eq!(rig.read("/api/projects").await["projects"][0]["id"], "riverside-shop");
    assert_eq!(kept_of(&rig, "riverside-shop").await, (None, usual()));
}

#[tokio::test]
async fn a_project_made_through_the_route_begins_with_nothing_said_whatever_was_kept_under_its_name() {
    let rig = Rig::new().await;
    let app = &rig.node().app;
    app.journal
        .kv_set(conductor::library::folders::NAMESPACE, "shop", &json!({ "folder": "old" }))
        .await
        .unwrap();
    app.studio.projects.folders().put("shop", conductor::library::folders::Folder::In("old".into()));
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    assert_eq!(kept_of(&rig, "shop").await, (None, usual()));
}

#[tokio::test]
async fn what_a_folder_of_its_repository_holds_is_moved_in_with_what_its_forks_were_made_from_and_left_where_it_was()
 {
    let rig = shop().await;
    let app = rig.node().app.clone();
    // A fork an earlier program made in the project's repository, with its record saying so.
    let file = format!("blueprints/{}", brand::blueprint_file("reach/round"));
    let words = "blueprints/reach/prompts/ask.md";
    write(&rig, &file, &forked()).await;
    write(&rig, words, "Ask it plainly.\n").await;
    write(&rig, &brand::blueprint_file("deploy"), "blueprint: deploy\nsteps:\n  one: { do: noop }\n").await;
    // One deeper in the repository, which is read by its whole path; and one where nothing is looked for.
    let deeper = format!("tools/{}", brand::blueprint_file("ship"));
    write(&rig, &deeper, "blueprint: tools/ship\nsteps:\n  one: { do: noop }\n").await;
    write(&rig, &format!(".hidden/{}", brand::blueprint_file("away")), "blueprint: away\n").await;
    let who = kernel::Principal::system();
    let origin = conductor::forked::Origin::of("reach/round", &forked(), &file, &who, 1);
    app.engine.fork_made("shop", origin, kernel::Source::actor(who.actor())).await.unwrap();
    rig.send(KEPT, json!({ "folder": "blueprints" })).await;
    assert_eq!(ran(&rig).await, ["also", "made"]);
    let library = app.engine.library().clone();
    assert!(library.is_own("tools/ship", Some("shop")), "read by its whole path while the folder is said");

    // Where the factory keeps them holds one of the names saying something else: nothing is moved.
    write(&rig, "@blueprints/deploy.bp", "blueprint: deploy\nsteps:\n  two: { do: noop }\n").await;
    let (status, refused) = rig.post(KEPT, json!({ "move_in": true })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap_or_default().contains("@blueprints/deploy.bp"),
        "{refused}"
    );
    assert!(!on_disk(&rig, &brand::blueprint_file("reach/round")).0.exists());
    assert_eq!(rig.read(KEPT).await["blueprints"]["said"], "folder");
    rig.call(Method::DELETE, "/api/projects/shop/file?path=@blueprints/deploy.bp", Some(&rig.token), None)
        .await;

    let moved = rig.send(KEPT, json!({ "move_in": true })).await;
    let to: Vec<&str> =
        moved["moved"].as_array().unwrap().iter().filter_map(|one| one["to"].as_str()).collect();
    assert_eq!(
        to,
        [
            "@blueprints/deploy.bp",
            "@blueprints/reach/prompts/ask.md",
            placed().as_str(),
            &format!("@blueprints/{deeper}")
        ],
        "{moved}"
    );
    assert!(library.is_own("tools/ship", Some("shop")), "and by the same name where the factory keeps it");
    assert!(!on_disk(&rig, &format!(".hidden/{}", brand::blueprint_file("away"))).0.exists());
    assert_eq!(moved["blueprints"], usual());
    assert_eq!(rig.read(KEPT).await["blueprints"], usual());
    // Each copied as it was, the repository's left as it was.
    for (from, there) in
        [(&file, placed()), (&words.to_string(), "@blueprints/reach/prompts/ask.md".to_string())]
    {
        let (_, repo) = on_disk(&rig, from);
        let (place, _) = on_disk(&rig, there.trim_start_matches("@blueprints/"));
        assert_eq!(std::fs::read(&repo).unwrap(), std::fs::read(&place).unwrap(), "{from}");
    }
    // What the fork was made from says where it is now, and it is the project's own still, vouched for by who moved it.
    assert_eq!(app.engine.forked_from("shop", "reach/round").await.unwrap().path, placed());
    assert_eq!(
        app.engine.library().called("reach/round", Some("shop")).as_deref(),
        Some(brand::blueprint_file("reach/round").as_str())
    );
    assert_eq!(ran(&rig).await, ["also", "made"]);
    // Asked again it finds them there as they are, and moves nothing over them.
    let again = rig.send(KEPT, json!({ "move_in": true, "from": "blueprints" })).await;
    assert_eq!(again["moved"].as_array().map(Vec::len), Some(4), "{again}");
}

#[tokio::test]
async fn a_factory_from_before_keeps_what_each_project_said_and_reads_no_folder_of_a_repository_it_did_not_say()
 {
    let mut rig = shop().await;
    // A project made of the source of this program: every blueprint that ships under
    // `blueprints/std/`, which a program from before read as the project's forks and passed over with a note.
    let source = rig.dir.join("source");
    std::fs::create_dir_all(source.join("blueprints/reach")).unwrap();
    std::fs::write(source.join("blueprints/reach").join(brand::blueprint_file("round")), forked()).unwrap();
    rig.send("/api/projects", json!({ "name": "Mine", "path": source })).await;
    // And one that said a folder of its own, as a program from before kept it.
    let app = rig.node().app.clone();
    std::fs::create_dir_all(on_disk(&rig, "old/reach").1).unwrap();
    std::fs::write(on_disk(&rig, &format!("old/{}", brand::blueprint_file("reach/round"))).1, forked())
        .unwrap();
    app.journal
        .kv_set(conductor::library::folders::NAMESPACE, "shop", &json!({ "folder": "old" }))
        .await
        .unwrap();
    rig.restart().await;

    let library = rig.node().app.engine.library().clone();
    assert_eq!(library.passed_over("reach/round", Some("mine")), None, "no note of a file it does not read");
    assert!(!library.is_own("reach/round", Some("mine")));
    assert_eq!(rig.read("/api/projects/mine/blueprints").await["blueprints"], usual());
    assert_eq!(rig.read(KEPT).await["blueprints"]["folder"], "old", "what it said is read as it was");
    assert!(library.is_own("reach/round", Some("shop")));
    // Moved in from where it read them before, it reads them where the factory keeps them.
    let moved = rig.send("/api/projects/mine/blueprints", json!({ "move_in": true })).await;
    assert_eq!(
        moved["moved"][0]["from"],
        json!(format!("blueprints/{}", brand::blueprint_file("reach/round"))),
        "{moved}"
    );
    assert!(
        library.is_own("reach/round", Some("mine")),
        "what the factory keeps for it is never passed over"
    );
    assert_eq!(library.passed_over("reach/round", Some("mine")), None);
    assert!(
        source.join("blueprints/reach").join(brand::blueprint_file("round")).is_file(),
        "the repository's left"
    );
}

/// What ships as `reach/round`, but that what it hears does `word`: a
/// text taken where its instance is, which following takes.
fn heard_as(word: &str) -> String {
    format!(
        "blueprint: reach/round\nversion: 1\non:\n  poke:\n    event: reach.poke\n    steps:\n      {word}: {{ do: noop }}\n\
         steps:\n  made: {{ do: noop }}\n"
    )
}

#[tokio::test]
async fn where_texts_are_not_followed_another_folder_of_its_own_is_taken_by_nothing_running() {
    let rig = shop().await;
    let file = brand::blueprint_file("reach/round");
    write(&rig, &format!("@blueprints/{file}"), &heard_as("noticed")).await;
    let body = json!({ "blueprint": "reach/round", "project": "shop", "wait": true });
    let instance = rig.send("/api/apply", body).await["instance"].as_str().unwrap().to_string();
    let before = rig.read(&format!("/api/instances/{instance}")).await;
    let mark = rig.mark();
    rig.send(KEPT, json!({ "none": true })).await;
    // Heard and gone through by what follows texts, which takes nothing here.
    rig.send(KEPT, json!({ "usual": true })).await;
    rig.event("project.blueprints", move |event| event.seq > mark && event.data["said"] == "usual").await;
    let taken = rig
        .said(journal::EventQuery { after: mark, topics: "instance.updated".into(), ..Default::default() })
        .await;
    assert!(taken.is_empty(), "{taken:?}");
    assert_eq!(rig.read(&format!("/api/instances/{instance}")).await["source"], before["source"]);
}

#[tokio::test]
async fn what_a_project_uses_lists_its_own_with_the_files_each_links_and_says_where_a_new_one_is_written() {
    let rig = shop().await;
    let text = "blueprint: tell\nsteps:\n  said:\n    do: text.put\n    with:\n      parts:\n        - from: ask.md\n        - from: none.md\n";
    write(&rig, "@blueprints/tell.bp", text).await;
    write(&rig, "@blueprints/prompts/ask.md", "Ask it plainly.\n").await;
    let used = rig.read("/api/blueprints/used").await;
    let shop = &used["projects"]["shop"];
    assert_eq!(shop["written"], "@blueprints", "{used}");
    let tell = shop["own"].as_array().unwrap().iter().find(|one| one["name"] == "tell").cloned();
    let tell = tell.unwrap_or_else(|| panic!("{used}"));
    assert_eq!(tell["file"], "@blueprints/tell.bp");
    assert_eq!(
        tell["links"],
        json!(["@blueprints/prompts/ask.md"]),
        "a file it names that is not there is not listed"
    );
    // One that keeps none writes none.
    rig.send(KEPT, json!({ "none": true })).await;
    assert_eq!(rig.read("/api/blueprints/used").await["projects"]["shop"]["written"], Value::Null);
}
