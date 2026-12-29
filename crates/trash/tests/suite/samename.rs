//! What is kept for a project that was taken away is given to nobody by its name (card 1875): not while it is in the
//! Trash, nor its folder once it is deleted for good. And in a factory where a second project was made over one in the
//! Trash before that was so, neither is changed, the owner is told, and neither takes what is the other's with it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use hosting::secrets::Secrets;
use kernel::{Error, ErrorKind, Opens, Principal, PrincipalKind};
use serde_json::json;

use crate::{Rig, ada};

/// Somebody who may write projects and their boards and records, as they open what they open now.
fn somebody(rig: &Rig, name: &str) -> Principal {
    let id = name.to_lowercase();
    Principal {
        kind: PrincipalKind::User,
        opens: rig.studio.identity.opens_of(&format!("user:{id}"), false),
        id,
        name: name.into(),
        scopes: ["projects", "board", "records"].map(str::to_string).to_vec(),
        key: None,
        held_back: Vec::new(),
    }
}

fn grace(rig: &Rig) -> Principal {
    somebody(rig, "Grace")
}

fn shops_folder(rig: &Rig) -> PathBuf {
    rig.dir.join("projects").join("shop")
}

/// A factory whose Trash takes secrets with a project, and `shop` of Ada's in it: a file, a card, an environment with
/// a secret, a run, a file deleted, and Mary on it.
async fn scene() -> (Rig, Secrets, String) {
    let mut rig = Rig::new().await;
    let own = link::own::Own::open(&rig.dir).unwrap();
    let secrets = Secrets::at(rig.dir.join("secrets"), own.at_rest());
    rig.trash = rig.trash.clone().with_secrets(Some(secrets.clone()));
    runs::Store::open(&rig.journal).await.unwrap();
    rig.board("shop").await;
    let projects = &rig.studio.projects;
    projects.write("shop", "docs/prices.md", "# What we pay\n", &ada()).await.unwrap();
    projects.write("shop", "docs/old.md", "# Let go\n", &ada()).await.unwrap();
    rig.studio.board.add("shop", "Hang the gate", "", None, vec![], &ada()).await.unwrap();
    rig.studio.identity.name_member("shop", "agent:mary", &ada()).await.unwrap();
    secrets.set_of("shop", "prod", "stripe", "sk-first").unwrap();
    let said = json!({ "name": "prod", "variables": {} });
    rig.journal.kv_set(runs::beside::PROJECT_ENVIRONMENTS, "shop\nprod", &said).await.unwrap();
    let planted = rig.journal.db().call(|connection| {
        connection.execute(
            "INSERT INTO instances (id, behaviour, revision, source, params, state, status, key, project, principal,
                 created, updated) VALUES ('first', 'thing', 'r1', '', '{}', '{}', 'stopped', 'first', 'shop', '{}', 1, 1)",
            [],
        )?;
        connection.execute(
            "INSERT INTO runs (id, instance, flow, revision, status, event, started, project)
             VALUES ('first.main', 'first', 'main', 'r1', 'ok', 'null', 2, 'shop')",
            [],
        )
    });
    planted.await.unwrap();
    projects.delete("shop", "docs/old.md", &ada()).await.unwrap();
    rig.clock.advance(Duration::from_secs(60));
    let entry = projects.forget("shop", &ada()).await.unwrap().unwrap();
    rig.clock.advance(Duration::from_secs(60));
    (rig, secrets, entry)
}

/// The same factory as one from before is: Grace made `Shop` over the one in the Trash, and was given its folder and
/// all that is kept under its id. Made by hand, with the first set aside as she makes it.
async fn scene_from_before() -> (Rig, Secrets, String) {
    let (rig, secrets, first) = scene().await;
    let sql = |text: &'static str| {
        let db = rig.journal.db().clone();
        async move { db.call(move |connection| connection.execute(text, [])).await.unwrap() }
    };
    let (folder, aside) = (shops_folder(&rig), rig.dir.join("aside"));
    std::fs::rename(&folder, &aside).unwrap();
    sql("UPDATE trash SET kind = 'aside' WHERE kind = 'project'").await;
    rig.studio.projects.create("Shop", None, &grace(&rig)).await.unwrap();
    sql("UPDATE trash SET kind = 'project' WHERE kind = 'aside'").await;
    sql("UPDATE projects SET brownfield = 1, trusted = 0 WHERE id = 'shop'").await;
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::rename(&aside, &folder).unwrap();
    rig.clock.advance(Duration::from_secs(60));
    (rig, secrets, first)
}

