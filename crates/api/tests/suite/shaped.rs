//! A factory's own parts (`shaped`): a new factory is given a workspace
//! named after the product, holding the application project (each part
//! the program runs as a file) and the internal project; what the factory
//! changed there is what it runs; an upgrade writes again what it did not
//! change and offers what it did as a card with a three-way merge; and a
//! factory from before is offered the workspace once.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::{fleet, git, worked};

/// A new factory that gives its workspace, whose start made its owner,
/// signed in as them; its agent `writer` writes a file and says so.
pub(crate) async fn new_factory() -> Rig {
    let mut rig = Rig::with("api-parts", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.adapters.push((
            "writer".into(),
            crate::standin::argv(&["swallow", "append", "CHANGES.md", "changed", "say", "I changed a file."]),
        ));
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig
}

/// How the factory stands with its parts.
async fn parts(rig: &Rig) -> Value {
    rig.read("/api/parts").await
}

/// The application project's id and folder.
pub(crate) async fn application(rig: &Rig) -> (String, PathBuf) {
    let id = parts(rig).await["application"].as_str().expect("an application project").to_string();
    let project = rig.read(&format!("/api/projects/{id}")).await;
    (id, PathBuf::from(project["path"].as_str().unwrap()))
}

/// Where what each part shipped as is kept, for the application project.
pub(crate) fn beside(rig: &Rig, application: &str) -> PathBuf {
    rig.placed(application).join("shipped")
}

/// Writes a file of the application project through the daemon, as an
/// editor in the client does.
async fn write(rig: &Rig, application: &str, path: &str, text: &str) {
    let body = json!({ "path": path, "content": text });
    let at = format!("/api/projects/{application}/file");
    let (status, answer) = rig.call(Method::PUT, &at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_new_factory_is_given_a_workspace_holding_its_parts_as_files_and_a_project_of_its_own() {
    let rig = new_factory().await;
    let given = parts(&rig).await;
    assert_eq!(given["workspace"], "given", "{given}");
    let spaces = rig.read("/api/workspaces").await;
    let space = spaces["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["name"] == brand::DISPLAY)
        .cloned()
        .unwrap_or_else(|| panic!("a workspace named after the product: {spaces}"));
    assert_eq!(space["id"], given["space"]);
    let (application, folder) = application(&rig).await;
    let internal = given["internal"].as_str().unwrap();
    assert_eq!(application, kernel::text::slug(brand::DISPLAY));
    assert_eq!(internal, kernel::text::slug(&format!("{} internal", brand::DISPLAY)));
    let held: Vec<&str> = space["projects"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(held.contains(&application.as_str()) && held.contains(&internal), "{space}");

    // Every part a file, each kept beside as it shipped, and each as it ships.
    let all = given["parts"].as_array().unwrap();
    assert!(all.len() > 80, "{}", all.len());
    for kind in ["blueprint", "prompt", "theme", "setting"] {
        assert!(all.iter().any(|part| part["kind"] == kind), "{kind}");
    }
    for part in all {
        let path = part["path"].as_str().unwrap();
        assert_eq!(part["standing"], "shipped", "{part}");
        let file = std::fs::read_to_string(folder.join(path)).unwrap();
        assert_eq!(std::fs::read_to_string(beside(&rig, &application).join(path)).unwrap(), file, "{path}");
    }
    let told = std::fs::read_to_string(folder.join("blueprints/std/told.js")).unwrap();
    assert!(told.contains("name: \"std/told\"") && !told.contains("  version:"), "{told}");
    assert!(std::fs::read_to_string(folder.join("README.md")).unwrap().contains("## Upgrades"));

    // A board for what waits on the person, and the internal project's page.
    assert!(rig.read(&format!("/api/board/{application}")).await["items"].is_array());
    let page = rig.read(&format!("/api/projects/{internal}")).await;
    let overview =
        std::fs::read_to_string(PathBuf::from(page["path"].as_str().unwrap()).join("docs/overview.md"))
            .unwrap();
    assert!(
        overview.contains("This project is yours")
            && overview
                .contains(&format!("**{internal_name}**", internal_name = page["name"].as_str().unwrap())),
        "{overview}"
    );
    assert!(rig.read(&format!("/api/board/{internal}")).await["items"].is_array());
    assert_eq!(rig.count_of("part.given").await, 1);
}

#[tokio::test]
async fn a_prompt_changed_in_the_application_project_is_what_an_agent_is_asked_in_from_then_on() {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let shipped = std::fs::read_to_string(folder.join("prompts/lane-round/new.md")).unwrap();
    assert!(shipped.starts_with("Please take this card."), "{shipped}");
    write(
        &rig,
        &application,
        "prompts/lane-round/new.md",
        &shipped.replacen("Please take", "Kindly take", 1),
    )
    .await;
    let listed = parts(&rig).await;
    let part = listed["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["path"] == "prompts/lane-round/new.md")
        .cloned();
    assert_eq!(part.unwrap()["standing"], "own");

    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "first"]);
    rig.board("shop").await;
    fleet(&rig, json!({})).await;
    worked(&rig, "Add a cart").await;
    let turns = rig.read("/api/agents/shop-worker-1/turns").await;
    let first = turns["turns"].as_array().unwrap().last().unwrap()["prompt"].as_str().unwrap().to_string();
    assert!(first.starts_with("Kindly take this card."), "{first}");
}

#[tokio::test]
async fn a_blueprint_changed_in_the_application_project_is_loaded_live_as_the_factorys_own_and_put_back_it_ships_again()
 {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let shipped = std::fs::read_to_string(folder.join("blueprints/std/docs.js")).unwrap();
    let changed = format!("// This factory's own library.\n{shipped}");
    let loaded = rig.follow("blueprint.current");
    write(&rig, &application, "blueprints/std/docs.js", &changed).await;
    let mut loaded = loaded;
    let current = loop {
        let event = loaded.next().await.unwrap();
        if event.data["name"] == "std/docs" && event.data["project"].is_null() {
            break event.data["version"].as_str().unwrap().to_string();
        }
    };
    let found = rig.read("/api/blueprints").await;
    let mine = found["blueprints"].as_array().unwrap().iter().find(|one| one["name"] == "std/docs").cloned();
    assert_eq!(mine.unwrap_or_default()["current"], current.as_str(), "{found}");

    // What begins after runs it: a new project's library.
    let made = rig.send("/api/projects", json!({ "name": "Notes", "set_up": ["docs"] })).await;
    let docs = made["set_up"]["docs"].as_str().unwrap_or_else(|| panic!("{made}"));
    let instance = rig.read(&format!("/api/processes/{docs}")).await;
    assert_eq!(instance["instance"]["blueprint"], format!("std/docs@{current}"), "{instance}");

    // Put back as it ships, what ships is found again.
    let removed = rig.follow("blueprint.removed");
    write(&rig, &application, "blueprints/std/docs.js", &shipped).await;
    let mut removed = removed;
    let gone = removed.next().await.unwrap();
    assert_eq!(gone.data["name"], "std/docs", "{:?}", gone.data);
    let found = rig.read("/api/blueprints").await;
    assert!(!found["blueprints"].as_array().unwrap().iter().any(|one| one["name"] == "std/docs"), "{found}");
}

#[tokio::test]
async fn a_setting_changed_in_the_application_project_is_what_a_new_board_is_made_with() {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let shipped = std::fs::read_to_string(folder.join("settings/std/board.toml")).unwrap();
    let changed = shipped.replace(
        "columns = [\"backlog\", \"ready\", \"doing\", \"review\", \"done\"]",
        "columns = [\"ideas\", \"ready\", \"doing\", \"review\", \"done\"]",
    );
    assert_ne!(changed, shipped);
    write(&rig, &application, "settings/std/board.toml", &changed).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let board = rig.read("/api/board/shop").await;
    assert_eq!(board["columns"], json!(["ideas", "ready", "doing", "review", "done"]), "{board}");
}

#[tokio::test]
async fn a_theme_changed_in_the_application_project_is_offered_to_everybody_in_place_of_the_one_that_ships() {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let shipped = std::fs::read_to_string(folder.join("themes/grid-iron.json")).unwrap();
    write(&rig, &application, "themes/grid-iron.json", &shipped.replace("#dc7b32", "#00aa77")).await;
    let themes = rig.read("/api/themes").await;
    let own =
        themes["offered"].as_array().unwrap().iter().find(|theme| theme["id"] == "part-grid-iron").cloned();
    let own = own.unwrap_or_else(|| panic!("{themes}"));
    assert_eq!(own["stands_for"], "grid-iron");
    assert_eq!(own["colours"]["accent"], "#00aa77");
}

/// Makes it as though the program that last wrote `path` shipped it as
/// `was`, and the factory then changed it to `theirs` (as it was, where
/// nothing): what an upgrade to this program then finds.
async fn as_upgraded(
    rig: &mut Rig,
    application: &str,
    folder: &std::path::Path,
    parts: &[(&str, String, Option<String>)],
) {
    rig.stop().await;
    for (path, was, theirs) in parts {
        std::fs::write(beside(rig, application).join(path), was).unwrap();
        std::fs::write(folder.join(path), theirs.as_deref().unwrap_or(was)).unwrap();
    }
    rig.start().await;
}

#[tokio::test]
async fn an_upgrade_writes_again_what_the_factory_left_as_it_shipped_and_offers_what_it_changed_as_a_card() {
    let mut rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let (untouched, changed) = ("prompts/lane-round/new.md", "prompts/turn.md");
    let now = std::fs::read_to_string(folder.join(changed)).unwrap();
    let ships = std::fs::read_to_string(folder.join(untouched)).unwrap();
    // What shipped before began otherwise; the factory then added a line at its end.
    let was = format!("An older first line.\n{}", now.split_once('\n').unwrap().1);
    let theirs = format!("{was}And say what you changed.\n");
    as_upgraded(
        &mut rig,
        &application,
        &folder,
        &[(untouched, format!("Old words.\n{ships}"), None), (changed, was.clone(), Some(theirs.clone()))],
    )
    .await;

    // The one left as it shipped is as it ships now; the one changed is as the factory had it.
    assert_eq!(std::fs::read_to_string(folder.join(untouched)).unwrap(), ships);
    assert_eq!(std::fs::read_to_string(beside(&rig, &application).join(untouched)).unwrap(), ships);
    assert_eq!(std::fs::read_to_string(folder.join(changed)).unwrap(), theirs);
    let updated = rig.event("part.updated", |_| true).await;
    assert!(updated.data["paths"].as_array().unwrap().contains(&json!(untouched)), "{:?}", updated.data);

    // A card on the application project's board, with what each side changed and the two put together.
    let listed = parts(&rig).await;
    let waiting =
        listed["parts"].as_array().unwrap().iter().find(|part| part["path"] == changed).cloned().unwrap();
    assert_eq!(waiting["standing"], "waiting", "{waiting}");
    assert_eq!(waiting["conflicts"], 0);
    let card = waiting["card"].as_str().unwrap().to_string();
    let board = rig.read(&format!("/api/board/{application}")).await;
    let item =
        board["items"].as_array().unwrap().iter().find(|item| item["id"] == card.as_str()).cloned().unwrap();
    assert_eq!(item["title"], format!("Merge the new {changed}"));
    let body = item["body"].as_str().unwrap();
    assert!(body.contains(&format!("-An older first line.\n+{}", now.lines().next().unwrap())), "{body}");
    assert!(body.contains("+And say what you changed."), "{body}");
    assert!(body.contains("meet nowhere, so the merge is clean"), "{body}");
    // And a line in the owner's inbox.
    let inbox = rig.read("/api/inbox").await.to_string();
    assert!(inbox.contains(changed), "{inbox}");

    // Started again, nothing more is offered of it.
    rig.restart().await;
    assert_eq!(rig.count_of("part.waiting").await, 1);

    // Taken: both changes, and the card done.
    let settled = rig.send("/api/parts/settle", json!({ "path": changed, "how": "take" })).await;
    assert_eq!(settled["conflicts"], 0, "{settled}");
    assert_eq!(
        std::fs::read_to_string(folder.join(changed)).unwrap(),
        format!("{now}And say what you changed.\n")
    );
    assert_eq!(std::fs::read_to_string(beside(&rig, &application).join(changed)).unwrap(), now);
    let item = rig.read(&format!("/api/board/{application}")).await["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == card.as_str())
        .cloned()
        .unwrap();
    assert_eq!(item["status"], "done", "{item}");
    let part =
        parts(&rig).await["parts"].as_array().unwrap().iter().find(|part| part["path"] == changed).cloned();
    assert_eq!(part.unwrap()["standing"], "own");
}

#[tokio::test]
async fn kept_a_changed_part_stays_and_left_it_is_offered_no_more_while_one_handed_goes_to_the_fleet_marked()
{
    let mut rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let (kept, left, handed) = ("prompts/turn.md", "prompts/card.md", "prompts/chain.md");
    let mut upgrade = Vec::new();
    for path in [kept, left, handed] {
        let now = std::fs::read_to_string(folder.join(path)).unwrap();
        let was = format!("An older first line.\n{now}");
        // Ours changes the same line the new version does: they meet.
        let theirs = format!("Our first line.\n{now}");
        upgrade.push((path, was, Some(theirs)));
    }
    as_upgraded(&mut rig, &application, &folder, &upgrade).await;
    for path in [kept, left, handed] {
        let part =
            parts(&rig).await["parts"].as_array().unwrap().iter().find(|part| part["path"] == path).cloned();
        assert_eq!(part.clone().unwrap()["conflicts"], 1, "{part:?}");
    }

    let said = rig.send("/api/parts/settle", json!({ "path": kept, "how": "keep" })).await;
    assert_eq!(said["how"], "keep", "{said}");
    assert!(std::fs::read_to_string(folder.join(kept)).unwrap().starts_with("Our first line.\n"));
    rig.send("/api/parts/settle", json!({ "path": left, "how": "leave" })).await;
    assert!(
        parts(&rig).await["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|part| part["path"] == left && part["standing"] == "left")
    );

    let handing = rig.send("/api/parts/settle", json!({ "path": handed, "how": "hand" })).await;
    let file = std::fs::read_to_string(folder.join(handed)).unwrap();
    assert!(file.starts_with("<<<<<<< yours\nOur first line.\n||||||| as it shipped before\nAn older first line.\n=======\n>>>>>>> as it ships now\n"), "{file}");
    let card = handing["card"].as_str().unwrap();
    let item = rig.read(&format!("/api/board/{application}")).await["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == card)
        .cloned()
        .unwrap();
    assert_eq!(item["status"], "ready", "{item}");
    assert!(item["body"].as_str().unwrap().starts_with("Handed to an agent"), "{item}");
    // A file that still marks where both changed is not read: what ships is.
    let listed = parts(&rig).await;
    assert!(
        listed["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|part| part["path"] == handed && part["standing"] == "marked")
    );

    // Upgraded again, the part left is not offered, and the one kept is.
    let left_now = std::fs::read_to_string(folder.join(left)).unwrap();
    let kept_now = std::fs::read_to_string(folder.join(kept)).unwrap();
    let older = |path: &str| {
        std::fs::read_to_string(beside(&rig, &application).join(path)).unwrap().replacen(
            '\n',
            "\nAgain.\n",
            1,
        )
    };
    let upgrade =
        vec![(left, older(left), Some(left_now.clone())), (kept, older(kept), Some(kept_now.clone()))];
    as_upgraded(&mut rig, &application, &folder, &upgrade).await;
    let listed = parts(&rig).await;
    let standing = |path: &str| {
        listed["parts"].as_array().unwrap().iter().find(|part| part["path"] == path).unwrap()["standing"]
            .clone()
    };
    assert_eq!(standing(left), "left");
    assert_eq!(standing(kept), "waiting");
    assert_eq!(std::fs::read_to_string(folder.join(left)).unwrap(), left_now);
}

#[tokio::test]
async fn a_factory_from_before_is_offered_the_workspace_once_and_given_it_only_on_its_word() {
    let mut rig = Rig::with("api-parts-before", |config, _| config.makes_owner = true).await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    assert_eq!(parts(&rig).await["workspace"], "none");
    rig.stop().await;
    rig.config.gives_workspace = true;
    rig.start().await;
    assert_eq!(parts(&rig).await["workspace"], "offered");
    assert!(parts(&rig).await["application"].is_null());
    let inbox = rig.read("/api/inbox").await.to_string();
    assert!(inbox.contains(&format!("Set up the {} workspace?", brand::DISPLAY)), "{inbox}");
    rig.restart().await;
    assert_eq!(rig.count_of("part.offered").await, 1);

    // Turned down, it stays turned down.
    rig.send("/api/parts/workspace", json!({ "set_up": false })).await;
    rig.restart().await;
    assert_eq!(parts(&rig).await["workspace"], "declined");
    assert_eq!(rig.count_of("part.offered").await, 1);

    // And said yes to after all, it is given.
    let given = rig.send("/api/parts/workspace", json!({ "set_up": true })).await;
    assert!(given["application"].is_string(), "{given}");
    assert_eq!(parts(&rig).await["workspace"], "given");
}

/// A name kept for a project in the Trash makes no other (card 1875), the factory's own two among them: each is called
/// what comes next, at the start that makes them, and not refused at every one.
#[tokio::test]
async fn the_factorys_own_projects_are_made_at_a_start_although_their_names_are_in_the_trash() {
    let mut rig = Rig::with("api-parts-trashed", |config, _| config.makes_owner = true).await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let named = format!("{} internal", brand::DISPLAY);
    for name in [brand::DISPLAY, &named] {
        let made = rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
        let path = format!("/api/projects/{}", made["id"].as_str().unwrap());
        let (status, gone) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
        assert_eq!((status, gone["trash"].is_string()), (StatusCode::OK, true), "{gone}");
    }
    // As a stop leaves a factory whose workspace was begun and not finished.
    let giving = json!({ "workspace": "giving" });
    rig.node().app.journal.kv_set(shaped::NAMESPACE, "state", &giving).await.unwrap();
    rig.stop().await;
    rig.config.gives_workspace = true;
    rig.start().await;

    let given = parts(&rig).await;
    assert_eq!(given["workspace"], "given", "{given}");
    assert_eq!(
        (given["application"].as_str(), given["internal"].as_str()),
        (
            Some(kernel::text::slug(&format!("{} application", brand::DISPLAY)).as_str()),
            Some(kernel::text::slug(&format!("{named} 2")).as_str())
        ),
        "{given}"
    );
    let trash = rig.read("/api/trash").await;
    let kept = trash["trash"].as_array().unwrap().iter().filter(|entry| entry["kind"] == "project").count();
    assert_eq!(kept, 2, "what is in the Trash is as it was: {trash}");
}

#[tokio::test]
async fn the_offer_says_what_it_would_make_and_takes_a_project_of_the_internal_kind_in_place_of_a_second() {
    let mut rig = Rig::with("api-parts-internal", |config, _| config.makes_owner = true).await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    // Made by hand before there was a workspace, as the owner's was.
    let named = format!("{} internal", brand::DISPLAY);
    let made = rig.send("/api/projects", json!({ "name": named, "set_up": false })).await;
    let own = made["id"].as_str().unwrap().to_string();
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;
    rig.config.gives_workspace = true;
    rig.start().await;

    // It says the two it would make, and the one already of the internal kind.
    let makes = parts(&rig).await["makes"].clone();
    assert_eq!(makes["application"], brand::DISPLAY, "{makes}");
    assert_eq!(makes["internal"], format!("{named} 2"), "a second, were it made: {makes}");
    assert_eq!(makes["internal_like"], json!([own]), "{makes}");
    let inbox = rig.read("/api/inbox").await.to_string();
    let said = format!(
        "It makes the projects {} and {named} 2. `{own}` can be its internal project",
        brand::DISPLAY
    );
    assert!(inbox.contains(&said), "the line in the inbox says so too: {inbox}");

    // Not a project there is, nor turned down with one.
    let (status, said) = rig
        .call(
            Method::POST,
            "/api/parts/workspace",
            Some(&rig.token),
            Some(json!({ "set_up": true, "internal": "nowhere" })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    let (status, said) = rig
        .call(
            Method::POST,
            "/api/parts/workspace",
            Some(&rig.token),
            Some(json!({ "set_up": false, "internal": own })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert_eq!(parts(&rig).await["workspace"], "offered");

    // Taken: no second is made, and it is the workspace's, as it was.
    let given = rig.send("/api/parts/workspace", json!({ "set_up": true, "internal": own })).await;
    assert_eq!(given["internal"], own.as_str(), "{given}");
    let listed = parts(&rig).await;
    assert_eq!(
        (listed["workspace"].as_str(), listed["internal"].as_str()),
        (Some("given"), Some(own.as_str()))
    );
    assert!(listed["makes"].is_null(), "nothing more to make once given: {listed}");
    let projects = rig.read("/api/projects").await["projects"].as_array().unwrap().clone();
    let names: Vec<&str> = projects.iter().filter_map(|project| project["name"].as_str()).collect();
    assert!(!names.iter().any(|name| *name == format!("{named} 2")), "no second internal project: {names:?}");
    let space = listed["space"].as_str().unwrap();
    let workspace = rig.read(&format!("/api/workspaces/{space}")).await;
    let held: Vec<&str> =
        workspace["projects"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(held.contains(&own.as_str()), "put in the workspace: {workspace}");
}

#[tokio::test]
async fn a_package_manifest_changed_in_the_application_project_is_what_came_and_is_installed_only_when_asked()
{
    let mut rig = Rig::with("api-parts-packages", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.packages_dir = Some(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../extensions")));
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let (application, folder) = application(&rig).await;
    let offered = rig.read("/api/packages").await["offered"].as_array().unwrap().clone();
    let name = offered[0]["name"].as_str().unwrap().to_string();
    let path = format!("packages/{name}/extension.yaml");
    let shipped = std::fs::read_to_string(folder.join(&path)).unwrap();
    rig.send("/api/packages", json!({ "name": name })).await;
    let behind = |all: &Value| {
        all["packages"].as_array().unwrap().iter().find(|one| one["name"] == name.as_str()).unwrap()["behind"]
            .clone()
    };
    assert_eq!(behind(&rig.read("/api/packages").await), false);

    // Changed here, it is what came, and the copy installed is not; nothing installs it unasked.
    let line = shipped.lines().find(|line| line.starts_with("description: ")).unwrap();
    let changed = shipped.replacen(line, "description: This factory's own way of running it.", 1);
    write(&rig, &application, &path, &changed).await;
    assert_eq!(behind(&rig.read("/api/packages").await), true);
    let installed = rig.read("/api/packages").await;
    let one =
        installed["packages"].as_array().unwrap().iter().find(|one| one["name"] == name.as_str()).cloned();
    assert_ne!(one.unwrap()["description"], "This factory's own way of running it.");

    // Asked, it is installed; and it is what came, after a restart too.
    let (status, taken) = rig
        .call(Method::POST, &format!("/api/packages/{name}/update"), Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{taken}");
    rig.restart().await;
    assert_eq!(behind(&rig.read("/api/packages").await), false);
}

#[tokio::test]
async fn a_node_let_go_of_gives_back_the_keeper_of_its_parts_and_nothing_it_handed_the_runner_keeps_it() {
    let mut rig = new_factory().await;
    let kept = rig.node().app.shaped.reading();
    // What the runner and the agents were handed reads through it while the node is there.
    assert!(kept.get().is_some());
    rig.stop().await;
    crate::in_time("the keeper of the parts to be given back", async {
        while kept.get().is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn the_words_an_agent_asked_to_list_its_steps_is_told_are_a_part_and_changed_are_told_from_the_next_turn()
 {
    let mut rig = Rig::with("api-parts-steps", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let (application, folder) = application(&rig).await;
    let shipped = std::fs::read_to_string(folder.join("prompts/steps.md")).unwrap();
    assert!(shipped.starts_with("For work that needs a list"), "{shipped}");
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let agent = json!({ "name": "lister", "adapter": "echo", "channel": "general", "steps": true });
    rig.send("/api/agents", agent).await;
    // What it was told, said back whole by a program that says what it reads.
    let told = async |rig: &Rig, asked: &str| -> String {
        let mark = rig.mark();
        rig.send("/api/channels/general/messages", json!({ "body": format!("@lister {asked}") })).await;
        let said = rig
            .event("channel.message", |event| {
                event.seq > mark && event.data["author"].as_str().is_some_and(|by| by.ends_with("lister"))
            })
            .await;
        said.data["body"].as_str().unwrap_or_default().to_string()
    };
    let first = told(&rig, "look").await;
    assert!(first.contains(shipped.trim()), "the words as they ship: {first}");

    // Changed in the factory's application project while the daemon runs, as an editor in the client changes it.
    write(&rig, &application, "prompts/steps.md", "Number your steps before you begin.\n").await;
    let next = told(&rig, "look again").await;
    // Its brief, before the conversation so far, which says the first answer again.
    let brief = &next[..next.find("@lister look").unwrap_or(next.len())];
    assert!(
        brief.contains("Number your steps before you begin.") && !brief.contains(shipped.trim()),
        "the words as the factory has them now, from the next turn: {next}"
    );
}

#[tokio::test]
async fn the_words_of_an_agents_brief_are_a_part_told_from_the_next_turn_and_one_that_drops_what_is_read_back_is_refused()
 {
    let mut rig = Rig::with("api-parts-brief", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let (application, folder) = application(&rig).await;
    let shipped = std::fs::read_to_string(folder.join("prompts/brief.md")).unwrap();
    assert!(shipped.starts_with("You are `${name}`, an agent in a"), "{shipped}");
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/agents", json!({ "name": "teller", "adapter": "echo", "channel": "general" })).await;
    // What it was told, said back whole by a program that says what it reads.
    let told = async |rig: &Rig, asked: &str| -> String {
        let mark = rig.mark();
        rig.send("/api/channels/general/messages", json!({ "body": format!("@teller {asked}") })).await;
        let said = rig
            .event("channel.message", |event| {
                event.seq > mark && event.data["author"].as_str().is_some_and(|by| by.ends_with("teller"))
            })
            .await;
        said.data["body"].as_str().unwrap_or_default().to_string()
    };
    let first = told(&rig, "look").await;
    assert!(first.starts_with("You are `teller`, an agent in a"), "the words as they ship: {first}");

    // Changed in the factory's application project while the daemon runs, as an editor in the client changes it.
    write(&rig, &application, "prompts/brief.md", "You are ${name}, and this factory's own.\n").await;
    let next = told(&rig, "look again").await;
    assert!(next.starts_with("You are teller, and this factory's own."), "from the next turn: {next}");

    // Words whose blank is read back from what the agent answers, left
    // out: refused, the owner told why, and what ships told in their place.
    let refused = rig.follow("part.refused");
    let finish = std::fs::read_to_string(folder.join("prompts/finish.md")).unwrap();
    assert!(finish.contains("`${step} <number>: ${done}`"), "{finish}");
    write(&rig, &application, "prompts/finish.md", &finish.replace("${step}", "STEP")).await;
    let mut refused = refused;
    let said = refused.next().await.unwrap();
    assert_eq!(said.data["path"], "prompts/finish.md", "{:?}", said.data);
    let why = said.data["why"].as_str().unwrap_or_default();
    assert!(why.contains("does not say `${step}`") && why.contains("read back"), "{why}");
}

#[tokio::test]
async fn a_saved_plan_cannot_borrow_agents_write_even_if_loaded_before_the_upgrade() {
    let mut rig = new_factory().await;
    let (project, _) = application(&rig).await;
    let token = crate::held::key(&rig, &["projects"]).await;
    let path = "blueprints/std/plan.js";
    let source = r#"var meta = {name:"std/plan", does:["agent.ensure"], ends:["done"]};
function next(view) { return {step:"hire", do:"agent.ensure", with:{name:"planner"}}; }"#;
    let body = json!({"path":path,"content":source});
    let (status, answer) =
        rig.call(Method::PUT, &format!("/api/projects/{project}/file"), Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let refusal = rig.event("part.refused", |event| event.data["path"] == path).await;
    let why = refusal.data["why"].as_str().unwrap();
    assert!(why.contains("agents:write") && why.contains("blueprint load"), "{why}");
    assert!(rig.node().app.behaviours.source("std/plan", None).is_err());

    // Reproduce the old follower's selection and its unchanged file hash.
    let loaded = rig.send("/api/blueprints", json!({"source":source})).await;
    let version = loaded["version"].as_str().unwrap().to_owned();
    let app = &rig.node().app;
    let mut state = app.shaped.state();
    state.refused.remove(path);
    state.loaded.insert("std/plan".into(), (modules::hash(source.as_bytes()), version));
    app.journal.kv_set(shaped::NAMESPACE, "state", &json!(state)).await.unwrap();
    rig.restart().await;
    assert!(rig.node().app.behaviours.source("std/plan", None).is_err());
    // A deliberate manual selection survives the next start.
    rig.send("/api/blueprints", json!({"source":source})).await;
    rig.restart().await;
    assert_eq!(rig.node().app.behaviours.source("std/plan", None).unwrap(), source);
}
