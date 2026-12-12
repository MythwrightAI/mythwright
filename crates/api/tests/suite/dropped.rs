//! A file brought into a project from somewhere else, pasted into a
//! document or dropped on a folder (`POST /api/projects/{id}/files`): kept
//! under the name it came with made safe, never over anything, said once
//! as it is written, read back as what its name says it is, and kept
//! private with the folder it is put in.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A library of the project's documents, and a person's days, which are theirs alone.
const LIBRARIES: &str = r#"
blueprint: libraries
permissions: [projects]
steps:
  docs:
    do: collection.ensure
    with:
      name: docs
      store: documents
      at: docs
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
      history: { record.created: "{actor} wrote it", record.updated: "{actor} changed its {changed}" }
  days:
    do: collection.ensure
    with:
      name: days
      store: documents
      at: notes/days
      reads: private:journal
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
      history: { record.created: "{actor} wrote it", record.updated: "{actor} changed its {changed}" }
"#;

/// The first bytes of a PNG and a few more: what it is, is what its name says.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDRpicture";

/// Text as it is written in an address.
fn written(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "helper", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

/// The project `shop` with both libraries, and a document in each.
async fn shop(rig: &Rig) -> std::path::PathBuf {
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "source": LIBRARIES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for (path, content) in [
        ("docs/guides/install.md", "# Installing it\n\nFirst the till.\n"),
        ("notes/days/2026-11-14.md", "# Saturday\n\nThe marmalade is under the stairs.\n"),
    ] {
        let written = Some(json!({ "path": path, "content": content }));
        let (status, answer) =
            rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), written).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    }
    std::path::PathBuf::from(project["path"].as_str().unwrap())
}

/// Brings `bytes` into `folder` of `shop` as `name`, said to be `media`, with `token`.
async fn bring(
    rig: &Rig,
    token: &str,
    folder: &str,
    name: &str,
    media: Option<&str>,
    bytes: &[u8],
) -> (StatusCode, Value) {
    let mut asked = rig
        .client
        .post(format!(
            "{}/api/projects/shop/files?folder={}&name={}",
            rig.url,
            written(folder),
            written(name)
        ))
        .bearer_auth(token)
        .body(bytes.to_vec());
    if let Some(media) = media {
        asked = asked.header("content-type", media);
    }
    let answer = asked.send().await.unwrap();
    let status = answer.status();
    (status, answer.json().await.unwrap_or(Value::Null))
}

/// A file of `shop` as it is handed over, with `token` and what else is said: its status, the headers asked for, and its bytes.
async fn raw(
    rig: &Rig,
    token: &str,
    path: &str,
    range: Option<&str>,
    headers: &[&str],
) -> (StatusCode, Vec<String>, Vec<u8>) {
    let mut asked = rig
        .client
        .get(format!("{}/api/projects/shop/raw?path={}", rig.url, written(path)))
        .bearer_auth(token);
    if let Some(range) = range {
        asked = asked.header("range", range);
    }
    let answer = asked.send().await.unwrap();
    let said = headers
        .iter()
        .map(|name| {
            answer.headers().get(*name).and_then(|value| value.to_str().ok()).unwrap_or_default().to_string()
        })
        .collect();
    (answer.status(), said, answer.bytes().await.unwrap().to_vec())
}

