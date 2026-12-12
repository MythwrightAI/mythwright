//! A workspace's graph over HTTP (`GET /api/workspaces/{id}/graph`,
//! `topics::graph`): its wikis' pages, its projects' documents, cards and
//! records, linked by what the pages and documents say and by the fields
//! that name a card or a record; narrowed by project and kind; and only
//! what the reader may read, so that a table kept private is no part of
//! the graph of somebody who does not hold what it is kept under, nor is
//! anything it names or that names it.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

const TABLES: &str = "blueprint: supplies
permissions: [projects, board]
steps:
  suppliers:
    do: collection.ensure
    with: { name: suppliers, fields: { title: { type: text, required: true } } }
  parts:
    do: collection.ensure
    with:
      name: parts
      fields: { title: { type: text, required: true }, supplier: { type: record, of: suppliers } }
  costs:
    do: collection.ensure
    with:
      name: costs
      reads: private:journal
      fields: { title: { type: text, required: true }, part: { type: record, of: parts } }
";

fn id(made: &Value) -> String {
    made["id"].as_str().unwrap_or_else(|| panic!("no id: {made}")).to_string()
}

/// The shop's things, in the usual workspace: what each was made as, by a word for it.
struct Shop {
    space: String,
    wiki: String,
    tools: String,
    glazes: String,
    kiln: String,
    feature: String,
    part: String,
    fix: String,
    supplier: String,
    clay: String,
    cost: String,
}

async fn shop(rig: &Rig) -> Shop {
    let made = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(made["path"].as_str().unwrap());
    rig.board("shop").await;
    let tools = id(&rig.send("/api/pages", json!({ "title": "Tools", "project": "shop" })).await);
    let body = format!("We keep [tools](topic:{tools}), and [a page long gone](topic:@-topics-999).");
    let wiki = id(&rig.send("/api/pages", json!({ "title": "Workshop", "body": body })).await);

    let docs = dir.join("docs");
    std::fs::create_dir_all(docs.join("guides")).unwrap();
    let glazes = format!(
        "# Glazes\n\nFired in [the kiln](guides/kiln.md#firing), with [the tools](topic:{tools}).\n\n`[not a link](nothing.md)`\n"
    );
    std::fs::write(docs.join("glazes.md"), glazes).unwrap();
    std::fs::write(
        docs.join("guides/kiln.md"),
        "# The kiln\n\nBack to [glazes](../glazes.md); not [elsewhere](https://example.com/glazes.md).\n",
    )
    .unwrap();
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/docs", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    let card = |title: &str, fields: Value| {
        let card = json!({ "title": title, "status": "ready", "fields": fields });
        async move { id(&rig.send("/api/board/shop/items", card).await) }
    };
    let feature = card("Sell mugs", json!({})).await;
    let part = card("Glaze them", json!({ "part_of": feature })).await;
    let fix = card("Fix the kiln", json!({ "fixes": [part] })).await;

    let applied = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let row = |table: &str, fields: Value| {
        let path = format!("/api/collections/shop/{table}/records");
        async move { id(&rig.send(&path, json!({ "fields": fields })).await) }
    };
    let supplier = row("suppliers", json!({ "title": "Potters' Supply" })).await;
    let clay = row("parts", json!({ "title": "Stoneware clay", "supplier": supplier })).await;
    let cost = row("costs", json!({ "title": "Clay, by the bag", "part": clay })).await;

    let space = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    Shop {
        space,
        wiki,
        tools,
        glazes: "shop-docs:glazes".into(),
        kiln: "shop-docs:guides:kiln".into(),
        feature,
        part,
        fix,
        supplier,
        clay,
        cost,
    }
}

