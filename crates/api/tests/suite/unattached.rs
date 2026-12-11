//! Something taken off a message, and a file a message names gone to the
//! Trash (card 1067, `talk::unattached`): the message says where the file
//! went, with Restore for whoever may give it back, never a link that hands
//! over nothing; whoever said a message, or manages its channel, takes an
//! attachment off it, and nobody else; the message keeps saying what was
//! taken off and by whom; a project's file is never touched by it; a copy
//! goes to the Trash and comes back from there; and moving a project's file
//! to the Trash is told first which messages attach it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person};

/// A project `shop` with a file of its own, a channel of it, and where the file is, whole.
async fn shop(rig: &Rig) -> std::path::PathBuf {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    let body = Some(json!({ "path": "docs/distribution.md", "content": "# Distribution\n" }));
    let (status, wrote) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::OK, "{wrote}");
    rig.send("/api/channels", json!({ "name": "shop-talk", "project": "shop" })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    kernel::whole::whole(&dir.join("docs").join("distribution.md")).unwrap()
}

/// Says something in `shop-talk` as `token` with `name` holding `holds` attached, as the file at `from` where that is
/// said: the message's id and the attachment's.
async fn post(
    rig: &Rig,
    token: &str,
    name: &str,
    from: Option<&std::path::Path>,
    holds: &str,
) -> (String, String) {
    let mut to = format!("{}/api/channels/shop-talk/attachments?name={name}", rig.url);
    if let Some(from) = from {
        let from: String = from.to_string_lossy().bytes().map(|byte| format!("%{byte:02X}")).collect();
        to.push_str(&format!("&from={from}"));
    }
    let sent = rig.client.post(to).bearer_auth(token).body(holds.to_string()).send().await.unwrap();
    assert_eq!(sent.status(), StatusCode::OK);
    let kept: Value = sent.json().await.unwrap();
    let body = json!({ "body": "Look at this.", "attachments": [kept["id"]] });
    let (status, said) =
        rig.call(Method::POST, "/api/channels/shop-talk/messages", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    (said["id"].as_str().unwrap().to_string(), kept["id"].as_str().unwrap().to_string())
}

/// The message `id` of `shop-talk`, as `token` reads it.
async fn message(rig: &Rig, token: &str, id: &str) -> Value {
    let (status, read) = rig.call(Method::GET, "/api/channels/shop-talk/messages", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    read["messages"].as_array().unwrap().iter().find(|one| one["id"] == id).cloned().expect("the message")
}

/// Takes `attachment` off `message` as `token`: how it went, and what was answered.
async fn take_off(rig: &Rig, token: &str, message: &str, attachment: &str) -> (StatusCode, Value) {
    let path = format!("/api/messages/{message}/attachments/{attachment}");
    rig.call(Method::DELETE, &path, Some(token), None).await
}

#[tokio::test]
async fn a_project_file_a_message_names_moved_to_the_trash_is_said_to_be_there_with_restore_for_whoever_may()
{
    let rig = Rig::new().await;
    let from = shop(&rig).await;
    let (said, id) = post(&rig, &rig.token, "distribution.md", Some(&from), "# Distribution\n").await;

    // Asked first, which messages attach it: the file, and the folder it is in.
    for path in ["docs/distribution.md", "docs"] {
        let asked = format!("/api/projects/shop/attached?path={}", path.replace('/', "%2F"));
        let (status, attached) = rig.call(Method::GET, &asked, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{attached}");
        assert_eq!(attached["attached"][0]["message"], said.as_str(), "{attached}");
        assert_eq!(attached["attached"][0]["called"], "#shop-talk", "{attached}");
        assert!(attached["says"][0].as_str().unwrap().contains("attached to 1 message"), "{attached}");
    }

    let (status, gone) = rig
        .call(Method::DELETE, "/api/projects/shop/file?path=docs%2Fdistribution.md", Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let trash = gone["trash"].as_str().unwrap().to_string();

    // Gone, it says it is in the Trash, and that its reader may give it back; its bytes are no link at all.
    let seen = &message(&rig, &rig.token, &said).await["attachments"][0];
    assert_eq!(
        (seen["file"]["state"].as_str(), seen["file"]["trash"].as_str(), seen["file"]["restores"].as_bool()),
        (Some("gone"), Some(trash.as_str()), Some(true)),
        "{seen}"
    );
    let bytes =
        rig.client.get(format!("{}/api/attachments/{id}", rig.url)).bearer_auth(&rig.token).send().await;
    assert_eq!(bytes.unwrap().status(), StatusCode::NOT_FOUND);

    // Whoever reads the project's files and may not write them is told where it went, and not offered Restore.
    let mira = person(&rig, "Mira").await;
    let reads = key(&rig, &mira.token, &["channels:read", "projects:read"]).await;
    let theirs = &message(&rig, &reads, &said).await["attachments"][0]["file"];
    assert_eq!((theirs["trash"].as_str(), theirs.get("restores")), (Some(trash.as_str()), None), "{theirs}");
    // Whoever may not read the project's files is told nothing of it.
    let talks = key(&rig, &mira.token, &["channels:read"]).await;
    let kept = &message(&rig, &talks, &said).await["attachments"][0]["file"];
    assert_eq!((kept["state"].as_str(), kept.get("trash")), (Some("kept"), None), "{kept}");

    // Given back, it is there again.
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    let back = &message(&rig, &rig.token, &said).await["attachments"][0]["file"];
    assert_eq!((back["state"].as_str(), back.get("trash")), (Some("there"), None), "{back}");

    // Deleted for good, it is only gone: nothing says it is anywhere.
    let (status, _) = rig
        .call(Method::DELETE, "/api/projects/shop/file?path=docs%2Fdistribution.md", Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    let entry = rig.call(Method::GET, "/api/trash", Some(&rig.token), None).await.1["trash"][0]["id"].clone();
    rig.send("/api/me/elevate", json!({ "password": "correct horse" })).await;
    let (status, forgot) = rig
        .call(Method::DELETE, &format!("/api/trash/{}", entry.as_str().unwrap()), Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{forgot}");
    let left = &message(&rig, &rig.token, &said).await["attachments"][0]["file"];
    assert_eq!((left["state"].as_str(), left.get("trash")), (Some("gone"), None), "{left}");
}

#[tokio::test]
async fn whoever_said_a_message_or_manages_its_channel_takes_an_attachment_off_it_and_the_message_keeps_saying_so()
 {
    let rig = Rig::new().await;
    let from = shop(&rig).await;
    let mira = person(&rig, "Mira").await;
    let otto = person(&rig, "Otto").await;
    let (said, file) = post(&rig, &mira.token, "distribution.md", Some(&from), "# Distribution\n").await;
    let (copied, copy) = post(&rig, &mira.token, "shot.txt", None, "a copy").await;

    // Somebody else in the channel, who neither said it nor manages the channel, is refused, and nothing changes.
    let (status, refused) = take_off(&rig, &otto.token, &said, &file).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(message(&rig, &otto.token, &said).await["attachments"][0]["id"], file.as_str());
    // Nor is it taken off a message that does not carry it.
    let (status, _) = take_off(&rig, &mira.token, &copied, &file).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Whoever said it takes the project's file off: the message says so, by whom, and the file stays where it is.
    let mark = rig.mark();
    let (status, answer) = take_off(&rig, &mira.token, &said, &file).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["trash"], Value::Null, "a project's file goes nowhere: {answer}");
    let now = message(&rig, &otto.token, &said).await;
    assert_eq!(now["attachments"], json!([]), "{now}");
    assert_eq!(
        (now["removed"][0]["name"].as_str(), now["removed"][0]["by_name"].as_str()),
        (Some("distribution.md"), Some("Mira"))
    );
    assert_eq!(
        std::fs::read_to_string(&from).unwrap(),
        "# Distribution\n",
        "the project's file is untouched"
    );
    let heard = rig.event("channel.attachment.removed", move |event| event.seq > mark).await;
    assert_eq!(
        (heard.data["message"].as_str(), heard.data["path"].as_str()),
        (Some(said.as_str()), Some("docs/distribution.md"))
    );
    // Taken off once, it is not there to take off again, and no longer said to attach the file.
    assert_eq!(take_off(&rig, &mira.token, &said, &file).await.0, StatusCode::NOT_FOUND);
    let asked = "/api/projects/shop/attached?path=docs%2Fdistribution.md";
    assert_eq!(rig.call(Method::GET, asked, Some(&rig.token), None).await.1["attached"], json!([]));

    // Whoever manages the channel takes a copy off somebody else's message: into the Trash, out of the folder.
    let (status, answer) = take_off(&rig, &rig.token, &copied, &copy).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let trash = answer["trash"].as_str().expect("a copy goes to the Trash").to_string();
    assert!(!rig.dir.join("data/attachments").join(&copy).exists(), "its file left the attachments");
    let listed = rig.call(Method::GET, "/api/trash", Some(&rig.token), None).await.1;
    let entry = listed["trash"].as_array().unwrap().iter().find(|one| one["id"] == trash.as_str()).cloned();
    assert_eq!(entry.expect("in the Trash")["kind"], "posted");
    assert_eq!(message(&rig, &mira.token, &copied).await["removed"][0]["name"], "shot.txt");
    let bytes =
        rig.client.get(format!("{}/api/attachments/{copy}", rig.url)).bearer_auth(&rig.token).send().await;
    assert_eq!(bytes.unwrap().status(), StatusCode::NOT_FOUND);

    // Given back from the Trash, the message carries it again, and says nothing of it having been taken off.
    let mark = rig.mark();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    rig.event("channel.attachment.restored", move |event| event.seq > mark).await;
    let back = message(&rig, &mira.token, &copied).await;
    assert_eq!(
        (back["attachments"][0]["id"].as_str(), back.get("removed")),
        (Some(copy.as_str()), None),
        "{back}"
    );
    let bytes =
        rig.client.get(format!("{}/api/attachments/{copy}", rig.url)).bearer_auth(&rig.token).send().await;
    assert_eq!(bytes.unwrap().text().await.unwrap(), "a copy");
}

/// Lets go of `id` in `shop-talk` as `token`, as a draft's x does: how it went, and what was answered.
async fn let_go(rig: &Rig, token: &str, id: &str) -> (StatusCode, Value) {
    rig.call(Method::DELETE, &format!("/api/channels/shop-talk/attachments/{id}"), Some(token), None).await
}

#[tokio::test]
async fn what_was_put_for_a_message_never_sent_is_let_go_by_whoever_put_it_and_by_nobody_else() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let mira = person(&rig, "Mira").await;
    let otto = person(&rig, "Otto").await;
    let put = |token: String, name: &'static str| {
        let to = format!("{}/api/channels/shop-talk/attachments?name={name}", rig.url);
        let client = rig.client.clone();
        async move {
            let sent = client.post(to).bearer_auth(token).body("a draft").send().await.unwrap();
            assert_eq!(sent.status(), StatusCode::OK);
            sent.json::<Value>().await.unwrap()["id"].as_str().unwrap().to_string()
        }
    };
    let draft = put(mira.token.clone(), "draft.png").await;
    let file = rig.dir.join("data/attachments").join(&draft);
    assert!(file.exists(), "kept beside the database while it waits for its message");

    // Somebody else may not let go of it, the channel's manager included: it is nobody's but Mira's.
    for token in [&otto.token, &rig.token] {
        let (status, answer) = let_go(&rig, token, &draft).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
    }
    assert!(file.exists());

    // Taken out of what she writes, it is let go with its file, and cannot be sent.
    let (status, answer) = let_go(&rig, &mira.token, &draft).await;
    assert_eq!((status, answer["let_go"].as_str()), (StatusCode::OK, Some(draft.as_str())), "{answer}");
    assert!(!file.exists(), "its file goes with it");
    let body = json!({ "body": "Look.", "attachments": [draft] });
    let (status, _) =
        rig.call(Method::POST, "/api/channels/shop-talk/messages", Some(&mira.token), Some(body)).await;
    assert_ne!(status, StatusCode::OK, "what was let go is not sent");

    // What is part of a message is not let go this way: it is taken off the message (`unattach`).
    let (_, sent) = post(&rig, &mira.token, "sent.png", None, "sent").await;
    assert_eq!(let_go(&rig, &mira.token, &sent).await.0, StatusCode::NOT_FOUND);
    assert!(rig.dir.join("data/attachments").join(&sent).exists());
}
