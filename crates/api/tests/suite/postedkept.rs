//! A project's file posted in a channel of no project, and one kept to hand there, over the daemon's routes: read by
//! whoever opens the project, and by nobody else by any way of reading a message, an attachment or what is said as it
//! happens (decision 0012; card 1889). Grace opens `a` alone (`opening::given_a`), and reads the usual workspace's own
//! channels as she did.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::following::grace;
use crate::kept::{Told, say};
use crate::posted::{attach, file, post};

/// What only somebody who opens `b` is told: the folder the file is in, and what it holds.
const BEDS: &str = "medlarbeds";
const HOLDS: &str = "The quince ripens.";

/// Writes `content` at `medlarbeds/<name>` of `b`: where it is, whole.
async fn write(rig: &Rig, name: &str, content: &str) -> std::path::PathBuf {
    let body = Some(json!({ "path": format!("{BEDS}/{name}"), "content": content }));
    let (status, wrote) = rig.call(Method::PUT, "/api/projects/b/file", Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::OK, "{wrote}");
    let dir = rig.node().app.studio.projects.dir_of("b").unwrap();
    kernel::whole::whole(&dir.join(BEDS).join(name)).unwrap()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("text: {value}")).to_string()
}

/// Nothing of the file but its own name.
#[track_caller]
fn names_nothing(of: &str, said: &str) {
    for word in [BEDS, "quince", "ripens", "\"project\":\"b\"", "of `b`"] {
        assert!(!said.contains(word), "{of} says `{word}`: {said}");
    }
}

#[tokio::test]
async fn a_file_of_a_project_somebody_does_not_open_is_kept_from_them_by_every_way_of_reading_a_message() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let mut told = Told::of(&rig, &grace.token).await;
    let from = write(&rig, "plan.html", HOLDS).await;
    let kept = attach(&rig, &rig.token, "lobby", "plan.html", Some(&from), HOLDS).await;
    assert_eq!(kept["file"]["path"], format!("{BEDS}/plan.html"), "{kept}");
    let said = post(&rig, &rig.token, "lobby", &kept).await;
    // Whoever posts is told that not everybody there reads it, and not who.
    assert_eq!(said["kept_from_some"], true, "{said}");
    assert!(!said.to_string().contains(&grace.actor), "{said}");
    let (message, id) = (text(&said["id"]), text(&kept["id"]));
    let reply = attach(&rig, &rig.token, "lobby", "plan.html", Some(&from), HOLDS).await;
    let under = json!({ "body": "And under it.", "attachments": [reply["id"]], "thread": message });
    say(&rig, &rig.token, "lobby", under).await;

    for holds in [HOLDS, "The quince ripens late, by the wall."] {
        write(&rig, "plan.html", holds).await;
        for path in [
            "/api/channels/lobby/messages".to_string(),
            format!("/api/channels/lobby/messages?thread={message}"),
        ] {
            let (status, read) = rig.call(Method::GET, &path, Some(&grace.token), None).await;
            assert_eq!(status, StatusCode::OK, "{read}");
            let first = read["messages"].as_array().unwrap().iter().find(|one| one["id"] == message.as_str());
            let first = first.unwrap_or_else(|| panic!("the message is there: {read}"));
            assert_eq!(first["body"], "The distribution.", "the message itself is whole");
            assert_eq!(
                first["attachments"][0],
                json!({ "id": id, "name": "plan.html", "media": "text/html", "size": 0, "file": { "state": "kept" } })
            );
            names_nothing(&path, &read.to_string());
        }
        let seen = format!("/api/attachments/{id}/seen");
        let (status, seen) = rig.call(Method::GET, &seen, Some(&grace.token), None).await;
        assert_eq!((status, &seen["file"]), (StatusCode::OK, &json!({ "state": "kept" })), "{seen}");
        for id in [id.clone(), format!("{id}/view")] {
            let (status, refused) = file(&rig, &grace.token, &id).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{id}: {refused}");
            names_nothing(&id, &refused);
        }
        // The owner reads it as it is now, as before.
        assert_eq!(file(&rig, &rig.token, &id).await, (StatusCode::OK, holds.to_string()));
    }

    // A copy made a file of that project, and one taken off its message, are said by their names.
    let copy = attach(&rig, &rig.token, "lobby", "notes.md", None, "Nine.").await;
    let carries = post(&rig, &rig.token, "lobby", &copy).await;
    let to = format!("/api/attachments/{}/project", text(&copy["id"]));
    rig.send(&to, json!({ "project": "b", "path": format!("{BEDS}/notes.md") })).await;
    let off = format!("/api/messages/{}/attachments/{}", text(&carries["id"]), text(&copy["id"]));
    let (status, off) = rig.call(Method::DELETE, &off, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{off}");
    say(&rig, &rig.token, "lobby", json!({ "body": "after the greengage" })).await;
    told.until("after the greengage").await;
    for topic in ["channel.message", "channel.attachment.placed", "channel.attachment.removed"] {
        assert!(told.heard.contains(topic), "{topic} is told as before: {}", told.heard);
    }
    names_nothing("the stream", &told.heard);
}

