//! A project's folder moved to another place on the disk
//! (`POST /api/projects/{id}/move`): its row, its repository and every
//! card's worktree follow it, its settings files are followed where it
//! went, its environments are as they were, and work goes on there; the
//! channel says so once. Refused while anything works in the folder, and
//! for a place it may not go. Stopped anywhere in the middle, the next
//! start finishes it.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::{finished, git, move_card, moved, worked};

/// Asks for `shop`'s folder to go to `to`, as `token`.
async fn move_to(rig: &Rig, token: &str, to: &Path) -> (StatusCode, Value) {
    let body = json!({ "to": to.to_string_lossy() });
    rig.call(Method::POST, "/api/projects/shop/move", Some(token), Some(body)).await
}

fn why(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

/// Where the project's row says its folder is.
async fn path_of(rig: &Rig) -> PathBuf {
    PathBuf::from(rig.read("/api/projects/shop").await["path"].as_str().unwrap())
}

/// Where git says the repository at `dir` and each of its worktrees are,
/// none of them lost.
fn worktrees(dir: &Path) -> Vec<PathBuf> {
    let listed = git(dir, &["worktree", "list", "--porcelain"]);
    assert!(!listed.contains("prunable"), "{listed}");
    listed.lines().filter_map(|line| line.strip_prefix("worktree ")).map(PathBuf::from).collect()
}

/// How many times the project's channel said its folder went to `to`.
async fn said_moved(rig: &Rig, to: &Path) -> usize {
    let line = format!("The folder of `shop` is now at {}", to.display());
    crate::lanes::said(rig).await.lines().filter(|said| said.starts_with(&line)).count()
}

/// A card added, worked and passed by its person, and merged: its id.
async fn merged(rig: &Rig, dir: &Path, title: &str) -> String {
    let id = worked(rig, title).await;
    assert!(dir.join(".lanes").join(&id).is_dir(), "{id} is worked in a place of its own");
    finished(rig, &id).await;
    assert_eq!(git(dir, &["log", "-1", "--format=%s", "main"]), format!("{id}: {title}"));
    assert!(!dir.join(".lanes").join(&id).exists());
    id
}

/// A shop whose fleet's worker writes a line where it is run and whose
/// cards a person passes, with a card worked and merged, an environment,
/// and its settings files followed: the rig and the project's folder.
async fn shop() -> (Rig, PathBuf) {
    let rig = crate::lanes::rig().await;
    let (dir, _) = crate::lanes::shop(&rig, json!({})).await;
    let made = rig.send("/api/projects/shop/environments", json!({ "name": "staging" })).await;
    assert_eq!(made["name"], "staging", "{made}");
    let (status, set) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/environments/staging/vars/REGION",
            Some(&rig.token),
            Some(json!({ "value": "north" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let before = rig.mark();
    let (status, following) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(json!({ "on": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{following}");
    rig.event("settings.followed", |event| event.seq > before).await;
    merged(&rig, &dir, "Add a cart").await;
    (rig, dir)
}

/// What a project whose folder went to `to` comes to: its row says so, the
/// old one is gone, its repository and the card in a lane (`lane`) are
/// where they went, the channel said so once, its environment is as it
/// was, a settings file changed there is heard, the card in the lane is
/// passed and merged there, and another card is worked and merged there.
async fn goes_on_at(rig: &Rig, was: &Path, to: &Path, lane: &str) {
    assert_eq!(path_of(rig).await, to);
    assert!(!was.exists(), "the old folder is there still");
    assert_eq!(worktrees(to), [to.to_path_buf(), to.join(".lanes").join(lane)]);
    assert_eq!(said_moved(rig, to).await, 1, "{}", crate::lanes::said(rig).await);
    let staging = rig.read("/api/projects/shop/environments/staging").await;
    assert_eq!(staging["vars"]["REGION"]["value"], "north", "{staging}");

    // Its files are followed where they are now.
    let file = to.join(brand::ID).join(settings::file::kind("team").unwrap().folder).join("shop.toml");
    let text = rig.send("/api/projects/shop/settings/team/export", json!({})).await["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    let before = rig.mark();
    std::fs::write(&file, text.replacen("count = 1\n", "count = 2\n", 1)).unwrap();
    // Following cannot vouch for the team file's writer. The owner
    // applies the change from its new place.
    let refused =
        rig.event("settings.refused", |event| event.seq > before && event.data["kind"] == "team").await;
    let why = refused.data["why"].as_str().unwrap();
    let command = format!("{} settings apply shop team", brand::CLI);
    assert!(why.contains("agents:write") && why.contains(&command), "{why}");
    rig.send("/api/projects/shop/settings/team/apply", json!({})).await;
    let applied = rig.event("settings.applied", |event| event.seq > refused.seq).await;
    assert_eq!(applied.data["changed"], 1, "{}", applied.data);

    // The card that was in a lane is passed and merged where it is now.
    finished(rig, lane).await;
    assert_eq!(git(to, &["log", "-1", "--format=%s", "main"]), format!("{lane}: Add a till"));
    // And another card is worked and merged there.
    merged(rig, to, "Add a door").await;
    assert_eq!(std::fs::read_to_string(to.join("CHANGES.md")).unwrap(), "changed\nchanged\nchanged\n");
    assert_eq!(worktrees(to), [to.to_path_buf()]);
}

#[tokio::test]
async fn a_project_moved_with_its_work_merged_and_a_card_in_a_lane_goes_on_where_its_folder_went() {
    let (rig, dir) = shop().await;
    let lane = worked(&rig, "Add a till").await;
    let to = rig.dir.join("gathered").join("black-friday").join("shop");

    let (status, moved) = move_to(&rig, &rig.token, &to).await;

    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["path"], to.to_string_lossy().as_ref());
    assert_eq!(moved["moved"]["was"], dir.to_string_lossy().as_ref());
    assert_eq!(moved["moved"]["copied"], false);
    let event = rig.event("project.moved", |_| true).await;
    assert_eq!(event.data["path"], to.to_string_lossy().as_ref());
    goes_on_at(&rig, &dir, &to, &lane).await;
}

#[tokio::test]
async fn a_project_copied_to_its_new_place_goes_on_there_as_one_renamed_does() {
    let (rig, dir) = shop().await;
    let lane = worked(&rig, "Add a till").await;
    // As it is to another disk, which every folder of a test is not.
    rig.node().app.studio.projects.moves_by_copying(true);
    let to = rig.dir.join("elsewhere").join("shop");

    let (status, moved) = move_to(&rig, &rig.token, &to).await;

    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["moved"]["copied"], true);
    assert!(moved["said"].as_str().unwrap().contains("copied there and the old folder removed"), "{moved}");
    // What was there is there as it was: nothing of it reads as changed.
    let changed = rig.send("/api/projects/shop/scan", json!({})).await;
    assert_eq!(changed["changes"], json!([]), "{changed}");
    goes_on_at(&rig, &dir, &to, &lane).await;
}

/// Ends whatever service the test left running, however it ends.
struct Ended<'a>(&'a Rig);

impl Drop for Ended<'_> {
    fn drop(&mut self) {
        for service in self.0.node().app.hosting.services() {
            if service.pid > 1 {
                let _ = hosting::group::stop(service.pid, true);
            }
        }
    }
}

#[tokio::test]
async fn a_folder_is_not_moved_while_a_turn_or_a_service_works_in_it_and_says_which() {
    let (rig, at) = crate::fleets::rig().await;
    let dir = crate::fleets::shop(&rig, json!({})).await;
    let _ended = Ended(&rig);
    let to = rig.dir.join("gathered").join("shop");

    // A reviewer at work on a card.
    let hold = crate::fleets::hold(&at);
    let id = crate::fleets::add(&rig, "Add a cart", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    rig.event("agent.turn.started", |event| event.seq > before && event.data["slot"] == "shop-reviewer-1")
        .await;
    let (status, refused) = move_to(&rig, &rig.token, &to).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(why(&refused).contains("shop-reviewer-1's turn"), "{}", why(&refused));
    assert!(dir.is_dir() && !to.exists());
    crate::fleets::let_go(&hold).await;
    moved(&rig, &id, "done", 0).await;
    rig.event("run.finished", |event| event.data["flow"] == "on.tidied").await;

    // A service running there.
    let hosts = "\
blueprint: hosts
permissions: [fleet]
steps:
  up: { do: service.start, with: { name: kept, cmd: IDLES, restart: never } }
"
    .replace("IDLES", &crate::standin::cmd(&["idle"]));
    let started = rig.send("/api/apply", json!({ "source": hosts, "project": "shop", "wait": true })).await;
    assert_eq!(started["finished"]["status"], "ok", "{started}");
    let (status, refused) = move_to(&rig, &rig.token, &to).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(why(&refused).contains("the service `kept`"), "{}", why(&refused));
    let instance = started["instance"].as_str().unwrap().to_string();
    rig.send(&format!("/api/processes/{instance}/stop"), json!({})).await;

    // With nothing at work there, it goes.
    let (status, moved) = move_to(&rig, &rig.token, &to).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(path_of(&rig).await, to);
}

#[tokio::test]
async fn a_folder_is_moved_only_to_a_place_of_its_own_outside_itself_and_the_factorys_data() {
    let rig = Rig::new().await;
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    let full = rig.dir.join("full");
    std::fs::create_dir_all(&full).unwrap();
    std::fs::write(full.join("theirs.md"), "somebody's").unwrap();
    let key = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["projects"] })).await;
    let key = key["token"].as_str().unwrap().to_string();

    let refusals: [(&Path, &str, &str); 6] = [
        (&full, &rig.token, "has something in it already"),
        (&dir.join("inside"), &rig.token, "a folder cannot be moved into itself"),
        (&rig.config.data_dir.join("mine"), &rig.token, "inside this factory's own data"),
        (Path::new("relative/shop"), &rig.token, "as a whole path"),
        (&rig.dir.join("a/../shop"), &rig.token, "as a whole path"),
        // Somewhere on the device is the owner's; the factory's own place for projects is not.
        (&rig.dir.join("anywhere"), &key, "admin"),
    ];
    for (to, token, says) in refusals {
        let (status, refused) = move_to(&rig, token, to).await;
        assert!(status.is_client_error(), "{}: {status} {refused}", to.display());
        assert!(why(&refused).contains(says), "{}: {}", to.display(), why(&refused));
        assert_eq!(path_of(&rig).await, dir);
    }
    assert_eq!(std::fs::read_dir(&full).unwrap().count(), 1);
    // Within the factory's own place for projects, a key that may write projects moves it.
    let within = dir.parent().unwrap().join("black-friday").join("shop");
    let (status, moved) = move_to(&rig, &key, &within).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["folder"], "own", "{moved}");
}

#[tokio::test]
async fn the_projects_are_listed_with_the_folder_they_are_made_in_and_one_moved_into_it_is_under_it() {
    let rig = Rig::new().await;
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    let listed = rig.read("/api/projects").await;
    let made_in = PathBuf::from(listed["projects_folder"].as_str().unwrap());
    assert_eq!(dir.parent().unwrap(), made_in, "{listed}");
    // A client lists it by the folders between that one and its own: none, and then `black-friday`.
    let within = made_in.join("black-friday").join("shop");
    let (status, moved) = move_to(&rig, &rig.token, &within).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    let listed = rig.read("/api/projects").await;
    assert_eq!(listed["projects_folder"], made_in.to_string_lossy().as_ref(), "{listed}");
    let path = PathBuf::from(listed["projects"][0]["path"].as_str().unwrap());
    assert_eq!(path.strip_prefix(&made_in).unwrap(), Path::new("black-friday").join("shop"), "{listed}");
}

#[tokio::test]
async fn a_move_stopped_anywhere_is_finished_as_the_daemon_starts_and_work_goes_on_where_the_folder_went() {
    use projects::Stop;
    let stops = [
        (Stop::Noted, false),
        (Stop::Copied, true),
        (Stop::Placed, true),
        (Stop::Shifted, false),
        (Stop::Shifted, true),
        (Stop::Repaired, false),
        (Stop::Written, false),
    ];
    for (stop, copied) in stops {
        let (mut rig, dir) = shop().await;
        let lane = worked(&rig, "Add a till").await;
        let to = rig.dir.join("gathered").join("shop");
        let app = &rig.node().app;
        app.studio.projects.moves_by_copying(copied);
        let movers =
            api::project_folder::Movers { studio: &app.studio, agents: &app.agents, hosting: &app.hosting };
        let by = kernel::Principal::system();
        let cut = api::project_folder::move_folder(&movers, "shop", &to, &by, Some(stop)).await;
        let why = cut.map(|_| String::new()).unwrap_or_else(|why| why.message);
        assert!(why.contains("stopped at"), "{stop:?}: the move was not stopped where it was to be: {why}");

        rig.restart().await;

        let finished =
            rig.event("project.moved", |event| event.data["path"] == to.to_string_lossy().as_ref()).await;
        assert_eq!(finished.data["finished"] == true, stop != Stop::Written, "{stop:?}: {}", finished.data);
        goes_on_at(&rig, &dir, &to, &lane).await;
    }
}
