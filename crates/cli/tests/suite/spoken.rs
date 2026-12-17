//! What `post` says is what it was given: new lines from standard input,
//! and a backslash and `n` left as those two characters.

use std::process::Stdio;

use tokio::io::AsyncWriteExt;

use crate::{Rig, command_in, soon};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_message_read_from_standard_input_keeps_its_lines_and_its_backslashes() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "orchard"]).await.ok();

    let mut command = command_in(&rig.dir, &rig.url, &["post", "orchard", "-"]);
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"first line\n\nsplit on \\n only\n").await.unwrap();
    drop(input);
    assert!(soon("`post orchard -`", child.wait()).await.unwrap().success());
    rig.run(&["post", "orchard", r"a\nb"]).await.ok();

    let read = rig.run(&["read", "orchard", "--json"]).await.ok();
    let read: serde_json::Value = serde_json::from_str(&read).unwrap();
    let said: Vec<&str> =
        read["messages"].as_array().unwrap().iter().filter_map(|one| one["body"].as_str()).collect();
    assert_eq!(said, ["first line\n\nsplit on \\n only", r"a\nb"]);
}
