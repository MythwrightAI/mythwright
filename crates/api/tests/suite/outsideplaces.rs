//! Nobody makes a channel in a project or a workspace they do not open, or moves one into it, and nobody learns there
//! that it exists (card 1847; decision 0012, D1 and D8). Four routes name where a channel goes in their body, where the
//! layer that holds a project in a path does not look: making a channel, saying what one belongs to, opening a
//! conversation as a channel, and opening a channel to make an extension in. The same of a page, made or moved, and of
//! a project, made or moved (card 1854).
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

pub(crate) async fn does(rig: &Rig, token: &str, method: Method, path: &str, body: Value) -> Value {
    let (status, answer) = rig.call(method, path, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

/// The two workspaces with a project in each, and Grace, who is let in to all but `back-office` and what is in it.
pub(crate) async fn outside_the_shop(rig: &Rig) -> Person {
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
pub(crate) async fn let_into_the_yard_alone(rig: &Rig) -> Person {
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

/// A page made by the owner, whose first sets pages up, and one `who` makes in the project they open: its id.
async fn a_page_of(rig: &Rig, who: &Person) -> String {
    rig.send("/api/pages", json!({ "title": "Ledger", "project": "shop" })).await;
    let page = json!({ "title": "Hers", "project": "yard" });
    does(rig, &who.token, Method::POST, "/api/pages", page).await["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_place_somebody_does_not_open_is_not_there_for_them_to_make_a_page_in_or_to_move_one_into() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let nell = person(&rig, "Nell").await;
    let place = format!("/api/pages/{}/place", a_page_of(&rig, &grace).await);
    rig.send("/api/channels", json!({ "name": "shop-talk", "project": "shop" })).await;
    let was = rig.read("/api/pages").await;
    let mut to_nell = Told::of(&rig, &nell.token).await;

    let page = json!({ "title": format!("{MARKED} plans"), "body": "her words" });
    for (kind, places) in HIDDEN {
        answered_alike(&rig, &grace.token, (Method::POST, "/api/pages"), &page, kind, places).await;
        answered_alike(&rig, &grace.token, (Method::POST, &place), &json!({}), kind, places).await;
    }
    assert_eq!(rig.read("/api/pages").await, was, "nothing is made, moved or renumbered");
    say(&rig, &rig.token, "shop-talk", json!({ "body": "marker-one" })).await;
    to_nell.until("marker-one").await;
    reads_none("by Nell", &to_nell.heard, &[MARKED, "topic.placed", "topic.moved"]);

    // In what she opens, each is as it was; and in any place for who opens everything.
    let usual = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let theirs =
        [("project", "yard", "yard"), ("workspace", "Front", "front"), ("workspace", &usual, &usual)];
    let hidden = [("project", "shop", "shop"), ("workspace", "Back Office", "back-office")];
    for (token, places) in
        [(&grace.token, theirs.to_vec()), (&rig.token, [&theirs[..], &hidden[..]].concat())]
    {
        for (kind, said, id) in places {
            let mut body = json!({ "title": "Plans" });
            body[kind] = json!(said);
            let made = does(&rig, token, Method::POST, "/api/pages", body).await;
            assert_eq!(made["data"][kind], id, "{made}");
            let moved = does(&rig, token, Method::POST, &place, json!({ kind: said })).await;
            assert_eq!(moved["data"][kind], id, "{moved}");
        }
        let made = does(&rig, token, Method::POST, "/api/pages", json!({ "title": "Loose" })).await;
        assert_eq!(made["data"]["workspace"], json!(usual), "{made}");
    }
}

#[tokio::test]
async fn whoever_is_only_shown_a_workspace_puts_no_page_in_it_and_says_where_one_goes() {
    let rig = Rig::new().await;
    outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    let place = format!("/api/pages/{}/place", a_page_of(&rig, &mira).await);
    let was = rig.read("/api/pages").await;
    for (path, said) in [
        ("/api/pages", json!("front")),
        ("/api/pages", json!("Front")),
        ("/api/pages", Value::Null),
        (place.as_str(), json!("front")),
        (place.as_str(), json!("Front")),
    ] {
        let body = json!({ "title": "Sloe plans", "workspace": said });
        let (status, refused) = rig.call(Method::POST, path, Some(&mira.token), Some(body)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path} in {said}: {refused}");
        let words = refused["error"]["message"].as_str().unwrap();
        assert!(words.contains("say a `project`"), "{path} in {said}: {words}");
    }
    assert_eq!(rig.read("/api/pages").await, was);
}

#[tokio::test]
async fn a_project_is_made_only_in_a_workspace_whoever_asks_opens_and_one_refused_leaves_no_folder() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    let was = rig.read("/api/projects").await;
    let folder = std::path::PathBuf::from(was["projects_folder"].as_str().unwrap()).join("sloe");
    let door = "/api/projects";
    // `Shop` is a name that is taken, which is not said before the workspace is asked.
    for name in [MARKED, "Shop"] {
        let body = json!({ "name": name, "set_up": false });
        for (kind, places) in HIDDEN.into_iter().filter(|(kind, _)| *kind == "workspace") {
            answered_alike(&rig, &grace.token, (Method::POST, door), &body, kind, places).await;
        }
        for said in ["front", "Front"] {
            let mut body = body.clone();
            body["workspace"] = json!(said);
            let (status, refused) = rig.call(Method::POST, door, Some(&mira.token), Some(body)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{said}: {refused}");
            let words = refused["error"]["message"].as_str().unwrap();
            assert!(words.contains("say a `workspace` you are one of the people of"), "{words}");
        }
    }
    assert_eq!(rig.read("/api/projects").await, was);
    assert!(!folder.exists(), "{}", folder.display());

    // Where they open it, it is made there; and with none said it goes to the usual one, whoever makes it.
    let usual = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    for (token, name, said, into) in [
        (&grace.token, "Barn", json!("Front"), "front"),
        (&rig.token, "Loft", json!("Back Office"), "back-office"),
        (&grace.token, "Shed", Value::Null, &usual),
        (&mira.token, "Coop", Value::Null, &usual),
    ] {
        let body = json!({ "name": name, "workspace": said, "set_up": false });
        let made = does(&rig, token, Method::POST, door, body).await;
        assert_eq!(made["workspace"], into, "{made}");
    }
}

/// `who` holds `admin` from here on, given by the owner, and opens no more than they did.
pub(crate) async fn manages(rig: &Rig, who: &Person) {
    let given = format!("/api/accounts/{}/given/admin", who.actor.trim_start_matches("user:"));
    does(rig, &rig.token, Method::PUT, &given, json!({})).await;
    let (status, said) = rig.call(Method::GET, "/api/projects/shop", Some(&who.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
}

#[tokio::test]
async fn whoever_does_not_manage_the_factory_moves_no_project_and_is_told_so_whatever_workspace_they_name() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let was = all(&rig).await;
    let mut answers = Vec::new();
    // One she opens, one hidden from her and one nobody has, by id and by name.
    for workspace in ["front", "Front", "back-office", "Back Office", "attic", "The Attic"] {
        let body = Some(json!({ "workspace": workspace }));
        let path = "/api/projects/yard/workspace";
        let (status, refused) = rig.call(Method::PUT, path, Some(&grace.token), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{workspace}: {refused}");
        assert!(refused["error"]["message"].as_str().unwrap().contains("admin"), "{workspace}: {refused}");
        answers.push(refused);
    }
    assert!(answers.iter().all(|answer| *answer == answers[0]), "{answers:?}");
    assert_eq!(all(&rig).await, was, "nothing is moved");
}

#[tokio::test]
async fn whoever_manages_the_factory_moves_a_project_only_into_a_workspace_they_open() {
    let rig = Rig::new().await;
    let grace = outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    // One more project both open, in the usual workspace: Mira is shown `front` for the yard, and moves this one.
    rig.send("/api/projects", json!({ "name": "Mill", "set_up": false })).await;
    let named = format!("/api/projects/mill/members/{}", mira.actor);
    does(&rig, &rig.token, Method::PUT, &named, json!({})).await;
    let moves = "/api/projects/mill/workspace";
    manages(&rig, &grace).await;
    manages(&rig, &mira).await;
    let was = all(&rig).await;

    // Only shown to Mira, who opens a project of it: refused plainly.
    for said in ["front", "Front"] {
        let body = Some(json!({ "workspace": said }));
        let (status, refused) = rig.call(Method::PUT, moves, Some(&mira.token), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{said}: {refused}");
        let words = refused["error"]["message"].as_str().unwrap();
        assert!(words.contains("say a `workspace` you are one of the people of"), "{said}: {words}");
    }
    // Hidden from whoever asks: not there, in the words it was asked by.
    for (kind, places) in HIDDEN.into_iter().filter(|(kind, _)| *kind == "workspace") {
        for who in [&grace, &mira] {
            answered_alike(&rig, &who.token, (Method::PUT, moves), &json!({}), kind, places).await;
        }
    }
    assert_eq!(all(&rig).await, was, "nothing is moved");

    // Grace is one of the people of `front`, and the owner opens everything.
    for (token, said, into) in [(&grace.token, "Front", "front"), (&rig.token, "Back Office", "back-office")]
    {
        let moved = does(&rig, token, Method::PUT, moves, json!({ "workspace": said })).await;
        assert_eq!(moved["workspace"], into, "{moved}");
    }
}

/// Begun by one who is in the workspace it goes to, by one who is in none, and by a key of theirs that may do only
/// that: each opens the project they have just made, so its first page is theirs to make.
#[tokio::test]
async fn a_project_begun_from_its_brief_has_its_page_whoever_begins_it() {
    let (rig, _) = crate::fleets::rig().await;
    let grace = outside_the_shop(&rig).await;
    let mira = let_into_the_yard_alone(&rig).await;
    // The first page of all sets pages up, which is the owner's to do.
    rig.send("/api/pages", json!({ "title": "Ledger", "project": "shop" })).await;
    let narrow = crate::kept::key(&rig, &mira.token, &["projects:begin"]).await;
    for (token, reads, name) in [
        (&grace.token, &grace.token, "Barn"),
        (&mira.token, &mira.token, "Coop"),
        (&narrow, &mira.token, "Loft"),
    ] {
        let body = json!({ "name": name, "brief": "A place for shelves." });
        let begun = does(&rig, token, Method::POST, "/api/begin/project.brief", body).await;
        let path = format!("/api/pages/{}", begun["page"].as_str().unwrap_or_else(|| panic!("{begun}")));
        let (status, page) = rig.call(Method::GET, &path, Some(reads), None).await;
        assert_eq!(status, StatusCode::OK, "{name}: {page}");
        assert_eq!(page["page"]["data"]["project"], begun["id"], "{page}");
    }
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
