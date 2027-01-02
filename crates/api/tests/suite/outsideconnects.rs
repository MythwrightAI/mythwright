//! A project or an agent named in a query, in a body or by an instance's id, where the layer before the routes asks
//! nobody (card 1888; decision 0012, D1 and D8): the files being connected in a project somebody does not open, and
//! its agents, are answered to them word for word as ones nobody has, and nothing is begun, decided or written there.
//! Every door that takes an agent's name is among them ([`doors`]; the one finder is `agents::found`). Grace opens `a`
//! alone (`opening::given_a`).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::connected::waiting;
use crate::following::{grace, membership};
use crate::kept::Person;

/// What only the file of a project Grace does not open says.
const WORD: &str = "Zanzibar";
const PATH: &str = "data/customers.csv";

/// What Grace is answered at `path`.
async fn answered(
    rig: &Rig,
    grace: &Person,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    rig.call(method, path, Some(&grace.token), body).await
}

/// That Grace is answered of `hidden` as of `missing`, which nobody has, at the path and with the body `asked` makes of
/// each: as not there, in the same words.
async fn alike(
    rig: &Rig,
    grace: &Person,
    method: Method,
    asked: impl Fn(&str) -> (String, Option<Value>),
    (hidden, missing): (&str, &str),
) {
    let (path, body) = asked(hidden);
    let (status, said) = answered(rig, grace, method.clone(), &path, body.clone()).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path} {body:?}: {said}");
    assert!(!said.to_string().contains(WORD), "{said}");
    let (path, body) = asked(missing);
    let (none, words) = answered(rig, grace, method, &path, body).await;
    assert_eq!((status, said.to_string().replace(hidden, missing)), (none, words.to_string()), "{path}");
}

/// The project `shop`, which Grace does not open, with a file of customers and nobody to propose for it.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let data = rig.node().app.studio.projects.dir_of("shop").unwrap().join("data");
    std::fs::create_dir_all(&data).unwrap();
    for file in ["customers.csv", "clients.csv"] {
        std::fs::write(data.join(file), format!("name,age\n{WORD},36\nAlan,41\n")).unwrap();
    }
}

