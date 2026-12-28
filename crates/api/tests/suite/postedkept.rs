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
    // A name guessed right takes nothing away and is answered as one guessed wrong, and nobody is told of either.
    let takes = async |token: &str, doc: &str| {
        let path = format!("{docs}?doc={}", doc.replace('/', "%2F").replace(':', "%3A"));
        rig.call(Method::DELETE, &path, Some(token), None).await
    };
    let (right, wrong) = (takes(&grace.token, &doc).await, takes(&grace.token, "b/none.md").await);
    assert_eq!(right, wrong, "a right guess says no more than a wrong one");
    assert_eq!(right, (StatusCode::OK, read.clone()));
    let said = rig.read("/api/events/recent?limit=200&topics=channel.docs").await;
    assert!(!said.to_string().contains("removed"), "{said}");
    assert_eq!(rig.read(docs).await["docs"][0]["doc"], doc, "the owner still has it");
    // One not opened is refused as one that is not there.
    let adds = async |doc: String| {
        rig.call(Method::POST, docs, Some(&grace.token), Some(json!({ "doc": doc }))).await
    };
    let (there, gone) = (adds(doc.clone()).await, adds(format!("b/{BEDS}/none.md")).await);
    assert_eq!(there.0, StatusCode::NOT_FOUND, "{}", there.1);
    assert_eq!((there.0, there.1.to_string().replace("plan.md", "none.md")), (gone.0, gone.1.to_string()));
    // Whoever may write there takes it away by what it is listed as to them, as they could before.
    let (status, left) = takes(&grace.token, &listed_as).await;
    assert_eq!((status, &left["docs"]), (StatusCode::OK, &json!([])), "{left}");
    // And whoever opens the project, by its name.
    rig.send(docs, json!({ "doc": doc })).await;
    let (status, left) = takes(&rig.token, &doc).await;
    assert_eq!((status, &left["docs"]), (StatusCode::OK, &json!([])), "{left}");
}

/// A blueprint that stands and hears what is said in `channel`, and one that waits for it once. Neither says anything
/// of what it heard: what a blueprint makes of it is its applier's to have said.
fn hearing(channel: &str) -> [String; 2] {
    let stands = format!(
        r#"var meta = {{
  name: "stands", ends: ["on"],
  hears: [{{ name: "said", on: "channel.message", where: {{ channel: "{channel}" }} }}],
}};
// It writes a line for what it hears: one that would end at once is passed by, and no run is begun.
function next(view) {{
  if (view.by !== "said" || (view.done || []).length) return {{ end: "on" }};
  return {{ do: [{{ key: "noted", do: "log", must: true, with: {{ message: "heard" }} }}] }};
}}
"#
    );
    let waits = format!(
        r#"var meta = {{ name: "waits", ends: ["heard"] }};
function next(view) {{
  var done = (view.done || [])[0];
  if (done && done.status !== "in hand") return {{ end: "heard" }};
  var said = {{ event: "channel.message", where: "event.data.channel == '{channel}'" }};
  return {{ do: [{{ key: "answer", do: "wait", must: true, with: said }}] }};
}}
"#
    );
    [stands, waits]
}

