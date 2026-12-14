//! The factory's own emoji (card 1253): added with a name and a small
//! picture by whoever holds `emoji:write`, seen by whoever holds
//! `emoji:read`, removed into the Trash by whoever added one or `admin`,
//! written in a message and reacted with by name, and given back.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person, say};
use crate::removedwords::{said, seq};

/// The first bytes of each kind of picture an emoji may be, and a little after them.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n-a-png-";
const GIF: &[u8] = b"GIF89a-a-gif-";
const WEBP: &[u8] = b"RIFF\x10\x00\x00\x00WEBPVP8 -a-webp-";
const SVG: &[u8] = b"<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 8 8\"><circle r=\"4\"/></svg>";

/// Adds `name` with `picture` as `token`: how it went, and what was answered.
async fn add(rig: &Rig, token: &str, name: &str, picture: &[u8]) -> (StatusCode, Value) {
    let url = format!("{}/api/emoji?name={name}", rig.url);
    let response = rig.client.post(url).bearer_auth(token).body(picture.to_vec()).send().await.unwrap();
    (response.status(), response.json::<Value>().await.unwrap_or_default())
}

/// The names the factory's own emoji are listed by, to `token`.
async fn names(rig: &Rig, token: &str) -> Vec<String> {
    let (status, listed) = rig.call(Method::GET, "/api/emoji", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    listed["emoji"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap().to_string()).collect()
}

async fn remove(rig: &Rig, token: &str, name: &str) -> (StatusCode, Value) {
    rig.call(Method::DELETE, &format!("/api/emoji/{name}"), Some(token), None).await
}

/// The picture of `name` as `token` is served it: how it went, its headers and its bytes.
async fn picture(rig: &Rig, token: &str, name: &str) -> (StatusCode, reqwest::header::HeaderMap, Vec<u8>) {
    let url = format!("{}/api/emoji/{name}", rig.url);
    let response = rig.client.get(url).bearer_auth(token).send().await.unwrap();
    let (status, headers) = (response.status(), response.headers().clone());
    (status, headers, response.bytes().await.unwrap().to_vec())
}

#[tokio::test]
async fn a_member_adds_an_emoji_everybody_who_may_see_them_lists_and_only_its_adder_or_an_admin_removes() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);

    // Mira adds one, said in the write that keeps it, its picture never said.
    let before = rig.mark();
    let (status, added) = add(&rig, &mira.token, "shipit", PNG).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    assert_eq!(
        (added["emoji"]["name"].as_str(), added["emoji"]["kind"].as_str(), added["emoji"]["by"].as_str()),
        (Some("shipit"), Some("image/png"), Some(mira.actor.as_str()))
    );
    let told = rig.event("emoji.added", move |event| event.seq > before).await;
    assert_eq!((told.data["name"].as_str(), told.data["by_name"].as_str()), (Some("shipit"), Some("Mira")));
    assert!(!told.data.to_string().contains("a-png"), "a picture's bytes are not said: {}", told.data);

    // Nell sees it, with who added it, and may add but not remove it; Mira may.
    let (_, listed) = rig.call(Method::GET, "/api/emoji", Some(&nell.token), None).await;
    assert_eq!(listed["emoji"][0]["by_name"], "Mira", "{listed}");
    assert_eq!((&listed["may_add"], &listed["emoji"][0]["may_remove"]), (&json!(true), &json!(false)));
    let (_, theirs) = rig.call(Method::GET, "/api/emoji", Some(&mira.token), None).await;
    assert_eq!(theirs["emoji"][0]["may_remove"], true, "{theirs}");
    let (status, refused) = remove(&rig, &nell.token, "shipit").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("somebody else added"), "{refused}");

    // A key that reads channels and nothing of emoji neither lists nor sees one; one that sees them does not add.
    let reads = key(&rig, &nell.token, &["channels:read"]).await;
    assert_eq!(rig.call(Method::GET, "/api/emoji", Some(&reads), None).await.0, StatusCode::FORBIDDEN);
    assert_eq!(picture(&rig, &reads, "shipit").await.0, StatusCode::FORBIDDEN);
    let sees = key(&rig, &nell.token, &["emoji:read"]).await;
    assert_eq!(names(&rig, &sees).await, ["shipit"]);
    assert_eq!(add(&rig, &sees, "party", GIF).await.0, StatusCode::FORBIDDEN);
    // An agent adds none until it is given the scope.
    let asked = json!({ "name": "walls", "template": "helper" });
    let invited = rig.send("/api/agent/invite", asked).await;
    let (_, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    let agent = joined["token"].as_str().unwrap().to_string();
    assert_eq!(add(&rig, &agent, "party", GIF).await.0, StatusCode::FORBIDDEN);

    // The owner manages the factory and removes anybody's; Mira removes her own.
    assert_eq!(add(&rig, &nell.token, "party", GIF).await.0, StatusCode::OK);
    assert_eq!(remove(&rig, &rig.token, "party").await.0, StatusCode::OK);
    let before = rig.mark();
    let (status, removed) = remove(&rig, &mira.token, ":shipit:").await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    let trash = removed["trash"].as_str().expect("into the Trash").to_string();
    let told = rig.event("emoji.removed", move |event| event.seq > before).await;
    assert_eq!(
        (told.data["name"].as_str(), told.data["trash"].as_str()),
        (Some("shipit"), Some(trash.as_str()))
    );
    assert!(names(&rig, &nell.token).await.is_empty());
}

