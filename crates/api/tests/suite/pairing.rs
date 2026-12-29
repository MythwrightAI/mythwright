//! A local place never authenticates at another door.
use crate::Rig;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

const ASK: &str = "/api/agent/local";
const REVIEW: &str = "/api/agent/review";
const PLACE: &str = "/api/agent/place";

async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    rig.board("shop").await;
    for name in ["shop", "side"] {
        rig.send("/api/channels", json!({"name":name,"project":"shop"})).await;
    }
    rig
}
async fn public(rig: &Rig, path: &str, body: Value) -> Value {
    let (status, value) = rig.call(Method::POST, path, None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{value}");
    value
}
async fn reserve(rig: &Rig, name: &str, channel: Option<&str>, card: Option<&str>) -> Value {
    let asked = public(
        rig,
        ASK,
        json!({"name":name,"program":"Tool","project":"shop","channel":channel,"card":card}),
    )
    .await;
    let pending = rig.send(REVIEW, json!({})).await;
    let line = &pending["pending"][0];
    assert_eq!(line["code"], asked["code"]);
    assert_eq!(line["code"].as_str().unwrap().len(), 4);
    assert!(line["proof"].is_null());
    let mut choice = json!({"action":"preview","code":line["code"],"asked":line["asked"]});
    let shown = rig.send(REVIEW, choice.clone()).await;
    choice["action"] = json!("allow");
    choice["place"] = shown["place"].clone();
    assert_eq!(rig.send(REVIEW, choice).await["status"], "reserved");
    assert!(rig.read("/api/agents").await["agents"].as_array().unwrap().iter().all(|a| a["name"] != name));
    asked["proof"].clone()
}
async fn claim(rig: &Rig, key: &Value) -> Value {
    public(rig, ASK, json!({"proof":key})).await
}
#[tokio::test]
async fn the_first_channel_key_leaves_root_vacant_and_opens_no_other_door() {
    let rig = shop().await;
    let key = reserve(&rig, "fern", Some("side"), None).await;
    let joined = claim(&rig, &key).await;
    assert_eq!(joined["place"]["root"], false, "{joined}");
    assert!(rig.send(REVIEW, json!({"action":"team","project":"shop"})).await["team"]["root"].is_null());
    for path in ["/api/me", "/api/channels", "/api/board/shop", "/api/agent/waiting", "/api/events"] {
        assert_eq!(
            rig.call(Method::GET, path, key.as_str(), None).await.0,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    public(&rig, PLACE, json!({"key":key,"action":"post","body":"hello"})).await;
    let lines = public(&rig, PLACE, json!({"key":key,"action":"messages"})).await;
    assert_eq!(lines["messages"][0]["body"], "hello");
    assert_eq!(
        rig.call(Method::POST, PLACE, None, Some(json!({"key":key,"action":"read_file","path":"notes"})))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
}
#[tokio::test]
async fn the_first_card_opens_only_that_card() {
    let rig = shop().await;
    let card = rig.send("/api/board/shop/items", json!({"title":"One"})).await;
    let key = reserve(&rig, "fern", None, card["id"].as_str()).await;
    assert_eq!(claim(&rig, &key).await["place"]["root"], false);
    let got = public(&rig, PLACE, json!({"key":key,"action":"card"})).await;
    assert_eq!(got["id"], card["id"]);
    assert_eq!(
        rig.call(Method::POST, PLACE, None, Some(json!({"key":key,"action":"messages"}))).await.0,
        StatusCode::FORBIDDEN
    );
}
#[tokio::test]
async fn concurrent_claims_need_fresh_consent_and_only_a_person_can_promote() {
    let rig = shop().await;
    let first = reserve(&rig, "fern", None, None).await;
    let second = reserve(&rig, "moss", None, None).await;
    assert_eq!(claim(&rig, &first).await["place"]["root"], true);
    assert_eq!(claim(&rig, &second).await["status"], "waiting");
    let pending = rig.send(REVIEW, json!({})).await;
    let line = &pending["pending"][0];
    let mut choice = json!({"action":"preview","code":line["code"],"asked":line["asked"]});
    choice["place"] = rig.send(REVIEW, choice.clone()).await["place"].clone();
    choice["action"] = json!("allow");
    rig.send(REVIEW, choice).await;
    assert_eq!(claim(&rig, &second).await["place"]["root"], false);
    let team = rig.send(REVIEW, json!({"action":"team","project":"shop"})).await;
    let change = json!({"action":"promote","name":"moss","project":"shop","revision":team["team"]["revision"],"scopes":team["root_scopes"]});
    let ordinary = crate::held::key(&rig, &["agents", "projects", "channels", "board"]).await;
    assert_eq!(
        rig.call(Method::POST, REVIEW, Some(&ordinary), Some(change.clone())).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(rig.send(REVIEW, change).await["root"], "moss");
    assert_eq!(public(&rig, PLACE, json!({"key":first,"action":"status"})).await["root"], false);
    public(&rig, PLACE, json!({"key":second,"action":"write_file","path":"notes.txt","content":"ok"})).await;
    public(&rig, PLACE, json!({"key":second,"action":"leave"})).await;
    assert!(rig.send(REVIEW, json!({"action":"team","project":"shop"})).await["team"]["root"].is_null());
}

#[tokio::test]
async fn declined_and_unknown_requests_wait_out_the_same_bounded_window() {
    let clock = kernel::ManualClock::new();
    let other = clock.clone();
    let rig =
        Rig::owned(Rig::with("local", |cfg, _| cfg.clock = Some(std::sync::Arc::new(other))).await).await;
    let body = json!({"name":"fern","program":"new\nline","channel":"unknown"});
    let asked = public(&rig, ASK, body.clone()).await;
    let list = rig.send(REVIEW, json!({})).await;
    let first = &list["pending"][0];
    assert_eq!(first["reported"]["program"], "newline");
    rig.send(REVIEW, json!({"action":"deny","asked":first["asked"],"code":first["code"]})).await;
    assert_eq!(claim(&rig, &asked["proof"]).await["status"], "waiting");
    let mut codes = vec![asked["code"].clone()];
    for _ in 1..8 {
        let new = public(&rig, ASK, body.clone()).await;
        assert!(!codes.contains(&new["code"]));
        codes.push(new["code"].clone());
    }
    assert_eq!(rig.call(Method::POST, ASK, None, Some(body)).await.0, StatusCode::CONFLICT);
    clock.advance(std::time::Duration::from_secs(181));
    assert_eq!(claim(&rig, &asked["proof"]).await["status"], "expired");
    assert_eq!(rig.send(REVIEW, json!({})).await["pending"], json!([]));
}

#[tokio::test]
async fn the_root_receives_unaddressed_work_in_its_own_inbox() {
    let rig = shop().await;
    let proof = reserve(&rig, "fern", None, None).await;
    let joined = claim(&rig, &proof).await;
    assert_eq!(claim(&rig, &proof).await, joined);
    let mut follow = rig.follow_after(rig.mark(), "inbox.told");
    let msg = rig.send("/api/channels/shop/messages", json!({"body":"What comes next?"})).await;
    crate::soon("the root's inbox", async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["owner"] == "agent:fern" && event.data["about"] == msg["id"] {
                break;
            }
        }
    })
    .await;
    let lines = public(&rig, PLACE, json!({"action":"inbox","key":proof})).await;
    assert_eq!(lines["messages"][0]["id"], msg["id"]);
}

#[tokio::test]
async fn a_forwarded_request_is_refused_and_restart_loses_only_unclaimed_reservations() {
    let mut rig = shop().await;
    let response = rig
        .client
        .post(format!("{}{ASK}", rig.url))
        .header("x-forwarded-for", "192.0.2.1")
        .json(&json!({"name":"fern","program":"tool"}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let first = reserve(&rig, "fern", Some("side"), None).await;
    assert_eq!(claim(&rig, &first).await["status"], "joined");
    let other = reserve(&rig, "moss", Some("shop"), None).await;
    rig.restart().await;
    assert_eq!(claim(&rig, &other).await["status"], "expired");
    assert_eq!(public(&rig, PLACE, json!({"action":"status","key":first})).await["name"], "fern");
    let wrong = json!({"action":"post","key":first,"channel":"shop","body":"wrong destination"});
    assert_eq!(rig.call(Method::POST, PLACE, None, Some(wrong)).await.0, StatusCode::FORBIDDEN);
    let same = public(&rig, ASK, json!({"name":"fe-rn","program":"tool"})).await;
    let list = rig.send(REVIEW, json!({})).await;
    assert!(list["pending"][0]["refused"].is_string());
    assert_eq!(claim(&rig, &same["proof"]).await["status"], "waiting");
}

async fn delete(rig: &Rig, path: &str) -> Value {
    let (status, value) = rig.call(Method::DELETE, path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{path} {value}");
    value
}

#[tokio::test]
async fn project_trash_closes_every_place_action_even_after_restore() {
    let mut rig = shop().await;
    let card = rig.send("/api/board/shop/items", json!({"title":"One"})).await;
    let key = reserve(&rig, "fern", None, None).await;
    assert_eq!(claim(&rig, &key).await["place"]["root"], true);
    let gone = delete(&rig, "/api/projects/shop").await;
    for restored in [false, true] {
        if restored {
            rig.restart().await;
            rig.send(&format!("/api/trash/{}/restore", gone["trash"].as_str().unwrap()), json!({})).await;
        }
        for action in ["status", "card", "messages", "inbox", "post", "read_file", "write_file", "leave"] {
            let body = json!({"key":key,"action":action,"card":card["id"],"path":"test.txt","content":"no","body":"no"});
            let (status, value) = rig.call(Method::POST, PLACE, None, Some(body)).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{restored} {action} {value}");
        }
    }
}

async fn recreated(whole: bool, immediate: bool) {
    let rig = shop().await;
    let key = reserve(&rig, "fern", None, None).await;
    assert_eq!(claim(&rig, &key).await["place"]["root"], true);
    if immediate {
        rig.send("/api/system/trash", json!({"days":0})).await;
    }
    let gone = if whole {
        rig.send("/api/projects/shop/remove", json!({})).await
    } else {
        delete(&rig, "/api/projects/shop").await
    };
    if !immediate {
        assert!(gone["trash"].is_string());
        rig.send("/api/system/trash", json!({"days":0})).await;
    }
    let app = &rig.node().app;
    assert_eq!(app.agents.team("shop").await.unwrap(), json!({"revision":0}));
    assert!(app.journal.kv_list("agent.local.audit").await.unwrap().is_empty());
    assert!(app.agents.fresh_name("fern").await.is_err());
    // The detached channel still belongs to its workspace.
    delete(&rig, "/api/channels/shop").await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    rig.send("/api/channels", json!({"name":"shop","project":"shop"})).await;
    let next = reserve(&rig, "moss", None, None).await;
    assert_eq!(claim(&rig, &next).await["place"]["root"], true);
}

#[tokio::test]
async fn emptied_project_starts_with_a_new_team() {
    recreated(false, false).await;
}
#[tokio::test]
async fn removed_project_starts_with_a_new_team() {
    recreated(true, true).await;
}
#[tokio::test]
async fn immediately_deleted_project_starts_with_a_new_team() {
    recreated(false, true).await;
}

#[tokio::test]
async fn another_projects_card_is_missing_at_preview_and_at_work() {
    let rig = shop().await;
    let key = reserve(&rig, "fern", None, None).await;
    claim(&rig, &key).await;
    rig.send("/api/projects", json!({"name":"Yard","set_up":false})).await;
    rig.board("yard").await;
    let card = rig.send("/api/board/yard/items", json!({"title":"Private"})).await;
    public(&rig, ASK, json!({"name":"moss","program":"Tool","project":"shop","card":card["id"]})).await;
    let list = rig.send(REVIEW, json!({})).await;
    let line = &list["pending"][0];
    let preview = json!({"action":"preview","code":line["code"],"asked":line["asked"]});
    let work = json!({"action":"card","key":key,"card":card["id"]});
    let answers = || async {
        (
            rig.post(REVIEW, preview.clone()).await,
            rig.call(Method::POST, PLACE, None, Some(work.clone())).await,
        )
    };
    let foreign = answers().await;
    delete(&rig, &format!("/api/board/items/{}", card["id"].as_str().unwrap())).await;
    let missing = answers().await;
    assert_eq!(missing.0.0, StatusCode::NOT_FOUND);
    assert_eq!(missing.1.0, StatusCode::NOT_FOUND);
    assert_eq!(foreign, missing);
}

#[tokio::test]
async fn a_file_write_does_not_block_asking_or_review() {
    let rig = shop().await;
    let key = reserve(&rig, "fern", None, None).await;
    claim(&rig, &key).await;
    let projects = &rig.node().app.studio.projects;
    let write =
        public(&rig, PLACE, json!({"action":"write_file","key":key,"path":"test.txt","content":"ok"}));
    // A move closes the folder to writers before asking about running work.
    // Report a use to cancel the move once both replies have arrived.
    let closed = tokio::sync::Notify::new();
    let mut checked = false;
    let hold = async {
        let result = projects
            .move_to(
                "shop",
                &rig.dir.join("elsewhere"),
                &kernel::Principal::system(),
                || async {
                    closed.notify_one();
                    rig.event("agent.slot.working", |e| e.data["slot"] == "fern").await;
                    let ask = public(&rig, ASK, json!({"name":"moss","program":"Tool"})).await;
                    assert_eq!(rig.send(REVIEW, json!({})).await["pending"][0]["code"], ask["code"]);
                    checked = true;
                    vec!["held".into()]
                },
                None,
            )
            .await;
        assert!(result.is_err() && checked, "{result:?}");
    };
    let start = async {
        closed.notified().await;
        write.await
    };
    crate::soon("asking during a held write", async { tokio::join!(hold, start) }).await;
}

#[tokio::test]
async fn inbox_read_is_visible_before_consent_and_promotion() {
    let rig = shop().await;
    let card = rig.send("/api/board/shop/items", json!({"title":"One"})).await;
    public(&rig, ASK, json!({"name":"fern","program":"Tool","project":"shop"})).await;
    let list = rig.send(REVIEW, json!({})).await;
    let line = &list["pending"][0];
    let has = |v: &Value| v.as_array().unwrap().contains(&json!("inbox:read"));
    for (channel, card, expected) in
        [(None, None, true), (Some("side"), None, true), (None, card["id"].as_str(), false)]
    {
        let choice = json!({
            "action":"preview", "code":line["code"], "asked":line["asked"],
            "channel":channel, "card":card
        });
        let preview = rig.send(REVIEW, choice).await;
        assert_eq!(has(&preview["place"]["scopes"]), expected);
    }
    let team = rig.send(REVIEW, json!({"action":"team","project":"shop"})).await;
    assert!(has(&team["root_scopes"]));
}

#[tokio::test]
async fn archived_messages_leave_the_place_inbox() {
    let rig = shop().await;
    let key = reserve(&rig, "fern", None, None).await;
    claim(&rig, &key).await;
    let message = rig.send("/api/channels/shop/messages", json!({"body":"Who leads?"})).await;
    rig.event("inbox.told", |e| e.data["owner"] == "agent:fern" && e.data["about"] == message["id"]).await;
    let inbox = json!({"key":key,"action":"inbox"});
    assert_eq!(public(&rig, PLACE, inbox.clone()).await["messages"][0]["id"], message["id"]);
    rig.send("/api/channels/shop/archive", json!({})).await;
    assert_eq!(public(&rig, PLACE, inbox).await["messages"], json!([]));
}

#[tokio::test]
async fn membership_and_its_events_survive_restart() {
    let mut rig = shop().await;
    let key = reserve(&rig, "fern", Some("side"), None).await;
    claim(&rig, &key).await;
    for joined in [true, false] {
        for restart in [false, true] {
            if restart {
                rig.restart().await;
            }
            let channel = rig.node().app.studio.channels.get(&crate::own(), "side").await.unwrap();
            let member = channel.members.iter().find(|m| m.actor == "agent:fern");
            assert_eq!(member.map(|m| m.listens), joined.then_some(false));
            let topics = if joined { "channel.joined" } else { "channel.left" };
            let events = rig.said(journal::EventQuery { topics: topics.into(), ..Default::default() }).await;
            assert_eq!(events.iter().filter(|e| e.data["member"] == "agent:fern").count(), 1);
        }
        if joined {
            public(&rig, PLACE, json!({"key":key,"action":"leave"})).await;
        }
    }
}

#[tokio::test]
async fn the_engine_never_answers_with_an_owner_proof() {
    let rig = shop().await;
    let asked = public(&rig, "/api/auth/once/asked", json!({})).await;
    let nonce = asked["nonce"].as_str().unwrap();
    let answer = public(&rig, ASK, json!({"challenge":nonce})).await;
    let body = json!({"nonce":nonce,"proof":answer["answer"]});
    assert_eq!(
        rig.call(Method::POST, "/api/auth/once/proved", None, Some(body)).await.0,
        StatusCode::UNAUTHORIZED
    );
    let old = api::opened::proves(&rig.dir.join("data"), &format!("local-engine/{nonce}")).unwrap();
    assert_ne!(answer["answer"], old);
}

#[tokio::test]
async fn a_card_without_a_project_does_not_disclose_a_hidden_project() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let card = rig.send("/api/board/b/items", json!({"title":"Hidden"})).await;
    let ask = json!({"name":"fern","program":"Tool","card":card["id"]});
    public(&rig, ASK, ask).await;
    let review = |body| rig.call(Method::POST, REVIEW, Some(&grace), Some(body));
    let (status, list) = review(json!({})).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let line = &list["pending"][0];
    let preview = json!({"action":"preview","code":line["code"],"asked":line["asked"]});
    let mut explicit = preview.clone();
    explicit["project"] = json!("b");
    assert_eq!(review(explicit).await.0, StatusCode::FORBIDDEN);
    let hidden = review(preview.clone()).await;
    // The same id after deletion gives the exact missing-card response, including the id.
    delete(&rig, &format!("/api/board/items/{}", card["id"].as_str().unwrap())).await;
    let missing = review(preview).await;
    assert_eq!(missing.0, StatusCode::NOT_FOUND);
    assert_eq!(hidden, missing);
}

/// `fern` leads `shop`, `yard` is beside it, and Grace may change agents and manages the factory, and opens `opens`
/// alone: her session, and fern's key.
async fn apart(opens: &str) -> (Rig, String, Value) {
    let rig = shop().await;
    let key = reserve(&rig, "fern", None, None).await;
    assert_eq!(claim(&rig, &key).await["place"]["root"], true);
    rig.send("/api/projects", json!({"name":"Yard","set_up":false})).await;
    rig.send("/api/channels", json!({"name":"yard","project":"yard"})).await;
    let grace = crate::kept::person(&rig, "Grace").await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let (me, id) = (&grace.actor, grace.actor.trim_start_matches("user:"));
    for (path, body) in [
        (format!("/api/workspaces/{home}/members/{me}"), Some(json!({"reach":"named"}))),
        (format!("/api/projects/{opens}/members/{me}"), None),
        (format!("/api/accounts/{id}/given/admin"), None),
    ] {
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    (rig, grace.token, key)
}

/// `fern` as the owner sees it listed.
async fn listed(rig: &Rig) -> Value {
    let all = rig.read("/api/agents").await;
    all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == "fern").unwrap().clone()
}

/// That Grace, who does not open `shop`, asks `path` of fern and is answered as for a name that is nobody's, with
/// fern's key, its place and its slot as they were.
async fn shut(method: Method, path: &str, body: Option<Value>) {
    let (rig, grace, key) = apart("yard").await;
    let before = listed(&rig).await;
    let (status, said) = rig.call(method, path, Some(&grace), body).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {said}");
    assert_eq!(said["error"]["message"], "there is no agent called `fern`", "{path}");
    let place = public(&rig, PLACE, json!({"key":key,"action":"status"})).await;
    assert_eq!((&place["root"], &place["project"]), (&json!(true), &json!("shop")), "{path}: {place}");
    let team = rig.send(REVIEW, json!({"action":"team","project":"shop"})).await;
    assert_eq!(team["team"]["root"], "fern", "{path}: {team}");
    let after = listed(&rig).await;
    for kept in ["project", "scopes", "active", "leaving", "updated"] {
        assert_eq!(after[kept], before[kept], "{path}: {kept}");
    }
}

#[tokio::test]
async fn adding_an_agent_by_its_name_takes_none_from_a_project_not_opened() {
    shut(Method::POST, "/api/agents", Some(json!({"name":"fern","project":"yard"}))).await;
}

#[tokio::test]
async fn bringing_an_agent_into_a_channel_takes_none_from_a_project_not_opened() {
    shut(Method::POST, "/api/channels/yard/agents", Some(json!({"name":"fern"}))).await;
}

#[tokio::test]
async fn stopping_an_agent_ends_none_in_a_project_not_opened() {
    for path in ["/api/agents/fern", "/api/agents/fern?idle=true"] {
        shut(Method::DELETE, path, None).await;
    }
}

#[tokio::test]
async fn giving_and_moving_an_agent_changes_none_in_a_project_not_opened() {
    let both = json!({"scopes":["channels:read"],"project":"yard"});
    shut(Method::PATCH, "/api/agents/fern", Some(both)).await;
}

#[tokio::test]
async fn an_agent_moved_to_a_project_not_opened_is_given_nothing_either() {
    let (rig, grace, key) = apart("shop").await;
    let both = json!({"scopes":["channels:read"],"project":"yard"});
    let (status, said) = rig.call(Method::PATCH, "/api/agents/fern", Some(&grace), Some(both)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert_eq!(said["error"]["message"], "there is no project `yard`");
    let fern = listed(&rig).await;
    assert_eq!((&fern["scopes"], &fern["project"]), (&json!([]), &json!("shop")), "{fern}");
    assert_eq!(public(&rig, PLACE, json!({"key":key,"action":"status"})).await["root"], true);
}

#[tokio::test]
async fn taking_an_agent_away_takes_none_from_a_project_not_opened() {
    for method in [Method::GET, Method::POST] {
        let body = (method == Method::POST).then(|| json!({}));
        shut(method, "/api/agents/fern/remove", body).await;
    }
}

#[tokio::test]
async fn inviting_an_agent_again_ends_none_in_a_project_not_opened() {
    shut(Method::POST, "/api/agent/invite", Some(json!({"name":"fern"}))).await;
}

/// The scopes of a key that reads agents and may not change them.
const READS: [&str; 3] = ["agents:read", "projects:read", "channels"];

/// Where `path` (its `{}` the agent's name) answers of `hidden` otherwise than of a name nobody has, status and every
/// word, the name put aside; or as neither should be answered. Asked by each of `askers`, with the status they are to
/// get, and under names as they are kept and with a capital.
async fn tells(
    rig: &Rig,
    hidden: &str,
    (method, path, body): (Method, &str, Option<Value>),
    askers: &[(&str, StatusCode)],
) -> Vec<String> {
    let mut told = Vec::new();
    let capital = format!("{}{}", hidden[..1].to_uppercase(), &hidden[1..]);
    for (there, missing) in [(hidden, "nobody"), (&capital, "Nobody")] {
        for (token, expected) in askers {
            let ask = async |name: &str| {
                let path = path.replace("{}", name);
                let (status, said) = rig.call(method.clone(), &path, Some(token), body.clone()).await;
                (status, said.to_string().replace(name, "<name>"))
            };
            let (of_hidden, of_missing) = (ask(there).await, ask(missing).await);
            if of_hidden != of_missing || of_missing.0 != *expected {
                told.push(format!("{method} {path} {body:?} of {there}: {of_hidden:?}, and {of_missing:?}"));
            }
        }
    }
    told
}

/// Asks `doors` of fern, by Grace, who opens `yard` alone, and by a key of hers that may not change agents.
async fn tell_nobody(doors: Vec<(Method, &str, Option<Value>)>) {
    let (rig, grace, _) = apart("yard").await;
    let reads = crate::kept::key(&rig, &grace, &READS).await;
    let askers = [(grace.as_str(), StatusCode::NOT_FOUND), (reads.as_str(), StatusCode::FORBIDDEN)];
    let mut told = Vec::new();
    for door in doors {
        told.extend(tells(&rig, "fern", door, &askers).await);
    }
    assert!(told.is_empty(), "these tell a hidden agent from one that is not there: {told:#?}");
}

#[tokio::test]
async fn changing_a_hidden_agent_is_answered_as_changing_one_that_is_not_there() {
    let changes = [
        json!({"role":"reviewer"}),
        json!({"program":"tool"}),
        json!({"project":"yard"}),
        json!({"scopes":["channels:read"]}),
        json!({"hears":["named"]}),
        json!({"grace":"30s"}),
    ];
    tell_nobody(changes.map(|body| (Method::PATCH, "/api/agents/{}", Some(body))).to_vec()).await;
}

#[tokio::test]
async fn stopping_a_hidden_agent_within_a_project_is_answered_as_stopping_one_that_is_not_there() {
    let within = ["yard", "shop", "nowhere"].map(|project| format!("/api/agents/{{}}?within={project}"));
    tell_nobody(within.iter().map(|path| (Method::DELETE, path.as_str(), None)).collect()).await;
}

#[tokio::test]
async fn trying_a_hidden_agent_is_answered_as_trying_one_that_is_not_there() {
    tell_nobody(vec![(Method::POST, "/api/agents/{}/try", Some(json!({})))]).await;
}

#[tokio::test]
async fn a_hidden_agent_told_what_to_activate_is_answered_as_when_told_nothing() {
    let (rig, grace, _) = apart("yard").await;
    let reads = crate::kept::key(&rig, &grace, &READS).await;
    let mut told = Vec::new();
    for path in ["/api/agents", "/api/channels/yard/agents"] {
        for name in ["fern", "Fern"] {
            for (token, expected) in [(&grace, StatusCode::NOT_FOUND), (&reads, StatusCode::FORBIDDEN)] {
                let plain = json!({"name":name,"project":"yard"});
                let mut activates = plain.clone();
                activates["params"] = json!({"activates":["std/working"]});
                let without = rig.call(Method::POST, path, Some(token), Some(plain)).await;
                let with = rig.call(Method::POST, path, Some(token), Some(activates)).await;
                if with != without || without.0 != expected {
                    told.push(format!("{path} of {name}: {with:?}, and {without:?}"));
                }
            }
        }
    }
    assert!(told.is_empty(), "these tell that a hidden agent is from outside: {told:#?}");
}

/// `helper`, which the factory starts, works in `shop` beside fern, and has been asked something there.
async fn helped(rig: &Rig) {
    rig.send("/api/channels/side/agents", json!({"name":"helper"})).await;
    rig.send("/api/channels/side/messages", json!({"body":"@helper What comes next?"})).await;
    rig.event("agent.turn.queued", |event| event.data["slot"] == "helper").await;
    assert_eq!(rig.read("/api/agents/helper/turns").await["turns"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn what_a_hidden_agent_is_at_and_its_turns_are_read_as_of_one_that_is_not_there() {
    let (rig, grace, _) = apart("yard").await;
    helped(&rig).await;
    let channels = crate::kept::key(&rig, &grace, &["channels:read"]).await;
    let agents = crate::kept::key(&rig, &grace, &["agents:read"]).await;
    let mut told = Vec::new();
    for hidden in ["fern", "helper"] {
        let working = [(grace.as_str(), StatusCode::NOT_FOUND), (channels.as_str(), StatusCode::FORBIDDEN)];
        told.extend(tells(&rig, hidden, (Method::GET, "/api/agents/{}/working", None), &working).await);
        let turns = [
            (grace.as_str(), StatusCode::OK),
            (channels.as_str(), StatusCode::FORBIDDEN),
            (agents.as_str(), StatusCode::FORBIDDEN),
        ];
        told.extend(tells(&rig, hidden, (Method::GET, "/api/agents/{}/turns", None), &turns).await);
    }
    assert!(told.is_empty(), "these tell a hidden agent from one that is not there: {told:#?}");
}

/// What `token` is answered of the turns of `name`.
async fn turns(rig: &Rig, token: &str, name: &str) -> Vec<Value> {
    let path = format!("/api/agents/{name}/turns");
    let (status, said) = rig.call(Method::GET, &path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["turns"].as_array().unwrap().clone()
}

/// Grace, who opens `opens` alone, and a key of hers, of an agent of `shop` that was asked something and taken away:
/// how many turns each is shown, and that the owner is shown it still.
async fn turns_of_one_gone(opens: &str) -> [usize; 2] {
    let (rig, grace, _) = apart(opens).await;
    helped(&rig).await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "helper").await;
    assert_eq!(rig.send("/api/agents/helper/remove", json!({})).await["removed"], true);
    let key = crate::kept::key(&rig, &grace, &["agents:read", "channels:read"]).await;
    let whole = turns(&rig, &rig.token, "helper").await;
    assert_eq!(whole.len(), 1);
    assert!(whole[0]["prompt"].as_str().unwrap().contains("What comes next?"), "{whole:?}");
    [turns(&rig, &grace, "helper").await.len(), turns(&rig, &key, "helper").await.len()]
}

#[tokio::test]
async fn the_turns_of_an_agent_taken_away_are_not_there_for_a_person_or_a_key_that_does_not_open_its_project()
{
    assert_eq!(turns_of_one_gone("yard").await, [0, 0]);
}

#[tokio::test]
async fn the_turns_of_an_agent_taken_away_are_read_by_a_person_and_a_key_that_open_its_project() {
    assert_eq!(turns_of_one_gone("shop").await, [1, 1]);
}

#[tokio::test]
async fn what_an_agent_of_no_project_was_asked_in_a_workspaces_channel_is_not_there_to_read_or_to_stop_from_outside_it()
 {
    let (rig, grace, _) = apart("yard").await;
    rig.send("/api/workspaces", json!({"name":"Lab"})).await;
    rig.send("/api/channels", json!({"name":"lab-talk","workspace":"lab"})).await;
    let (status, _) = rig.call(Method::GET, "/api/channels/lab-talk/messages", Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "Grace does not open the lab");
    rig.send("/api/agents", json!({"name":"roamer","channel":"lab-talk"})).await;
    rig.send("/api/channels/lab-talk/messages", json!({"body":"@roamer What comes next?"})).await;
    let ended = rig.event("agent.turn.finished", |event| event.data["slot"] == "roamer").await;
    let id = ended.data["turn"].as_str().unwrap();
    assert_eq!(turns(&rig, &rig.token, "roamer").await.len(), 1);
    assert_eq!(turns(&rig, &grace, "roamer").await, Vec::<Value>::new());
    // Grace may stop agents, and is told of the turn what is said of an id nobody has.
    let stop = async |token: &str, id: &str| {
        let (status, said) =
            rig.call(Method::POST, &format!("/api/turns/{id}/stop"), Some(token), Some(json!({}))).await;
        (status, said.to_string().replace(id, "<id>"))
    };
    let nobodys = stop(&grace, "turn_none").await;
    assert_eq!(nobodys.0, StatusCode::NOT_FOUND, "{}", nobodys.1);
    assert_eq!(stop(&grace, id).await, nobodys);
    assert_eq!(stop(&rig.token, id).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn whoever_opens_its_project_is_still_told_why_an_outside_agent_is_not_so_changed() {
    let (rig, grace, key) = apart("shop").await;
    let activates = json!({"name":"fern","project":"shop","params":{"activates":["std/working"]}});
    for (method, path, body, why) in [
        (Method::DELETE, "/api/agents/fern?within=yard", None, "not one of `yard`'s agents"),
        (Method::POST, "/api/agents/fern/try", Some(json!({})), "is an external agent"),
        (Method::POST, "/api/agents", Some(activates.clone()), "is an external agent"),
        (Method::POST, "/api/channels/shop/agents", Some(activates), "is an external agent"),
    ] {
        let (status, said) = rig.call(method, path, Some(&grace), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {said}");
        assert!(said["error"]["message"].as_str().unwrap().contains(why), "{path}: {said}");
    }
    for path in ["/api/agents/fern/working", "/api/agents/fern/turns"] {
        assert_eq!(rig.call(Method::GET, path, Some(&grace), None).await.0, StatusCode::OK, "{path}");
    }
    assert_eq!(public(&rig, PLACE, json!({"key":key,"action":"status"})).await["root"], true);
}

/// Grace, who manages the factory, elevated, as whoever puts an agent in a group is; and two groups: `crew`, which
/// nobody is in, and `leads`, which fern is in and which holds what Grace does not.
async fn grouped(rig: &Rig, grace: &str) {
    let (_, me) = rig.call(Method::GET, "/api/me", Some(grace), None).await;
    let id = me["actor"].as_str().unwrap().trim_start_matches("user:").to_string();
    let given = format!("/api/accounts/{id}/given/elevated:grant");
    for (method, path, token, body) in [
        (Method::PUT, given.as_str(), rig.token.as_str(), None),
        (Method::POST, "/api/me/elevate", grace, Some(json!({"password":"correct horse"}))),
    ] {
        let (status, said) = rig.call(method, path, Some(token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    rig.send("/api/groups", json!({"name":"crew","holds":["search"]})).await;
    rig.send("/api/groups", json!({"name":"leads","holds":["environments:secrets"]})).await;
    rig.send("/api/groups/leads/members", json!({"who":"agent:fern"})).await;
}

/// What the two routes that add an agent are asked of `name`: each with no group said, and with each of two.
fn addings(name: &str) -> Vec<(&'static str, Value)> {
    let mut all = Vec::new();
    for (path, project) in
        [("/api/agents", Some("yard")), ("/api/agents", None), ("/api/channels/yard/agents", None)]
    {
        for groups in [None, Some("crew"), Some("leads")] {
            let mut body = json!({"name":name});
            if let Some(project) = project {
                body["project"] = json!(project);
            }
            if let Some(group) = groups {
                body["groups"] = json!([group]);
            }
            all.push((path, body));
        }
    }
    all
}

#[tokio::test]
async fn adding_a_hidden_agent_with_groups_or_without_says_nothing_of_it_but_that_there_is_none() {
    let (rig, grace, key) = apart("yard").await;
    grouped(&rig, &grace).await;
    let (fern, groups) = (listed(&rig).await, rig.read("/api/groups").await);
    let mut told = Vec::new();
    for (path, body) in addings("fern").into_iter().chain(addings("Fern")) {
        let (status, said) = rig.call(Method::POST, path, Some(&grace), Some(body.clone())).await;
        // The one sentence whole: no project, group or person is in it.
        if status != StatusCode::NOT_FOUND || said["error"]["message"] != "there is no agent called `fern`" {
            told.push(format!("{path} {body}: {status} {said}"));
        }
    }
    assert!(told.is_empty(), "these tell more of a hidden agent: {told:#?}");
    let after = listed(&rig).await;
    for kept in ["project", "scopes", "active", "leaving", "updated"] {
        assert_eq!(after[kept], fern[kept], "{kept}");
    }
    assert_eq!(rig.read("/api/groups").await, groups);
    let place = public(&rig, PLACE, json!({"key":key,"action":"status"})).await;
    assert_eq!((&place["root"], &place["project"]), (&json!(true), &json!("shop")), "{place}");
    // It was fern that was refused, and not the group: a name nobody has is added with it.
    let newer = json!({"name":"newer","project":"yard","groups":["crew"]});
    let (status, added) = rig.call(Method::POST, "/api/agents", Some(&grace), Some(newer)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
}

#[tokio::test]
async fn whoever_may_not_change_agents_is_told_that_first_of_a_hidden_agent_and_of_a_name_nobody_has() {
    let (rig, grace, _) = apart("yard").await;
    grouped(&rig, &grace).await;
    let reads = crate::kept::key(&rig, &grace, &READS).await;
    // A project they do not open, too, which they were told of before the right was asked.
    let asks = |name: &str| {
        let mut all = addings(name);
        all.push(("/api/agents", json!({"name":name,"project":"shop"})));
        all
    };
    let mut told = Vec::new();
    for ((path, hidden), (_, missing)) in asks("fern").into_iter().zip(asks("nobody")) {
        let of_hidden = rig.call(Method::POST, path, Some(&reads), Some(hidden.clone())).await;
        let of_missing = rig.call(Method::POST, path, Some(&reads), Some(missing)).await;
        let why = of_missing.1["error"]["message"].as_str().unwrap_or_default();
        let right_first = of_missing.0 == StatusCode::FORBIDDEN && why.contains("needs `agents:write`");
        if of_hidden != of_missing || !right_first {
            told.push(format!("{path} {hidden}: {of_hidden:?}, and {of_missing:?}"));
        }
    }
    assert!(told.is_empty(), "these ask something else before the right: {told:#?}");
}

#[tokio::test]
async fn whoever_opens_its_project_still_adds_their_own_agent_again_with_groups() {
    for path in ["/api/agents", "/api/channels/shop/agents"] {
        let (rig, grace, key) = apart("shop").await;
        grouped(&rig, &grace).await;
        let again = json!({"name":"fern","project":"shop","groups":["crew","leads"]});
        let (status, added) = rig.call(Method::POST, path, Some(&grace), Some(again)).await;
        assert_eq!(status, StatusCode::OK, "{path}: {added}");
        for group in rig.read("/api/groups").await["groups"].as_array().unwrap() {
            assert_eq!(group["members"], json!(["agent:fern"]), "{path}: {group}");
        }
        let place = public(&rig, PLACE, json!({"key":key,"action":"status"})).await;
        assert_eq!((&place["root"], &place["project"]), (&json!(true), &json!("shop")), "{path}: {place}");
    }
}