#[tokio::test]
async fn a_file_being_connected_in_a_project_somebody_does_not_open_is_not_there_for_them_at_any_door() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    shop(&rig).await;
    let asked = rig.send("/api/connect", json!({ "project": "shop", "path": PATH })).await;
    let id = asked["instance"].as_str().unwrap().to_string();
    let shown = waiting(&rig, &id).await;
    assert!(shown["read"]["sample"].to_string().contains(WORD), "the owner is shown its first rows: {shown}");

    // Neither listed, shown, begun nor decided.
    for project in ["shop", "nowhere"] {
        let path = format!("/api/connect?project={project}");
        let listed = answered(&rig, &grace, Method::GET, &path, None).await;
        assert_eq!(listed, (StatusCode::OK, json!({ "connects": [] })), "{project}");
    }
    let one = |id: &str| (format!("/api/connect/{id}"), None);
    alike(&rig, &grace, Method::GET, one, (&id, "in_nobodys")).await;
    for path in [PATH, "data/clients.csv", "data/missing.csv", "data"] {
        let begins =
            |project: &str| ("/api/connect".into(), Some(json!({ "project": project, "path": path })));
        alike(&rig, &grace, Method::POST, begins, ("shop", "nowhere")).await;
    }
    for body in [json!({ "approve": true }), json!({ "approve": true, "contract": "none" }), json!({})] {
        let decides = |id: &str| (format!("/api/connect/{id}"), Some(body.clone()));
        alike(&rig, &grace, Method::POST, decides, (&id, "in_nobodys")).await;
    }
    let listed = rig.read("/api/connect?project=shop").await;
    let all = listed["connects"].as_array().unwrap();
    assert!(all.len() == 1 && all[0]["waits"] == true, "nothing was begun or decided: {listed}");

    // Named on it, she is shown it as anybody who opens it is, and connects a file of her own.
    membership(&rig, &grace, "shop", Method::PUT).await;
    let (status, shown) = answered(&rig, &grace, Method::GET, &format!("/api/connect/{id}"), None).await;
    assert!(status == StatusCode::OK && shown["read"]["sample"].to_string().contains(WORD), "{shown}");
    let body = json!({ "project": "shop", "path": "data/clients.csv" });
    let (status, asked) = answered(&rig, &grace, Method::POST, "/api/connect", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    let hers = asked["instance"].as_str().unwrap().to_string();
    waiting(&rig, &hers).await;

    // Taken off it again, what she asked for is not hers to decide, nor there; and named on it once more, it is.
    membership(&rig, &grace, "shop", Method::DELETE).await;
    alike(&rig, &grace, Method::GET, one, (&hers, "in_nobodys")).await;
    for body in [json!({ "approve": true }), json!({ "decline": true })] {
        let decides = |id: &str| (format!("/api/connect/{id}"), Some(body.clone()));
        alike(&rig, &grace, Method::POST, decides, (&hers, "in_nobodys")).await;
    }
    assert_eq!(rig.read(&format!("/api/connect/{hers}")).await["waits"], true, "nothing was decided");
    membership(&rig, &grace, "shop", Method::PUT).await;
    let decline = Some(json!({ "decline": true, "why": "the wrong file" }));
    let (status, said) = answered(&rig, &grace, Method::POST, &format!("/api/connect/{hers}"), decline).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// `walls`, an agent from outside in `b`, which Grace does not open: its token.
async fn walls(rig: &Rig) -> String {
    let asked = json!({ "name": "walls", "project": "b", "template": "helper" });
    let invitation = rig.send("/api/agent/invite", asked).await["invitation"].clone();
    let joining = json!({ "invitation": invitation });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(joining)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

async fn inbox(rig: &Rig, token: &str) -> Value {
    let (status, box_) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{box_}");
    box_["lines"].clone()
}

#[tokio::test]
async fn an_agent_of_a_project_somebody_does_not_open_is_written_to_as_one_nobody_has() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let agent = walls(&rig).await;
    let conversations = "/api/inbox/conversations";
    for name in ["walls", "builder-b"] {
        for to in ["@", "", "agent:"] {
            let writes = |name: &str| {
                let to = format!("{to}{name}");
                (conversations.into(), Some(json!({ "to": ["@ada", to], "subject": "It", "text": WORD })))
            };
            alike(&rig, &grace, Method::POST, writes, (name, "nobody")).await;
        }
    }
    assert_eq!(inbox(&rig, &agent).await, json!([]), "nothing reaches it");
    let owners = inbox(&rig, &rig.token).await;
    assert!(!owners.to_string().contains(WORD), "nor anybody written to beside it: {owners}");

    // A name a person has too is the person's for her, and says nothing of the agent; the owner is asked which.
    let person = crate::kept::person(&rig, "Walls").await;
    let to = json!({ "to": ["@walls"], "text": "who hangs the gate?" });
    let (status, refused) = rig.call(Method::POST, conversations, Some(&rig.token), Some(to.clone())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let (status, written) = answered(&rig, &grace, Method::POST, conversations, Some(to)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let members = written["channel"]["members"].to_string();
    assert!(members.contains(&person.actor) && !members.contains("agent:walls"), "{members}");
    assert_eq!(inbox(&rig, &agent).await, json!([]));

    // Whoever opens the project writes to it as before. The agent opens no more than its project first: nobody is named
    // on a project whose agent opens more than they do.
    rig.send("/api/agents/walls/narrow", json!({})).await;
    membership(&rig, &grace, "b", Method::PUT).await;
    let to = json!({ "to": ["agent:walls"], "text": "who hangs the gate?" });
    let (status, written) = answered(&rig, &grace, Method::POST, conversations, Some(to)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    assert_eq!(inbox(&rig, &agent).await.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn a_reply_to_a_notice_that_names_an_agent_somebody_does_not_open_is_kept_as_one_that_names_nobody() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let agent = walls(&rig).await;
    // A notice of hers: a card added to a board she opens, told by an automation of it.
    let then = json!([{ "do": "ring", "to": [grace.actor], "says": "New: {Title}" }]).to_string();
    let rings = json!({ "title": "News", "table": "board", "when": "added", "then": then });
    rig.send("/api/projects/a/automations", rings).await;
    let mark = rig.mark();
    rig.send("/api/board/a/items", json!({ "title": "Sheds" })).await;
    let owner = grace.actor.clone();
    let told = rig
        .event("inbox.told", move |event| {
            event.seq > mark && event.data["owner"] == owner.as_str() && event.data["kind"] == "notice"
        })
        .await;
    let line = format!("/api/inbox/{}", told.data["line"].as_str().unwrap());
    let mut answers = Vec::new();
    for name in ["walls", "nobody"] {
        let body = Some(json!({ "body": format!("@{name} look at this") }));
        let (status, said) = answered(&rig, &grace, Method::POST, &format!("{line}/reply"), body).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        // Kept as a reply of the notice's own, and not as what is said in a conversation with it.
        let id = said["message"].as_str().unwrap().to_string();
        answers.push(id.split('_').next().unwrap().to_string());
    }
    assert_eq!(answers[0], answers[1]);
    assert_eq!(inbox(&rig, &agent).await, json!([]), "nothing reaches it");
}

/// What each door that takes an agent's name is asked with `name` in it, of the project `a`, its card and its page: the
/// method, the path and the body.
fn doors(name: &str, card: &str, page: &str) -> Vec<(Method, String, Value)> {
    let whole = format!("agent:{name}");
    let members = format!("/api/board/items/{card}/members");
    let environments = "/api/projects/a/environments";
    let visuals = format!("/api/pages/{page}/visuals");
    let news = |then: Value| {
        let then = json!([then]).to_string();
        json!({ "title": "News", "table": "board", "when": "added", "then": then })
    };
    let extension = json!({ "name": "one", "agent": name, "workspace": "lab" });
    let room = json!({ "name": "room", "project": "a", "members": [whole] });
    let mut doors = vec![
        (Method::PATCH, format!("/api/board/items/{card}"), json!({ "assignee": name })),
        (Method::POST, members.clone(), json!({ "who": name })),
        (Method::POST, members, json!({ "who": whole })),
        (Method::PUT, format!("/api/notes/{name}"), json!({ "note": "Prefers mornings." })),
        (Method::PUT, format!("{environments}/members"), json!({ "add": [name] })),
        (Method::PUT, format!("{environments}/members"), json!({ "add": [whole] })),
        (Method::PUT, format!("{environments}/prod/members"), json!({ "add": [name] })),
        (Method::POST, "/api/packages/create".into(), extension),
        (Method::POST, "/api/grants".into(), json!({ "agent": name, "channel": "a-talk", "to": "@ada" })),
        (Method::POST, "/api/channels".into(), room),
        (Method::POST, "/api/channels/a-talk/members".into(), json!({ "actor": whole })),
        (Method::PUT, "/api/agent/templates/mine".into(), json!({ "from": name, "title": "Mine" })),
        (Method::POST, visuals.clone(), json!({ "asked": "a grid", "agent": name })),
        (Method::POST, format!("{visuals}/pick"), json!({ "agent": name })),
    ];
    let automations = || "/api/projects/a/automations".to_string();
    for named in [name, whole.as_str()] {
        let connects = json!({ "project": "a", "path": PATH, "agent": named });
        doors.push((Method::POST, "/api/connect".into(), connects));
        for does in ["tell", "ring"] {
            let then = json!({ "do": does, "to": [named], "says": "Look" });
            doors.push((Method::POST, automations(), news(then)));
        }
    }
    let asks = json!({ "do": "ask", "agent": name, "says": "Look" });
    doors.push((Method::POST, automations(), news(asks)));
    doors
}

/// What the doors say of a name nobody has, each in its words.
const NOBODY: [&str; 5] = [
    "there is no agent called",
    "is no agent's name",
    "nobody here is",
    "is nobody here",
    "names nobody to tell",
];

fn is_nobody(said: &Value) -> bool {
    NOBODY.iter().any(|words| said.to_string().contains(words))
}

/// `a` as Grace names agents in it: a card, a page, an environment, a channel and a file to connect, with what she
/// holds beside a member's own; `lab`, of which she is one of the people, to make a channel in; and `roamer`, an agent
/// of no project. The card and the page.
async fn yard(rig: &Rig, grace: &Person) -> (String, String) {
    let id = grace.actor.trim_start_matches("user:");
    for (path, body) in [
        (format!("/api/accounts/{id}/given/environments:secrets"), None),
        (format!("/api/workspaces/lab/members/{}", grace.actor), Some(json!({ "reach": "whole" }))),
    ] {
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    let data = rig.node().app.studio.projects.dir_of("a").unwrap().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("customers.csv"), "name,age\nAda,36\nAlan,41\n").unwrap();
    rig.send("/api/projects/a/environments", json!({ "name": "prod" })).await;
    rig.send("/api/channels", json!({ "name": "a-talk", "project": "a" })).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    // Each agent holds something: one that holds nothing is nobody to tell to anybody, its own project's people too.
    let holds = json!({ "scopes": ["records:read"] });
    let roamer = json!({ "name": "roamer", "scopes": holds["scopes"] });
    rig.send("/api/channels/general/agents", roamer).await;
    for name in ["builder-a", "builder-b"] {
        let path = format!("/api/agents/{name}");
        let (status, said) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(holds.clone())).await;
        assert_eq!((status, &said["scopes"]), (StatusCode::OK, &holds["scopes"]), "{said}");
    }
    let card = rig.send("/api/board/a/items", json!({ "title": "Sheds" })).await;
    let page = json!({ "title": "Sheds", "body": "A shed keeps the rain off.", "project": "a" });
    let page = rig.send("/api/pages", page).await;
    (card["id"].as_str().unwrap().into(), page["id"].as_str().unwrap().into())
}

#[tokio::test]
async fn an_agent_somebody_is_not_shown_is_a_name_nobody_has_at_every_door_that_takes_one() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let agent = walls(&rig).await;
    let (card, page) = yard(&rig, &grace).await;
    let hides = |said: &str| !said.contains("walls") && !said.contains("builder-b");

    // One from outside and one started here, each beside a name nobody has: the same, but for the name. Every door that
    // tells them apart is said, and not the first alone.
    let mut told: Vec<String> = Vec::new();
    for hidden in ["walls", "builder-b"] {
        let asked = |name: &str| {
            let mut all: Vec<(Method, String, Option<Value>)> = doors(name, &card, &page)
                .into_iter()
                .map(|(does, at, body)| (does, at, Some(body)))
                .collect();
            all.push((Method::GET, format!("/api/reactions?emoji=⏳&by={name}"), None));
            all.push((Method::GET, format!("/api/notes/{name}"), None));
            all.push((Method::DELETE, format!("/api/notes/{name}"), None));
            all
        };
        for ((method, path, body), (_, missing, none)) in asked(hidden).into_iter().zip(asked("nobody")) {
            let (status, said) = answered(&rig, &grace, method.clone(), &path, body.clone()).await;
            let (refused, words) = answered(&rig, &grace, method, &missing, none).await;
            let nobody = refused.is_client_error() && is_nobody(&words) && hides(&words.to_string());
            let same = (status, said.to_string().replace(hidden, "nobody")) == (refused, words.to_string());
            if !nobody || !same {
                let asked = body.unwrap_or_default();
                told.push(format!(
                    "{path} {asked}\n  `{hidden}`: {status} {said}\n  `nobody`: {refused} {words}"
                ));
            }
        }
    }
    assert!(told.is_empty(), "{} answers tell them apart:\n{}", told.len(), told.join("\n"));

    // Nothing was begun, made or written by any of it, and neither was given a turn.
    assert_eq!(rig.read("/api/connect?project=a").await["connects"], json!([]));
    let channels = rig.read("/api/channels").await["channels"].clone();
    let made = |name: &str| channels.as_array().unwrap().iter().any(|one| one["name"] == name);
    assert!(made("a-talk") && !made("room") && !made("extension-one"), "{channels}");
    let turns = rig.read("/api/events/recent?topics=agent.turn.*&limit=100").await;
    assert!(hides(&turns.to_string()), "{turns}");
    let on = rig.read(&format!("/api/board/items/{card}/members")).await;
    assert!(hides(&on.to_string()), "{on}");
    assert_eq!(inbox(&rig, &agent).await, json!([]));
}

#[tokio::test]
async fn an_agent_somebody_is_shown_is_found_at_every_door_and_the_owner_finds_them_all() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    walls(&rig).await;
    let (card, page) = yard(&rig, &grace).await;
    let owner = Person { token: rig.token.clone(), actor: "the owner".into() };
    // An agent of her own project and one of no project, and to the owner those of every project. A door may refuse one
    // for what it is (it has no inbox, it is not in the channel), and never as a name nobody has. Every door that does
    // is said, and not the first alone.
    let mut lost: Vec<String> = Vec::new();
    for (who, name) in [
        (&grace, "builder-a"),
        (&grace, "roamer"),
        (&owner, "builder-b"),
        (&owner, "walls"),
        (&owner, "roamer"),
    ] {
        for (method, path, body) in doors(name, &card, &page) {
            let (status, said) = answered(&rig, who, method, &path, Some(body.clone())).await;
            if is_nobody(&said) {
                lost.push(format!("{} asks {path} {body}\n  `{name}`: {status} {said}", who.actor));
            }
        }
        let path = format!("/api/reactions?emoji=⏳&by={name}");
        let (status, marked) = answered(&rig, who, Method::GET, &path, None).await;
        if status != StatusCode::OK {
            lost.push(format!("{} asks {path}: {status} {marked}", who.actor));
        }
        let path = format!("/api/notes/{name}");
        let (status, note) = answered(&rig, who, Method::GET, &path, None).await;
        if status != StatusCode::OK || note["member"] != format!("agent:{name}") {
            lost.push(format!("{} asks {path}: {status} {note}", who.actor));
        }
    }
    assert!(lost.is_empty(), "{} doors lose an agent that is shown:\n{}", lost.len(), lost.join("\n"));
    // A word that is nobody's is answered to each with those they are shown.
    let at = format!("/api/board/items/{card}");
    let gives = || Some(json!({ "assignee": "nobody" }));
    let (status, hers) = answered(&rig, &grace, Method::PATCH, &at, gives()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{hers}");
    let hers = hers.to_string();
    assert!(hers.contains("builder-a") && hers.contains("roamer"), "{hers}");
    assert!(!hers.contains("walls") && !hers.contains("builder-b"), "{hers}");
    let (status, all) = answered(&rig, &owner, Method::PATCH, &at, gives()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{all}");
    let all = all.to_string();
    assert!(["builder-a", "builder-b", "roamer", "walls"].iter().all(|name| all.contains(name)), "{all}");
}

#[tokio::test]
async fn an_agent_kept_somewhere_already_stays_through_a_save_by_somebody_who_is_not_shown_it() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let (card, _) = yard(&rig, &grace).await;
    let kept = json!("agent:builder-b");
    let members = "/api/projects/a/environments/prod/members";
    let (status, said) =
        rig.call(Method::PUT, members, Some(&rig.token), Some(json!({ "add": ["builder-b"] }))).await;
    assert_eq!((status, &said["environment"]["members"]), (StatusCode::OK, &json!([kept])), "{said}");
    // Somebody else added, the list sent back as it was read, and that agent taken off as the list says it.
    let hers = json!("agent:builder-a");
    for (body, now) in [
        (json!({ "add": ["builder-a"] }), json!([kept, hers])),
        (json!({ "members": [kept, hers] }), json!([kept, hers])),
        (json!({ "remove": [kept] }), json!([hers])),
    ] {
        let (status, said) = answered(&rig, &grace, Method::PUT, members, Some(body.clone())).await;
        assert_eq!((status, &said["environment"]["members"]), (StatusCode::OK, &now), "{body}: {said}");
    }

    let on = format!("/api/board/items/{card}/members");
    rig.send(&on, json!({ "who": "builder-b" })).await;
    let renames = Some(json!({ "title": "Sheds and gates" }));
    let (status, said) =
        answered(&rig, &grace, Method::PATCH, &format!("/api/board/items/{card}"), renames).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, said) = answered(&rig, &grace, Method::POST, &on, Some(json!({ "who": "builder-a" }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let now = rig.read(&on).await.to_string();
    assert!(now.contains("agent:builder-b") && now.contains("agent:builder-a"), "{now}");
}

#[tokio::test]
async fn a_person_who_shares_the_name_of_an_agent_somebody_is_not_shown_is_the_one_named() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let agent = walls(&rig).await;
    let (card, _) = yard(&rig, &grace).await;
    let person = crate::kept::person(&rig, "Walls").await;
    let at = format!("/api/board/items/{card}");
    let gives = Some(json!({ "assignee": "walls" }));
    let (status, refused) = rig.call(Method::PATCH, &at, Some(&rig.token), gives.clone()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("say which"), "the owner is asked which: {refused}");
    let (status, given) = answered(&rig, &grace, Method::PATCH, &at, gives).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let found = rig.read(&at).await.to_string();
    assert!(found.contains(&person.actor) && !found.contains("agent:walls"), "{found}");

    let then = json!([{ "do": "ring", "to": ["walls"], "says": "New: {Title}" }]).to_string();
    let rings = json!({ "title": "News", "table": "board", "when": "added", "then": then });
    let (status, made) =
        answered(&rig, &grace, Method::POST, "/api/projects/a/automations", Some(rings)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mark = rig.mark();
    rig.send("/api/board/a/items", json!({ "title": "Gates" })).await;
    let owner = person.actor.clone();
    rig.event("inbox.told", move |event| event.seq > mark && event.data["owner"] == owner.as_str()).await;
    assert_eq!(inbox(&rig, &agent).await, json!([]), "the agent of that name is told nothing");
}

#[tokio::test]
async fn a_button_that_names_an_agent_whoever_presses_it_is_not_shown_reaches_nobody() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let agent = walls(&rig).await;
    // Where an ask is posted: the channel called after the project, which is asked for before the agent is.
    rig.send("/api/channels", json!({ "name": "a", "project": "a" })).await;
    let params = json!({ "name": "notes", "layout": "table" });
    let table = json!({ "blueprint": "std/table", "project": "a", "key": "table-notes", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", table).await["finished"]["status"], "ok");
    // Made by the owner, who is shown it.
    for (label, does) in [
        ("Tell", json!({ "do": "tell", "to": ["walls"], "says": WORD })),
        ("Ask", json!({ "do": "ask", "agent": "walls", "says": WORD })),
    ] {
        let button = json!({ "label": label, "kind": "button", "button": { "do": does } });
        rig.send("/api/collections/a/notes/fields", button).await;
    }
    let row = rig.send("/api/collections/a/notes/records", json!({ "fields": { "title": "Sheds" } })).await;
    let row = row["id"].as_str().unwrap();
    let press = |field: &str| format!("/api/records/{row}/press/{field}");
    let mut reached: Vec<String> = Vec::new();
    for field in ["tell", "ask"] {
        let (status, said) = answered(&rig, &grace, Method::POST, &press(field), Some(json!({}))).await;
        if !status.is_client_error() || !is_nobody(&said) {
            reached.push(format!("{field}: {status} {said}"));
        }
    }
    assert!(reached.is_empty(), "{}", reached.join("\n"));
    assert_eq!(inbox(&rig, &agent).await, json!([]), "nothing reaches it");
    let talk = rig.read("/api/channels/a/messages").await;
    assert!(!talk.to_string().contains(WORD), "{talk}");

    // Pressed by the owner the same button gets as far as the agent: what refused Grace is whom it names.
    rig.send(&press("ask"), json!({})).await;
    let talk = rig.read("/api/channels/a/messages").await;
    assert!(talk.to_string().contains(WORD), "{talk}");
}