fn edges(graph: &Value) -> Vec<(String, String, String)> {
    let text = |edge: &Value, key: &str| edge[key].as_str().unwrap().to_string();
    graph["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| (text(edge, "from"), text(edge, "to"), text(edge, "via")))
        .collect()
}

fn edge(from: &str, to: &str, via: &str) -> (String, String, String) {
    (from.to_string(), to.to_string(), via.to_string())
}

fn node<'a>(graph: &'a Value, id: &str) -> Option<&'a Value> {
    graph["nodes"].as_array().unwrap().iter().find(|node| node["id"] == id)
}

fn kinds(graph: &Value) -> Vec<String> {
    let mut kinds: Vec<String> = graph["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["kind"].as_str().unwrap().to_string())
        .collect();
    kinds.dedup();
    kinds
}

#[tokio::test]
async fn a_workspaces_graph_holds_its_pages_documents_cards_and_records_linked_as_they_say_and_name() {
    let rig = Rig::new().await;
    let shop = shop(&rig).await;
    let graph = rig.read(&format!("/api/workspaces/{}/graph", shop.space)).await;
    assert_eq!(graph["workspace"], json!(shop.space));
    let found = edges(&graph);
    for wanted in [
        edge(&shop.wiki, &shop.tools, "link"),
        edge(&shop.glazes, &shop.kiln, "link"),
        edge(&shop.kiln, &shop.glazes, "link"),
        edge(&shop.glazes, &shop.tools, "link"),
        edge(&shop.part, &shop.feature, "part_of"),
        edge(&shop.fix, &shop.part, "fixes"),
        edge(&shop.clay, &shop.supplier, "supplier"),
        edge(&shop.cost, &shop.clay, "part"),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
    assert!(!found.iter().any(|(_, to, _)| to == "@-topics-999"), "a link to nothing is no edge: {found:?}");
    assert!(
        !found.iter().any(|(_, to, _)| to.contains("nothing")),
        "nor is a link written as code: {found:?}"
    );
    assert_eq!(kinds(&graph), ["topic", "document", "card", "record"], "by kind, in that order");

    let tools = node(&graph, &shop.tools).unwrap();
    assert_eq!(
        (&tools["kind"], &tools["title"], &tools["project"], &tools["links_in"], &tools["links_out"]),
        (&json!("topic"), &json!("Tools"), &json!("shop"), &json!(2), &json!(0))
    );
    assert_eq!(node(&graph, &shop.wiki).unwrap()["project"], Value::Null, "the workspace's own wiki");
    let glazes = node(&graph, &shop.glazes).unwrap();
    assert_eq!(
        (&glazes["title"], &glazes["table"], &glazes["path"], &glazes["links_out"]),
        (&json!("Glazes"), &json!("docs"), &json!("docs/glazes.md"), &json!(2))
    );
    let part = node(&graph, &shop.part).unwrap();
    assert_eq!(
        (&part["kind"], &part["table"], &part["links_in"]),
        (&json!("card"), &json!("board"), &json!(1))
    );
    assert_eq!(node(&graph, &shop.clay).unwrap()["title"], "Stoneware clay");

    // Narrowed by kind, and by project, which leaves out what is the workspace's own.
    let cards = rig.read(&format!("/api/workspaces/{}/graph?kind=card", shop.space)).await;
    assert_eq!(kinds(&cards), ["card"]);
    assert_eq!(edges(&cards).len(), 2, "{cards}");
    let written = rig.read(&format!("/api/workspaces/{}/graph?kind=topic&kind=document", shop.space)).await;
    assert_eq!(kinds(&written), ["topic", "document"]);
    assert!(edges(&written).contains(&edge(&shop.glazes, &shop.tools, "link")));
    let of_shop = rig.read(&format!("/api/workspaces/{}/graph?project=shop", shop.space)).await;
    assert!(node(&of_shop, &shop.wiki).is_none() && node(&of_shop, &shop.tools).is_some());
    let none = rig.read(&format!("/api/workspaces/{}/graph?project=elsewhere", shop.space)).await;
    assert!(none["nodes"].as_array().unwrap().is_empty(), "{none}");

    let (status, refused) = rig.get(&format!("/api/workspaces/{}/graph?kind=card,chair", shop.space)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(said(&refused).contains("`chair` is no kind of thing a graph holds"), "{refused}");
    let (status, _) = rig.get("/api/workspaces/nowhere-at-all/graph").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_table_kept_private_is_no_part_of_the_graph_of_whoever_does_not_hold_what_it_is_kept_under() {
    let rig = Rig::new().await;
    let shop = shop(&rig).await;
    let path = format!("/api/workspaces/{}/graph", shop.space);

    let reader = key(&rig, &["records:read", "board:read"]).await;
    let (status, graph) = rig.call(Method::GET, &path, Some(&reader), None).await;
    assert_eq!(status, StatusCode::OK, "{graph}");
    assert!(node(&graph, &shop.cost).is_none(), "{graph}");
    assert!(!graph.to_string().contains("Clay, by the bag"), "{graph}");
    let found = edges(&graph);
    assert!(!found.iter().any(|(from, ..)| *from == shop.cost), "{found:?}");
    assert!(
        found.contains(&edge(&shop.clay, &shop.supplier, "supplier")),
        "what is not kept is there: {found:?}"
    );
    assert_eq!(node(&graph, &shop.clay).unwrap()["links_in"], 0, "nor is it counted");

    // Holding the board alone, the cards and nothing else; holding neither, nothing at all.
    let board = key(&rig, &["board:read"]).await;
    let (status, graph) = rig.call(Method::GET, &path, Some(&board), None).await;
    assert_eq!(status, StatusCode::OK, "{graph}");
    assert_eq!(kinds(&graph), ["card"]);
    let talker = key(&rig, &["channels:read"]).await;
    let (status, refused) = rig.call(Method::GET, &path, Some(&talker), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(!refused.to_string().contains("Tools"), "{refused}");

    // The owner, who holds what it is kept under, is given it.
    let graph = rig.read(&path).await;
    assert!(edges(&graph).contains(&edge(&shop.cost, &shop.clay, "part")));
}

#[tokio::test]
async fn a_workspaces_graph_says_of_each_table_it_read_the_field_its_things_are_called_by_and_those_its_links_are_read_from()
 {
    let rig = Rig::new().await;
    let shop = shop(&rig).await;
    let path = format!("/api/workspaces/{}/graph", shop.space);
    let drawing = |graph: &Value, project: &str, name: &str| {
        graph["tables"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["project"] == project && one["name"] == name)
            .cloned()
    };
    let graph = rig.read(&path).await;
    let pages = drawing(&graph, "@", "topics").unwrap_or_else(|| panic!("the pages: {}", graph["tables"]));
    assert_eq!(
        (&pages["title"], &pages["links"]),
        (&json!("title"), &json!(["body", "summary", "workspace", "project"]))
    );
    let board = drawing(&graph, "shop", "board").unwrap();
    let links: Vec<&str> = board["links"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(board["title"] == "title" && links.contains(&"part_of") && links.contains(&"fixes"), "{board}");
    assert_eq!(drawing(&graph, "shop", "parts").unwrap()["links"], json!(["supplier"]));
    assert_eq!(drawing(&graph, "shop", "suppliers").unwrap()["links"], json!([]));
    let docs = drawing(&graph, "shop", "docs").unwrap();
    assert_eq!((&docs["title"], &docs["links"][0]), (&json!("title"), &json!("body")));
    assert!(drawing(&graph, "shop", "costs").is_some());

    // A table left out of somebody's graph is not said either; nor one of a kind not asked for.
    let reader = key(&rig, &["records:read", "board:read"]).await;
    let (_, theirs) = rig.call(Method::GET, &path, Some(&reader), None).await;
    assert!(drawing(&theirs, "shop", "costs").is_none(), "{}", theirs["tables"]);
    let cards = rig.read(&format!("{path}?kind=card")).await;
    let names: Vec<&str> =
        cards["tables"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert_eq!(names, ["board"]);
}
