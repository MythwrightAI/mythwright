//! Topics as wikis, pages in a tree: a page made under
//! another, moved within its wiki, to the top and under another wiki of
//! its own owner, each in one write and said; refused under itself, below
//! itself, beside a page it is not going beside and under a page of
//! another owner; staying put writing nothing; given to another owner only
//! as it is put there; and every page under a page of its own owner after
//! every move, place and settle (card 905).

use kernel::ErrorKind;
use kernel::topics::{Line, Place, Tree};
use serde_json::{Map, Value, json};

use crate::{Rig, ada};

/// Every page as the tree reads it: its id, title, parent and position.
async fn pages(rig: &Rig) -> Vec<Value> {
    rig.topics.list(&ada()).await.unwrap()
}

/// The titles of the pages directly under `parent` (the wikis, for none),
/// in the order they stand.
async fn under(rig: &Rig, parent: Option<&str>) -> Vec<String> {
    let pages = pages(rig).await;
    let lines = lines(&pages);
    let tree = Tree::read(&lines);
    let title = |id: &str| {
        pages.iter().find(|page| page["id"] == json!(id)).unwrap()["data"]["title"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let parent = parent.map(|named| pages.iter().find(|page| page["data"]["title"] == json!(named)).unwrap());
    let parent = parent.map(|page| page["id"].as_str().unwrap().to_string());
    tree.beside(parent.as_deref()).iter().map(|line| title(&line.id)).collect()
}

fn lines(pages: &[Value]) -> Vec<Line> {
    pages
        .iter()
        .map(|page| Line {
            id: page["id"].as_str().unwrap().to_string(),
            parent: page["data"]["parent"].as_str().map(str::to_string),
            position: page["position"].as_f64().unwrap(),
            owner: None,
            home: page["data"]["home"].as_str().map(str::to_string),
        })
        .collect()
}

/// That every page has an owner, and the owner of the page above it, whatever was done.
async fn each_under_a_page_of_its_owner(rig: &Rig) {
    let pages = pages(rig).await;
    let lines = lines(&pages);
    let tree = Tree::read(&lines);
    let place = |id: &str| {
        let page = pages.iter().find(|page| page["id"] == json!(id)).unwrap();
        Place::of(page["data"].as_object().unwrap())
    };
    for page in &pages {
        let id = page["id"].as_str().unwrap();
        assert!(place(id).is_some(), "{id} is somewhere");
        if let Some(above) = tree.above(id) {
            assert_eq!(place(id), place(above), "{id} is of the owner of {above}, the page it is under");
        }
    }
}

async fn make(rig: &Rig, title: &str, under: &str) -> String {
    let made = rig.topics.make_under(title, "", under, (None, false), &ada()).await.unwrap();
    made["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_page_made_under_another_is_of_its_owner_and_stands_after_every_page() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let handbook =
        rig.topics.make("Handbook", "", (None, Some("shop")), (None, false), &ada()).await.unwrap();
    let deploying = make(&rig, "Deploying", "Handbook").await;
    let staging =
        rig.topics.make_under("To staging", "Run it.", &deploying, (None, false), &ada()).await.unwrap();
    assert_eq!(staging["data"]["parent"], json!(deploying));
    assert_eq!(
        (staging["data"]["project"].clone(), staging["data"]["workspace"].clone()),
        (json!("shop"), Value::Null),
        "a page is where its wiki is"
    );
    assert!(staging["position"].as_f64() > handbook["position"].as_f64());
    assert_eq!(under(&rig, Some("Handbook")).await, ["Deploying"]);
    assert_eq!(under(&rig, Some("Deploying")).await, ["To staging"]);
    let read = rig.topics.read("To staging", &ada()).await.unwrap();
    let path: Vec<&str> =
        read["path"].as_array().unwrap().iter().map(|one| one["title"].as_str().unwrap()).collect();
    assert_eq!(path, ["Handbook", "Deploying"], "{read}");
    let held = rig.topics.read("Deploying", &ada()).await.unwrap();
    assert_eq!(held["pages"], json!([{ "id": staging["id"], "title": "To staging", "status": null }]));

    let nothing =
        rig.topics.make_under("Nowhere", "", "Nothing like it", (None, false), &ada()).await.unwrap_err();
    assert_eq!(nothing.kind, ErrorKind::NotFound);
    each_under_a_page_of_its_owner(&rig).await;
}

#[tokio::test]
async fn a_page_moves_within_its_wiki_to_the_top_and_under_another_wiki_of_its_owner_in_one_write_said() {
    let rig = Rig::new().await;
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    rig.topics.make("Recipes", "", (None, None), (None, false), &ada()).await.unwrap();
    make(&rig, "Getting started", "Handbook").await;
    let deploying = make(&rig, "Deploying", "Handbook").await;
    make(&rig, "To staging", &deploying).await;
    make(&rig, "Rolling back", &deploying).await;
    assert_eq!(under(&rig, Some("Handbook")).await, ["Getting started", "Deploying"]);

    // Before another of its level.
    rig.topics.move_to("Deploying", Some("Handbook"), Some("Getting started"), &ada()).await.unwrap();
    assert_eq!(under(&rig, Some("Handbook")).await, ["Deploying", "Getting started"]);
    rig.topics.move_to("Rolling back", Some("Deploying"), Some("To staging"), &ada()).await.unwrap();
    assert_eq!(under(&rig, Some("Deploying")).await, ["Rolling back", "To staging"]);
    let moved = rig.events("topic.moved").await;
    assert_eq!(moved.len(), 2);
    assert_eq!(moved[0].data["parent"], json!(rig.topics.find("Handbook", &ada()).await.unwrap().id));
    assert_eq!(moved[0].data["was"]["parent"], moved[0].data["parent"], "it was under the same page");
    assert_eq!(moved[0].data["by"], json!("user:ada"));
    assert_eq!(moved[0].source.actor.as_deref(), Some("user:ada"));

    // Under another wiki of its own owner: every page under it goes with it, and no owner changes.
    let came = rig.topics.move_to("Deploying", Some("Recipes"), None, &ada()).await.unwrap();
    assert_eq!(came["data"]["workspace"], json!("ada-s-workspace"), "{came}");
    assert_eq!(under(&rig, Some("Recipes")).await, ["Deploying"]);
    assert_eq!(
        under(&rig, Some("Deploying")).await,
        ["Rolling back", "To staging"],
        "its pages came with it"
    );
    assert!(rig.events("topic.placed").await.is_empty(), "nothing was put with another owner");
    each_under_a_page_of_its_owner(&rig).await;

    // To the top, where it is a wiki of its own and keeps its owner.
    let top = rig.topics.move_to("Rolling back", None, None, &ada()).await.unwrap();
    assert_eq!(top["data"]["parent"], Value::Null);
    assert_eq!(top["data"]["workspace"], json!("ada-s-workspace"));
    assert_eq!(under(&rig, None).await, ["Handbook", "Recipes", "Rolling back"]);
    let last = rig.events("topic.moved").await;
    assert_eq!(last.last().unwrap().data["parent"], Value::Null);
    assert!(last.iter().all(|event| event.data.get("placed").is_none()), "none was put with another owner");
    // And a wiki under a page of its own owner: a page of that page's wiki.
    rig.topics.move_to("Handbook", Some("To staging"), None, &ada()).await.unwrap();
    assert_eq!(under(&rig, Some("To staging")).await, ["Handbook"]);
    assert_eq!(under(&rig, Some("Handbook")).await, ["Getting started"]);
    each_under_a_page_of_its_owner(&rig).await;
}

#[tokio::test]
async fn a_page_dragged_under_another_owners_page_stays_its_owners_and_nothing_is_written() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.studio.projects.create("Ledger", None, &ada()).await.unwrap();
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    rig.topics.make("Payments", "", (None, Some("shop")), (None, false), &ada()).await.unwrap();
    rig.topics.make("Accounts", "", (None, Some("ledger")), (None, false), &ada()).await.unwrap();
    make(&rig, "Refunds", "Payments").await;
    make(&rig, "Deploying", "Handbook").await;
    let written = rig.events("record.*").await.len();

    // A project's page under another project's, a workspace's under a project's, a project's under a workspace's.
    for (page, under, owner) in [
        ("Refunds", "Accounts", "the project `ledger`"),
        ("Deploying", "Payments", "the project `shop`"),
        ("Refunds", "Handbook", "the workspace `ada-s-workspace`"),
    ] {
        let refused = rig.topics.move_to(page, Some(under), None, &ada()).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Invalid, "{page} under {under}");
        assert!(
            refused.message.contains(&format!("`{under}` is a page of {owner}"))
                && refused
                    .message
                    .contains("page move <page> --project P` (or `--workspace W`) gives it to another"),
            "{}",
            refused.message
        );
    }
    let refunds = rig.topics.find("Refunds", &ada()).await.unwrap();
    assert_eq!(refunds.data["project"], json!("shop"), "it is its project's still");
    assert_eq!(rig.events("record.*").await.len(), written, "nothing was written");
    assert!(rig.events("topic.moved").await.is_empty() && rig.events("topic.placed").await.is_empty());
    each_under_a_page_of_its_owner(&rig).await;
}

#[tokio::test]
async fn a_move_under_itself_below_itself_beside_nothing_or_into_another_workspace_is_refused_and_writes_nothing()
 {
    let rig = Rig::new().await;
    rig.studio.workspaces.create("Research", &ada()).await.unwrap();
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    rig.topics.make("Papers", "", (Some("research"), None), (None, false), &ada()).await.unwrap();
    let deploying = make(&rig, "Deploying", "Handbook").await;
    make(&rig, "To staging", &deploying).await;
    make(&rig, "Getting started", "Handbook").await;
    let written = rig.events("record.*").await.len();
    assert!(written >= 5, "each page made was said: {written}");

    let refused = |error: kernel::Error| (error.kind, error.message);
    let itself = rig.topics.move_to("Deploying", Some("Deploying"), None, &ada()).await.unwrap_err();
    let (kind, said) = refused(itself);
    assert_eq!(kind, ErrorKind::Invalid);
    assert!(said.contains("`Deploying` cannot go under itself or a page that is under it"), "{said}");
    let below = rig.topics.move_to("Handbook", Some("To staging"), None, &ada()).await.unwrap_err();
    assert!(below.message.contains("cannot go under itself"), "{}", below.message);
    let owner = ada();
    let beside = rig.topics.move_to("Getting started", Some("Handbook"), Some("To staging"), &owner);
    let beside = beside.await.unwrap_err();
    assert!(
        beside.message.contains("`To staging` is not beside where `Getting started` is to go"),
        "{}",
        beside.message
    );
    let elsewhere = rig.topics.move_to("Deploying", Some("Papers"), None, &ada()).await.unwrap_err();
    assert!(
        elsewhere.message.contains("`Papers` is a page of the workspace `research`")
            && elsewhere.message.contains("a page moves among its own workspace's pages"),
        "{}",
        elsewhere.message
    );
    // Where it is, nothing is written and nothing said.
    rig.topics.move_to("Deploying", Some("Handbook"), Some("Getting started"), &ada()).await.unwrap();
    rig.topics.move_to("Handbook", None, Some("Papers"), &ada()).await.unwrap();
    assert_eq!(rig.events("record.*").await.len(), written, "nothing was written");
    assert!(rig.events("topic.moved").await.is_empty(), "nothing was said");
}

#[tokio::test]
async fn a_page_is_given_to_another_owner_with_its_pages_and_one_under_another_comes_out_from_under_it() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    let deploying = make(&rig, "Deploying", "Handbook").await;
    make(&rig, "To staging", &deploying).await;
    make(&rig, "Getting started", "Handbook").await;
    let was = rig.topics.find("Handbook", &ada()).await.unwrap().position;
    let placed = rig.topics.place("Handbook", (None, Some("shop")), &ada()).await.unwrap();
    assert_eq!(placed["data"]["project"], json!("shop"));
    assert_eq!(placed["position"].as_f64(), Some(was), "a wiki keeps where it stands");
    assert_eq!(rig.events("topic.placed").await.len(), 4, "the wiki and each page under it");
    assert!(rig.events("topic.moved").await.is_empty(), "a wiki moves under nothing");
    each_under_a_page_of_its_owner(&rig).await;

    // A page under another, given to the workspace: it comes out from under it, at the end of every page, with its own.
    let last = pages(&rig).await.iter().map(|page| page["position"].as_f64().unwrap()).fold(0.0, f64::max);
    let came = rig.topics.place("Deploying", (Some("ada-s-workspace"), None), &ada()).await.unwrap();
    assert_eq!(came["data"]["parent"], Value::Null);
    assert_eq!(came["data"]["workspace"], json!("ada-s-workspace"));
    assert!(came["position"].as_f64().unwrap() > last, "{came}");
    assert_eq!(under(&rig, Some("Deploying")).await, ["To staging"], "its page came with it");
    assert_eq!(under(&rig, Some("Handbook")).await, ["Getting started"]);
    let staging = rig.topics.find("To staging", &ada()).await.unwrap();
    assert_eq!(staging.data["workspace"], json!("ada-s-workspace"));
    // Said as moved, marked as placed, so that its followers are told once, by its `topic.placed`.
    let moved = rig.events("topic.moved").await;
    assert_eq!(moved.len(), 1, "only the page cut loose moved");
    assert_eq!(moved[0].data["record"], json!(deploying));
    assert_eq!(moved[0].data["was"]["parent"], json!(rig.topics.find("Handbook", &ada()).await.unwrap().id));
    assert_eq!(moved[0].data["placed"], json!(true));
    assert!(!kernel::topics::tells_followers("topic.moved", &moved[0].data, false));
    assert_eq!(rig.events("topic.placed").await.len(), 6, "and each of the two pages placed");
    each_under_a_page_of_its_owner(&rig).await;

    // To its own owner: a wiki stays, a page under another is refused, naming the door that is.
    let written = rig.events("record.*").await.len();
    rig.topics.place("Deploying", (Some("ada-s-workspace"), None), &ada()).await.unwrap();
    let own = rig.topics.place("Getting started", (None, Some("shop")), &ada()).await.unwrap_err();
    assert_eq!(own.kind, ErrorKind::Invalid);
    assert!(own.message.contains("`Getting started` is already the project `shop`'s"), "{}", own.message);
    assert!(own.message.contains("--top"), "{}", own.message);
    // Saying nowhere is never the usual workspace by default.
    let nowhere = rig.topics.place("Getting started", (None, None), &ada()).await.unwrap_err();
    assert_eq!(nowhere.kind, ErrorKind::Invalid);
    assert!(
        nowhere.message.contains("Say where `Getting started` is to go")
            && nowhere.message.contains("--project P")
            && nowhere.message.contains("--top"),
        "{}",
        nowhere.message
    );
    assert_eq!(rig.events("record.*").await.len(), written, "none of them wrote anything");
}