#[tokio::test]
async fn a_run_that_kept_a_message_from_before_is_handed_with_it_whole_and_without_whose_the_file_was() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let lobby = text(&rig.send("/api/channels", json!({ "name": "lobby" })).await["id"]);
    for source in hearing(&lobby) {
        rig.send("/api/blueprints", json!({ "source": source })).await;
    }
    // One run a message sets off, and one that waits for it: both in `a`, which Grace opens.
    let stands = rig.send("/api/apply", json!({ "blueprint": "stands", "project": "a", "wait": true })).await;
    assert_eq!(stands["finished"]["status"], "ok", "{stands}");
    let waits = rig.send("/api/apply", json!({ "blueprint": "waits", "project": "a" })).await;
    let (hearer, began) = (text(&stands["instance"]), text(&stands["run"]));
    let (waiter, waited) = (text(&waits["instance"]), text(&waits["run"]));
    rig.event("step.waiting", |event| event.source.run.as_deref() == Some(waited.as_str())).await;
    let from = write(&rig, "plan.md", HOLDS).await;
    let kept = attach(&rig, &rig.token, "lobby", "plan.md", Some(&from), HOLDS).await;
    post(&rig, &rig.token, "lobby", &kept).await;
    rig.event("run.finished", |event| event.source.run.as_deref() == Some(waited.as_str())).await;
    let ended = rig
        .event("run.finished", |event| {
            event.source.instance.as_deref() == Some(hearer.as_str())
                && event.source.run.as_deref() != Some(began.as_str())
        })
        .await;
    let set_off = ended.source.run.clone().unwrap();

    // Each run's own copy written again as a program from before kept it, naming the project and the path.
    let path = format!("{BEDS}/plan.md");
    let runs = rig.node().app.journal.kept_at(Some("a"), journal::keeps::RUNS);
    let (of_event, of_step) = (set_off.clone(), waited.clone());
    let rewrote = runs.db().call(move |connection| {
        let event = connection.execute(
            "UPDATE runs SET event = json_set(json_remove(event, '$.data.attachments[0].of_project'),
                '$.data.attachments[0].file', json_object('project', 'b', 'path', ?1))
             WHERE id = ?2 AND json_extract(event, '$.data.attachments[0].of_project')",
            [&path, &of_event],
        )?;
        let output = connection.execute(
            "UPDATE steps SET output = json_set(json_remove(output, '$.event.data.attachments[0].of_project'),
                '$.event.data.attachments[0].file', json_object('project', 'b', 'path', ?1))
             WHERE run = ?2 AND json_extract(output, '$.event.data.attachments[0].of_project')",
            [&path, &of_step],
        )?;
        Ok((event, output))
    });
    assert_eq!(rewrote.await.unwrap(), (1, 1));

    for when in ["as it ended", "packed away"] {
        if when == "packed away" {
            assert!(crate::packedread::packed(&rig, "a").await.runs >= 2);
        }
        // For everybody, as an event is read out: the owner too.
        for token in [&grace.token, &rig.token] {
            for (run, instance) in [(&set_off, &hearer), (&waited, &waiter)] {
                for path in [
                    format!("/api/runs/{run}"),
                    format!("/api/runs?instance={instance}"),
                    "/api/runs?project=a&limit=100".to_string(),
                    format!("/api/processes/{instance}"),
                ] {
                    let (status, read) = rig.call(Method::GET, &path, Some(token), None).await;
                    assert_eq!(status, StatusCode::OK, "{path}, {when}: {read}");
                    names_nothing(&format!("{path}, {when}"), &read.to_string());
                    let shown = match read["runs"].as_array() {
                        Some(runs) => runs.iter().find(|one| one["id"] == run.as_str()),
                        None => Some(&read),
                    };
                    let shown = shown.unwrap_or_else(|| panic!("{path}, {when}, the run is there: {read}"));
                    // A packed run's row keeps what set it off without its data, so a list cannot ask which channel it
                    // was said in, and says the run is kept from its reader: only read alone is it known.
                    let unknown = when == "packed away" && run == &set_off && !path.ends_with(run.as_str());
                    assert!(unknown || shown.get("kept_from").is_none(), "{path}, {when}: {shown}");
                    // Read alone it has all it kept: a list has no steps, and of a packed run no more of its event
                    // than that there was one.
                    if path.ends_with(run.as_str()) {
                        let heard = match run == &set_off {
                            true => &shown["event"],
                            false => &shown["steps"][0]["output"]["event"],
                        };
                        assert_eq!(heard["data"]["body"], "The distribution.", "{path}, {when}: {shown}");
                        let attached = &heard["data"]["attachments"][0];
                        assert_eq!(
                            (&attached["name"], &attached["of_project"], attached.get("file")),
                            (&json!("plan.md"), &json!(true), None),
                            "{path}, {when}: {shown}"
                        );
                    }
                }
            }
        }
    }
}
