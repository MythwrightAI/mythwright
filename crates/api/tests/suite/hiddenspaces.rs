//! A workspace somebody is not shown answers as one that is not there, by every route that names one in its path, its
//! query or its body to read it, change it, arrange it or let somebody into it (card 1872; decision 0012, D8): by its
//! id and by its name, in the same words but for the name asked by. Nothing of it is changed, and nothing is said. One
//! somebody is only shown, since they open a project of it, hands them nothing of its own: no page, and no folder of its
//! tree in which they may see nothing. It is its people's to arrange, rename and remove, and to move anything into by
//! removing another. A name that a hidden one has is said to be taken, and not by which.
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

#[tokio::test]
async fn whoever_is_only_shown_a_workspace_neither_arranges_renames_nor_removes_it_and_is_told_whom_to_ask() {
    let rig = Rig::new().await;
    outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    // Managing the factory lets her in no further.
    manages(&rig, &mira).await;
    let tree = "/api/workspaces/front/tree";
    does(&rig, &rig.token, Method::POST, tree, json!({ "op": "folder", "name": "Layoffs" })).await;
    let was = stands(&rig).await;

    let mut told = Vec::new();
    for said in ["front", "Front"] {
        let shown = format!("you open a project of the workspace `{said}` and not the workspace itself");
        for (method, under, body) in [
            (Method::POST, "/tree", Some(json!({ "op": "folder", "name": "Mine" }))),
            // A folder she is not shown, and one there is not.
            (Method::POST, "/tree", Some(json!({ "op": "name", "folder": "w1", "name": "Known" }))),
            (Method::POST, "/tree", Some(json!({ "op": "name", "folder": "w99", "name": "Known" }))),
            (Method::POST, "/tree", Some(json!({ "op": "move", "nodes": ["w1"] }))),
            (Method::POST, "/tree", Some(json!({ "op": "move", "nodes": ["w99"] }))),
            (Method::POST, "/tree", Some(json!({ "op": "spin" }))),
            (Method::PATCH, "", Some(json!({ "name": "Mine" }))),
            (Method::PATCH, "", Some(json!({ "name": "Back Office" }))),
            (Method::PATCH, "", Some(json!({}))),
            (Method::DELETE, "", None),
            // Before where it would go is asked: one hidden from her, and one nobody has.
            (Method::DELETE, "", Some(json!({ "to": "back-office" }))),
            (Method::DELETE, "", Some(json!({ "to": "attic" }))),
        ] {
            let path = format!("/api/workspaces/{said}{under}");
            let (status, answer) = rig.call(method.clone(), &path, Some(&mira.token), body.clone()).await;
            let words = answer["error"]["message"].as_str().unwrap_or_default();
            let plainly = words.starts_with(&shown) && words.contains("ask one of its people to let you in");
            if status != StatusCode::FORBIDDEN || !plainly {
                told.push(format!("{method} {path} {body:?}: {status} {answer}"));
            }
        }
    }
    assert!(told.is_empty(), "{told:#?}");
    assert_eq!(stands(&rig).await, was, "nothing is changed, and nothing said");
}

#[tokio::test]
async fn what_is_in_a_workspace_goes_only_into_one_whoever_removes_it_opens() {
    let rig = Rig::new().await;
    outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    // A project changes who opens it as it moves, which is the factory's manager's to say.
    manages(&rig, &mira).await;
    // Two of her own: one with a project in it, and one with only a channel.
    for name in ["Loft", "Den"] {
        does(&rig, &mira.token, Method::POST, "/api/workspaces", json!({ "name": name })).await;
    }
    let mill = json!({ "name": "Mill", "workspace": "loft", "set_up": false });
    does(&rig, &mira.token, Method::POST, "/api/projects", mill).await;
    let talk = json!({ "name": "den-talk", "workspace": "den" });
    let talk = does(&rig, &mira.token, Method::POST, "/api/channels", talk).await["id"].clone();
    let was = stands(&rig).await;

    for from in ["loft", "den"] {
        let path = format!("/api/workspaces/{from}");
        // Only shown to her, since she opens the yard: refused plainly.
        for to in ["front", "Front"] {
            let body = Some(json!({ "to": to }));
            let (status, refused) = rig.call(Method::DELETE, &path, Some(&mira.token), body).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{from} into {to}: {refused}");
            let words = refused["error"]["message"].as_str().unwrap();
            assert!(words.contains("say a `workspace` you are one of the people of"), "{from}: {words}");
        }
        // Hidden from her, and nobody's: neither is there.
        for to in ["back-office", "Back Office", "attic", "The Attic"] {
            let body = Some(json!({ "to": to }));
            let (status, refused) = rig.call(Method::DELETE, &path, Some(&mira.token), body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{from} into {to}: {refused}");
            assert_eq!(refused["error"]["message"], format!("there is no workspace `{to}`"), "{from}");
        }
    }
    assert_eq!(stands(&rig).await, was, "everything is where it was, and nothing is said");

    // Into another she opens it goes, as it always did.
    does(&rig, &mira.token, Method::DELETE, "/api/workspaces/den", json!({ "to": "Loft" })).await;
    let loft = rig.read("/api/workspaces/loft").await;
    assert_eq!((&loft["projects"], &loft["channels"]), (&json!(["mill"]), &json!([talk])), "{loft}");
}

#[tokio::test]
async fn a_name_a_hidden_workspace_has_is_said_to_be_taken_and_not_by_which() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let calls = async |token: &str, name: &str| {
        let mut answers = Vec::new();
        for (method, path) in [(Method::POST, "/api/workspaces"), (Method::PATCH, "/api/workspaces/front")] {
            let body = Some(json!({ "name": name }));
            let (status, refused) = rig.call(method, path, Some(token), body).await;
            assert_eq!(status, StatusCode::CONFLICT, "{path} {name}: {refused}");
            answers.push(refused["error"]["message"].as_str().unwrap().to_string());
        }
        answers
    };
    let was = stands(&rig).await;
    for name in ["Back Office", "back-office", "BACK  OFFICE"] {
        let taken = format!("`{name}` is taken: call this one something else");
        assert_eq!(calls(&grace.token, name).await, [taken.clone(), taken]);
        for words in calls(&rig.token, name).await {
            assert!(words.contains("there is already a workspace called `Back Office`"), "{words}");
        }
    }
    assert_eq!(stands(&rig).await, was, "nothing is made or renamed, and nothing said");

    // Called something else since: she is told of neither name by the other.
    let renamed = json!({ "name": "Night Desk" });
    does(&rig, &rig.token, Method::PATCH, "/api/workspaces/back-office", renamed).await;
    for name in ["Back Office", "back-office", "night desk"] {
        let taken = format!("`{name}` is taken: call this one something else");
        assert_eq!(calls(&grace.token, name).await, [taken.clone(), taken]);
    }
}
