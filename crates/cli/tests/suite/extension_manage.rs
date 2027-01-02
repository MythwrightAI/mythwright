//! A package made beside a scratch installation. Its only program marks
//! each start and answers the model question, so even one extra start shows.
#![cfg(unix)]

use crate::places::{PROGRAM, Started, copied};
use serde_json::Value;
use std::os::unix::fs::PermissionsExt;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn inspecting_starts_nothing_and_an_off_extension_stays_installed() {
    let (_made, app) = copied("managed");
    let folder = app.join("extensions/sample");
    std::fs::create_dir_all(&folder).unwrap();
    let marker = app.join("started");
    let program = app.join("sample-tool");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\necho start >> '{}'\necho '{{\"models\":[{{\"id\":\"basic\"}}]}}'\n",
            marker.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let manifest = folder.join("extension.yaml");
    let first = format!(
        r#"extension: sample
title: Sample
description: A test extension.
version: 1.0.0
agent:
  program: {}
  permissions: [read, edit]
  input: ${{ turn.prompt }}
  output:
    - reply: ${{ event.text }}
  wall:
    keeps: [".sample"]
    signin: [".sample/auth"]
  models:
    ask:
      args: ["models"]
      answer: ${{ line.models != null }}
      list: ${{ line.models }}
      id: ${{ model.id }}
actions:
  knock:
    description: Knock.
    args: ["knock"]
"#,
        program.display()
    );
    std::fs::write(&manifest, &first).unwrap();
    let copy = Started::from(&app.join(PROGRAM)).await;
    copy.register().await;
    copy.run(&["extension", "add", "sample"]).await;
    // Its model is named: left out, the program is asked for its default, which is a start.
    let helper = ["agent", "add", "helper", "--adapter", "sample", "--model", "basic", "--no-wall"];
    copy.run(&[&helper[..], &["--permission", "edit"]].concat()).await;
    let shown = copy.run(&["extension", "show", "sample"]).await;
    for part in [
        "Sample",
        "1.0.0",
        "came with the program",
        "sample-tool",
        "Actions",
        "sample.knock",
        "Blueprints",
        "Views",
        "Permissions",
        "Needs",
        "Settings",
        "helper",
        "Projects",
        "Triggers",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    let tried = copy.run(&["extension", "try", "sample"]).await;
    assert!(tried.contains("is here") && tried.contains("is missing"), "{tried}");
    assert!(!copy.run(&["extension", "list"]).await.contains("sample.knock"));
    assert!(copy.run(&["extension", "list", "--actions"]).await.contains("sample.knock"));
    let listed: Value = serde_json::from_str(&copy.run(&["extension", "list", "--json"]).await).unwrap();
    for key in [
        "name",
        "title",
        "version",
        "enabled",
        "program",
        "attention",
        "actions",
        "needs",
        "settings",
        "origin",
    ] {
        assert!(!listed["packages"][0][key].is_null(), "{key}: {listed}");
    }
    let set = copy.run(&["extension", "set", "sample", "actions=off"]).await;
    assert!(set.contains("actions=off"), "{set}");
    for wrong in ["wrong=on", "actions=maybe"] {
        let bad = copy.ran(&["extension", "set", "sample", wrong]).await;
        assert_ne!(bad.code, 0);
        assert!(bad.err.contains("actions"), "{}", bad.err);
    }
    copy.run(&["workspace", "create", "annex"]).await;
    copy.run(&["project", "create", "shop", "--bare", "--workspace", "annex"]).await;
    copy.run(&["extension", "off", "sample", "--workspace", "annex"]).await;
    let local = copy.run(&["extension", "show", "sample", "--project", "shop"]).await;
    assert!(local.contains("enabled=off"), "{local}");
    assert!(copy.run(&["extension", "show", "sample"]).await.contains("enabled=on"));
    copy.run(&["extension", "on", "sample", "--project", "shop"]).await;
    copy.run(&["extension", "off", "sample"]).await;
    for args in [&["agent", "try", "helper"][..], &["package", "models", "sample", "--fresh"]] {
        let refused = copy.ran(args).await;
        assert!(refused.code != 0 && refused.err.contains("is off"), "{}", refused.err);
    }
    assert!(copy.run(&["package", "list"]).await.contains("sample.knock"));
    assert!(!marker.exists());
    copy.run(&["extension", "on", "sample"]).await;
    assert!(copy.run(&["extension", "models", "sample", "--fresh"]).await.contains("basic"));
    assert_eq!(std::fs::read_to_string(marker).unwrap(), "start\n");
    std::fs::write(manifest, first.replace("read, edit", "read, edit, full").replace("1.0.0", "2.0.0"))
        .unwrap();
    let preview = copy.run(&["extension", "changes", "sample"]).await;
    assert!(preview.lines().next().unwrap().contains("full"), "{preview}");
    let refused = copy.ran(&["extension", "update", "sample"]).await;
    assert!(refused.err.contains("--accept-changes"), "{}", refused.err);
    assert!(copy.run(&["extension", "show", "sample"]).await.contains("1.0.0"));
    copy.run(&["extension", "update", "sample", "--accept-changes"]).await;
    let now = copy.run(&["extension", "show", "sample"]).await;
    assert!(now.contains("2.0.0") && now.contains("actions=off"), "{now}");
}