fn only_taken(why: &Error, name: &str) {
    assert_eq!(why.message, format!("`{}` is taken: call this one something else", name.trim()));
    assert_eq!(why.kind, ErrorKind::Conflict);
}

/// Every file under `folder`, by its path and what it says.
fn files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => folders.push(path),
                false => found.push((path.to_string_lossy().into_owned(), std::fs::read(&path).unwrap())),
            }
        }
    }
    found.sort();
    found
}

/// The titles of the cards of `shop`.
async fn cards(rig: &Rig) -> Vec<String> {
    let listed = rig.studio.board.list("shop").await.unwrap_or_default();
    listed.into_iter().map(|card| card.title.clone()).collect()
}

/// The environments kept of `shop`.
async fn environments(rig: &Rig) -> Vec<String> {
    let kept = rig.journal.kv_list(runs::beside::PROJECT_ENVIRONMENTS).await.unwrap();
    kept.into_iter().map(|(key, _)| key).collect()
}

/// That everything kept under the id `shop` is there: the card, the secret and the environment.
async fn all_kept(rig: &Rig, secrets: &Secrets) {
    assert_eq!(cards(rig).await, ["Hang the gate"]);
    assert_eq!(secrets.get_of("shop", "prod", "stripe").unwrap(), "sk-first");
    assert_eq!(environments(rig).await, ["shop\nprod"]);
}

#[tokio::test]
async fn the_name_of_a_project_in_the_trash_makes_no_other_whoever_asks() {
    let (rig, secrets, entry) = scene().await;
    let (projects, before) = (&rig.studio.projects, files(&shops_folder(&rig)));
    for name in ["Shop", "shop", " SHOP "] {
        only_taken(&projects.create(name, None, &grace(&rig)).await.unwrap_err(), name);
        // Mary opened it, and is told no more: only who opens everything knows of the Trash.
        let mary = Principal { opens: Opens::project("shop"), ..somebody(&rig, "Mary") };
        only_taken(&projects.create(name, None, &mary).await.unwrap_err(), name);
        let why = projects.create(name, None, &ada()).await.unwrap_err();
        assert_eq!(why.kind, ErrorKind::Conflict);
        for said in [
            "is in the Trash".to_string(),
            format!("`{} trash restore {entry}`", brand::CLI),
            format!("`{} trash forget {entry}`", brand::CLI),
        ] {
            assert!(why.message.contains(&said), "{}", why.message);
        }
        // And what chooses a name by itself passes it over (`shaped::given`).
        assert!(!projects.is_free(name, &ada()).await.unwrap());
    }
    assert!(projects.is_free("Shop 2", &ada()).await.unwrap());
    assert!(projects.list().await.unwrap().is_empty());
    assert_eq!(files(&shops_folder(&rig)), before, "its folder is as it was");
    assert!(projects.dir_of("shop").is_none());
    all_kept(&rig, &secrets).await;
}