/// Plants a page's owner as a row from before could hold it, by no door that checks it.
async fn owned(rig: &Rig, title: &str, (workspace, project): (Option<&str>, Option<&str>)) {
    let found = rig.topics.find(title, &ada()).await.unwrap();
    let (table, mut record) = rig.studio.collections.record(&found.id).await.unwrap();
    record.data.insert("workspace".into(), json!(workspace));
    record.data.insert("project".into(), json!(project));
    rig.studio.collections.put(&table, record).await.unwrap();
}

#[tokio::test]
async fn a_wiki_whose_project_is_gone_is_settled_with_its_pages_still_under_it() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.topics.make("Handbook", "", (None, Some("shop")), (None, false), &ada()).await.unwrap();
    let deploying = make(&rig, "Deploying", "Handbook").await;
    make(&rig, "To staging", &deploying).await;
    rig.studio.projects.forget("shop", &ada()).await.unwrap();
    assert_eq!(rig.topics.settle(None).await.unwrap(), 3, "the wiki and its two pages");
    let staging = rig.topics.find("To staging", &ada()).await.unwrap();
    assert_eq!(staging.data["workspace"], json!("ada-s-workspace"));
    assert_eq!(under(&rig, Some("Deploying")).await, ["To staging"]);
    assert_eq!(under(&rig, Some("Handbook")).await, ["Deploying"]);
    assert!(rig.events("topic.moved").await.is_empty(), "nothing was cut loose");
    each_under_a_page_of_its_owner(&rig).await;
    assert_eq!(rig.topics.settle(None).await.unwrap(), 0, "everything is where it is to be");
}

