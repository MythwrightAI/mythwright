//! A profile started over (`profile reset`, card 634): asked twice, its
//! running daemon stopped, and its data folder put aside, dated, beside
//! where it was; never the factory the command is asked of, and nothing
//! done where either answer is not given.
//!
//! Unix's alone: its factories are the real program as processes of their
//! own (`profiles::Home`), each stopped by a signal sent it.
#![cfg(unix)]

use std::process::Stdio;

use tokio::io::AsyncWriteExt;

use crate::profiles::Home;
use crate::{Ran, soon};

/// `profile reset <name>` as typed in a terminal, `answers` what is typed
/// at each of its questions, a line each; `more` before the command's own
/// words.
async fn reset(home: &Home, more: &[&str], name: &str, answers: &str) -> Ran {
    let args: Vec<&str> = more.iter().copied().chain(["profile", "reset", name]).collect();
    let mut command = home.command(&args);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut typed = child.stdin.take().unwrap();
    typed.write_all(answers.as_bytes()).await.unwrap();
    drop(typed);
    let output = soon("`profile reset`", child.wait_with_output()).await.unwrap();
    Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_profile_started_over_is_asked_twice_stopped_and_its_folder_put_aside_and_never_the_one_asked() {
    let home = Home::new("startedover");
    let mut prod = home.start(&["--profile", "prod"]).await;
    let mut dev = home.start(&["--profile", "dev1"]).await;
    let data = home.data_of("dev1");

    // Not the factory the command is asked of.
    let asked = reset(&home, &["--profile", "dev1"], "dev1", "dev1\nyes\n").await;
    assert_ne!(asked.code, 0, "{}", asked.out);
    assert!(asked.err.contains("cannot start itself over"), "{}", asked.err);
    // Not where its name is not typed back, nor where it is not yes.
    let wrong = reset(&home, &[], "dev1", "prod\nyes\n").await;
    assert!(wrong.code != 0 && wrong.err.contains("nothing was done"), "{}", wrong.err);
    let unsure = reset(&home, &[], "dev1", "dev1\nno\n").await;
    assert!(unsure.code != 0 && unsure.err.contains("nothing was done"), "{}", unsure.err);
    assert!(home.run(&["--profile", "dev1", "status"]).await.ok().contains("(dev1) on "), "still running");

    // Typed back and yes: stopped, and its folder put aside, whole.
    let done = reset(&home, &["--json"], "dev1", "dev1\nyes\n").await;
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    let said: serde_json::Value = serde_json::from_str(done.out.trim()).unwrap();
    let aside = std::path::PathBuf::from(said["aside"].as_str().unwrap());
    soon("its daemon to have stopped", dev.child.wait()).await.unwrap();
    assert!(!data.exists(), "its folder is no longer where it was");
    assert_eq!(aside.parent(), data.parent());
    assert!(aside.join("journal.db").is_file(), "nothing of it deleted");
    // The other is as it was.
    assert!(home.run(&["--profile", "prod", "status"]).await.ok().contains("(prod) on "));
    prod.stop().await;

    // Started again, it is a first start on a folder of its own.
    let mut again = home.start(&["--profile", "dev1"]).await;
    assert!(data.join("journal.db").is_file());
    again.stop().await;
}