#[tokio::test]
async fn what_was_said_of_a_projects_file_before_names_no_place_as_it_is_read_now() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let recent = "/api/events/recent?limit=200&topics=channel.message,channel.attachment.*,channel.docs";
    let (_, before) = rig.call(Method::GET, recent, Some(&grace.token), None).await;
    let cursor = text(&before["cursor"]);
    let from = write(&rig, "plan.md", HOLDS).await;
    let kept = attach(&rig, &rig.token, "lobby", "plan.md", Some(&from), HOLDS).await;
    let said = post(&rig, &rig.token, "lobby", &kept).await;
    let off = format!("/api/messages/{}/attachments/{}", text(&said["id"]), text(&kept["id"]));
    let (status, off) = rig.call(Method::DELETE, &off, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{off}");
    let copy = attach(&rig, &rig.token, "lobby", "notes.md", None, "Nine.").await;
    post(&rig, &rig.token, "lobby", &copy).await;
    let to = format!("/api/attachments/{}/project", text(&copy["id"]));
    rig.send(&to, json!({ "project": "b", "path": format!("{BEDS}/notes.md") })).await;
    rig.send("/api/channels/lobby/docs", json!({ "doc": format!("b/{BEDS}/plan.md") })).await;
    say(&rig, &rig.token, "lobby", json!({ "body": "after the greengage" })).await;

    // Each written again as a program from before kept it, naming the project and the path.
    let path = format!("{BEDS}/plan.md");
    let rewrote = rig.node().app.journal.db().call(move |connection| {
        let named = connection.execute(
            "UPDATE events SET data = json_set(data, '$.project', 'b', '$.path', ?1)
             WHERE topic IN ('channel.attachment.placed', 'channel.attachment.removed')",
            [&path],
        )?;
        let kept = connection.execute(
            "UPDATE events SET data = json_set(data, '$.doc', 'b/' || ?1) WHERE topic = 'channel.docs'",
            [&path],
        )?;
        let said = connection.execute(
            "UPDATE events SET data = json_set(json_remove(data, '$.attachments[0].of_project'),
                '$.attachments[0].file', json_object('project', 'b', 'path', ?1))
             WHERE topic = 'channel.message' AND json_extract(data, '$.attachments[0].of_project')",
            [&path],
        )?;
        Ok((named, kept, said))
    });
    assert_eq!(rewrote.await.unwrap(), (2, 1, 1));

    let (status, read) = rig.call(Method::GET, recent, Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let read = read["events"].as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>();
    let mut stream = rig
        .client
        .get(format!("{}/api/events?since={cursor}", rig.url))
        .bearer_auth(&grace.token)
        .send()
        .await
        .unwrap();
    let mut streamed = String::new();
    crate::soon("what was said before to be told", async {
        while !streamed.contains("after the greengage") {
            streamed.push_str(&String::from_utf8_lossy(&stream.chunk().await.unwrap().expect("it goes on")));
        }
    })
    .await;
    for (way, said) in [("the recent events", read.join("\n")), ("the stream", streamed)] {
        for topic in [
            "The distribution.",
            "\"of_project\":true",
            "channel.attachment.placed",
            "channel.attachment.removed",
            "channel.docs",
            "plan.md",
        ] {
            assert!(said.contains(topic), "{way} still says {topic}: {said}");
        }
        names_nothing(way, &said);
        assert!(!said.contains("\"b/"), "{way}: {said}");
    }
}