#[tokio::test]
async fn the_folder_of_a_project_in_the_trash_is_made_no_others_by_its_path_or_by_its_name() {
    let (rig, _, entry) = scene().await;
    let (projects, before) = (&rig.studio.projects, files(&shops_folder(&rig)));
    // However it is written, by somebody who may say a path.
    let around = rig.dir.join("projects").join("..").join("projects").join("shop");
    let held = Principal { scopes: vec!["*".into()], ..grace(&rig) };
    for path in [shops_folder(&rig), around] {
        only_taken(&projects.create("Other", Some(path.clone()), &held).await.unwrap_err(), "Other");
        let why = projects.create("Other", Some(path), &ada()).await.unwrap_err().message;
        assert!(why.contains(&entry), "{why}");
    }
    assert_eq!(files(&shops_folder(&rig)), before);

    // One whose folder has another name than its id, as after a change of id.
    let depot = rig.dir.join("projects").join("depot");
    std::fs::rename(shops_folder(&rig), &depot).unwrap();
    let to = depot.to_string_lossy().into_owned();
    let moved = rig.journal.db().call(move |connection| {
        connection.execute(
            "UPDATE trash SET kept = json_set(kept, '$.project.path', ?1) WHERE kind = 'project'",
            [to],
        )
    });
    moved.await.unwrap();
    only_taken(&projects.create("Depot", None, &grace(&rig)).await.unwrap_err(), "Depot");
    let why = projects.create("Depot", None, &ada()).await.unwrap_err().message;
    assert!(why.contains("(`shop`) is in the Trash"), "{why}");
    assert!(projects.list().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_project_given_back_has_all_it_had_and_whoever_opened_it() {
    let (rig, secrets, entry) = scene().await;
    rig.trash.restore(&entry, false, &ada()).await.unwrap();
    all_kept(&rig, &secrets).await;
    assert_eq!(rig.studio.projects.read("shop", "docs/prices.md").await.unwrap(), "# What we pay\n");
    assert!(rig.studio.identity.opens_of("agent:mary", false).project_opened("shop"), "Mary is on it still");
    assert!(!grace(&rig).opens("shop"));
}

/// A project deleted for good, by hand or at once where nothing is kept, with its folder left on the disk.
async fn deleted_for_good(at_once: bool) {
    let (rig, secrets, entry) = scene().await;
    let projects = &rig.studio.projects;
    if at_once {
        rig.trash.restore(&entry, false, &ada()).await.unwrap();
        rig.trash.keep_for(Some(0), &ada()).await.unwrap();
        assert!(projects.forget("shop", &ada()).await.unwrap().is_none());
        rig.trash.project_gone("shop").await.unwrap();
    } else {
        rig.trash.forget(&entry, &ada()).await.unwrap();
    }
    let before = files(&shops_folder(&rig));
    only_taken(&projects.create("Shop", None, &grace(&rig)).await.unwrap_err(), "Shop");
    assert_eq!(files(&shops_folder(&rig)), before);
    assert!(secrets.get_of("shop", "prod", "stripe").is_err());
    assert!(environments(&rig).await.is_empty());

    // The owner may take the folder up, and it is files and nothing more.
    let taken = projects.create("Shop", None, &ada()).await.unwrap();
    assert!(taken.brownfield && !taken.trusted);
    assert_eq!(projects.read("shop", "docs/prices.md").await.unwrap(), "# What we pay\n");
    assert!(cards(&rig).await.is_empty());

    // With the folder gone too, the name is anybody's, and what is made is empty.
    match projects.forget("shop", &ada()).await.unwrap() {
        Some(again) => drop(rig.trash.forget(&again, &ada()).await.unwrap()),
        None => rig.trash.project_gone("shop").await.unwrap(),
    }
    std::fs::remove_dir_all(shops_folder(&rig)).unwrap();
    let made = projects.create("Shop", None, &grace(&rig)).await.unwrap();
    assert!(!made.brownfield);
    assert!(projects.read("shop", "docs/prices.md").await.is_err());
    assert!(cards(&rig).await.is_empty());
    assert!(rig.trash.list(&grace(&rig)).await.unwrap().is_empty());
}

#[tokio::test]
async fn the_folder_of_one_deleted_for_good_is_taken_up_by_the_owner_alone_and_the_name_is_anybodys_without_it()
 {
    deleted_for_good(false).await;
}

#[tokio::test]
async fn so_it_is_where_nothing_deleted_is_kept() {
    deleted_for_good(true).await;
}

#[tokio::test]
async fn a_second_project_made_over_one_in_the_trash_before_is_left_as_it_is_and_only_the_owner_is_told() {
    let (rig, secrets, first) = scene_from_before().await;
    let projects = &rig.studio.projects;
    let grace = grace(&rig);
    assert!(grace.opens("shop"));
    all_kept(&rig, &secrets).await;

    // What the owner is told of it.
    let mixed = projects.twice().await.unwrap().mixed("shop").unwrap();
    assert_eq!(mixed["trash"], json!([first]));
    let said = mixed["said"].as_str().unwrap();
    assert!(said.contains(&first) && said.contains("change the secrets"), "{said}");

    // What the first deleted is hers to see no more than the first is; what she deletes herself is.
    assert!(rig.trash.list(&grace).await.unwrap().is_empty());
    projects.write("shop", "docs/mine.md", "# Mine\n", &grace).await.unwrap();
    projects.delete("shop", "docs/mine.md", &grace).await.unwrap();
    let hers = rig.trash.list(&grace).await.unwrap();
    assert_eq!(hers.iter().map(|one| one.called.as_str()).collect::<Vec<_>>(), ["mine.md"]);
    let all = rig.trash.list(&ada()).await.unwrap();
    assert_eq!(all.len(), 3, "the owner is shown the first, its file, and hers");
    let old = all.iter().find(|one| one.called == "old.md").unwrap();
    for id in [&first, &old.id] {
        assert_eq!(rig.trash.restore(id, false, &grace).await.unwrap_err().kind, ErrorKind::NotFound);
        assert_eq!(rig.trash.forget(id, &grace).await.unwrap_err().kind, ErrorKind::NotFound);
    }
    assert!(projects.in_trash("shop", "docs/old.md", &grace).await.is_none());
    assert!(projects.in_trash("shop", "docs/old.md", &ada()).await.is_some());

    // The first is not given back over it.
    let why = rig.trash.restore(&first, false, &ada()).await.unwrap_err().message;
    assert!(why.contains("there is a project called `shop` again"), "{why}");

    // And deleting it for good takes nothing of hers.
    rig.trash.forget(&first, &ada()).await.unwrap();
    all_kept(&rig, &secrets).await;
    assert_eq!(projects.read("shop", "docs/prices.md").await.unwrap(), "# What we pay\n");
    assert!(projects.twice().await.unwrap().mixed("shop").is_none());
    let hers = rig.trash.list(&grace).await.unwrap();
    assert_eq!(hers.iter().map(|one| one.called.as_str()).collect::<Vec<_>>(), ["mine.md"]);
}

#[tokio::test]
async fn of_two_of_one_id_in_the_trash_only_the_owner_gives_one_back_and_deleting_one_leaves_the_others() {
    let (rig, secrets, first) = scene_from_before().await;
    let grace = grace(&rig);
    let second = rig.studio.projects.forget("shop", &grace).await.unwrap().unwrap();
    assert!(grace.opens("shop"), "she opened the second, and so its id");
    assert!(rig.trash.list(&grace).await.unwrap().is_empty());
    for id in [&first, &second] {
        let why = rig.trash.restore(id, false, &grace).await.unwrap_err();
        assert_eq!(why.message, format!("there is nothing in the Trash called `{id}`"));
    }
    let (_, _, said) = rig.trash.restore(&second, false, &ada()).await.unwrap();
    assert!(said.unwrap().starts_with("Two projects had the id `shop`"));

    // Both there again, one deleted for good: the other is whole, and is given back with nothing more to say.
    let second = rig.studio.projects.forget("shop", &ada()).await.unwrap().unwrap();
    rig.trash.forget(&second, &ada()).await.unwrap();
    all_kept(&rig, &secrets).await;
    let (_, _, said) = rig.trash.restore(&first, false, &ada()).await.unwrap();
    assert_eq!(said, None);
    all_kept(&rig, &secrets).await;

    // And the last of them takes everything with it.
    let last = rig.studio.projects.forget("shop", &ada()).await.unwrap().unwrap();
    rig.trash.forget(&last, &ada()).await.unwrap();
    assert!(secrets.get_of("shop", "prod", "stripe").is_err());
    assert!(environments(&rig).await.is_empty());
}

#[tokio::test]
async fn the_trash_emptying_itself_of_one_leaves_what_is_the_others() {
    const DAY: Duration = Duration::from_secs(86_400);
    // With the second there.
    let (rig, secrets, first) = scene_from_before().await;
    rig.trash.keep_for(Some(10), &ada()).await.unwrap();
    rig.clock.advance(11 * DAY);
    rig.trash.empty().await.unwrap();
    assert!(rig.trash.list(&ada()).await.unwrap().iter().all(|entry| entry.id != first));
    all_kept(&rig, &secrets).await;

    // With the second in the Trash too, a while after.
    let (rig, secrets, first) = scene_from_before().await;
    rig.trash.keep_for(Some(10), &ada()).await.unwrap();
    rig.clock.advance(5 * DAY);
    let second = rig.studio.projects.forget("shop", &ada()).await.unwrap().unwrap();
    rig.clock.advance(6 * DAY);
    rig.trash.empty().await.unwrap();
    let left: Vec<String> = rig.trash.list(&ada()).await.unwrap().into_iter().map(|entry| entry.id).collect();
    assert!(left.contains(&second) && !left.contains(&first), "{left:?}");
    all_kept(&rig, &secrets).await;
    rig.clock.advance(5 * DAY);
    rig.trash.empty().await.unwrap();
    assert!(secrets.get_of("shop", "prod", "stripe").is_err());
    assert!(environments(&rig).await.is_empty());
}
