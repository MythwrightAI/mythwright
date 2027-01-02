//! Which git the daemon asks, as `status` says it: a line where that is too
//! old to be kept out of a repository inside a card's worktree, or does not
//! say which it is, and nothing of one that is new enough. And a line where
//! what it writes is held by no wall, with why.
//!
//! Unix's alone: the git that is found first is a file of a Unix shell,
//! which says a version of its own and hands everything else on.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

use serde_json::Value;

use crate::daemon::Daemon;
use crate::{Rig, scratch};

/// What `status` says of the walls and of the daemon's git, and what it answers of both, of a factory that holds
/// `walls`.
async fn stands(walls: api::Walls) -> (Vec<String>, Value) {
    let dir = scratch("gitstands");
    let order = std::sync::Arc::new(journal::Order::default());
    let mut config = Rig::config(&dir, &order, "127.0.0.1:0");
    config.walls = Some(walls);
    let node = api::Node::start(config).await.unwrap();
    let rig = Rig { url: node.url(), node: Some(node), dir, order };
    rig.run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
        .await
        .ok();
    let told = rig.run(&["status"]).await.ok();
    let of_walls = told.lines().filter(|line| line.to_lowercase().contains("wall")).map(str::to_string);
    let mut read: Value = serde_json::from_str(&rig.run(&["status", "--json"]).await.ok()).unwrap();
    (of_walls.collect(), read["device"]["walls"].take())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn status_says_that_the_daemons_git_writes_behind_no_wall_and_why_and_nothing_where_it_is_held() {
    let git_has_none = |line: &str| line.starts_with("The daemon's git writes behind no wall here");

    // As somebody started it so, which the line before says already.
    let (lines, walls) = stands(api::Walls::Open).await;
    assert!(lines[0].starts_with("It was started holding no walls"), "{lines:#?}");
    assert!(lines.len() == 2 && git_has_none(&lines[1]) && lines[1].contains("no wall here:"), "{lines:#?}");
    assert_eq!((&walls["open"], &walls["git"]["held"]), (&Value::Bool(true), &Value::Bool(false)), "{walls}");

    // On a system with nothing to hold one.
    let (lines, walls) = stands(api::Walls::Held(scratch("noholder").join("none"))).await;
    assert!(lines[0].starts_with("No wall can be held here: "), "{lines:#?}");
    assert!(lines.len() == 2 && git_has_none(&lines[1]) && lines[1].contains("no wall here:"), "{lines:#?}");
    assert_eq!(walls["git"]["why"], walls["why"], "{walls}");

    let system = crate::system_walls();
    if let Err(why) = hosting::written::can(&system) {
        eprintln!("{why}");
        return;
    }
    // On one that holds an agent's, and cannot show the whole device only to read.
    let odd = scratch("oddholder");
    std::fs::create_dir_all(&odd).unwrap();
    let holder = odd.join("holder");
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *'--bind /put/'{}' / '*) echo \"bwrap: Can't remount readonly on /newroot/odd: \
         Permission denied\" >&2; exit 1 ;; esac\nexec /usr/bin/bwrap \"$@\"\n",
        "?".repeat(52)
    );
    std::fs::write(&holder, script).unwrap();
    std::fs::set_permissions(&holder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (lines, walls) = stands(api::Walls::Held(holder)).await;
    assert!(lines[0].starts_with("Walls are held here"), "{lines:#?}");
    assert!(lines.len() == 2 && git_has_none(&lines[1]), "{lines:#?}");
    assert!(
        lines[1].contains("remount readonly on ") && lines[1].contains("Permission denied"),
        "{lines:#?}"
    );
    assert_eq!((&walls["held"], &walls["git"]["held"]), (&Value::Bool(true), &Value::Bool(false)), "{walls}");
    let _ = std::fs::remove_dir_all(odd);

    // Where both are held nothing more is said.
    let (lines, walls) = stands(system).await;
    assert!(lines.len() == 1 && lines[0].starts_with("Walls are held here"), "{lines:#?}");
    assert_eq!(walls["git"], serde_json::json!({ "held": true }), "{walls}");
}

/// A disk mounted since, which is stood in for: the holder refuses once a file is beside it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn status_says_that_git_lost_its_wall_and_to_what_once_a_git_met_a_disk_mounted_since_the_start() {
    if let Err(why) = hosting::written::can(&crate::system_walls()) {
        eprintln!("{why}");
        return;
    }
    let beside = scratch("mountedsince");
    std::fs::create_dir_all(&beside).unwrap();
    let holder = beside.join("holder");
    let script = r#"#!/bin/sh
case " $* " in *'--bind /put/'*' / '*)
  if [ -e "$0.mounted" ]; then
    echo "bwrap: Can't remount readonly on /newroot/mnt/stick: Operation not permitted" >&2
    exit 1
  fi ;;
esac
exec /usr/bin/bwrap "$@"
"#;
    std::fs::write(&holder, script).unwrap();
    std::fs::set_permissions(&holder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let walls = api::Walls::Held(holder);
    let (lines, read) = stands(walls.clone()).await;
    assert!(lines.len() == 1 && lines[0].starts_with("Walls are held here"), "{lines:#?}");
    assert_eq!(read["git"], serde_json::json!({ "held": true }), "{read}");

    // Whatever git is asked there: nothing of a repository is in the way.
    std::fs::write(beside.join("holder.mounted"), "").unwrap();
    let top = std::path::Path::new("/");
    let asks = || {
        let git = kernel::git::asking_version();
        hosting::written::ready(&walls, top, top, git, &["commit"], false).unwrap()
    };
    let mut met = asks();
    assert!(met.held, "{:?}", met.unheld);
    // For a project that the disk is not mounted in.
    let why = hosting::written::never_asked(&walls, &beside, &met.git.output().unwrap()).unwrap();
    assert!(why.contains("mounted at `/mnt/stick`"), "{why}");
    assert!(!asks().held);

    let (lines, read) = stands(walls).await;
    assert!(lines.len() == 2 && lines[0].starts_with("Walls are held here"), "{lines:#?}");
    assert!(
        lines[1].starts_with("The daemon's git writes behind no wall here")
            && lines[1].contains("mounted at `/mnt/stick`"),
        "{lines:#?}"
    );
    assert_eq!((&read["held"], &read["git"]["held"]), (&Value::Bool(true), &Value::Bool(false)), "{read}");
    let _ = std::fs::remove_dir_all(beside);
}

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