#[tokio::test]
async fn a_copy_is_everybodys_who_reads_the_channel_and_a_file_somebody_does_not_open_is_posted_as_one() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let from = write(&rig, "plan.md", HOLDS).await;
    // Said nothing of where it is, as `--copy` does; and by Grace, who says where it is and does not open `b`.
    for (token, said) in [(&rig.token, None), (&grace.token, Some(&from))] {
        let kept = attach(&rig, token, "lobby", "plan.md", said.map(|from| from.as_path()), HOLDS).await;
        assert_eq!(kept["file"], Value::Null, "{kept}");
        let message = post(&rig, token, "lobby", &kept).await;
        assert_eq!(message["kept_from_some"], Value::Null, "{message}");
        write(&rig, "plan.md", "Changed since.").await;
        for reader in [&grace.token, &rig.token] {
            assert_eq!(
                file(&rig, reader, &text(&kept["id"])).await,
                (StatusCode::OK, HOLDS.to_string()),
                "as it was"
            );
        }
        write(&rig, "plan.md", HOLDS).await;
    }
    // In the project's own channel everybody who reads it opens the project, and nothing more is said.
    rig.send("/api/channels", json!({ "name": "b-talk", "project": "b" })).await;
    let kept = attach(&rig, &rig.token, "b-talk", "plan.md", Some(&from), HOLDS).await;
    let message = post(&rig, &rig.token, "b-talk", &kept).await;
    assert_eq!(message["attachments"][0]["file"]["state"], "there", "{message}");
    assert_eq!(message["kept_from_some"], Value::Null, "{message}");
}

#[tokio::test]
async fn a_channels_document_of_a_project_somebody_does_not_open_is_kept_and_taken_away_by_what_it_is_listed_as()
 {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    rig.send("/api/channels", json!({ "name": "lobby" })).await;
    write(&rig, "plan.md", HOLDS).await;
    let docs = "/api/channels/lobby/docs";
    let doc = format!("b/{BEDS}/plan.md");
    rig.send(docs, json!({ "doc": doc })).await;
    let (status, read) = rig.call(Method::GET, docs, Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let one = &read["docs"][0];
    assert_eq!((&one["state"], &one["title"]), (&json!("kept"), &Value::Null), "{read}");
    names_nothing("the list", &read.to_string());
    let listed_as = text(&one["doc"]);
    assert_ne!(listed_as, doc);
    // One not opened is refused as one that is not there.
    let adds = async |doc: String| {
        rig.call(Method::POST, docs, Some(&grace.token), Some(json!({ "doc": doc }))).await
    };
    let (there, gone) = (adds(doc).await, adds(format!("b/{BEDS}/none.md")).await);
    assert_eq!(there.0, StatusCode::NOT_FOUND, "{}", there.1);
    assert_eq!((there.0, there.1.to_string().replace("plan.md", "none.md")), (gone.0, gone.1.to_string()));
    // Whoever may write there takes it away by what it is listed as to them, as they could before.
    let path = format!("{docs}?doc={}", listed_as.replace(':', "%3A"));
    let (status, left) = rig.call(Method::DELETE, &path, Some(&grace.token), None).await;
    assert_eq!((status, &left["docs"]), (StatusCode::OK, &json!([])), "{left}");
}
