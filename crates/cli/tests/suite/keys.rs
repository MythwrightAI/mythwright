//! A key withdrawn from the terminal stops what it applied, unless it is
//! told to leave it (`key revoke <id> [--leave]`), and a key rolled is the
//! same key with another secret (`key roll <id>`), held by the real binary.

use std::process::Stdio;

use serde_json::Value;
use tokio::io::AsyncWriteExt;

use crate::{Ran, Rig, command_in, soon};

/// A behaviour called `name` that stays, listening, once it is applied.
fn stays(name: &str) -> String {
    format!(
        "blueprint: {name}\non:\n  heard:\n    event: channel.message\n    steps:\n      again: {{ do: emit, with: {{ topic: {name}.heard }} }}\n"
    )
}

/// A key that holds less than its maker: its id and its token.
async fn key(rig: &Rig, name: &str) -> (String, String) {
    let made =
        rig.run(&["key", name, "--scope", "blueprints", "--scope", "channels", "--scope", "emit"]).await.ok();
    let token = made.lines().next().unwrap().to_string();
    let listed: Value = serde_json::from_str(&rig.run(&["keys", "--json"]).await.ok()).unwrap();
    let id = listed["credentials"].as_array().unwrap().iter().find(|one| one["name"] == name).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    (id, token)
}

/// The ids of the instances that are alive.
async fn alive(rig: &Rig) -> Vec<String> {
    let listed: Value = serde_json::from_str(&rig.run(&["processes", "--json"]).await.ok()).unwrap();
    let all = listed["instances"].as_array().or(listed.as_array()).cloned().unwrap_or_default();
    all.iter().map(|one| one["id"].as_str().unwrap().to_string()).collect()
}

/// Applies a behaviour called `name` that stays, as `token`: the instance.
async fn applied(rig: &Rig, token: &str, name: &str) -> String {
    let file = rig.dir.join(format!("{name}.bp"));
    std::fs::write(&file, stays(name)).unwrap();
    let before = alive(rig).await;
    rig.run(&["apply", file.to_str().unwrap(), "--token", token]).await.ok();
    let after = alive(rig).await;
    after.into_iter().find(|one| !before.contains(one)).expect("it to be alive")
}

#[tokio::test]
async fn a_key_revoked_from_the_terminal_stops_what_it_applied_unless_told_to_leave_it() {
    let rig = Rig::signed_in().await;
    let (left_id, left_token) = key(&rig, "left").await;
    let (stopped_id, stopped_token) = key(&rig, "stopped").await;
    let by_left = applied(&rig, &left_token, "one").await;
    let by_stopped = applied(&rig, &stopped_token, "two").await;

    let said = rig.run(&["key", "revoke", &left_id, "--leave"]).await.ok();
    assert!(
        said.contains("`left` is withdrawn") && said.contains("still running") && said.contains(&by_left),
        "{said}"
    );
    assert!(alive(&rig).await.contains(&by_left), "it was left as it was told to be");
    assert_ne!(rig.run(&["whoami", "--token", &left_token]).await.code, 0, "the key is somebody's still");

    let said = rig.run(&["key", "revoke", &stopped_id]).await.ok();
    assert!(said.contains("What it applied was stopped") && said.contains(&by_stopped), "{said}");
    let still = alive(&rig).await;
    assert!(!still.contains(&by_stopped) && still.contains(&by_left), "{still:?}");
}

#[tokio::test]
async fn a_key_rolled_from_the_terminal_has_another_secret_and_what_it_applied_goes_on() {
    let rig = Rig::signed_in().await;
    let (id, old) = key(&rig, "rolled").await;
    let by_key = applied(&rig, &old, "kept").await;

    // A key may roll itself.
    let said = rig.run(&["key", "roll", &id, "--token", &old]).await.ok();
    let new = said.trim_end().to_string();
    assert!(new.starts_with("key_") && new != old && !new.contains('\n'), "{said}");
    assert_ne!(rig.run(&["whoami", "--token", &old]).await.code, 0, "the old secret still works");
    assert_eq!(rig.run(&["whoami", "--token", &new]).await.code, 0);
    assert!(alive(&rig).await.contains(&by_key), "what it applied was stopped as it was rolled");
    let help = rig.run(&["help", "key"]).await.ok();
    assert!(help.contains("key roll <id>") && help.contains("--leave"), "{help}");
}

/// `secret set <name>` from the terminal, given `given` on standard input.
async fn set(rig: &Rig, name: &str, given: &str) -> Ran {
    let mut command = command_in(&rig.dir, &rig.url, &["secret", "set", name]);
    let mut child =
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(given.as_bytes()).await.unwrap();
    let output = soon("`secret set` to end", child.wait_with_output()).await.unwrap();
    Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// What the factory keeps as the secret `name`, if anything.
fn kept(rig: &Rig, name: &str) -> Option<String> {
    rig.node.as_ref().unwrap().app.hosting.secrets().unwrap().get(name).ok()
}

#[tokio::test]
async fn a_key_made_into_a_pipe_is_one_line_that_is_the_key_and_what_is_said_of_it_goes_to_standard_error() {
    let rig = Rig::signed_in().await;
    let made = rig.run(&["key", "ci", "--scope", "board:read"]).await;
    assert_eq!(made.code, 0, "{}", made.err);
    let token = made.out.strip_suffix('\n').expect("a line's end after the key");
    assert!(token.starts_with("key_") && !token.contains('\n'), "{:?}", made.out);
    assert!(made.err.contains("shown once") && made.err.contains("It holds: board:read"), "{}", made.err);
    assert_eq!(rig.run(&["whoami", "--token", token]).await.code, 0, "the line is not the key");

    let listed: Value = serde_json::from_str(&rig.run(&["keys", "--json"]).await.ok()).unwrap();
    let id = listed["credentials"].as_array().unwrap().iter().find(|one| one["name"] == "ci").unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let rolled = rig.run(&["key", "roll", &id]).await;
    assert_eq!(rolled.code, 0, "{}", rolled.err);
    let new = rolled.out.strip_suffix('\n').expect("a line's end after the key");
    assert!(new.starts_with("key_") && !new.contains('\n') && new != token, "{:?}", rolled.out);
    assert!(rolled.err.contains("shown once"), "{}", rolled.err);

    let help = rig.run(&["help", "key"]).await.ok();
    assert!(help.contains("the key alone and a line's"), "{help}");
}

#[tokio::test]
async fn a_secret_of_three_lines_on_standard_input_is_refused_and_not_kept() {
    let rig = Rig::signed_in().await;
    let given = "key_abc\nThis is shown once. Keep it somewhere safe.\nIt holds: emit\n";
    let refused = set(&rig, "insights", given).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(
        refused.err.contains("holds 3 lines; a secret is one line: give it the key alone")
            && refused.err.contains("| head -1"),
        "{}",
        refused.err
    );
    assert_eq!(kept(&rig, "insights"), None, "three lines were kept");

    let help = rig.run(&["help", "secret"]).await.ok();
    assert!(help.contains("more than one line that"), "{help}");
}

#[tokio::test]
async fn a_secret_with_one_line_end_after_it_is_kept_without_it() {
    let rig = Rig::signed_in().await;
    set(&rig, "insights", "key_abc\n").await.ok();
    assert_eq!(kept(&rig, "insights").as_deref(), Some("key_abc"));
}