#[tokio::test]
async fn a_page_found_under_another_owners_page_is_cut_loose_with_its_own_and_keeps_its_owner() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.studio.projects.create("Ledger", None, &ada()).await.unwrap();
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    let x = make(&rig, "X", "Handbook").await;
    make(&rig, "Y", &x).await;
    let z = make(&rig, "Z", "Handbook").await;
    make(&rig, "Z1", &z).await;
    // W(workspace) › X(shop) › Y(shop): X is cut loose, with Y still under it.
    owned(&rig, "X", (None, Some("shop"))).await;
    owned(&rig, "Y", (None, Some("shop"))).await;
    // W(workspace) › Z(shop) › Z1(workspace): Z is cut loose, and so is Z1, under a page of another owner.
    owned(&rig, "Z", (None, Some("shop"))).await;
    let last = pages(&rig).await.iter().map(|page| page["position"].as_f64().unwrap()).fold(0.0, f64::max);
    assert_eq!(rig.topics.settle(None).await.unwrap(), 3, "X, Z and Z1 cut loose");
    assert_eq!(under(&rig, Some("Handbook")).await, Vec::<String>::new());
    assert_eq!(under(&rig, Some("X")).await, ["Y"], "the page under X agrees with it, and stays");
    assert_eq!(under(&rig, None).await, ["Handbook", "X", "Z", "Z1"], "each at the end, in the order walked");
    for (title, project) in [("X", Some("shop")), ("Y", Some("shop")), ("Z", Some("shop")), ("Z1", None)] {
        let page = rig.topics.find(title, &ada()).await.unwrap();
        assert_eq!(page.data["project"], json!(project), "{title} keeps its owner");
        assert!(page.position > last || title == "Y", "{title} stands after every page");
    }
    let moved = rig.events("topic.moved").await;
    assert_eq!(moved.len(), 3);
    assert!(moved.iter().all(|event| event.data["parent"].is_null() && event.data.get("placed").is_none()));
    assert!(moved.iter().all(|event| event.source.actor.as_deref() == Some("system")), "said as the system");
    assert!(rig.events("topic.placed").await.is_empty(), "no owner changed");
    each_under_a_page_of_its_owner(&rig).await;
    assert_eq!(rig.topics.settle(None).await.unwrap(), 0);
}

