//! A project or an agent named in a query, in a body or by an instance's id, where the layer before the routes asks
//! nobody (card 1888; decision 0012, D1 and D8): the files being connected in a project somebody does not open, and
//! its agents, are answered to them word for word as ones nobody has, and nothing is begun, decided or written there.
//! Grace opens `a` alone (`opening::given_a`).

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

    // Whoever opens the project writes to it as before.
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
