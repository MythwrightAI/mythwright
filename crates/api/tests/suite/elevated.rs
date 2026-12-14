//! Elevated access (`people::elevated`): what the factory's owner, and
//! anybody given a part of it, holds only for a few minutes after they
//! confirm it's them. At rest every dangerous act is refused with a
//! sentence that says how to confirm; a password, the data folder's proof
//! or a code a terminal answers elevates a session until its minutes run
//! out on the factory's clock, it is ended, the session signs out or the
//! daemon stops; one request alone is elevated by the proof in a header;
//! a key, an agent, a group with an agent, the bot and an instance never
//! hold it; and the record of who was elevated and what they did is kept
//! and read back, and nothing removes it.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person};

/// A node on a clock the test moves.
async fn clocked() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-elevated", |config, _| config.clock = Some(Arc::new(moved))).await;
    (Rig::owned(rig).await, clock)
}

fn scopes(me: &Value, field: &str) -> Vec<String> {
    me["principal"][field]
        .as_array()
        .map_or(Vec::new(), |all| all.iter().filter_map(Value::as_str).map(str::to_string).collect())
}

async fn me(rig: &Rig, token: &str) -> Value {
    let (status, me) = rig.call(Method::GET, "/api/me", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{me}");
    me
}

/// A nonce and what the rig's data folder proves of it, as a body says them.
async fn proof(rig: &Rig) -> (String, String) {
    let said = rig.elevation_proof().await;
    let (nonce, proof) = said.split_once('.').unwrap();
    (nonce.to_string(), proof.to_string())
}

async fn elevate_with_password(rig: &Rig, token: &str) -> Value {
    let body = json!({ "password": "correct horse", "why": "a test" });
    let (status, made) = rig.call(Method::POST, "/api/me/elevate", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    made
}

#[tokio::test]
async fn the_owner_at_rest_holds_back_what_is_held_only_while_elevated_and_is_told_how_to_confirm() {
    let rig = Rig::new().await;
    let me = me(&rig, &rig.token).await;
    assert!(!scopes(&me, "scopes").iter().any(|scope| scope.starts_with("elevated")), "{me}");
    assert_eq!(scopes(&me, "held_back"), vec!["elevated".to_string()], "{me}");
    assert_eq!(me["elevation"], Value::Null);
    // Everything else the owner holds is there as it always was.
    for held in ["admin", "private", "http:send", "environments:secrets"] {
        assert!(scopes(&me, "scopes").contains(&held.to_string()), "{held}: {me}");
    }

    let (status, refused) =
        rig.unelevated(Method::PUT, "/api/system/elevation", Some(json!({ "minutes": 5 }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(refused["error"]["kind"], "elevate", "{refused}");
    let said = refused["error"]["message"].as_str().unwrap();
    assert!(said.contains("`elevated:grant`") && said.contains("Confirm it's you"), "{said}");
}

#[tokio::test]
async fn each_dangerous_act_is_refused_at_rest_and_done_once_elevated() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    let grace_id = grace.actor.trim_start_matches("user:").to_string();
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    let acts: Vec<(Method, String, Option<Value>)> = vec![
        (Method::PUT, format!("/api/accounts/{grace_id}/given/environments:secrets"), None),
        (Method::POST, "/api/groups".into(), Some(json!({ "name": "deploys", "holds": ["channels"] }))),
        (Method::POST, "/api/projects/shop/trust".into(), Some(json!({ "trusted": true }))),
        (Method::POST, "/api/system/trash".into(), Some(json!({ "days": 3 }))),
        (Method::POST, "/api/agents".into(), Some(json!({ "name": "loose", "wall": false }))),
        (Method::PUT, "/api/system/elevation".into(), Some(json!({ "minutes": 15 }))),
    ];
    for (method, path, body) in &acts {
        let (status, refused) = rig.unelevated(method.clone(), path, body.clone()).await;
        assert_eq!(
            (status, refused["error"]["kind"].as_str()),
            (StatusCode::FORBIDDEN, Some("elevate")),
            "{path}: {refused}"
        );
    }
    // Elevated for each request alone, as `mw` and the rig do it, each is done.
    for (method, path, body) in acts {
        let (status, done) = rig.call(method, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {done}");
    }
    // Deleting for good from the Trash, after something is there.
    rig.send("/api/system/trash", json!({ "days": 30 })).await;
    let (status, gone) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let listed = rig.read("/api/trash").await;
    let id = listed["trash"][0]["id"].as_str().unwrap_or_else(|| panic!("{listed}")).to_string();
    let (status, refused) = rig.unelevated(Method::DELETE, &format!("/api/trash/{id}"), None).await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("elevate")),
        "{refused}"
    );
    let (status, done) = rig.call(Method::DELETE, &format!("/api/trash/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    // Keeping what is deleted for longer, or taking the trust back, hands nothing on and takes nothing.
    let (status, longer) =
        rig.unelevated(Method::POST, "/api/system/trash", Some(json!({ "days": 60 }))).await;
    assert_eq!(status, StatusCode::OK, "{longer}");
}

#[tokio::test]
async fn a_password_elevates_the_session_for_the_factorys_minutes_and_the_clock_ends_it() {
    let (rig, clock) = clocked().await;
    let before = rig.node().app.journal.now_ms();
    let made = elevate_with_password(&rig, &rig.token).await;
    assert_eq!(made["elevation"]["proved"], "password");
    assert_eq!(made["elevation"]["until"].as_i64().unwrap(), before + 10 * 60 * 1000, "{made}");
    let now = me(&rig, &rig.token).await;
    assert!(scopes(&now, "scopes").contains(&"elevated".to_string()), "{now}");
    assert_eq!(now["elevation"]["id"], made["elevation"]["id"]);
    let (status, done) =
        rig.unelevated(Method::PUT, "/api/system/elevation", Some(json!({ "minutes": 3 }))).await;
    assert_eq!(status, StatusCode::OK, "{done}");

    // The minutes said hold from the next one; this one runs out at its own.
    let mark = rig.mark();
    clock.advance(Duration::from_secs(10 * 60));
    let ended = rig.event("identity.elevation.ended", |event| event.seq > mark).await;
    assert_eq!(ended.data["how"], "expired");
    assert_eq!(me(&rig, &rig.token).await["elevation"], Value::Null);
    let (status, refused) =
        rig.unelevated(Method::PUT, "/api/system/elevation", Some(json!({ "minutes": 4 }))).await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("elevate")),
        "{refused}"
    );
    let again = elevate_with_password(&rig, &rig.token).await;
    let until = again["elevation"]["until"].as_i64().unwrap() - rig.node().app.journal.now_ms();
    assert_eq!(until, 3 * 60 * 1000, "{again}");
}

#[tokio::test]
async fn a_wrong_password_elevates_nothing_and_its_tries_are_counted() {
    let rig = Rig::new().await;
    for _ in 0..5 {
        let body = json!({ "password": "wrong horse" });
        let (status, wrong) = rig.call(Method::POST, "/api/me/elevate", Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}");
    }
    let body = json!({ "password": "correct horse" });
    let (status, refused) = rig.call(Method::POST, "/api/me/elevate", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("too many"), "{refused}");
    assert_eq!(me(&rig, &rig.token).await["elevation"], Value::Null);
}

#[tokio::test]
async fn the_data_folder_elevates_the_owners_session_and_with_the_header_one_request_alone() {
    let rig = Rig::new().await;
    let (nonce, proved) = proof(&rig).await;
    let body = json!({ "nonce": nonce, "proof": proved });
    let (status, made) =
        rig.call(Method::POST, "/api/me/elevate", Some(&rig.token), Some(body.clone())).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["elevation"]["proved"], "data folder");
    // A nonce is good once.
    let (status, again) = rig.call(Method::POST, "/api/me/elevate", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{again}");
    let (status, ended) = rig.call(Method::DELETE, "/api/me/elevate", Some(&rig.token), None).await;
    assert_eq!((status, ended["ended"].as_bool()), (StatusCode::OK, Some(true)), "{ended}");
    assert_eq!(me(&rig, &rig.token).await["elevation"], Value::Null);

    // One request: done, and nothing left elevated after it.
    let (status, done) =
        rig.call(Method::PUT, "/api/system/elevation", Some(&rig.token), Some(json!({ "minutes": 5 }))).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(me(&rig, &rig.token).await["elevation"], Value::Null);
    // A proof that proves nothing is refused before anything is done.
    let client = crate::client();
    let (nonce, _) = proof(&rig).await;
    let answer = client
        .put(format!("{}/api/system/elevation", rig.url))
        .bearer_auth(&rig.token)
        .header("x-elevate", format!("{nonce}.nothing"))
        .json(&json!({ "minutes": 7 }))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(rig.read("/api/system/elevation").await["minutes"], 5);
}

#[tokio::test]
async fn a_page_is_elevated_by_a_code_a_terminal_answers_with_the_data_folders_proof() {
    let rig = Rig::new().await;
    let (status, asked) =
        rig.call(Method::POST, "/api/me/elevate/asked", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    let code = asked["code"].as_str().unwrap().to_string();
    assert_eq!(code.len(), 9, "{code}");
    // Answered by a terminal that holds no session at all.
    let (nonce, proved) = proof(&rig).await;
    let body = json!({ "code": code.to_lowercase(), "nonce": nonce, "proof": proved });
    let (status, made) = rig.call(Method::POST, "/api/me/elevate", None, Some(body.clone())).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["elevation"]["proved"], "data folder, for a page");
    assert_eq!(me(&rig, &rig.token).await["elevation"]["id"], made["elevation"]["id"]);
    // A code is good once.
    let (nonce, proved) = proof(&rig).await;
    let body = json!({ "code": code, "nonce": nonce, "proof": proved });
    let (status, again) = rig.call(Method::POST, "/api/me/elevate", None, Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{again}");
}

#[tokio::test]
async fn the_data_folder_confirms_the_owner_and_nobody_else() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    let (nonce, proved) = proof(&rig).await;
    let body = json!({ "nonce": nonce, "proof": proved });
    let (status, refused) = rig.call(Method::POST, "/api/me/elevate", Some(&grace.token), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // A member holds nothing of it unless given it, and is told so plainly, not to confirm.
    let (status, refused) = rig
        .call(Method::PUT, "/api/system/elevation", Some(&grace.token), Some(json!({ "minutes": 5 })))
        .await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("denied")),
        "{refused}"
    );
    // Given a part of it, she holds it only once she confirms with her password.
    let id = grace.actor.trim_start_matches("user:");
    rig.call(Method::PUT, &format!("/api/accounts/{id}/given/elevated:erase"), Some(&rig.token), None).await;
    assert_eq!(scopes(&me(&rig, &grace.token).await, "held_back"), vec!["elevated:erase".to_string()]);
    elevate_with_password(&rig, &grace.token).await;
    assert!(scopes(&me(&rig, &grace.token).await, "scopes").contains(&"elevated:erase".to_string()));
}

#[tokio::test]
async fn a_key_an_agent_a_group_with_an_agent_and_the_bot_never_hold_it() {
    let rig = Rig::new().await;
    elevate_with_password(&rig, &rig.token).await;
    let asked = json!({ "name": "wide", "scopes": ["elevated:erase"] });
    let (status, refused) = rig.call(Method::POST, "/api/credentials", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("a key never holds"), "{refused}");
    // Made with nothing said by somebody elevated, it holds what they hold at rest.
    let made = rig.send("/api/credentials", json!({ "name": "usual" })).await;
    let held: Vec<&str> = made["scopes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(held.contains(&"admin") && !held.iter().any(|scope| scope.starts_with("elevated")), "{made}");
    let usual = made["token"].as_str().unwrap();
    let (status, refused) =
        rig.call(Method::PUT, "/api/system/elevation", Some(usual), Some(json!({ "minutes": 5 }))).await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("denied")),
        "{refused}"
    );
    assert!(
        refused["error"]["message"].as_str().unwrap().contains("a key or an agent never holds it"),
        "{refused}"
    );

    let (status, refused) = rig
        .call(
            Method::POST,
            "/api/agents",
            Some(&rig.token),
            Some(json!({ "name": "wide", "scopes": ["elevated:read"] })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    rig.send("/api/agents", json!({ "name": "helper" })).await;
    let made = rig.send("/api/groups", json!({ "name": "readers", "holds": ["elevated:read"] })).await;
    let group = made["group"]["id"].as_str().unwrap().to_string();
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/groups/{group}/members"),
            Some(&rig.token),
            Some(json!({ "who": "helper" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) = rig
        .call(
            Method::PUT,
            "/api/system/speaker/holds",
            Some(&rig.token),
            Some(json!({ "holds": ["elevated:read"] })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let _ = key(&rig, &rig.token, &["board:read"]).await;
}

#[tokio::test]
async fn signing_out_ends_the_elevation_and_a_start_begins_with_nobody_elevated() {
    let mut rig = Rig::new().await;
    let other = crate::kept::signed_in(&rig, "Ada").await;
    elevate_with_password(&rig, &other).await;
    let mark = rig.mark();
    let (status, out) = rig.call(Method::POST, "/api/auth/logout", Some(&other), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let ended = rig.event("identity.elevation.ended", |event| event.seq > mark).await;
    assert_eq!(ended.data["how"], "signed out");

    elevate_with_password(&rig, &rig.token).await;
    rig.restart().await;
    assert_eq!(me(&rig, &rig.token).await["elevation"], Value::Null);
    let record = rig.read("/api/elevations").await;
    let hows: Vec<&str> =
        record["elevations"].as_array().unwrap().iter().filter_map(|one| one["how"].as_str()).collect();
    assert!(hows.contains(&"stopped") && hows.contains(&"signed out"), "{record}");
}

#[tokio::test]
async fn what_is_done_elevated_is_written_down_and_read_back_and_each_reads_their_own() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    elevate_with_password(&rig, &rig.token).await;
    rig.send("/api/groups", json!({ "name": "deploys", "holds": ["channels"] })).await;
    rig.read("/api/me").await;
    rig.read("/api/me").await;
    let record = rig.read("/api/elevations").await;
    let first = &record["elevations"][0];
    assert_eq!(
        (first["name"].as_str(), first["proved"].as_str(), first["why"].as_str()),
        (Some("Ada"), Some("password"), Some("a test"))
    );
    let did: Vec<String> = first["did"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            format!("{} {} {}", one["method"].as_str().unwrap(), one["path"].as_str().unwrap(), one["status"])
        })
        .collect();
    assert!(did.contains(&"POST /api/groups 200".to_string()), "{did:?}");
    // The change is said too, naming who made it, in the write that kept it.
    let said = rig.event("identity.elevation.did", |event| event.data["route"] == "/api/groups").await;
    assert_eq!((said.data["method"].as_str(), said.data["status"].as_u64()), (Some("POST"), Some(200)));
    assert_eq!(
        said.source.actor.as_deref(),
        Some(format!("user:{}", first["account"].as_str().unwrap()).as_str())
    );
    // A read is written down the first time its address is read.
    assert_eq!(did.iter().filter(|one| one.starts_with("GET /api/me ")).count(), 1, "{did:?}");

    // Grace reads her own, which is none, and not everybody's.
    let (status, hers) = rig.call(Method::GET, "/api/elevations", Some(&grace.token), None).await;
    assert_eq!((status, hers["elevations"].as_array().map(Vec::len)), (StatusCode::OK, Some(0)), "{hers}");
    let (status, refused) = rig.call(Method::GET, "/api/elevations?all=true", Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

/// Nothing changes or removes a row of the record but filling in once how
/// an elevation ended (`people::elevated`): every statement that names its
/// tables is there, and none deletes.
#[tokio::test]
async fn nothing_but_the_elevation_itself_writes_the_record_and_nothing_removes_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for dir in std::fs::read_dir(&root).unwrap().flatten() {
        let src = dir.path().join("src");
        let mut stack = vec![src];
        while let Some(at) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&at) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for line in text.lines() {
                        let names = line.contains("elevated_did") || line.contains("elevations");
                        let writes =
                            ["DELETE", "UPDATE", "INSERT", "DROP"].iter().any(|word| line.contains(word));
                        if names && writes {
                            found.push((
                                path.file_name().unwrap().to_string_lossy().into_owned(),
                                line.trim().to_string(),
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(!found.is_empty());
    for (file, line) in &found {
        assert_eq!(file, "elevated.rs", "{line}");
        assert!(!line.contains("DELETE") && !line.contains("DROP"), "{line}");
        if line.contains("UPDATE") {
            assert!(line.contains("SET ended") && line.contains("ended IS NULL"), "{line}");
        }
    }
}

#[tokio::test]
async fn a_kept_channel_one_is_not_in_is_read_only_while_elevated() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    let made = json!({ "name": "hers", "kept": true });
    let (status, channel) = rig.call(Method::POST, "/api/channels", Some(&grace.token), Some(made)).await;
    assert_eq!(status, StatusCode::OK, "{channel}");
    let id = channel["channel"]["id"]
        .as_str()
        .or(channel["id"].as_str())
        .unwrap_or_else(|| panic!("{channel}"))
        .to_string();
    let listed = |all: &Value| all.to_string().contains(&id);
    assert!(!listed(&rig.read("/api/channels").await));
    // Asked for by itself, it is said to take elevation, to whoever would read it then and nobody else.
    let (status, refused) = rig.unelevated(Method::GET, &format!("/api/channels/{id}"), None).await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("elevate")),
        "{refused}"
    );
    let otto = person(&rig, "Otto").await;
    let (status, _) = rig.call(Method::GET, &format!("/api/channels/{id}"), Some(&otto.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    elevate_with_password(&rig, &rig.token).await;
    assert!(listed(&rig.read("/api/channels").await));
    let (status, read) = rig.call(Method::GET, &format!("/api/channels/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
}

/// What is asked together is asked at rest (`routes::together`): the record of elevated access writes a read by its
/// own address, and one asked inside another has none, so an elevated session's read of a kept channel is refused
/// there in the elevate kind, and asked alone it is read and written down.
#[tokio::test]
async fn a_kept_channel_is_never_read_unrecorded_by_asking_it_together() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    let made = json!({ "name": "hers", "kept": true });
    let (status, channel) = rig.call(Method::POST, "/api/channels", Some(&grace.token), Some(made)).await;
    assert_eq!(status, StatusCode::OK, "{channel}");
    let id = channel["channel"]["id"]
        .as_str()
        .or(channel["id"].as_str())
        .unwrap_or_else(|| panic!("{channel}"))
        .to_string();
    elevate_with_password(&rig, &rig.token).await;
    let alone = format!("/api/channels/{id}");
    let did = |record: &Value| -> Vec<String> {
        record["elevations"][0]["did"].as_array().map_or(Vec::new(), |all| {
            all.iter().filter_map(|one| one["path"].as_str().map(str::to_string)).collect()
        })
    };

    let asked = format!("/api/together?get=/channels/{id}&get=/channels/{id}/messages");
    let (status, together) = rig.unelevated(Method::GET, &asked, None).await;
    assert_eq!(status, StatusCode::OK, "{together}");
    for answer in together["answers"].as_array().unwrap() {
        assert_eq!(
            (answer["status"].as_u64(), answer["body"]["error"]["kind"].as_str()),
            (Some(403), Some("elevate")),
            "{answer}"
        );
    }
    let record = rig.read("/api/elevations").await;
    assert!(!did(&record).iter().any(|path| path.contains(&id)), "{record}");

    // Asked alone, the same session reads it, and the read is written down by its address.
    let (status, read) = rig.unelevated(Method::GET, &alone, None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let record = rig.read("/api/elevations").await;
    assert!(did(&record).contains(&alone), "{record}");
}

#[tokio::test]
async fn the_minutes_are_said_from_one_to_sixty() {
    let rig = Rig::new().await;
    assert_eq!(rig.read("/api/system/elevation").await["minutes"], 10);
    for wrong in [0, 61] {
        let (status, refused) = rig
            .call(Method::PUT, "/api/system/elevation", Some(&rig.token), Some(json!({ "minutes": wrong })))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    }
    let (status, said) = rig
        .call(Method::PUT, "/api/system/elevation", Some(&rig.token), Some(json!({ "minutes": 60 })))
        .await;
    assert_eq!((status, said["minutes"].as_u64()), (StatusCode::OK, Some(60)), "{said}");
}