#[tokio::test]
async fn a_page_with_no_owner_is_given_its_wikis_and_a_gone_owners_page_cut_loose_is_told_of_once() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    let x = make(&rig, "X", "Handbook").await;
    make(&rig, "Y", &x).await;
    make(&rig, "Lost", "Handbook").await;
    // W(workspace) › X(shop, gone) › Y(shop, gone), and a page under W with no owner at all.
    owned(&rig, "X", (None, Some("shop"))).await;
    owned(&rig, "Y", (None, Some("shop"))).await;
    owned(&rig, "Lost", (None, None)).await;
    rig.studio.projects.forget("shop", &ada()).await.unwrap();
    rig.topics.settle(None).await.unwrap();
    // The page with no owner stays where it stands, given its wiki's.
    let lost = rig.topics.find("Lost", &ada()).await.unwrap();
    assert_eq!(lost.data["workspace"], json!("ada-s-workspace"));
    assert_eq!(under(&rig, Some("Handbook")).await, ["Lost"]);
    // X is cut loose, then put in the workspace with Y, which stays under it.
    assert_eq!(under(&rig, Some("X")).await, ["Y"]);
    let moved = rig.events("topic.moved").await;
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].data["record"], json!(x));
    assert_eq!(moved[0].data["placed"], json!(true), "its followers are told by its `topic.placed` alone");
    assert!(!kernel::topics::tells_followers("topic.moved", &moved[0].data, false));
    each_under_a_page_of_its_owner(&rig).await;
}