#[tokio::test]
async fn an_emoji_is_named_once_in_lower_case_letters_digits_dashes_and_underscores_and_never_as_a_built_in_one()
 {
    let rig = Rig::new().await;
    for (name, why) in [
        ("Shipit", "lower-case"),
        ("ship%20it", "lower-case"),
        ("s", "2 to 32"),
        ("a-name-that-is-much-too-long-to-be-typed", "2 to 32"),
        ("thumbs_up", "built-in"),
        ("party_popper", "built-in"),
        ("rocket", "built-in"),
    ] {
        let (status, refused) = add(&rig, &rig.token, name, PNG).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name}: {refused}");
        assert!(refused.to_string().contains(why), "{name}: {refused}");
    }
    // Its colons are taken off; a name is had once.
    assert_eq!(add(&rig, &rig.token, ":ship_it-2:", PNG).await.0, StatusCode::OK);
    let (status, taken) = add(&rig, &rig.token, "ship_it-2", GIF).await;
    assert_eq!(status, StatusCode::CONFLICT, "{taken}");
    assert_eq!(names(&rig, &rig.token).await, ["ship_it-2"]);
}

#[tokio::test]
async fn an_emoji_is_a_small_png_gif_webp_or_svg_served_inert() {
    let rig = Rig::new().await;
    for (name, picture, kind) in [
        ("a-png", PNG, "image/png"),
        ("a-gif", GIF, "image/gif"),
        ("a-webp", WEBP, "image/webp"),
        ("an-svg", SVG, "image/svg+xml"),
    ] {
        let (status, added) = add(&rig, &rig.token, name, picture).await;
        assert_eq!(
            (status, added["emoji"]["kind"].as_str()),
            (StatusCode::OK, Some(kind)),
            "{name}: {added}"
        );
        let (status, headers, bytes) = picture_of(&rig, name).await;
        assert_eq!((status, bytes.as_slice()), (StatusCode::OK, picture), "{name}");
        assert_eq!(headers["content-type"], kind);
        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert!(
            headers["content-security-policy"].to_str().unwrap().starts_with("sandbox"),
            "{name}: inert by itself"
        );
    }
    // Whatever it was said to be, what it is is read from it.
    for (picture, why) in [
        (b"just words".to_vec(), "none of them"),
        (Vec::new(), "needs a picture"),
        ([PNG, &vec![0; 300 * 1024]].concat(), "256 KB at most"),
    ] {
        let url = format!("{}/api/emoji?name=other", rig.url);
        let sent =
            rig.client.post(url).bearer_auth(&rig.token).header("content-type", "image/png").body(picture);
        let response = sent.send().await.unwrap();
        let status = response.status();
        let refused = response.text().await.unwrap();
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(refused.contains(why), "{refused}");
    }
    assert_eq!(names(&rig, &rig.token).await, ["a-gif", "a-png", "a-webp", "an-svg"]);
}

async fn picture_of(rig: &Rig, name: &str) -> (StatusCode, reqwest::header::HeaderMap, Vec<u8>) {
    picture(rig, &rig.token, name).await
}