#[tokio::test]
async fn a_file_brought_in_is_kept_under_a_safe_name_of_its_own_and_never_over_anything_there() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let beside = "docs/guides/install";
    let mut follow = rig.follow("project.file.changed");

    // A picture pasted into a document goes in the folder beside it, made where it is not there yet.
    let (status, first) =
        bring(&rig, &rig.token, beside, "Map of the coast.png", Some("image/png"), PNG).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["path"], "docs/guides/install/Map-of-the-coast.png", "{first}");
    assert_eq!(
        (first["name"].as_str(), first["shown"].as_str()),
        (Some("Map-of-the-coast.png"), Some("picture"))
    );
    assert_eq!(
        (first["media"].as_str(), first["size"].as_u64()),
        (Some("image/png"), Some(PNG.len() as u64))
    );
    assert_eq!(std::fs::read(dir.join("docs/guides/install/Map-of-the-coast.png")).unwrap(), PNG);

    // It is said once, as it is written, by whoever brought it.
    let said = crate::soon("the file said to be added", async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["path"] == "docs/guides/install/Map-of-the-coast.png" {
                return event;
            }
        }
    })
    .await;
    assert_eq!(said.data["change"], "added", "{:?}", said.data);
    assert!(
        said.source.actor.as_deref().is_some_and(|actor| actor.starts_with("user:")),
        "{:?}",
        said.source
    );

    // Brought again under the same name, it is the next number, and the first is as it was.
    let (_, second) =
        bring(&rig, &rig.token, beside, "Map of the coast.png", Some("image/png"), b"another").await;
    assert_eq!(second["path"], "docs/guides/install/Map-of-the-coast-2.png", "{second}");
    let (_, third) =
        bring(&rig, &rig.token, beside, "Map of the coast.png", Some("image/png"), b"a third").await;
    assert_eq!(third["path"], "docs/guides/install/Map-of-the-coast-3.png", "{third}");
    assert_eq!(std::fs::read(dir.join("docs/guides/install/Map-of-the-coast.png")).unwrap(), PNG);

    // Each kind as its name says, whatever the request said; a name with none is given its kind's.
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#333"/></svg>"##;
    type Case<'a> = (&'a str, Option<&'a str>, &'a [u8], &'a str, &'a str);
    let cases: &[Case] = &[
        // (the name it came with, what the request said, what it holds, what it is called, how it is shown)
        ("", Some("image/webp"), b"RIFF....WEBP", "picture.webp", "picture"),
        ("drawing.svg", Some("image/png"), svg, "drawing.svg", "picture"),
        ("scripted.svg", None, b"<svg onload=\"alert(1)\"></svg>", "scripted.svg", "file"),
        ("../../../outside.pdf", Some("application/pdf"), b"%PDF-1.7", "outside.pdf", "pdf"),
        ("Walk on the shore.MP4", None, b"....ftypisom", "Walk-on-the-shore.mp4", "video"),
        ("gulls.mp3", None, b"ID3", "gulls.mp3", "sound"),
        ("sources.zip", None, b"PK\x03\x04", "sources.zip", "file"),
        ("page.html", Some("text/html"), b"<script>parent.ran = 1</script>", "page.html", "file"),
    ];
    for (name, media, bytes, called, shown) in cases {
        let (status, answer) = bring(&rig, &rig.token, beside, name, *media, bytes).await;
        assert_eq!(status, StatusCode::OK, "{name}: {answer}");
        assert_eq!(answer["path"], format!("{beside}/{called}"), "{name}: {answer}");
        assert_eq!(answer["shown"], *shown, "{name}: {answer}");
    }
    assert!(!dir.join("outside.pdf").exists() && !dir.parent().unwrap().join("outside.pdf").exists());

    // Read back as what its name says it is, never guessed, and nothing in it run or fetched.
    let asked = ["content-type", "x-content-type-options", "content-security-policy", "accept-ranges"];
    let (status, said, bytes) =
        raw(&rig, &rig.token, "docs/guides/install/Map-of-the-coast.png", None, &asked).await;
    assert_eq!((status, bytes.as_slice()), (StatusCode::OK, PNG));
    assert_eq!(&said[..2], ["image/png", "nosniff"]);
    assert!(said[2].starts_with("sandbox") && said[2].contains("default-src 'none'"), "{said:?}");
    assert_eq!(said[3], "bytes");
    let (_, said, _) = raw(&rig, &rig.token, "docs/guides/install/page.html", None, &asked).await;
    assert_eq!(said[0], "application/octet-stream", "{said:?}");
    // A PDF is opened by the browser's own viewer, which opens none that is sandboxed; it still fetches nothing.
    let (_, said, _) = raw(&rig, &rig.token, "docs/guides/install/outside.pdf", None, &asked).await;
    assert_eq!(said[0], "application/pdf");
    assert!(!said[2].contains("sandbox") && said[2].contains("default-src 'none'"), "{said:?}");
    // And a part of a video, asked for, as a player asks while it is played from somewhere in the middle.
    let (status, said, bytes) = raw(
        &rig,
        &rig.token,
        "docs/guides/install/Walk-on-the-shore.mp4",
        Some("bytes=4-"),
        &["content-range", "content-type"],
    )
    .await;
    assert_eq!((status, bytes.as_slice()), (StatusCode::PARTIAL_CONTENT, b"ftypisom".as_slice()));
    assert_eq!(said, ["bytes 4-11/12", "video/mp4"]);

    // Listed with the project's files, in the folder beside the document, which is no document of the library.
    let tree = rig.read("/api/projects/shop/tree").await;
    let paths: Vec<&str> =
        tree["entries"].as_array().unwrap().iter().filter_map(|entry| entry["path"].as_str()).collect();
    assert!(
        paths.contains(&"docs/guides/install/Map-of-the-coast-2.png")
            && paths.contains(&"docs/guides/install"),
        "{paths:?}"
    );
    let docs = rig.read("/api/collections/shop/docs/records").await;
    assert!(!docs.to_string().contains(".png"), "{docs}");

    // A document brought into the library is one of its documents, written by whoever brought it.
    let (_, notes) =
        bring(&rig, &rig.token, "docs", "Release notes.md", None, b"# Release notes\n\nThe first.\n").await;
    assert_eq!(notes["path"], "docs/Release-notes.md", "{notes}");
    // A history is written by its keeper as it reads the journal, after the answer: its line is waited for.
    rig.event("collection.history", |event| event.data["record"] == "shop-docs:Release-notes").await;
    let history = rig.read("/api/records/shop-docs:Release-notes/history").await;
    assert!(history.to_string().contains("wrote it"), "{history}");

    // Refused: nothing in it, a folder that leads out or is never listed, a name that is a folder there.
    let (status, answer) = bring(&rig, &rig.token, beside, "empty.png", Some("image/png"), b"").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer["error"]["message"].as_str().unwrap().contains("nothing in `empty.png`"), "{answer}");
    let (status, answer) = bring(&rig, &rig.token, "../elsewhere", "a.png", None, PNG).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    let (status, answer) = bring(&rig, &rig.token, "docs/node_modules", "a.png", None, PNG).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer["error"]["message"].as_str().unwrap().contains("never listed"), "{answer}");
    // By whoever may only read the project's files.
    let reader = key(&rig, &["projects:read", "records:read"]).await;
    let (status, answer) = bring(&rig, &reader, beside, "a.png", None, PNG).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
}

