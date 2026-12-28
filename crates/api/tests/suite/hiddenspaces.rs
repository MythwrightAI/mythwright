//! A workspace somebody is not shown answers as one that is not there, by every route that names one in its path, its
//! query or its body to read it, change it, arrange it or let somebody into it (card 1872; decision 0012, D8): by its
//! id and by its name, in the same words but for the name asked by. Nothing of it is changed, and nothing is said. One
//! somebody is only shown, since they open a project of it, hands them nothing of its own: no page, and no folder of its
//! tree in which they may see nothing.
//!
//! Where something is to be made in one, or moved into one, is `outsideplaces.rs`, whose people these are: Grace is one
//! of the people of `front`, where `yard` is, and is not shown `back-office`, where `shop` is; Mira opens `yard` alone,
//! and is only shown `front`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::outsideplaces::{does, let_into_the_yard_alone, manages, outside_the_shop};

/// What Grace is not shown and what nobody has: as each is said in a path, and as its refusal says it.
const NAMED: [[(&str, &str); 2]; 2] = [
    [("back-office", "back-office"), ("attic", "attic")],
    [("Back%20Office", "Back Office"), ("The%20Attic", "The Attic")],
];

/// `back-office` arranged by the owner, with a page of its own.
async fn arranged(rig: &Rig) {
    let page = json!({ "title": "Wages", "workspace": "back-office" });
    does(rig, &rig.token, Method::POST, "/api/pages", page).await;
    let tree = "/api/workspaces/back-office/tree";
    does(rig, &rig.token, Method::POST, tree, json!({ "op": "folder", "name": "Merger" })).await;
}

/// Everything of the workspaces as the owner reads it, and how much was said of any.
async fn stands(rig: &Rig) -> (Vec<Value>, Vec<usize>) {
    let mut read = Vec::new();
    for path in ["/api/workspaces", "/api/workspaces/back-office/tree", "/api/workspaces/front/tree"] {
        read.push(rig.read(path).await);
    }
    let mut said = Vec::new();
    for topic in ["workspace.*", "project.placed", "channel.placed", "identity.member.*"] {
        said.push(rig.count_of(topic).await);
    }
    (read, said)
}

#[tokio::test]
async fn a_workspace_somebody_is_not_shown_answers_every_door_as_one_nobody_has_and_is_left_as_it_was() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    arranged(&rig).await;
    // An invitation is the factory's manager's to make, who opens no more for being it.
    manages(&rig, &grace).await;
    let was = stands(&rig).await;

    let doors = [
        (Method::GET, "/api/workspaces/{}", None),
        (Method::PATCH, "/api/workspaces/{}", Some(json!({ "name": "Mine" }))),
        (Method::DELETE, "/api/workspaces/{}", None),
        (Method::DELETE, "/api/workspaces/{}", Some(json!({ "to": "front" }))),
        (Method::DELETE, "/api/workspaces/front", Some(json!({ "to": "{}" }))),
        (Method::GET, "/api/workspaces/{}/tree", None),
        (Method::POST, "/api/workspaces/{}/tree", Some(json!({ "op": "folder", "name": "Mine" }))),
        (
            Method::POST,
            "/api/workspaces/{}/tree",
            Some(json!({ "op": "name", "folder": "w1", "name": "Known" })),
        ),
        (Method::POST, "/api/workspaces/{}/tree", Some(json!({ "op": "move", "nodes": ["w1"] }))),
        (Method::POST, "/api/workspaces/{}/tree", Some(json!({ "op": "link", "address": "project:yard" }))),
        (Method::POST, "/api/workspaces/{}/tree", Some(json!({ "op": "spin" }))),
        (Method::GET, "/api/workspaces/{}/graph", None),
        (Method::GET, "/api/history?workspace={}", None),
        (Method::POST, "/api/invites", Some(json!({ "workspace": "{}" }))),
        (Method::POST, "/api/invites", Some(json!({ "workspace": "{}", "projects": ["shop"] }))),
    ];
    let mut told = Vec::new();
    for (method, path, body) in &doors {
        for (in_a_path, name) in NAMED.into_iter().flatten() {
            let path = path.replace("{}", in_a_path);
            let body = body
                .as_ref()
                .map(|body| serde_json::from_str::<Value>(&body.to_string().replace("{}", name)).unwrap());
            let (status, answer) = rig.call(method.clone(), &path, Some(&grace.token), body.clone()).await;
            let nowhere = json!(format!("there is no workspace `{name}`"));
            if (status, &answer["error"]["message"]) != (StatusCode::NOT_FOUND, &nowhere) {
                told.push(format!("{method} {path} {body:?}: {status} {answer}"));
            }
        }
    }
    assert!(told.is_empty(), "{told:#?}");
    assert_eq!(stands(&rig).await, was, "nothing is changed, and nothing said");

    // Whoever opens it is answered by its name as by its id, as they always were.
    for (named, _) in [NAMED[0][0], NAMED[1][0]] {
        for path in ["", "/tree", "/graph"] {
            let path = format!("/api/workspaces/{named}{path}");
            rig.read(&path).await;
        }
    }
}

#[tokio::test]
async fn whoever_is_only_shown_a_workspace_reads_nothing_of_its_own_and_its_people_read_it_whole() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    for page in
        [json!({ "title": "Wages", "workspace": "front" }), json!({ "title": "Shelves", "project": "yard" })]
    {
        does(&rig, &rig.token, Method::POST, "/api/pages", page).await;
    }
    let path = "/api/workspaces/front/tree";
    for op in [
        json!({ "op": "folder", "name": "Outside", "seen": ["project:yard"] }),
        json!({ "op": "folder", "name": "Racks", "into": "w1" }),
        json!({ "op": "move", "nodes": ["project:yard"], "into": "w2" }),
        json!({ "op": "folder", "name": "Layoffs", "into": "w1" }),
        json!({ "op": "folder", "name": "Lawsuit" }),
    ] {
        does(&rig, &rig.token, Method::POST, path, op).await;
    }
    let reads = async |token: &str, path: &str| {
        let (status, answer) = rig.call(Method::GET, path, Some(token), None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {answer}");
        answer
    };
    // Her project is where its people put it, and nothing beside it is said to be there.
    let racks = json!({ "folder": "w2", "name": "Racks", "items": [{ "thing": "project:yard" }] });
    let hers = json!([{ "folder": "w1", "name": "Outside", "items": [racks] }]);
    assert_eq!(reads(&mira.token, path).await["items"], hers);
    let theirs = reads(&grace.token, path).await.to_string();
    for folder in ["Outside", "Racks", "Layoffs", "Lawsuit"] {
        assert!(theirs.contains(folder), "{folder}: {theirs}");
    }

    let graph = "/api/workspaces/front/graph?kind=topic";
    let titles = |graph: Value| {
        let nodes = graph["nodes"].as_array().unwrap().iter();
        let mut titles: Vec<String> = nodes.map(|node| node["title"].as_str().unwrap().to_string()).collect();
        titles.sort();
        titles
    };
    assert_eq!(titles(reads(&mira.token, graph).await), ["Shelves"]);
    assert_eq!(titles(reads(&grace.token, graph).await), ["Shelves", "Wages"]);
}