#[tokio::test]
async fn an_emoji_is_written_and_reacted_with_by_name_and_one_removed_is_its_name_until_the_trash_gives_it_back()
 {
    let mut rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    assert_eq!(add(&rig, &mira.token, "shipit", PNG).await.0, StatusCode::OK);
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    // Written in a message as its name, kept as it was written.
    let message = say(&rig, &nell.token, "orchard", json!({ "body": "ready :shipit: go" })).await;
    let (_, read) = rig.call(Method::GET, "/api/channels/orchard/messages", Some(&nell.token), None).await;
    let all = read["messages"].as_array().or(read.as_array()).unwrap().clone();
    assert!(all.iter().any(|one| one["body"] == "ready :shipit: go"), "{read}");

    // A reaction on a message and on a card's comment, kept as the name.
    let react = async |path: String, emoji: &str, on: bool| {
        let how = if on { Method::PUT } else { Method::DELETE };
        rig.call(how, &format!("{path}/{emoji}"), Some(&nell.token), None).await
    };
    let on_message = format!("/api/messages/{message}/reactions");
    let (status, done) = react(on_message.clone(), ":shipit:", true).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(done["reactions"][0]["emoji"], ":shipit:", "{done}");
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Mugs", "body": "" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "shipped :shipit:" })).await;
    let comment = seq(&said(&rig, &card, 1).await[0]);
    let on_comment = format!("/api/records/{card}/comments/{comment}/reactions");
    let (status, done) = react(on_comment.clone(), ":shipit:", true).await;
    assert_eq!((status, &done["reactions"][0]["emoji"]), (StatusCode::OK, &json!(":shipit:")), "{done}");
    // A name the factory has no emoji of is no reaction.
    let (status, refused) = react(on_message.clone(), ":nonesuch:", true).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(refused.to_string().contains(":nonesuch:"), "{refused}");

    // Removed: not listed nor drawn, reacted with by nobody more, and what was written and reacted stays its name.
    let (_, removed) = remove(&rig, &mira.token, "shipit").await;
    let trash = removed["trash"].as_str().unwrap().to_string();
    assert!(names(&rig, &nell.token).await.is_empty());
    assert_eq!(picture(&rig, &nell.token, "shipit").await.0, StatusCode::NOT_FOUND);
    assert_eq!(react(on_message.clone(), ":shipit:", true).await.0, StatusCode::NOT_FOUND);
    assert_eq!(react(on_comment.clone(), ":shipit:", true).await.0, StatusCode::NOT_FOUND);
    let (_, kept) = rig.call(Method::GET, &on_message, Some(&nell.token), None).await;
    assert_eq!(kept["reactions"][0]["emoji"], ":shipit:", "{kept}");
    // Its name is held while it is in the Trash.
    let (status, held) = add(&rig, &nell.token, "shipit", GIF).await;
    assert_eq!(status, StatusCode::CONFLICT, "{held}");
    assert!(held.to_string().contains("Trash"), "{held}");

    // In the Trash, seen by whoever sees emoji; given back by whoever added it, not by another member.
    let (_, listed) = rig.call(Method::GET, "/api/trash", Some(&nell.token), None).await;
    let entry = listed["trash"].as_array().unwrap().iter().find(|one| one["id"] == trash.as_str()).cloned();
    let entry = entry.unwrap_or_else(|| panic!("{trash} in {listed}"));
    assert_eq!(
        (entry["kind"].as_str(), entry["called"].as_str(), &entry["may"]),
        (Some("emoji"), Some(":shipit:"), &json!(false))
    );
    let (status, _) = rig
        .call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&nell.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let before = rig.mark();
    let (status, back) = rig
        .call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&mira.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{back}");
    let told = rig.event("emoji.restored", move |event| event.seq > before).await;
    assert_eq!(told.data["name"], "shipit");
    assert_eq!(names(&rig, &nell.token).await, ["shipit"]);
    assert_eq!(picture(&rig, &nell.token, "shipit").await.2, PNG, "its picture as it was");
    assert_eq!(react(on_comment.clone(), ":shipit:", false).await.0, StatusCode::OK);
    assert_eq!(react(on_comment, ":shipit:", true).await.0, StatusCode::OK);

    // There after a restart; removed again and deleted for good, its name is free.
    rig.restart().await;
    assert_eq!(names(&rig, &nell.token).await, ["shipit"]);
    let (_, removed) = remove(&rig, &rig.token, "shipit").await;
    let trash = removed["trash"].as_str().unwrap().to_string();
    rig.send("/api/me/elevate", json!({ "password": "correct horse" })).await;
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(add(&rig, &nell.token, "shipit", GIF).await.0, StatusCode::OK);
    assert_eq!(picture(&rig, &nell.token, "shipit").await.2, GIF);
}
