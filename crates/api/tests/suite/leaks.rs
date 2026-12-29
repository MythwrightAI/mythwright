//! The leak suite (decision 0012, §7): Grace is given the project `a` of the workspace `home` alone, and `b`, beside
//! it, holds a card and a page placed in it, each saying a word nothing of `a` says. Every route that hands out what a
//! project holds, as `classified.rs` classifies it, is asked of `b`'s as Grace, by every way its path can be filled
//! from what `b` holds: none answers with the word. And the lists and the search that hand out what is everywhere. And
//! a row named in a body or a query, which no path says (card 1849).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::classified::{Held, held};

/// What nothing of `a`, and everything of `b`, says.
const WORD: &str = "Zanzibar";

/// `b`'s card and page, each saying the word, and a channel of `b` and one of `lab`, each with the word said in it, and
/// once of Grace by her handle: the card's and the page's ids.
async fn kept_in_b(rig: &Rig) -> (String, String) {
    for (name, belongs) in
        [("b-talk", json!({ "project": "b" })), ("lab-talk", json!({ "workspace": "lab" }))]
    {
        let mut made = json!({ "name": name });
        made.as_object_mut().unwrap().extend(belongs.as_object().unwrap().clone());
        rig.send("/api/channels", made).await;
        rig.send(
            &format!("/api/channels/{name}/messages"),
            json!({ "body": format!("@grace the {WORD} numbers") }),
        )
        .await;
    }
    let card = rig.send("/api/board/b/items", json!({ "title": format!("{WORD} shipping") })).await;
    let card = card["id"].as_str().or(card["item"]["id"].as_str()).unwrap().to_string();
    let page = rig
        .send(
            "/api/pages",
            json!({ "title": format!("{WORD} plans"), "body": format!("The {WORD} run."), "project": "b" }),
        )
        .await;
    let page = page["id"].as_str().or(page["topic"]["id"].as_str()).unwrap().to_string();
    (card, page)
}

/// Each way a route's path is filled from what `b` holds, or none where something in it is not known here.
fn filled(path: &str, card: &str, page: &str) -> Vec<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let mut ways = vec![String::new()];
    for (at, part) in parts.iter().enumerate() {
        let before = if at > 0 { parts[at - 1] } else { "" };
        let with: Vec<&str> = match *part {
            "{project}" => vec!["b"],
            "{id}" if before == "projects" => vec!["b"],
            "{id}" if before == "records" || before == "items" => vec![card],
            "{id}" if before == "pages" => vec![page],
            "{id}" if before == "channels" => vec!["b-talk", "lab-talk"],
            "{name}" if before == "{project}" => vec!["board"],
            part if part.starts_with('{') => return Vec::new(),
            part => vec![part],
        };
        ways = ways.iter().flat_map(|way| with.iter().map(move |one| format!("{way}/{one}"))).collect();
    }
    ways.into_iter().map(|way| way.trim_start_matches('/').to_string()).map(|way| format!("/{way}")).collect()
}

