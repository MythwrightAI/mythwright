//! Files of this machine outside every project, opened from a table: a
//! run's log. Read only from the folders the factory was told of, by
//! whoever each folder's reader takes, never by a path that goes up by
//! `..` or through a link out of its folder; sent a window at a time, as
//! words; and followed as it is written, by the system's word and no
//! timer. The list is changed by whoever manages the factory, with an
//! event, adding only while elevated.

use std::io::Write;
use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

/// A folder of the rig's own, outside its data, with a log of `lines` numbered lines in it.
fn runs(rig: &Rig, lines: usize) -> (PathBuf, PathBuf) {
    let folder = rig.dir.join("runs");
    std::fs::create_dir_all(&folder).unwrap();
    let log = folder.join("run.log");
    let text: String = (0..lines).map(|line| format!("line {line:05} of the run\n")).collect();
    std::fs::write(&log, text).unwrap();
    (kernel::whole::whole(&folder).unwrap(), kernel::whole::whole(&log).unwrap())
}

fn at(path: &Path, more: &str) -> String {
    let path = path.to_string_lossy();
    format!("/api/machine/file?path={}{more}", url_encoded(&path))
}

fn url_encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

async fn allow(rig: &Rig, folder: &Path, reader: Option<&str>) -> Value {
    let body = json!({ "folder": folder.to_string_lossy(), "reader": reader });
    let (status, answer) = rig.call(Method::PUT, "/api/machine/folders", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

async fn read_as(rig: &Rig, token: &str, path: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, path, Some(token), None).await
}

#[tokio::test]
async fn a_file_in_a_folder_the_factory_reads_is_sent_its_last_part_first_and_a_range_as_asked() {
    let rig = &Rig::new().await;
    let (folder, log) = runs(rig, 4000);
    let size = std::fs::metadata(&log).unwrap().len();

    // Nothing is read before the folder is said.
    let (status, refused) = rig.get(&at(&log, "")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("is in no folder whose files this factory reads"), "{refused}");
    assert!(said(&refused).contains("Settings"), "{refused}");

    // Said, with the event that says it, heard by whoever manages the factory.
    let mut told = rig.follow("system.folders");
    let listed = allow(rig, &folder, None).await;
    assert_eq!(listed["folders"], json!([{ "folder": folder.to_string_lossy(), "reader": "admin" }]));
    let event = crate::soon("the folders said", told.next()).await.unwrap();
    assert_eq!(event.data["folders"][0]["folder"], json!(folder.to_string_lossy()));
    assert_eq!(rig.read("/api/machine/folders").await["folders"], listed["folders"]);

    // Its last part, beginning with a whole line and ending at its end.
    let last = rig.read(&at(&log, "")).await;
    assert_eq!(last["size"], size);
    assert_eq!(last["upto"], size);
    assert_eq!(last["binary"], false);
    let text = last["text"].as_str().unwrap();
    assert!(text.starts_with("line ") && text.ends_with("line 03999 of the run\n"), "{text}");
    let from = last["from"].as_u64().unwrap();
    assert!(from > 0 && size - from <= 64 * 1024, "{last}");
    assert_eq!(text.len() as u64, size - from);

    // A range, as asked; and the part before a place, a line whole.
    let first = rig.read(&at(&log, "&from=0&upto=22")).await;
    assert_eq!((first["from"].as_u64(), first["upto"].as_u64()), (Some(0), Some(22)));
    assert_eq!(first["text"], "line 00000 of the run\n");
    let before = rig.read(&at(&log, &format!("&upto={from}&tail=30"))).await;
    assert_eq!(before["upto"].as_u64(), Some(from));
    let words = before["text"].as_str().unwrap();
    assert!(words.starts_with("line ") && words.ends_with(" of the run\n") && words.len() == 22, "{before}");

    // Never more than a megabyte at once, whatever is asked.
    let (_, big) = runs(rig, 70_000);
    let most = rig.read(&at(&big, "&tail=100000000")).await;
    assert!(
        most["upto"].as_u64().unwrap() - most["from"].as_u64().unwrap() <= 1024 * 1024,
        "{}",
        most["from"]
    );

    // A file that is no text is said to be one, with none of it.
    let binary = folder.join("core.bin");
    std::fs::write(&binary, [0x7f, b'E', b'L', b'F', 0, 0, 1, 2]).unwrap();
    let read = rig.read(&at(&binary, "")).await;
    assert_eq!((read["binary"].as_bool(), read.get("text")), (Some(true), None), "{read}");

    // Taken off, it is read no more.
    let (status, gone) = rig
        .call(
            Method::DELETE,
            &format!("/api/machine/folders?folder={}", url_encoded(&folder.to_string_lossy())),
            Some(&rig.token),
            None,
        )
        .await;
    assert_eq!((status, &gone["folders"]), (StatusCode::OK, &json!([])), "{gone}");
    assert_eq!(rig.get(&at(&log, "")).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_path_outside_the_folders_up_by_dots_or_through_a_link_out_is_refused_saying_why() {
    let rig = &Rig::new().await;
    let (folder, log) = runs(rig, 10);
    allow(rig, &folder, None).await;
    let elsewhere = rig.dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("secret.txt"), "not to be read\n").unwrap();

    let refused = |path: String, status: StatusCode, words: &'static str| async move {
        let (got, answer) = rig.get(&at(Path::new(&path), "")).await;
        assert_eq!(got, status, "{path}: {answer}");
        assert!(said(&answer).contains(words), "{path}: {answer}");
        assert!(!answer.to_string().contains("not to be read"), "{answer}");
    };
    let outside = elsewhere.join("secret.txt").to_string_lossy().to_string();
    refused(outside, StatusCode::FORBIDDEN, "is in no folder whose files this factory reads").await;
    // Up and out by `..`, and up and back in: neither is said whole.
    let up = format!("{}/../elsewhere/secret.txt", folder.to_string_lossy());
    refused(up, StatusCode::FORBIDDEN, "goes up a folder by `..`").await;
    let back = format!("{}/../runs/run.log", folder.to_string_lossy());
    refused(back, StatusCode::FORBIDDEN, "goes up a folder by `..`").await;
    refused("runs/run.log".into(), StatusCode::BAD_REQUEST, "is not a whole path").await;
    // A link in the folder that leads out of it.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(elsewhere.join("secret.txt"), folder.join("out.log")).unwrap();
        let link = folder.join("out.log").to_string_lossy().to_string();
        refused(link, StatusCode::FORBIDDEN, "is a link that leads out of").await;
        // One that leads to a file of the folder is read where it leads.
        std::os::unix::fs::symlink(&log, folder.join("same.log")).unwrap();
        let same = rig.read(&at(&folder.join("same.log"), "")).await;
        assert!(same["text"].as_str().unwrap().contains("line 00009"), "{same}");
    }
    let missing = folder.join("never.log").to_string_lossy().to_string();
    refused(missing, StatusCode::NOT_FOUND, "there is no file at").await;

    // Nor is a folder said that holds the factory's own data, or is in it.
    for kept in [rig.dir.clone(), rig.dir.join("data")] {
        let body = json!({ "folder": kept.to_string_lossy() });
        let (status, answer) =
            rig.call(Method::PUT, "/api/machine/folders", Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
        assert!(said(&answer).contains("this factory's own data"), "{answer}");
    }
    assert_eq!(rig.read("/api/machine/folders").await["folders"].as_array().unwrap().len(), 1);
}

/// Somebody invited who does not manage the factory: their session's token.
async fn member(rig: &Rig) -> String {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    grace["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_folder_is_read_by_whoever_its_reader_takes_and_said_only_by_whoever_manages_the_factory_elevated()
{
    let rig = &Rig::new().await;
    let (folder, log) = runs(rig, 10);
    let grace = member(rig).await;
    let reads = key(rig, &["records:read"]).await;

    // Saying it takes confirming it's you, and managing the factory.
    let body = json!({ "folder": folder.to_string_lossy() });
    let (status, unconfirmed) = rig.unelevated(Method::PUT, "/api/machine/folders", Some(body.clone())).await;
    assert_eq!((status, unconfirmed["error"]["kind"].as_str()), (StatusCode::FORBIDDEN, Some("elevate")));
    let (status, answer) = rig.call(Method::PUT, "/api/machine/folders", Some(&grace), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert_eq!(read_as(rig, &grace, "/api/machine/folders").await.0, StatusCode::FORBIDDEN);

    // Read by whoever manages the factory where nobody is said.
    allow(rig, &folder, None).await;
    let (status, refused) = read_as(rig, &reads, &at(&log, "")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("are read by whoever holds `admin`"), "{refused}");
    assert!(said(&refused).contains("ask whoever manages the factory"), "{refused}");

    // A scope: whoever holds it reads, and whoever does not, not.
    allow(rig, &folder, Some("records:read")).await;
    assert_eq!(read_as(rig, &reads, &at(&log, "")).await.0, StatusCode::OK);
    let boardish = key(rig, &["board:read"]).await;
    assert_eq!(read_as(rig, &boardish, &at(&log, "")).await.0, StatusCode::FORBIDDEN);

    // A group: its members read, whatever they hold, and nobody else by it.
    let testers = rig.send("/api/groups", json!({ "name": "Testers", "holds": [] })).await;
    let id = testers["group"]["id"].as_str().unwrap().to_string();
    allow(rig, &folder, Some("group:Testers")).await;
    assert_eq!(rig.read("/api/machine/folders").await["folders"][0]["reader"], format!("group:{id}"));
    let (status, refused) = read_as(rig, &grace, &at(&log, "")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("the members of the group"), "{refused}");
    assert_eq!(read_as(rig, &reads, &at(&log, "")).await.0, StatusCode::FORBIDDEN);
    rig.send(&format!("/api/groups/{id}/members"), json!({ "who": "grace@example.com" })).await;
    let (status, read) = read_as(rig, &grace, &at(&log, "")).await;
    assert_eq!(status, StatusCode::OK, "{read}");

    // Nothing that is no scope, nor a group that is not there.
    for reader in ["nonsense:read", "group:nobody"] {
        let body = json!({ "folder": folder.to_string_lossy(), "reader": reader });
        let (status, answer) =
            rig.call(Method::PUT, "/api/machine/folders", Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{reader}: {answer}");
    }
}

#[tokio::test]
async fn a_file_followed_is_told_of_its_size_as_lines_are_added_and_only_while_it_is_read() {
    let rig = &Rig::new().await;
    let (folder, log) = runs(rig, 3);
    allow(rig, &folder, None).await;
    let size = std::fs::metadata(&log).unwrap().len();
    let path = log.to_string_lossy().to_string();
    let follow = format!("{}/api/machine/follow?path={}", rig.url, url_encoded(&path));
    let mut stream = crate::client().get(&follow).bearer_auth(&rig.token).send().await.unwrap();
    assert_eq!(stream.status(), StatusCode::OK);
    let mut heard = String::new();
    assert_eq!(next_size(&mut stream, &mut heard).await, size);

    // A line written by another program is told, by its size, and read from where the page was.
    let mut file = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
    file.write_all(b"line 00003 written as the run went on\n").unwrap();
    file.flush().unwrap();
    let grown = next_size(&mut stream, &mut heard).await;
    assert!(grown > size, "{grown}");
    let more = rig.read(&at(&log, &format!("&from={size}"))).await;
    assert_eq!(more["text"], "line 00003 written as the run went on\n");

    // Taken off the list, what follows it is told nothing more and ends.
    let gone = format!("/api/machine/folders?folder={}", url_encoded(&folder.to_string_lossy()));
    rig.call(Method::DELETE, &gone, Some(&rig.token), None).await;
    file.write_all(b"line 00004 nobody is told of\n").unwrap();
    file.flush().unwrap();
    crate::soon("the stream to end", async {
        while let Some(chunk) = stream.chunk().await.unwrap() {
            assert!(!String::from_utf8_lossy(&chunk).contains("size"), "told after it was taken off");
        }
    })
    .await;

    // And a follower that may not read it is not let in at all.
    let reads = key(rig, &["records:read"]).await;
    let refused = crate::client().get(&follow).bearer_auth(&reads).send().await.unwrap();
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
}

/// The size the stream says next, from what it said that was not read yet.
async fn next_size(stream: &mut reqwest::Response, heard: &mut String) -> u64 {
    crate::soon("the file's size told", async {
        loop {
            if let Some(at) = heard.find("data:")
                && let Some(end) = heard[at..].find('\n')
            {
                let said: Value = serde_json::from_str(heard[at + 5..at + end].trim()).unwrap();
                heard.replace_range(..at + end, "");
                return said["size"].as_u64().unwrap();
            }
            let chunk = stream.chunk().await.unwrap().expect("the stream goes on");
            heard.push_str(&String::from_utf8_lossy(&chunk));
        }
    })
    .await
}

#[tokio::test]
async fn a_text_column_is_said_to_name_a_file_and_that_outlives_its_table_declared_again() {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let tables = "blueprint: runs
permissions: [projects, board]
steps:
  runs:
    do: collection.ensure
    with:
      name: runs
      fields:
        title: { type: text, required: true }
        log: { type: text, file: true }
        printed: { type: text }
        seconds: { type: number }
";
    let apply =
        |source: String| rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true }));
    let applied = apply(tables.to_string()).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let field = |table: &Value, name: &str| {
        table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
    };
    let table = || async {
        let all = rig.read("/api/collections?project=shop").await;
        all["collections"].as_array().unwrap().iter().find(|one| one["name"] == "runs").cloned().unwrap()
    };
    assert_eq!(field(&table().await, "log")["file"], true);

    // Said of another column by whoever may save a view, and taken back.
    let printed = "/api/collections/shop/runs/fields/printed";
    let changed = rig.call(Method::PATCH, printed, Some(&rig.token), Some(json!({ "file": true }))).await;
    assert_eq!(changed.0, StatusCode::OK, "{}", changed.1);
    assert_eq!(field(&table().await, "printed")["file_chosen"], true);
    let log = "/api/collections/shop/runs/fields/log";
    rig.call(Method::PATCH, log, Some(&rig.token), Some(json!({ "file": false }))).await;
    assert_eq!(field(&table().await, "log")["file_chosen"], false);

    // What was chosen stands as the table is declared again (with a column more, so that it is).
    let more = tables.replace(
        "        seconds: { type: number }\n",
        "        seconds: { type: number }\n        notes: { type: text }\n",
    );
    let applied = apply(more).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let again = table().await;
    assert!(again["fields"].as_array().unwrap().iter().any(|one| one["name"] == "notes"), "{again}");
    assert_eq!(
        (field(&again, "printed")["file_chosen"].as_bool(), field(&again, "log")["file_chosen"].as_bool()),
        (Some(true), Some(false))
    );

    // Words alone say where a file is.
    let seconds = "/api/collections/shop/runs/fields/seconds";
    let (status, refused) =
        rig.call(Method::PATCH, seconds, Some(&rig.token), Some(json!({ "file": true }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("only words (a `text`) say where a file is"), "{refused}");
    // Nor by whoever may not save a view of it.
    let reader = key(rig, &["records:read"]).await;
    let (status, _) = rig.call(Method::PATCH, printed, Some(&reader), Some(json!({ "file": null }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