#[tokio::test]
async fn a_file_brought_in_past_what_the_daemon_takes_is_refused_as_too_large_and_the_most_is_said() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let meta = rig.read("/api/meta").await;
    let most = studio::projects::MAX_RAW_BYTES;
    assert_eq!(meta["most_file_bytes"].as_u64(), Some(most), "{meta}");
    // And what is attached is said as well, for whoever attaches many at once (card 1184).
    assert_eq!(
        meta["most_attachment_bytes"].as_u64(),
        Some(studio::attachments::MAX_ATTACHMENT_BYTES as u64),
        "{meta}"
    );
    assert_eq!(
        meta["most_per_message"].as_u64(),
        Some(studio::attachments::MAX_PER_MESSAGE as u64),
        "{meta}"
    );
    let (status, _) =
        bring(&rig, &rig.token, "docs", "huge.png", Some("image/png"), &vec![7u8; most as usize + 1]).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    // As large as it may be, it is taken.
    let (status, answer) =
        bring(&rig, &rig.token, "docs", "large.png", Some("image/png"), &vec![7u8; most as usize]).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["size"].as_u64(), Some(most));
}

#[tokio::test]
async fn a_picture_of_a_document_kept_private_is_read_only_by_whoever_reads_the_documents_in_every_way() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let helper = key(&rig, kernel::principal::AGENT_SCOPES).await;
    let day = "notes/days/2026-11-14";
    let mut follow = rig.follow("project.file.changed");

    // The owner brings a picture and a note into the folder beside the day.
    let (status, picture) = bring(&rig, &rig.token, day, "stairs.png", Some("image/png"), PNG).await;
    assert_eq!(status, StatusCode::OK, "{picture}");
    let (status, note) =
        bring(&rig, &rig.token, day, "list.txt", Some("text/plain"), b"quince jelly, kept apart").await;
    assert_eq!(status, StatusCode::OK, "{note}");
    let picture = picture["path"].as_str().unwrap().to_string();
    assert_eq!(picture, "notes/days/2026-11-14/stairs.png");
    crate::soon("the note said to be added", async {
        while follow.next().await.unwrap().data["path"] != "notes/days/2026-11-14/list.txt" {}
    })
    .await;
    let refused = |status: StatusCode, body: &Value, what: &str| {
        assert_eq!(status, StatusCode::FORBIDDEN, "{what}: {body}");
        assert!(body.to_string().contains("kept private"), "{what}: {body}");
    };

    // Not put there by whoever may not read the days.
    let (status, answer) = bring(&rig, &helper, day, "planted.png", Some("image/png"), PNG).await;
    refused(status, &answer, "bringing one in");
    // Not listed, not read as it is, nor as text, nor whether it is there.
    let (_, tree) = rig.call(Method::GET, "/api/projects/shop/tree", Some(&helper), None).await;
    assert!(!tree.to_string().contains("stairs.png") && !tree.to_string().contains("list.txt"), "{tree}");
    let (status, _, bytes) = raw(&rig, &helper, &picture, None, &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_ne!(bytes, PNG);
    let (status, body) = rig
        .call(Method::GET, &format!("/api/projects/shop/file?path={picture}&head"), Some(&helper), None)
        .await;
    refused(status, &body, "whether it is there");
    // Nor as the library's pages, where the picture is beside its page.
    let (status, _) =
        rig.call(Method::GET, "/library/shop/days/2026-11-14/stairs.png", Some(&helper), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // Nor found by searching.
    rig.node().app.studio.search.catch_up().await.unwrap();
    let (_, hits) = rig.call(Method::GET, "/api/search?q=quince", Some(&helper), None).await;
    assert!(!hits.to_string().contains("list.txt"), "{hits}");
    let found = rig.read("/api/search?q=quince").await;
    assert!(found.to_string().contains("notes/days/2026-11-14/list.txt"), "{found}");
    // Nor heard of as it was written.
    let topics = "/api/events/recent?topics=project.file.changed&limit=100";
    let (_, heard) = rig.call(Method::GET, topics, Some(&helper), None).await;
    assert!(!heard.to_string().contains("stairs.png"), "{heard}");
    assert!(heard.to_string().contains("docs/guides/install.md"), "the helper hears of the rest: {heard}");
    assert!(rig.read(topics).await.to_string().contains("stairs.png"));

    // Whoever holds what the days are kept under reads it as the owner does, as a page's picture too.
    let holds: Vec<&str> =
        kernel::principal::AGENT_SCOPES.iter().copied().chain(["private:journal"]).collect();
    let trusted = key(&rig, &holds).await;
    let (status, _, bytes) = raw(&rig, &trusted, &picture, None, &[]).await;
    assert_eq!((status, bytes.as_slice()), (StatusCode::OK, PNG));
    let served = rig
        .client
        .get(format!("{}/library/shop/days/2026-11-14/stairs.png", rig.url))
        .bearer_auth(&trusted)
        .send()
        .await
        .unwrap();
    assert_eq!(served.status(), StatusCode::OK);
    assert_eq!(served.bytes().await.unwrap().as_ref(), PNG);
}