#[tokio::test]
async fn nothing_of_a_project_not_opened_is_handed_out_by_any_route_that_hands_out_rows() {
    let rig = Rig::new().await;
    let person = crate::following::grace(&rig).await;
    crate::following::membership(&rig, &person, "b", Method::PUT).await;
    let grace = person.token.clone();
    let body = json!({"kind":"project","thing":"b"});
    let (status, follow) = rig.call(Method::POST, "/api/following", Some(&grace), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{follow}");
    let (card, page) = kept_in_b(&rig).await;
    let (status, before) = rig.call(Method::GET, "/api/inbox", Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(before.to_string().contains(WORD), "{before}");
    crate::following::membership(&rig, &person, "b", Method::DELETE).await;
    let hidden = hidden_process(&rig).await;
    let markers = [
        WORD,
        "builder-b",
        "\"project\":\"b\"",
        "hidden-name",
        hidden["instance"].as_str().unwrap(),
        hidden["run"].as_str().unwrap(),
    ];
    // Something of `b` deleted, in the Trash.
    let gone = rig.send("/api/board/b/items", json!({ "title": format!("{WORD} old crates") })).await;
    let gone = gone["id"].as_str().or(gone["item"]["id"].as_str()).unwrap().to_string();
    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/board/items/{gone}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    rig.node().app.studio.search.catch_up().await.unwrap();
    // The owner reads the word where it is, so that a route not answering it to Grace is not answering it to anybody.
    assert!(rig.read(&format!("/api/records/{card}")).await.to_string().contains(WORD));
    assert!(rig.read("/api/channels/b-talk/messages").await.to_string().contains(WORD));
    assert!(rig.read("/api/channels/lab-talk/messages").await.to_string().contains(WORD));
    assert!(rig.read("/api/trash").await.to_string().contains(WORD), "the owner finds what was deleted");

    let mut asked = 0;
    for route in crate::routed::served() {
        let Some((method, path)) = route.split_once(' ') else { continue };
        if method != "GET" {
            continue;
        }
        let hands_out = match held(&route) {
            Some(Held::Layered) => true,
            Some(Held::Door(door)) => {
                ["D2", "D4", "D5", "D8", "D9", "D10", "D11"].iter().any(|one| door.contains(one))
            }
            _ => false,
        };
        if !hands_out {
            continue;
        }
        for path in filled(path, &card, &page) {
            let (status, said) = rig.call(Method::GET, &path, Some(&grace), None).await;
            let text = said.to_string();
            for marker in markers {
                assert!(!text.contains(marker), "{path} gave Grace {marker} ({status}): {said}");
            }
            asked += 1;
        }
    }
    assert!(asked >= 60, "the routes that hand out rows are asked, each as its path is filled: {asked}");

    // And what hands out everything: the pages, the factory's pages' rows, a page asked for, and the search.
    for path in [
        "/api/pages".to_string(),
        "/api/pages?words=off".to_string(),
        "/api/collections/@/topics/rows".to_string(),
        "/api/collections/@/topics/records".to_string(),
        "/api/collections/@/topics/rows/counted".to_string(),
        format!("/api/pages/{page}"),
        format!("/api/search?q={WORD}"),
        format!("/api/search?q={WORD}%20kind:topic"),
        format!("/api/search?q={WORD}%20kind:card"),
        format!("/api/search?q={WORD}%20kind:message"),
        "/api/channels".to_string(),
        "/api/workspaces".to_string(),
        "/api/inbox".to_string(),
        "/api/following".to_string(),
        "/api/trash".to_string(),
    ] {
        let (status, said) = rig.call(Method::GET, &path, Some(&grace), None).await;
        if path == "/api/following" {
            assert_eq!(said["following"], json!([]), "{said}");
        }
        if matches!(path.as_str(), "/api/pages" | "/api/pages?words=off") {
            assert_eq!(status, StatusCode::OK, "{said}");
            assert!(!said["pages"].as_array().unwrap().iter().any(|row| row["id"] == page));
        }
        assert!(
            !said.to_string().contains(WORD),
            "{path} answered Grace with what `b` holds ({status}): {said}"
        );
    }
    let (status, _) = rig.call(Method::GET, &format!("/api/pages/{page}"), Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a page of `b` is not there for her");
    let (status, _) = rig.call(Method::GET, &format!("/api/records/{card}"), Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nor a card of `b`");
    for channel in ["b-talk", "lab-talk"] {
        let (status, _) =
            rig.call(Method::GET, &format!("/api/channels/{channel}/messages"), Some(&grace), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{channel} is not there for her");
    }
    let found = rig.read(&format!("/api/search?q={WORD}")).await;
    assert!(found.to_string().contains(WORD), "the owner finds it: {found}");
}

// Only the key fixtures need shell. The member play uses Grace as invited.
async fn fleet_key(rig: &Rig, grace: &str, also_b: bool) -> String {
    let (_, me) = rig.call(Method::GET, "/api/me", Some(grace), None).await;
    let actor = me["actor"].as_str().unwrap();
    let id = actor.strip_prefix("user:").unwrap();
    let mut paths = vec![format!("/api/accounts/{id}/given/shell")];
    if also_b {
        paths.push(format!("/api/projects/b/members/{actor}"));
    }
    for path in paths {
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    let mut scopes = kernel::principal::MEMBER_SCOPES.to_vec();
    scopes.push("shell");
    let token = crate::kept::key(rig, grace, &scopes).await;
    let (_, listed) = rig.call(Method::GET, "/api/projects", Some(&token), None).await;
    let projects = listed["projects"].as_array().unwrap();
    assert_eq!(projects.len(), if also_b { 2 } else { 1 });
    assert_eq!(projects.iter().any(|one| one["id"] == "b"), also_b);
    token
}

fn fleet(project: &str) -> Value {
    json!({"blueprint":"fleet","key":"fleet","project":project,"force":true,"wait":true})
}

async fn fleets(rig: &Rig) -> Value {
    let mut last = Value::Null;
    for project in ["a", "b"] {
        last = rig.send("/api/apply", fleet(project)).await;
        assert_eq!(last["finished"]["status"], "ok", "{last}");
    }
    last
}

#[tokio::test]
async fn d7_an_equal_key_that_opens_b_can_take_label_and_stop_its_fleet() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let key = fleet_key(&rig, &grace, true).await;
    let b = fleets(&rig).await;
    let base = format!("/api/processes/{}", b["instance"].as_str().unwrap());
    for (method, path, body) in [
        (Method::POST, "/api/apply".into(), fleet("b")),
        (Method::POST, format!("{base}/apply"), json!({"force":true,"wait":true})),
        (Method::PUT, format!("{base}/labels"), json!({"add":["mine"]})),
        (Method::POST, format!("{base}/stop"), json!({})),
    ] {
        let (status, said) = rig.call(method, &path, Some(&key), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
        if path.ends_with("/labels") {
            assert!(said["labels"].as_array().unwrap().contains(&json!("mine")));
        }
        if path.ends_with("/apply") {
            assert_eq!(said["instance"], b["instance"]);
            assert_eq!(said["finished"]["status"], "ok", "{said}");
        }
    }
    let stopped = rig.node().app.engine.process(b["instance"].as_str().unwrap()).await.unwrap();
    assert!(!stopped.status.is_live());
    assert!(stopped.principal.key.is_some());
}

#[tokio::test]
async fn d7_member() {
    outside(false).await
}

#[tokio::test]
async fn d7_key() {
    outside(true).await
}

async fn outside(key: bool) {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let token = if key { fleet_key(&rig, &grace, false).await } else { grace };
    let b = fleets(&rig).await;
    let id = b["instance"].as_str().unwrap();
    let source = "blueprint: printed\nsteps:\n  say: { do: log, with: { message: Zanzibar } }\n";
    let printed = rig.send("/api/apply", json!({"project":"b","source":source,"wait":true})).await;
    let run = printed["run"].as_str().unwrap();
    let log = format!("/api/runs/{run}/steps/say/log");
    assert!(rig.read(&log).await.to_string().contains(WORD));
    let base = format!("/api/processes/{id}");
    let versions = format!("{base}/versions");
    let before = rig.read(&versions).await;
    let engine = &rig.node().app.engine;
    let old = engine.process(id).await.unwrap();
    let mut failures = Vec::new();
    // An agent's take used to branch into approval before the fleet checks.
    let invite = rig
        .send(
            "/api/agent/invite",
            json!({"name":"helper","project":"a","scopes":["blueprints","projects","inbox"]}),
        )
        .await;
    let (_, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({"invitation":invite["invitation"]})))
        .await;
    rig.send("/api/agents/helper/narrow", json!({})).await;
    let (status, _) = rig
        .call(
            Method::POST,
            &format!("{base}/apply"),
            Some(joined["token"].as_str().unwrap()),
            Some(json!({"take":true})),
        )
        .await;
    if status != StatusCode::NOT_FOUND {
        failures.push(format!("agent take: {status}"));
    }
    for path in [
        "/api/processes".into(),
        "/api/runs".into(),
        "/api/runs?project=a&project=b".into(),
        format!("/api/runs?instance={id}"),
        "/api/runs?project=b".into(),
    ] {
        let (status, said) = rig.call(Method::GET, &path, Some(&token), None).await;
        eprintln!(
            "GET {path}: {status}, contains b: {}",
            said.to_string().contains(id) || said.to_string().contains(run)
        );
        if status != StatusCode::OK || said.to_string().contains(id) || said.to_string().contains(run) {
            failures.push(format!("{path}: {status} leaked or failed"));
        }
    }
    // Exercise every door even on the vulnerable build. Stop last.
    let requests = [
        (Method::GET, base.clone(), None, id),
        (Method::GET, versions.clone(), None, id),
        (Method::GET, format!("{base}/steps"), None, id),
        (Method::GET, format!("/api/runs/{run}"), None, run),
        (Method::GET, log, None, run),
        (
            Method::POST,
            "/api/apply".into(),
            Some(json!({"blueprint":"std/board","project":"b","key":"another","wait":true})),
            "b",
        ),
        (Method::POST, "/api/apply".into(), Some(fleet("b")), "b"),
        (Method::POST, format!("{base}/apply"), Some(json!({"force":true,"wait":true})), id),
        (Method::POST, format!("{base}/apply"), Some(json!({"take":true,"params":{"project":"a"}})), id),
        (Method::PUT, format!("{base}/labels"), Some(json!({"add":["mine"]})), id),
        (Method::POST, format!("{base}/stop"), Some(json!({})), id),
    ];
    for (method, path, body, target) in requests {
        let mut missing = body.clone();
        if target == "b" {
            missing.as_mut().unwrap()["project"] = json!("absent");
        }
        let miss = rig.call(method.clone(), &path.replace(target, "absent"), Some(&token), missing).await;
        let (status, said) = rig.call(method.clone(), &path, Some(&token), body).await;
        eprintln!("{method} {path}: {status} {}", said["error"]);
        let (missed, answered) =
            (miss.1.to_string(), said.to_string().replace(&format!("`{target}`"), "`absent`"));
        if status != StatusCode::NOT_FOUND || miss.0 != status || answered != missed {
            failures.push(format!("{method} {path}: {status} {}", said["error"]));
        }
    }
    let now = engine.process(id).await.unwrap();
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!(rig.read(&versions).await, before);
    assert_eq!(now.status, old.status);
    assert_eq!(now.revision, old.revision);
    assert_eq!(now.principal, old.principal);
    assert_eq!(now.labelled, old.labelled);
}

#[tokio::test]
async fn d6_and_d7_routes_are_all_exercised() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let cursor = rig.read("/api/events/recent").await["cursor"].as_str().unwrap().to_string();
    kept_in_b(&rig).await;
    rig.send("/api/board/a/items", json!({"title":"visible-marker"})).await;
    let compare = json!({"name":"hidden","project":"b","of":"std/lane-round","per":"item",
        "ways":[{"name":"big","with":{"agent":"big"}},{"name":"small","with":{"agent":"small"}}]});
    rig.send("/api/comparisons", compare.clone()).await;
    let mut failures = vec![];
    let mut collision = compare.clone();
    collision["project"] = json!("a");
    let (status, _) = rig.call(Method::POST, "/api/comparisons", Some(&grace), Some(collision)).await;
    if status != StatusCode::NOT_FOUND {
        failures.push(format!("comparison by name: {status}"));
    }

    for route in crate::routed::served() {
        let Some(Held::Door(door)) = held(&route) else { continue };
        if !door.starts_with("D6:") && !door.starts_with("D7:") {
            continue;
        }
        let (verb, path) = route.split_once(' ').unwrap();
        let method = Method::from_bytes(verb.as_bytes()).unwrap();
        let (path, body, miss) = match route.as_str() {
            // Played by d7_member and d7_key above.
            "GET /api/processes"
            | "GET /api/processes/{id}"
            | "GET /api/processes/{id}/versions"
            | "GET /api/processes/{id}/steps"
            | "POST /api/processes/{id}/apply"
            | "PUT /api/processes/{id}/labels"
            | "POST /api/processes/{id}/stop"
            | "POST /api/apply"
            | "GET /api/runs"
            | "GET /api/runs/{id}"
            | "GET /api/runs/{id}/steps/{step}/log" => continue,
            "GET /api/events" => {
                let url = format!("{}/api/events?topics=board.item.created&since={cursor}", rig.url);
                let mut stream = crate::client().get(url).bearer_auth(&grace).send().await.unwrap();
                let mut text = String::new();
                while !text.contains("visible-marker") {
                    let chunk = crate::soon("the visible card", stream.chunk()).await.unwrap().unwrap();
                    text.push_str(&String::from_utf8_lossy(&chunk));
                }
                assert!(!text.contains(WORD));
                continue;
            }
            "GET /api/history" | "GET /api/events/recent" | "GET /api/starts" | "GET /api/comparisons" => {
                (path.into(), None, false)
            }
            "GET /api/pipelines/ran" => (format!("{path}?project=b&name=std/board"), None, true),
            "GET /api/pipelines/begun" => (format!("{path}?project=b&asked=one"), None, true),
            "POST /api/comparisons" => {
                let mut another = compare.clone();
                another["name"] = json!("another");
                (path.into(), Some(another), true)
            }
            "GET /api/comparisons/{name}" => (path.replace("{name}", "hidden"), None, true),
            "POST /api/comparisons/{name}/end" | "PUT /api/comparisons/{name}/rule" => {
                (path.replace("{name}", "hidden"), Some(json!({})), true)
            }
            "POST /api/comparisons/{name}/shares" => {
                (path.replace("{name}", "hidden"), Some(json!({"shares":{"big":2,"small":1}})), true)
            }
            _ => panic!("exercise {route} here"),
        };
        let (status, said) = rig.call(method, &path, Some(&grace), body).await;
        let failed = if miss {
            status != StatusCode::NOT_FOUND
        } else {
            status != StatusCode::OK
                || said.to_string().contains(WORD)
                || (path == "/api/comparisons" && said.to_string().contains("hidden"))
        };
        if failed {
            let events = said["events"].as_array().into_iter().flatten();
            let held: Vec<_> = events.filter(|one| one.to_string().contains(WORD)).collect();
            failures.push(format!("{route}: {status} {held:?}"));
        }
    }
    for path in ["/api/history?project=b", "/api/history?workspace=lab", "/api/comparisons/hidden"] {
        let (status, _) = rig.call(Method::GET, path, Some(&grace), None).await;
        if status != StatusCode::NOT_FOUND {
            failures.push(format!("{path}: {status}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

fn only_a(cursor: &str) {
    let places = journal::cursor::read(cursor).unwrap();
    for project in ["b", "c"] {
        assert_eq!(places.named(&journal::of_project(project)), None, "{cursor}");
    }
}

async fn stream_as(rig: &Rig, token: &str, path: &str) -> reqwest::Response {
    let response = crate::client().get(format!("{}{path}", rig.url)).bearer_auth(token).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    response
}

async fn next_cursor(stream: &mut reqwest::Response, text: &mut String) -> (String, Value) {
    let (id, data) = next_frame(stream, text).await;
    only_a(&id);
    (id, data)
}

/// Read complete frames, including any behind notice before the next id.
async fn next_frame(stream: &mut reqwest::Response, text: &mut String) -> (String, Value) {
    crate::soon("a frame with a cursor", async {
        loop {
            while let Some(end) = text.find("\n\n") {
                let frame: String = text.drain(..end + 2).collect();
                let line =
                    |prefix: &str| frame.lines().find_map(|line| line.strip_prefix(prefix)).map(str::trim);
                assert_ne!(line("event:"), Some("behind"), "{frame}");
                if let Some(id) = line("id:") {
                    let data = line("data:").map(|s| serde_json::from_str(s).unwrap()).unwrap_or(Value::Null);
                    return (id.to_string(), data);
                }
            }
            text.push_str(&String::from_utf8_lossy(&stream.chunk().await.unwrap().unwrap()));
        }
    })
    .await
}

#[tokio::test]
async fn d6_cursor_in_snapshots_and_live_updates_names_only_open_projects() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    rig.send("/api/board/b/items", json!({"title": WORD})).await;
    for (path, field) in [
        ("/api/meta", "at"),
        ("/api/collections/a/board/rows", "at"),
        ("/api/fleet", "cursor"),
        ("/api/events/recent", "cursor"),
    ] {
        let (status, body) = rig.call(Method::GET, path, Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        only_a(body[field].as_str().unwrap());
    }
    let mut live = stream_as(&rig, &grace, "/api/live/a/board").await;
    let mut text = String::new();
    let (_, ready) = next_cursor(&mut live, &mut text).await;
    rig.send("/api/board/a/items", json!({"title": "New"})).await;
    let (_, updated) = next_cursor(&mut live, &mut text).await;
    assert_eq!(updated["rows"], ready["rows"].as_u64().unwrap() + 1);
}

#[tokio::test]
async fn d6_cursor_resumes_without_behind_repeats_or_gaps() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    rig.send("/api/board/a/items", json!({"title":"Before"})).await;
    // A notice that was never kept in B must not cause a behind on reconnect.
    rig.node()
        .app
        .journal
        .of(Some("b"))
        .pass_on("test.said", kernel::Source::default(), json!({"project":"b"}))
        .await
        .unwrap();
    let path = "/api/events?topics=board.item.created";
    let mut stream = stream_as(&rig, &grace, path).await;
    let (mut cursor, _) = next_cursor(&mut stream, &mut String::new()).await;
    if let Some(b) = rig.node().app.journal.of_project("b") {
        b.emit("test.said", kernel::Source::default(), json!({"n":"gone","project":"b"})).await.unwrap();
        b.forget_events("test.said", "n", "gone").await.unwrap();
    }
    drop(stream);
    for title in ["First", "Second", "Third"] {
        rig.send("/api/board/a/items", json!({"title":title})).await;
    }
    for title in ["First", "Second", "Third"] {
        let mut stream = stream_as(&rig, &grace, &format!("{path}&since={cursor}")).await;
        let (id, event) = next_cursor(&mut stream, &mut String::new()).await;
        assert_eq!(event["data"]["title"], title, "{event}");
        cursor = id;
    }
}

#[tokio::test]
async fn d6_granted_while_connected_hears_the_next_card_once() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (_, me) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    let actor = me["actor"].as_str().unwrap();
    rig.send("/api/board/b/items", json!({"title":"Before"})).await;
    rig.send("/api/board/c/items", json!({"title":"Hidden"})).await;
    let (_, recent) = rig.call(Method::GET, "/api/events/recent", Some(&grace), None).await;
    let cursor = recent["cursor"].as_str().unwrap();
    only_a(cursor);
    let path = format!("/api/events?topics=board.item.created&since={cursor}");
    let mut stream = stream_as(&rig, &grace, &path).await;
    let mut text = String::new();
    rig.send("/api/board/a/items", json!({"title":"Connected"})).await;
    let (_, event) = next_cursor(&mut stream, &mut text).await;
    assert_eq!(event["data"]["title"], "Connected");

    let path = format!("/api/projects/b/members/{actor}");
    let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // A second card in the same journal bounds the check for duplicates.
    for title in ["First", "Second"] {
        rig.send("/api/board/b/items", json!({"title":title})).await;
    }
    for title in ["First", "Second"] {
        let (id, event) = next_frame(&mut stream, &mut text).await;
        assert_eq!(event["data"]["title"], title, "{event}");
        let after = journal::cursor::read(&id).unwrap();
        assert_eq!(after.named(&journal::of_project("c")), None);
        if let Some(b) = rig.node().app.journal.of_project("b") {
            assert_eq!(after.named(b.name()), event["seq"].as_u64());
            assert!(event["seq"].as_u64().unwrap() < journal::cursor::read(cursor).unwrap().of(b.name()));
        }
    }
}

#[tokio::test]
async fn d6_more_when_a_hidden_event_fills_the_page() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    // Said of a project and kept in the factory's journal, so that B's is
    // the newest in the very journal the page is filled from.
    let topic = "project.arranged";
    let arranged = |project: &str| json!({"project":project,"nth":1,"by":"user:ada","forgot":false});
    for project in ["a", "b"] {
        rig.node().app.journal.emit_here(topic, kernel::Source::default(), arranged(project)).await.unwrap();
    }
    for limit in [1, 2] {
        let path = format!("/api/events/recent?topics={topic}&limit={limit}");
        let (status, body) = rig.call(Method::GET, &path, Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["events"].as_array().unwrap().len(), 1, "{body}");
        assert_eq!(body["events"][0]["data"]["project"], "a");
        assert_eq!(body["more"], false, "{body}");
    }
    rig.node().app.journal.emit_here(topic, kernel::Source::default(), arranged("a")).await.unwrap();
    let path = format!("/api/events/recent?topics={topic}&limit=1");
    let (_, body) = rig.call(Method::GET, &path, Some(&grace), None).await;
    assert_eq!(body["more"], true, "{body}");
}

async fn hidden_process(rig: &Rig) -> Value {
    let source = "blueprint: hidden-name\nsteps:\n  say: { do: log, with: { message: Zanzibar } }\n";
    rig.send("/api/apply", json!({"project":"b","source":source,"wait":true})).await
}

#[tokio::test]
async fn restricted_lists() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let made = hidden_process(&rig).await;
    let id = made["instance"].as_str().unwrap();
    let run = made["run"].as_str().unwrap();
    let fleet = fleets(&rig).await;
    let live = fleet["instance"].as_str().unwrap();
    for path in ["/api/fleet", "/api/conductors"] {
        let (status, body) = rig.call(Method::GET, path, Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let text = body.to_string();
        for hidden in ["builder-b", live, id, "\"project\":\"b\""] {
            assert!(!text.contains(hidden), "{path} disclosed {hidden}");
        }
    }
    for (kind, q) in
        [("agent", "builder-b"), ("project", "b"), ("run", id), ("run", run), ("run", "hidden-name")]
    {
        let path = format!("/api/search?kind={kind}&q={q}");
        let (status, body) = rig.call(Method::GET, &path, Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK);
        let hits = body["hits"].to_string();
        for hidden in ["builder-b", "project:b", id, run, "hidden-name"] {
            assert!(!hits.contains(hidden), "{path}: {hits}");
        }
    }
    for (key, value) in [("instance", id), ("run", run)] {
        let path = format!("/api/events/recent?{key}={value}");
        let hidden = rig.call(Method::GET, &path, Some(&grace), None).await;
        let absent = rig.call(Method::GET, &path.replace(value, "absent"), Some(&grace), None).await;
        assert_eq!(hidden.0, absent.0);
        for field in ["events", "more", "behind", "error"] {
            assert_eq!(hidden.1[field], absent.1[field]);
        }
    }
}

#[tokio::test]
async fn restricted_service_log() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    rig.node().app.engine.logs().append("services", "unowned", 1, 'o', WORD);
    let (_, log) = rig.call(Method::GET, "/api/services/unowned/log", Some(&grace), None).await;
    assert_eq!(log["lines"], json!([]));
}

#[tokio::test]
async fn restricted_agent_changes_and_conductors() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let mut failures = Vec::new();
    for (method, path, body) in [
        (Method::GET, "/api/conductors/b", None),
        (Method::POST, "/api/conductors/b/apply", Some(json!({}))),
        (Method::POST, "/api/agents", Some(json!({"name":"builder-b"}))),
        (Method::PATCH, "/api/agents/builder-b", Some(json!({"scopes":["board:read"]}))),
        (Method::DELETE, "/api/agents/builder-b", None),
        (Method::GET, "/api/agents/builder-b/remove", None),
        (Method::POST, "/api/agents/builder-b/remove", Some(json!({}))),
        (Method::POST, "/api/agents/builder-b/try", Some(json!({}))),
        (
            Method::POST,
            "/api/apply",
            Some(
                json!({"blueprint":"std/board","params":{"project":"b"},"principal":{"kind":"hub","opens":"every"}}),
            ),
        ),
    ] {
        let (status, body) = rig.call(method, path, Some(&grace), body).await;
        if status != StatusCode::NOT_FOUND {
            failures.push(format!("{path}: {status} {body}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[tokio::test]
async fn disconnected_grant_needs_one_refresh() {
    if journal::apart() == Some(false) {
        return;
    }
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (_, me) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    let (_, old) = rig.call(Method::GET, "/api/events/recent", Some(&grace), None).await;
    let old = old["cursor"].as_str().unwrap();
    let path = format!("/api/projects/b/members/{}", me["actor"].as_str().unwrap());
    let (status, body) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    rig.send("/api/board/b/items", json!({"title":"While away"})).await;
    let recent = |cursor: &str| format!("/api/events/recent?after={cursor}");
    let (_, fresh) = rig.call(Method::GET, &recent(old), Some(&grace), None).await;
    assert_eq!(fresh["behind"], true, "{fresh}");
    for after in ["0", fresh["cursor"].as_str().unwrap()] {
        let (_, body) = rig.call(Method::GET, &recent(after), Some(&grace), None).await;
        assert_ne!(body["behind"], true, "{body}");
    }
    let path = format!("/api/events?topics=board.item.created&since={old}");
    let mut stream = stream_as(&rig, &grace, &path).await;
    let mut text = String::new();
    while !text.contains("\n\n") {
        text.push_str(&String::from_utf8_lossy(
            &crate::soon("behind", stream.chunk()).await.unwrap().unwrap(),
        ));
    }
    let first: String = text.drain(..text.find("\n\n").unwrap() + 2).collect();
    assert!(first.contains("behind") && first.contains("\"all\":true"), "{first}");
    rig.send("/api/board/b/items", json!({"title":"Back"})).await;
    let (cursor, _) = next_frame(&mut stream, &mut text).await;
    assert!(journal::cursor::read(&cursor).unwrap().named("project:b").is_some());
    let (_, body) = rig.call(Method::GET, &recent(&cursor), Some(&grace), None).await;
    assert_ne!(body["behind"], true);
}

/// What waits for a person's word in `b`: told to Grace while she opens it, and handed out by nothing once she does not.
#[tokio::test]
async fn nothing_that_waits_for_a_word_in_a_project_not_opened_is_handed_out_or_decided() {
    let rig = Rig::new().await;
    let grace = crate::following::grace(&rig).await;
    crate::following::membership(&rig, &grace, "b", Method::PUT).await;
    let (run, ask) = crate::unopened::waits_in_b(&rig, WORD).await;
    rig.event("inbox.told", |event| {
        event.data["owner"] == grace.actor && event.data["about"] == run.as_str()
    })
    .await;
    let ways = [
        "/api/asked".to_string(),
        format!("/api/asked/{ask}"),
        format!("/api/asked?run={run}"),
        "/api/inbox".to_string(),
        "/api/inbox?all=true".to_string(),
    ];
    for path in &ways {
        let (_, said) = rig.call(Method::GET, path, Some(&grace.token), None).await;
        assert!(said.to_string().contains(WORD), "{path}, of what she opens: {said}");
    }
    crate::following::membership(&rig, &grace, "b", Method::DELETE).await;
    for path in &ways {
        let (status, said) = rig.call(Method::GET, path, Some(&grace.token), None).await;
        assert!(
            !said.to_string().contains(WORD),
            "{path} answered Grace what waits in `b` ({status}): {said}"
        );
    }
    for how in ["approve", "decline", "withdraw"] {
        let path = format!("/api/asked/{ask}/{how}");
        let (status, said) = rig.call(Method::POST, &path, Some(&grace.token), Some(json!({}))).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {said}");
        assert!(!said.to_string().contains(WORD), "{path}: {said}");
    }
    let waits = rig.read(&format!("/api/asked/{ask}")).await;
    assert_eq!(waits["status"], "waiting", "nothing she asked decided it: {waits}");
}

/// What names a project in a query or a body, which the layer of the paths does not see, answers of `b` as of a
/// project that never was, whatever the asker holds.
#[tokio::test]
async fn what_names_a_project_beside_its_path_does_not_say_that_one_not_opened_is_there() {
    let rig = Rig::new().await;
    let grace = crate::following::grace(&rig).await.token;
    let narrow = crate::kept::key(&rig, &grace, &["inbox:read", "inbox:write"]).await;
    let ways = |project: &str| {
        let chosen = json!({ "told": true, "project": project });
        let table = json!({ "kind": "table", "thing": format!("{project}/board") });
        [
            (Method::GET, format!("/api/inbox/kinds?project={project}"), None),
            (Method::PUT, "/api/inbox/chosen/card.added".to_string(), Some(chosen)),
            (Method::POST, "/api/following".to_string(), Some(table)),
            (Method::POST, "/api/following".to_string(), Some(json!({ "kind": "board", "thing": project }))),
        ]
    };
    for token in [&narrow, &grace] {
        let mut answers = Vec::new();
        for project in ["b", "nowhere"] {
            for (method, path, body) in ways(project) {
                let (status, said) = rig.call(method, &path, Some(token), body).await;
                answers.push((status, said.to_string().replace(&format!("`{project}`"), "`it`")));
            }
        }
        let (of_b, of_none) = answers.split_at(answers.len() / 2);
        assert_eq!(of_b, of_none);
    }
}

/// A page made as the owner makes one: its id.
async fn page(rig: &Rig, said: Value) -> String {
    let made = rig.send("/api/pages", said).await;
    made["id"].as_str().or(made["topic"]["id"].as_str()).unwrap().to_string()
}

/// How often a row was said so far to be changed, taken away or put in the Trash by `actor`.
async fn done(rig: &Rig, actor: &str) -> usize {
    let topics = "record.updated,record.removed,topic.revised,trash.put".to_string();
    let said = rig.said(journal::EventQuery { topics, limit: 10_000, ..Default::default() }).await;
    said.iter().filter(|event| event.source.actor.as_deref() == Some(actor)).count()
}

#[tokio::test]
async fn a_row_of_a_place_not_opened_named_in_a_body_or_a_query_is_answered_as_one_nobody_has() {
    let rig = Rig::new().await;
    let person = crate::following::grace(&rig).await;
    let grace = person.token.clone();
    let plans = format!("{WORD} plans");
    let of_b = page(&rig, json!({ "title": plans, "body": WORD, "project": "b" })).await;
    let under = page(&rig, json!({ "title": format!("{WORD} costs"), "under": of_b })).await;
    let of_lab = page(&rig, json!({ "title": format!("{WORD} lab"), "workspace": "lab" })).await;
    let hers = [
        page(&rig, json!({ "title": "Sheds", "project": "a" })).await,
        page(&rig, json!({ "title": "Gates", "project": "a" })).await,
    ];
    // An agent of `b` named on a card of `a`: it may not read it and is not asked, and the row is held to `b` too.
    let card = rig.send("/api/board/a/items", json!({ "title": "Sell mugs" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let words = format!("@builder-b the {WORD} numbers?");
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
    let ask = crate::agentrequests::row_at(&rig, "not-asked", |row| row["words"] == words.as_str()).await;
    let ask = ask["id"].as_str().unwrap().to_string();

    for (table, id) in [("topics", &of_b), ("topics", &under), ("topics", &of_lab), ("agent-requests", &ask)]
    {
        let nobodys = format!("@-{table}-99999");
        let rows = format!("/api/collections/@/{table}/rows");
        // About it, by its id and by its number.
        let number = id.rsplit_once('-').unwrap().1;
        for (said, missing) in [(id.as_str(), nobodys.as_str()), (number, "99999")] {
            let mut answers = Vec::new();
            for one in [said, missing] {
                let path = format!("{rows}?around={one}");
                let (status, answer) = rig.call(Method::GET, &path, Some(&grace), None).await;
                assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {answer}");
                answers.push(answer.to_string().replace(&format!("`{one}`"), "`it`"));
            }
            assert_eq!(answers[0], answers[1]);
        }
        // Named among others.
        let path = format!("{rows}?ids={id},{nobodys}");
        let (status, named) = rig.call(Method::GET, &path, Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK, "{named}");
        let nothing = |id: &str| json!({ "id": id, "in": false, "row": null });
        assert_eq!(named["rows"], json!([nothing(id), nothing(&nobodys)]));
        // Set and removed, alone and between two pages of her own.
        let batch = format!("/api/collections/@/{table}/records/batch");
        for doing in [json!({ "fields": { "status": "answered" } }), json!({ "remove": true })] {
            for among in [false, true] {
                let mut answers = Vec::new();
                for one in [id.as_str(), nobodys.as_str()] {
                    let mut body = doing.clone();
                    body["ids"] = if among { json!([hers[0], one, hers[1]]) } else { json!([one]) };
                    let (status, answer) = rig.call(Method::POST, &batch, Some(&grace), Some(body)).await;
                    assert_eq!(status, StatusCode::NOT_FOUND, "{batch} of {one}: {answer}");
                    answers.push(answer.to_string().replace(&format!("{one} "), "it "));
                }
                assert_eq!(answers[0], answers[1]);
            }
        }
    }
    assert_eq!(done(&rig, &person.actor).await, 0, "nothing was done to any of them");
    for id in [&of_b, &under, &of_lab, &hers[0], &hers[1]] {
        assert_eq!(rig.read(&format!("/api/records/{id}")).await["id"], id.as_str());
    }

    // Her own two, by the same two routes, as ever; and the owner is handed a page of `b`.
    let rows = "/api/collections/@/topics/rows";
    let path = format!("{rows}?around={}", hers[0]);
    let (status, about) = rig.call(Method::GET, &path, Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK, "{about}");
    assert_eq!(about["around"]["row"]["data"]["title"], "Sheds", "{about}");
    let about = rig.read(&format!("{rows}?around={of_b}")).await;
    assert_eq!(about["around"]["row"]["data"]["title"], plans.as_str(), "{about}");
    let batch = "/api/collections/@/topics/records/batch";
    let body = json!({ "ids": hers, "remove": true });
    let (status, gone) = rig.call(Method::POST, batch, Some(&grace), Some(body)).await;
    assert_eq!((status, &gone["removed"]), (StatusCode::OK, &json!(2)), "{gone}");
    assert!(done(&rig, &person.actor).await >= 2, "what she does is said as hers");
    // The owner takes a page of `b` away, and the page under it goes with it.
    rig.send(batch, json!({ "ids": [of_b], "remove": true })).await;
    let (status, _) = rig.get(&format!("/api/records/{under}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
