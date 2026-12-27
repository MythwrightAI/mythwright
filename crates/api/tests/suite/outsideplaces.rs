//! Nobody makes a channel in a project or a workspace they do not open, or moves one into it, and nobody learns there
//! that it exists (card 1847; decision 0012, D1 and D8). Four routes name where a channel goes in their body, where the
//! layer that holds a project in a path does not look: making a channel, saying what one belongs to, opening a
//! conversation as a channel, and opening a channel to make an extension in.
//!
//! Grace opens the project `yard` and is one of the people of `front`, the workspace it is in. `shop`, in the workspace
//! `Back Office` (`back-office`), she does not open. Mira opens `yard` and no workspace: she is shown that `front` is
//! there, and that is all. Nell opens everything there is, and is told nothing of what either tried.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, Told, person, reads_none, say};

/// What Grace tries is called after this, so that whoever is told any of it is seen to be.
const MARKED: &str = "Sloe";

async fn does(rig: &Rig, token: &str, method: Method, path: &str, body: Value) -> Value {
    let (status, answer) = rig.call(method, path, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

/// The two workspaces with a project in each, and Grace, who is let in to all but `back-office` and what is in it.
async fn outside_the_shop(rig: &Rig) -> Person {
    for (workspace, id, project) in [("Front", "front", "Yard"), ("Back Office", "back-office", "Shop")] {
        assert_eq!(rig.send("/api/workspaces", json!({ "name": workspace })).await["id"], id);
        rig.send("/api/projects", json!({ "name": project, "workspace": id, "set_up": false })).await;
    }
    let grace = person(rig, "Grace").await;
    let member = format!("/api/workspaces/back-office/members/{}", grace.actor);
    let (status, said) = rig.call(Method::DELETE, &member, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // She opens the one and not the other, by the routes that ask already.
    for (path, there) in [
        ("/api/projects/yard", StatusCode::OK),
        ("/api/projects/shop", StatusCode::NOT_FOUND),
        ("/api/workspaces/front", StatusCode::OK),
        ("/api/workspaces/back-office", StatusCode::NOT_FOUND),
    ] {
        let (status, said) = rig.call(Method::GET, path, Some(&grace.token), None).await;
        assert_eq!(status, there, "{path}: {said}");
    }
    grace
}

/// A conversation Grace writes to Ada: its id.
async fn conversation(rig: &Rig, grace: &Person) -> String {
    let to = json!({ "to": ["@ada"], "subject": "The gate", "text": "who mends it?" });
    let written = does(rig, &grace.token, Method::POST, "/api/inbox/conversations", to).await;
    written["channel"]["id"].as_str().unwrap().to_string()
}

/// Asks `path` as `token` with `body`, once with each of `places` said in it: a place that is hidden from whoever asks,
/// and one nobody has. Each is not there, and but for what was asked the two answers are the same, word for word.
async fn answered_alike(
    rig: &Rig,
    token: &str,
    (method, path): (Method, &str),
    body: &Value,
    kind: &str,
    places: [&str; 2],
) {
    let mut answers = Vec::new();
    for place in places {
        let mut body = body.clone();
        body[kind] = json!(place);
        let (status, answer) = rig.call(method.clone(), path, Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path} with the {kind} `{place}`: {answer}");
        answers.push(answer.to_string().replace(place, "<it>"));
    }
    assert_eq!(answers[0], answers[1], "{path} with the {kind} `{}`", places[0]);
}

/// The places Grace does not open, each beside one nobody has: by a project's id, a workspace's id and its name.
const HIDDEN: [(&str, [&str; 2]); 3] = [
    ("project", ["shop", "attic"]),
    ("workspace", ["back-office", "attic"]),
    ("workspace", ["Back Office", "The Attic"]),
];

/// What there is, as the owner reads it.
async fn all(rig: &Rig) -> [Value; 2] {
    [rig.read("/api/channels").await, rig.read("/api/workspaces").await]
}

/// The own channels of a workspace, by id, as the owner reads them.
async fn own_of(rig: &Rig, workspace: &str) -> Vec<Value> {
    rig.read(&format!("/api/workspaces/{workspace}")).await["channels"].as_array().unwrap().clone()
}

#[tokio::test]
async fn a_place_somebody_does_not_open_is_not_there_for_them_to_make_a_channel_in_or_to_move_one_into() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let nell = person(&rig, "Nell").await;
    rig.send("/api/channels", json!({ "name": "shop-talk", "project": "shop" })).await;
    does(&rig, &grace.token, Method::POST, "/api/channels", json!({ "name": "hers", "project": "yard" }))
        .await;
    let talk = conversation(&rig, &grace).await;
    let of_talk = format!("/api/channels/{talk}");
    let (_, talk_was) = rig.call(Method::GET, &of_talk, Some(&grace.token), None).await;
    assert_eq!(talk_was["conversation"], true, "{talk_was}");
    let was = all(&rig).await;
    let mut to_nell = Told::of(&rig, &nell.token).await;

    let opening = format!("/api/inbox/conversations/{talk}/channel");
    let plans = format!("{MARKED} plans");
    let doors = [
        (Method::POST, "/api/channels", json!({ "name": plans })),
        // Before any other answer that could tell the two apart: a name that is taken, an agent there is not, and
        // members that are nobody's.
        (Method::POST, "/api/channels", json!({ "name": "shop-talk" })),
        (Method::POST, "/api/channels", json!({ "name": plans, "members": ["agent:nobody"] })),
        (Method::POST, "/api/channels", json!({ "name": plans, "members": ["nobody"] })),
        (Method::POST, "/api/channels", json!({ "name": plans, "kept": true })),
        (Method::PUT, "/api/channels/hers/belongs", json!({})),
        (Method::POST, opening.as_str(), json!({ "name": plans })),
        (Method::POST, opening.as_str(), json!({})),
    ];
    for (method, path, body) in &doors {
        for (kind, places) in HIDDEN {
            answered_alike(&rig, &grace.token, (method.clone(), path), body, kind, places).await;
        }
    }

    // Nothing was made or moved, and the conversation is one still.
    assert_eq!(all(&rig).await, was);
    let (_, talk_is) = rig.call(Method::GET, &of_talk, Some(&grace.token), None).await;
    assert_eq!(talk_is, talk_was);
    // And nobody was told anything of it, whoever opens the shop.
    say(&rig, &rig.token, "shop-talk", json!({ "body": "marker-one" })).await;
    to_nell.until("marker-one").await;
    reads_none("by Nell", &to_nell.heard, &[MARKED, "channel.created", "channel.placed", "channel.kept"]);
}

#[tokio::test]
async fn whoever_opens_a_place_makes_a_channel_in_it_and_moves_one_into_it_as_they_always_did() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let token = &grace.token;
    let make = |body: Value| does(&rig, token, Method::POST, "/api/channels", body);

    // Made in the project she opens, and in the workspace she is one of the people of, by its id and by its name.
    let made = make(json!({ "name": "yard-talk", "project": "yard" })).await;
    assert_eq!(made["project"], "yard", "{made}");
    for (name, workspace) in [("plans", "front"), ("sketches", "Front")] {
        let made = make(json!({ "name": name, "workspace": workspace })).await;
        assert!(own_of(&rig, "front").await.contains(&made["id"]), "{workspace}: {made}");
    }
    // With neither said, the usual workspace's own.
    let loose = make(json!({ "name": "loose" })).await;
    let usual = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    assert!(own_of(&rig, &usual).await.contains(&loose["id"]), "{loose}");

    // Moved into each.
    let belongs = "/api/channels/loose/belongs";
    let moved = does(&rig, token, Method::PUT, belongs, json!({ "project": "yard" })).await;
    assert_eq!((&moved["project"], &moved["workspace"]), (&json!("yard"), &Value::Null), "{moved}");
    let moved = does(&rig, token, Method::PUT, belongs, json!({ "workspace": "Front" })).await;
    assert_eq!((&moved["project"], &moved["workspace"]), (&Value::Null, &json!("front")), "{moved}");

    // A conversation of hers opened in each, and in neither.
    for (place, project, workspace) in [
        (json!({ "project": "yard" }), json!("yard"), Value::Null),
        (json!({ "workspace": "front" }), Value::Null, json!("front")),
        (json!({}), Value::Null, json!(usual)),
    ] {
        let opening = format!("/api/inbox/conversations/{}/channel", conversation(&rig, &grace).await);
        let opened = does(&rig, token, Method::POST, &opening, place).await;
        assert_eq!((&opened["channel"]["project"], &opened["workspace"]), (&project, &workspace), "{opened}");
        assert_eq!(opened["channel"].get("conversation"), None, "{opened}");
    }

    // Ada opens everything, and makes and moves one anywhere.
    let ada = &rig.token;
    let made = rig.send("/api/channels", json!({ "name": "shop-talk", "project": "shop" })).await;
    assert_eq!(made["project"], "shop", "{made}");
    let made = rig.send("/api/channels", json!({ "name": "ledger", "workspace": "Back Office" })).await;
    assert!(own_of(&rig, "back-office").await.contains(&made["id"]), "{made}");
    let moved = does(&rig, ada, Method::PUT, belongs, json!({ "project": "shop" })).await;
    assert_eq!(moved["project"], "shop", "{moved}");
}

/// Mira, who is named on the project `yard` and is one of the people of no workspace: she is shown `front`, which it is
/// in, with nothing of its own.
async fn let_into_the_yard_alone(rig: &Rig) -> Person {
    let mira = person(rig, "Mira").await;
    let named = format!("/api/projects/yard/members/{}", mira.actor);
    let (status, said) = rig.call(Method::PUT, &named, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let workspaces = rig.read("/api/workspaces").await["workspaces"].as_array().unwrap().clone();
    for workspace in &workspaces {
        let member = format!("/api/workspaces/{}/members/{}", workspace["id"].as_str().unwrap(), mira.actor);
        let (status, said) = rig.call(Method::DELETE, &member, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let (status, front) = rig.call(Method::GET, "/api/workspaces/front", Some(&mira.token), None).await;
    assert_eq!(status, StatusCode::OK, "{front}");
    assert_eq!((&front["projects"], &front["channels"]), (&json!(["yard"]), &json!([])), "{front}");
    mira
}

#[tokio::test]
async fn whoever_is_only_shown_a_workspace_puts_no_channel_in_it_and_with_its_project_does_as_always() {
    let rig = Rig::new().await;
    outside_the_shop(&rig).await;
    let nell = person(&rig, "Nell").await;
    let mira = let_into_the_yard_alone(&rig).await;
    let token = &mira.token;
    rig.send("/api/channels", json!({ "name": "yard-talk", "project": "yard" })).await;
    does(&rig, token, Method::POST, "/api/channels", json!({ "name": "hers", "project": "yard" })).await;
    let talk = conversation(&rig, &mira).await;
    let of_talk = format!("/api/channels/{talk}");
    let (_, talk_was) = rig.call(Method::GET, &of_talk, Some(token), None).await;
    let was = all(&rig).await;
    let mut to_nell = Told::of(&rig, &nell.token).await;

    // By the workspace's id, by its name, and with nothing said where a channel would then go to the usual one: she is
    // refused plainly, since she knows the first is there, and is told to say a project.
    let opening = format!("/api/inbox/conversations/{talk}/channel");
    let plans = format!("{MARKED} plans");
    let (front, called, unsaid) = (json!("front"), json!("Front"), Value::Null);
    for (method, path, places) in [
        (Method::POST, "/api/channels", vec![&front, &called, &unsaid]),
        (Method::POST, opening.as_str(), vec![&front, &called, &unsaid]),
        (Method::PUT, "/api/channels/hers/belongs", vec![&front, &called]),
    ] {
        for place in places {
            let body = json!({ "name": plans, "workspace": place });
            let (status, refused) = rig.call(method.clone(), path, Some(token), Some(body)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{path} in {place}: {refused}");
            let words = refused["error"]["message"].as_str().unwrap();
            assert!(words.contains("say a `project`"), "{path} in {place}: {words}");
        }
    }
    // Nothing was made or moved, and nobody was told of it.
    assert_eq!(all(&rig).await, was);
    let (_, talk_is) = rig.call(Method::GET, &of_talk, Some(token), None).await;
    assert_eq!(talk_is, talk_was);
    say(&rig, &rig.token, "yard-talk", json!({ "body": "marker-one" })).await;
    to_nell.until("marker-one").await;
    reads_none("by Nell", &to_nell.heard, &[MARKED, "channel.created", "channel.placed", "channel.kept"]);

    // With the project she opens, each is as it was.
    let yard = json!({ "name": "Yard plans", "project": "yard" });
    let made = does(&rig, token, Method::POST, "/api/channels", yard.clone()).await;
    assert_eq!(made["project"], "yard", "{made}");
    let moved = does(&rig, token, Method::PUT, "/api/channels/hers/belongs", yard.clone()).await;
    assert_eq!(moved["project"], "yard", "{moved}");
    let opened = does(&rig, token, Method::POST, &opening, yard).await;
    assert_eq!(opened["channel"]["project"], "yard", "{opened}");
    assert_eq!(opened["channel"].get("conversation"), None, "{opened}");
}

#[tokio::test]
async fn a_channel_to_make_an_extension_is_opened_only_in_a_workspace_whoever_asks_opens() {
    let rig = crate::extending::factory("api-outsideplaces-extending").await;
    let grace = outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    let path = "/api/packages/create";
    // With an agent that is up, and with one there is not, which is said of neither.
    for agent in ["builder", "nobody"] {
        let body = json!({ "name": "tracker", "agent": agent });
        for (kind, places) in HIDDEN.into_iter().filter(|(kind, _)| *kind == "workspace") {
            answered_alike(&rig, &grace.token, (Method::POST, path), &body, kind, places).await;
        }
        // Mira is only shown the one, and opens neither it nor the usual one: told to say a workspace, since this door
        // takes no project.
        for place in [json!("front"), json!("Front"), Value::Null] {
            let mut body = body.clone();
            body["workspace"] = place;
            let (status, refused) = rig.call(Method::POST, path, Some(&mira.token), Some(body.clone())).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{body}: {refused}");
            let words = refused["error"]["message"].as_str().unwrap();
            assert!(words.contains("say a `workspace`"), "{body}: {words}");
        }
    }
    reads_none("in any channel's name", &rig.read("/api/channels").await.to_string(), &["extension-"]);

    // In the workspace she is one of the people of it is opened, and in any by who opens everything.
    let asked = json!({ "name": "tracker", "agent": "builder", "workspace": "front" });
    let opened = does(&rig, &grace.token, Method::POST, path, asked).await;
    assert_eq!(opened["name"], "extension-tracker", "{opened}");
    assert!(own_of(&rig, "front").await.contains(&opened["id"]), "{opened}");
    let asked = json!({ "name": "ledger", "agent": "builder", "workspace": "Back Office" });
    let opened = rig.send(path, asked).await;
    assert!(own_of(&rig, "back-office").await.contains(&opened["id"]), "{opened}");
}
