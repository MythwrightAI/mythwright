//! A kept daemon stopped by `down`, whose stop goes on after it has said
//! yes (card 1333). The owner's factory was left down after an install:
//! `down` ended with the yes, the daemon went on stopping for longer than
//! whatever started it again waited, and the keeper (`up`), which ends
//! with its daemon and starts nothing, was taken for one that would start
//! it. Nothing in the log said when the stop was over.
//!
//! Here something holds the folder for as long as the test likes, as a
//! daemon still putting its databases away does: `down` is over only when
//! nothing has the folder, a fresh `up` started meanwhile says why its
//! daemon cannot start yet and goes on asking, and it answers once the
//! folder is let go.
//!
//! Linux's alone: the folder is held by a copy of the daemon's own lock,
//! taken as the system lets a program take another's (`pidfd_getfd`).
#![cfg(target_os = "linux")]

use std::os::fd::OwnedFd;
use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, BufReader};

use crate::daemon::{Daemon, alive, kept_by};
use crate::{command_in, soon};

/// A copy of the lock the daemon `pid` holds on its data folder, or
/// nothing where the system will not hand one over.
fn lock_of(pid: u32, data: &std::path::Path) -> Option<OwnedFd> {
    use rustix::process::{Pid, PidfdFlags, PidfdGetfdFlags, pidfd_getfd, pidfd_open};
    let lock = data.join("lock");
    let fd = std::fs::read_dir(format!("/proc/{pid}/fd"))
        .unwrap()
        .flatten()
        .find(|fd| std::fs::read_link(fd.path()).is_ok_and(|link| link == lock))
        .and_then(|fd| fd.file_name().to_str()?.parse::<i32>().ok())
        .expect("the daemon holds its folder's lock");
    let pidfd = pidfd_open(Pid::from_raw(pid as i32)?, PidfdFlags::empty()).ok()?;
    pidfd_getfd(&pidfd, fd, PidfdGetfdFlags::empty()).ok()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn down_is_over_when_the_stop_is_and_an_up_started_meanwhile_says_why_and_answers_once_it_is() {
    let mut daemon = Daemon::start("up").await;
    let keeper = daemon.child.id().unwrap();
    let kept = kept_by(keeper);
    let Some(held) = lock_of(kept, &daemon.dir.join("data")) else {
        println!("this system lets the test take nothing of its daemon's: the stop is not drawn out here");
        return;
    };

    let mut down = command_in(&daemon.dir, &daemon.url, &["down"])
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut said = BufReader::new(down.stdout.take().unwrap()).lines();
    let first = soon("down to say yes", said.next_line()).await.unwrap().unwrap();
    assert!(first.starts_with("the daemon is stopping"), "{first}");

    // The daemon has gone and its keeper with it, saying so, and started
    // nothing: what it kept is stopped, not dying.
    let ended = soon("the keeper to end", daemon.child.wait()).await.unwrap();
    assert!(ended.success(), "{ended:?}");
    assert!(!alive(kept), "the daemon has ended");
    let printed = daemon.printed().await;
    assert!(printed.contains("  stopped  Stopped in "), "the stop says it is over, last:\n{printed}");
    assert!(daemon.said().contains("nothing keeps it running now"), "{}", daemon.said());

    // And `down` is not over while something has the folder.
    let waiting = soon("down to say what it waits for", said.next_line()).await.unwrap().unwrap();
    assert!(waiting.starts_with("waiting for the stop to be over"), "{waiting}");
    assert!(down.try_wait().unwrap().is_none(), "down waits while the folder is held");

    // A fresh `up` meanwhile says why its daemon does not start yet, and
    // goes on asking.
    let mut heard = daemon.begin_heard("up");
    soon("the fresh daemon to say why it does not start", async {
        while let Some(line) = heard.next_line().await.unwrap() {
            if line.contains("is held and is not being served: a daemon of it is still stopping") {
                return;
            }
        }
        panic!("the fresh keeper ended without saying why its daemon did not start");
    })
    .await;

    // Let go of, the stop is over for `down`, and the fresh one answers.
    drop(held);
    let over = soon("down to say the stop is over", said.next_line()).await.unwrap().unwrap();
    assert!(over.starts_with("the daemon has stopped, in "), "{over}");
    assert!(soon("down to end", down.wait()).await.unwrap().success());
    daemon.until("is running at").await;
    assert_eq!(daemon.run(&["status"]).await.code, 0, "the fresh start answers");
    drop(heard);
    daemon.stop().await;
}

/// `down` with nothing drawing the stop out ends with it, and an `up`
/// started at once answers. The keeper has let go of the folder by then
/// (`folder::kept`), which is what a fresh `up` asks; its process may take
/// a moment more to be gone, ending its runtime.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn down_ends_once_the_daemon_and_its_keeper_have_and_up_at_once_answers() {
    let mut daemon = Daemon::start("up").await;
    let said = daemon.run(&["down"]).await.ok();
    assert!(said.starts_with("the daemon is stopping"), "{said}");
    assert!(said.contains("the daemon has stopped, in "), "{said}");
    assert!(soon("the keeper to end", daemon.child.wait()).await.unwrap().success());

    daemon.begin("up");
    daemon.until("is running at").await;
    assert_eq!(daemon.run(&["status"]).await.code, 0);
    daemon.stop().await;
}