#[tokio::test]
async fn only_the_keeper_writes_a_pages_place_in_the_tree_and_a_change_by_any_other_door_keeps_it() {
    let rig = Rig::new().await;
    rig.topics.make("Handbook", "", (None, None), (None, false), &ada()).await.unwrap();
    let page = make(&rig, "Deploying", "Handbook").await;
    let was = rig.topics.find(&page, &ada()).await.unwrap();
    let mut body = Map::new();
    body.insert("body".into(), json!("# How"));
    rig.studio.records.update(&page, body, &ada(), None).await.unwrap();
    let now = rig.topics.find(&page, &ada()).await.unwrap();
    assert_eq!((now.position, now.data["parent"].clone()), (was.position, was.data["parent"].clone()));
    let mut parent = Map::new();
    parent.insert("parent".into(), json!(null));
    let refused = rig.studio.records.update(&page, parent, &ada(), None).await.unwrap_err();
    assert!(refused.message.contains("`parent` of a `topic` is written by"), "{}", refused.message);
    assert!(refused.message.contains("`page make --under`"), "{}", refused.message);
}

#[tokio::test]
async fn two_moves_at_once_that_would_make_a_ring_are_one_moved_and_one_refused() {
    let rig = Rig::new().await;
    rig.topics.make("One", "", (None, None), (None, false), &ada()).await.unwrap();
    rig.topics.make("Two", "", (None, None), (None, false), &ada()).await.unwrap();
    let owner = ada();
    let (first, second) = tokio::join!(
        rig.topics.move_to("One", Some("Two"), None, &owner),
        rig.topics.move_to("Two", Some("One"), None, &owner),
    );
    assert!(first.is_ok() != second.is_ok(), "one of them was moved: {first:?} {second:?}");
    let refused = first.err().or(second.err()).unwrap();
    assert!(refused.message.contains("cannot go under itself"), "{}", refused.message);
    assert_eq!(under(&rig, None).await.len(), 1, "one wiki, with the other under it");
    each_under_a_page_of_its_owner(&rig).await;
}
