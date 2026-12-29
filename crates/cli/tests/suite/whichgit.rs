//! Which git the daemon asks, as `status` says it: a line where that is too
//! old to be kept out of a repository inside a card's worktree, or does not
//! say which it is, and nothing of one that is new enough.
//!
//! Unix's alone: the git that is found first is a file of a Unix shell,
//! which says a version of its own and hands everything else on.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

use serde_json::Value;

use crate::daemon::Daemon;
use crate::scratch;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn status_says_in_a_line_that_git_is_older_than_is_needed_and_nothing_of_one_that_is_not() {
    let own = std::env::var("PATH").unwrap_or_default();
    let cases = [
        ("git version 2.39.5", Some("2.39.5"), Some("Git here is 2.39.5, which is older than 2.45.")),
        ("nothing of the kind", None, Some("Git here did not say which version it is")),
        ("git version 2.45.0", Some("2.45.0"), None),
    ];
    for (said, version, line) in cases {
        let found_first = scratch("whichgit");
        std::fs::create_dir_all(&found_first).unwrap();
        let git = found_first.join("git");
        let script = format!(
            "#!/bin/sh\nif [ \"$1\" = --version ]; then echo '{said}'; exit 0; fi\nPATH='{own}' exec git \"$@\"\n"
        );
        std::fs::write(&git, script).unwrap();
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
        let daemon = Daemon::start_on("serve", Some(&format!("{}:{own}", found_first.display()))).await;

        let told = daemon.run(&["status"]).await.ok();
        let of_git: Vec<&str> = told.lines().filter(|line| line.starts_with("Git here")).collect();
        match line {
            Some(line) => {
                assert_eq!(of_git.len(), 1, "{told}");
                assert!(
                    of_git[0].starts_with(line) && of_git[0].contains("Install git 2.45 or newer"),
                    "{told}"
                );
            }
            None => assert!(of_git.is_empty(), "{told}"),
        }
        let read: Value = serde_json::from_str(&daemon.run(&["status", "--json"]).await.ok()).unwrap();
        assert_eq!(read["device"]["git"]["version"].as_str(), version, "{read}");
        drop(daemon);
        let _ = std::fs::remove_dir_all(found_first);
    }
}
