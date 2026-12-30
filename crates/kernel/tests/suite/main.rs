//! One test binary for the crate; add modules here.

mod added;
mod addressed;
mod anchor;
mod answered;
mod approvals;
mod article;
mod became;
mod bookmarks;
mod booting;
mod branches;
mod brought;
mod columns;
mod contents;
mod cookie;
mod credential;
mod decide;
mod emoji;
mod experiments;
mod filtered;
mod flags;
mod following;
mod gltf;
mod go;
mod graph;
mod held;
mod importmap;
mod inked;
mod laid;
mod librarylinks;
mod looked;
mod members;
mod memory;
mod merged;
mod onarticle;
mod opens;
mod outline;
mod pageaddress;
mod pagebranches;
mod pagesettings;
mod parts;
mod partsdecided;
mod partsread;
mod pinned;
mod ranked;
mod repository;
mod scopes;
mod shared;
mod sites;
mod sought;
mod spent;
mod spoken;
mod storage;
mod styled;
mod talked;
mod text;
mod topics;
mod trash;
mod versions;
mod visuals;
mod whole;
mod worded;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use kernel::clock::rfc3339;
use kernel::event::{topic_matches, topic_matches_any};
use kernel::{Cancel, Clock, ManualClock, Principal, PrincipalKind};

#[tokio::test]
async fn a_manual_clock_only_moves_when_told() {
    let clock = ManualClock::new();
    let start = clock.now_ms();
    let woke = Arc::new(AtomicBool::new(false));
    let task = tokio::spawn({
        let (clock, woke) = (clock.clone(), woke.clone());
        async move {
            clock.sleep(Duration::from_secs(300 * 60)).await;
            woke.store(true, Ordering::SeqCst);
        }
    });
    clock.sleeps_started(1).await;
    assert_eq!(clock.sleeping(), 1);

    clock.advance(Duration::from_secs(299 * 60));
    tokio::task::yield_now().await;
    assert!(!woke.load(Ordering::SeqCst), "a minute early");

    clock.advance(Duration::from_secs(60));
    task.await.unwrap();
    assert!(woke.load(Ordering::SeqCst));
    assert_eq!(clock.now_ms() - start, 300 * 60 * 1000);
    assert_eq!(clock.sleeping(), 0);
}

#[tokio::test]
async fn a_sleep_until_a_time_wakes_at_that_time_however_far_the_clock_moved_after_it_was_read() {
    let clock = ManualClock::new();
    let wake_at = clock.now_ms() + 60_000;
    // Moved half way between the time being worked out and the sleep: a
    // sleep of the minute from then would wake half a minute late.
    clock.advance(Duration::from_secs(30));
    let sleep = clock.sleep_until(wake_at);
    clock.advance(Duration::from_secs(30));
    sleep.await;
    // And one whose time has gone by is over at once.
    clock.sleep_until(wake_at).await;
}

#[tokio::test]
async fn a_zero_sleep_returns_at_once() {
    ManualClock::new().sleep(Duration::ZERO).await;
}

#[tokio::test]
async fn cancelling_a_parent_cancels_its_children_but_not_the_reverse() {
    let parent = Cancel::new();
    let child = parent.child();
    let sibling = parent.child();
    let grandchild = child.child();

    child.cancel();
    assert!(child.is_cancelled() && grandchild.is_cancelled());
    assert!(!parent.is_cancelled() && !sibling.is_cancelled());
    grandchild.cancelled().await;

    let waiting = tokio::spawn({
        let sibling = sibling.clone();
        async move { sibling.cancelled().await }
    });
    tokio::task::yield_now().await;
    assert!(!waiting.is_finished());
    parent.cancel();
    waiting.await.unwrap();
}

#[test]
fn ids_sort_by_time_and_secrets_are_long() {
    let earlier = kernel::id::new("run", 1_767_225_600_000);
    let later = kernel::id::new("run", 1_767_225_600_001);
    assert!(earlier < later, "{earlier} {later}");
    assert!(earlier.starts_with("run_") && earlier.len() == 20);
    assert_ne!(kernel::id::new("run", 0), kernel::id::new("run", 0));

    let secret = kernel::id::secret();
    assert_eq!(secret.len(), 52);
    assert_ne!(secret, kernel::id::secret());
    assert!((0..100).all(|_| kernel::id::random_below(10) < 10));
}

#[test]
fn only_what_is_shaped_as_an_operation_made_by_the_runner_is_one() {
    assert!(kernel::id::is_operation(&kernel::id::operation()));
    let not = ["", "own", "op_", "op_another", "run_01kd0000000000000000", "OP_0123456789abcdefghjkmnpqrs"];
    let not = not.iter().copied().chain(["op_0123456789abcdefghjkmnpqri", "op_0123456789abcdefghjkmnpqrs7"]);
    assert!(not.clone().all(|id| !kernel::id::is_operation(id)), "{:?}", not.collect::<Vec<_>>());
}

#[test]
fn ids_made_in_one_millisecond_sort_in_the_order_they_were_made_whatever_is_made_between() {
    // A clock that stands still, as a test's does, with another's ids
    // made in between: each id is put after the last of its millisecond
    // where rows are kept by them, and never among the pages before it.
    let still = 1_767_225_600_000;
    let mut made = Vec::new();
    for n in 0..500 {
        made.push(kernel::id::new("run", still));
        kernel::id::new("run", still + 1 + n);
    }
    let mut sorted = made.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted, made, "ids of one millisecond did not follow one another");
}

#[test]
fn timestamps_format_as_rfc3339() {
    assert_eq!(rfc3339(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(rfc3339(1_767_225_600_000), "2026-01-01T00:00:00.000Z");
    assert_eq!(rfc3339(1_709_210_096_789), "2024-02-29T12:34:56.789Z");
    assert_eq!(rfc3339(-1), "1969-12-31T23:59:59.999Z");
}

#[test]
fn topic_patterns() {
    assert!(topic_matches("board.item.moved", "board.item.moved"));
    assert!(topic_matches("board.item.*", "board.item.moved"));
    assert!(!topic_matches("board.*", "board.item.moved"));
    assert!(topic_matches("board.**", "board.item.moved"));
    assert!(topic_matches("**", "anything.at.all"));
    assert!(topic_matches("**.moved", "board.item.moved"));
    assert!(topic_matches("board.**", "board"));
    assert!(!topic_matches("board.item.moved", "board.item"));
    assert!(topic_matches_any("step.*, board.**", "board.item.moved"));
    assert!(!topic_matches_any("step.*, run.*", "board.item.moved"));
}

#[test]
fn scopes_grant_by_area_verb_or_wildcard() {
    let agent = Principal {
        kind: PrincipalKind::Agent,
        id: "builder".into(),
        name: "builder".into(),
        scopes: vec!["board".into(), "channels:read".into()],
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    };
    assert!(agent.can("board:write") && agent.can("board:read"));
    assert!(agent.can("channels:read") && !agent.can("channels:write"));
    assert!(!agent.can("admin"));
    assert_eq!(agent.actor(), "agent:builder");
    let err = agent.require("shell").unwrap_err();
    assert!(err.message.contains("needs `shell`"), "{}", err.message);
    assert!(Principal::system().can("anything:at-all"));
}

#[test]
fn what_is_kept_to_its_members_is_held_by_nobody_whatever_they_hold() {
    use kernel::principal::{MEMBER, covers, kept_to};
    // What is held, what is asked, and whether holding the one is holding the other.
    let cases: &[(&[&str], &str, bool)] = &[
        (&["*"], "member:ch_1", false),
        (&["member"], "member:ch_1", false),
        (&["member:ch_1"], "member:ch_1", false),
        (&["private", "admin", "channels"], "member:ch_1", false),
        (&[], "member:ch_1", false),
        (&["*"], "member:", false),
        // What only begins as it does, or says it further on, is a scope like any other.
        (&["*"], "members:read", true),
        (&["members"], "members:read", true),
        (&["member"], "member", true),
        (&["private"], "private:member:ch_1", true),
        (&["channels:read"], "channels:read", true),
        (&["channels:read"], "channels:member:", false),
    ];
    for (holds, scope, so) in cases {
        let held: Vec<String> = holds.iter().map(|scope| scope.to_string()).collect();
        assert_eq!(covers(&held, scope), *so, "whether holding {holds:?} is holding `{scope}`");
    }
    assert!(!Principal::system().can("member:ch_1"), "the system holds everything, and is no member by that");
    assert!(Principal::system().require("member:ch_1").is_err());
    assert_eq!(kept_to("member:ch_1"), Some("ch_1"));
    assert_eq!(kept_to(&format!("{MEMBER}a:b")), Some("a:b"));
    assert_eq!((kept_to("member"), kept_to("private:journal"), kept_to("members:read")), (None, None, None));
}

#[test]
fn leave_to_use_one_extension_package_is_not_leave_for_another_or_for_a_shell() {
    let with = |scopes: &[&str]| Principal {
        kind: PrincipalKind::Agent,
        id: "builder".into(),
        name: "builder".into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    };
    let one = with(&["extensions:example"]);
    assert!(one.can("extensions:example"));
    assert!(!one.can("extensions:another") && !one.can("extensions") && !one.can("shell"));
    assert!(with(&["extensions"]).can("extensions:example"), "the area is every package's");
    assert!(!with(&["shell"]).can("extensions:example"), "and a shell is not a package");

    // A person may use them unless that was taken away; an agent may not
    // unless it was given. Neither runs commands unless given that
    // (the owner holds it by their role).
    use kernel::principal::{AGENT_SCOPES, MEMBER_SCOPES, SCOPES};
    assert!(SCOPES.iter().any(|(scope, _)| *scope == "extensions"), "it is one of the scopes there are");
    assert!(with(MEMBER_SCOPES).can("extensions:example") && !with(MEMBER_SCOPES).can("shell"));
    assert!(!with(AGENT_SCOPES).can("extensions:example") && !with(AGENT_SCOPES).can("shell"));
}

/// What a command would be started with: its arguments, and what it adds
/// to the environment.
fn asked(command: &std::process::Command) -> (Vec<String>, Vec<(String, String)>) {
    let text = |text: &std::ffi::OsStr| text.to_string_lossy().into_owned();
    let args = command.get_args().map(text).collect();
    let env = command.get_envs().filter_map(|(name, value)| Some((text(name), text(value?)))).collect();
    (args, env)
}

#[test]
fn git_is_asked_with_nothing_of_the_repositorys_run_for_it_and_nobody_prompted() {
    // A hook is a file in the repository, or runs one, and so is the
    // program a repository may name to say what changed; and the daemon
    // asks with no wall around it.
    let git = kernel::git::git(std::path::Path::new("/a/project"));
    assert_eq!(git.get_program(), "git");
    let (args, env) = asked(&git);
    // Nor is anything left running after it: git's own upkeep, which it
    // would start detached after a commit, a merge or a fetch, is asked
    // for by whoever asked those, in its turn.
    // And whatever would take it into a repository inside this one is off,
    // each by its name: a person's settings may say otherwise of any.
    assert_eq!(
        args,
        [
            "-C",
            "/a/project",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "maintenance.auto=false",
            "-c",
            "diff.submodule=short",
            "-c",
            "status.submoduleSummary=false",
            "-c",
            "submodule.recurse=false",
            "-c",
            "fetch.recurseSubmodules=false",
            "-c",
            "push.recurseSubmodules=no",
            "-c",
            "merge.autoStash=false",
            "-c",
            "rebase.autoStash=false",
            "-c",
            "diff.ignoreSubmodules=dirty"
        ]
    );
    // No lock is taken that the asking can do without; and a remote that
    // wants a password fails at once, where a prompt nobody sees would
    // wait for ever.
    let told = |name: &str| (name.to_string(), "0".to_string());
    assert_eq!(env, [told("GIT_OPTIONAL_LOCKS"), told("GIT_TERMINAL_PROMPT")]);
}

#[test]
fn what_looks_at_a_worktrees_files_is_held_out_of_the_repositories_inside_it() {
    let held = "--ignore-submodules=dirty";
    let cases: [(&[&str], &[&str]); 6] = [
        (&["status", "--porcelain"], &["status", held, "--porcelain"]),
        (&["diff"], &["diff", held]),
        (&["diff", "--stat", "one", "--", "status"], &["diff", held, "--stat", "one", "--", "status"]),
        // Said once, however often it is asked.
        (&["diff", held, "--quiet"], &["diff", held, "--quiet"]),
        // Nothing else takes it.
        (&["log", "diff"], &["log", "diff"]),
        (&[], &[]),
    ];
    for (asked, told) in cases {
        assert_eq!(kernel::git::outside(asked), told, "{asked:?}");
    }
    assert_eq!(kernel::git::outside(kernel::git::STATUS), kernel::git::STATUS);
    // What joins two histories is what may look for a commit in one of them.
    for asked in [["merge", "one"], ["rebase", "one"], ["revert", "one"], ["cherry-pick", "one"]] {
        assert!(kernel::git::joins(&asked), "{asked:?}");
    }
    for asked in [&["merge-base", "one", "other"][..], &["fetch"], &["merge", "--abort"], &[]] {
        assert!(!kernel::git::joins(asked), "{asked:?}");
    }
}

#[test]
fn what_git_is_asked_that_may_write_is_known_and_something_new_is_taken_to() {
    use kernel::git::{lists, makes_commits, reaches_out, writes};
    // What is asked; whether it writes, makes a commit, writes the list of worktrees, speaks to a remote.
    let cases: [(&[&str], [bool; 4]); 22] = [
        (&["commit", "-m", "status"], [true, true, false, false]),
        (&["-c", "user.useConfigOnly=true", "commit", "-m", "one"], [true, true, false, false]),
        (&["merge", "one"], [true, true, false, false]),
        (&["merge", "--abort"], [true, false, false, false]),
        (&["rebase", "main"], [true, true, false, false]),
        (&["add", "-A"], [true, false, false, false]),
        (&["checkout", "-B", "one"], [true, false, false, false]),
        (&["update-ref", "-d", "refs/heads/one"], [true, false, false, false]),
        (&["worktree", "add", "one"], [true, false, true, false]),
        (&["worktree", "list", "--porcelain"], [false, false, true, false]),
        (&["maintenance", "run", "--auto"], [true, false, true, false]),
        (&["fetch", "origin"], [true, false, false, true]),
        (&["push", "origin", "main"], [true, false, false, true]),
        (&["symbolic-ref", "--short", "--quiet", "HEAD"], [false; 4]),
        (&["symbolic-ref", "HEAD", "refs/heads/one"], [true, false, false, false]),
        (&["status", "--porcelain"], [false; 4]),
        (&["-c", "core.quotePath=false", "diff", "--cached"], [false; 4]),
        (&["rev-parse", "HEAD"], [false; 4]),
        (&["config", "--get", "user.name"], [false; 4]),
        (&["log", "-1"], [false; 4]),
        // One nobody said anything of is held as one that writes.
        (&["something-new"], [true, false, false, false]),
        (&[], [false; 4]),
    ];
    for (asked, wanted) in cases {
        assert_eq!(
            [writes(asked), makes_commits(asked), lists(asked), reaches_out(asked)],
            wanted,
            "{asked:?}"
        );
    }
    // A fetch is told to write no `FETCH_HEAD` by a git that knows how, and nothing else is.
    let version = |said: &str| kernel::git::version(&format!("git version {said}"));
    let told = |asked, said| kernel::git::leaving_no_fetch_head(asked, version(said).as_ref()).join(" ");
    assert_eq!(told(&["fetch", "--quiet", "origin"], "2.29.0"), "fetch --no-write-fetch-head --quiet origin");
    assert_eq!(told(&["fetch", "origin"], "2.28.1"), "fetch origin");
    assert_eq!(told(&["fetch", "origin"], "new"), "fetch origin");
    assert_eq!(told(&["merge", "fetch"], "2.53.0"), "merge fetch");
}

#[test]
fn which_git_is_here_is_read_from_what_it_says_and_one_that_is_older_or_does_not_say_is_said_to_be() {
    let cases = [
        ("git version 2.53.0\n", Some(("2.53.0", (2, 53))), true),
        ("git version 2.45.0", Some(("2.45.0", (2, 45))), true),
        ("git version 2.45.0-rc0", Some(("2.45.0-rc0", (2, 45))), true),
        ("git version 3.0.1", Some(("3.0.1", (3, 0))), true),
        ("git version 2.44.9", Some(("2.44.9", (2, 44))), false),
        // As Debian, a Mac and Git for Windows write it.
        ("git version 2.39.5", Some(("2.39.5", (2, 39))), false),
        ("git version 2.39.5 (Apple Git-154)", Some(("2.39.5", (2, 39))), false),
        ("git version 2.45.1.windows.1", Some(("2.45.1.windows.1", (2, 45))), true),
        // What does not read as a version is none.
        ("git version 1", None, false),
        ("git version new", None, false),
        ("git", None, false),
        ("", None, false),
    ];
    for (answered, wanted, new_enough) in cases {
        let version = kernel::git::version(answered);
        let read = version.as_ref().map(|version| (version.said.as_str(), version.at));
        assert_eq!(read, wanted, "{answered}");
        let says = kernel::git::too_old(version.as_ref());
        assert_eq!(says.is_none(), new_enough, "{answered}: {says:?}");
        let Some(says) = says else { continue };
        let here = match wanted {
            Some((said, _)) => format!("Git here is {said}, which is older than 2.45."),
            None => {
                "Git here did not say which version it is, and is taken to be older than 2.45.".to_string()
            }
        };
        assert!(says.starts_with(&here) && says.contains("Install git 2.45 or newer"), "{says}");
    }
    let asking = kernel::git::asking_version();
    assert_eq!((asking.get_program().to_str(), asking.get_args().count()), (Some("git"), 1));
}

#[test]
fn git_is_told_where_a_repository_of_its_own_is_and_finds_any_other_by_itself() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("git-{}", kernel::id::secret()));
    let told = |dir: &std::path::Path| {
        let (_, env) = asked(&kernel::git::git(dir));
        env.into_iter().find(|(name, _)| name == "GIT_COMMON_DIR").map(|(_, at)| std::path::PathBuf::from(at))
    };
    let (shop, lane) = (dir.join("shop"), dir.join("lane"));
    std::fs::create_dir_all(shop.join(".git")).unwrap();
    std::fs::create_dir_all(&lane).unwrap();
    // A folder of that name with nothing in it is no repository; one inside another's finds that.
    assert_eq!((told(&shop), kernel::git::own(&shop)), (None, None));
    std::fs::write(shop.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let own = kernel::whole::whole(&shop).unwrap().join(".git");
    assert_eq!((told(&shop), kernel::git::own(&shop)), (Some(own.clone()), Some(own)));
    // A worktree of another says itself where its repository is, in a file.
    std::fs::write(lane.join(".git"), "gitdir: ../shop/.git/worktrees/lane\n").unwrap();
    assert_eq!((told(&lane), told(&dir.join("nowhere"))), (None, None));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_is_a_repository_by_what_its_git_folder_holds_and_a_worktree_by_its_file() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("git-{}", kernel::id::secret()));
    let (shop, lane) = (dir.join("shop"), dir.join("lane"));
    std::fs::create_dir_all(&shop).unwrap();
    std::fs::create_dir_all(&lane).unwrap();
    assert!(!kernel::git::is_repository(&shop), "nothing of that name");
    std::fs::create_dir(shop.join(".git")).unwrap();
    assert!(!kernel::git::is_repository(&shop), "an empty folder of that name, as a wall leaves one");
    std::fs::write(shop.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    assert!(kernel::git::is_repository(&shop));
    assert!(!kernel::git::is_repository(&shop.join("inside")), "a folder inside another's is not one itself");
    std::fs::write(lane.join(".git"), "gitdir: ../shop/.git/worktrees/lane\n").unwrap();
    assert!(kernel::git::is_repository(&lane), "a worktree or a submodule says where its own is, in a file");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn git_is_not_handed_who_commits_by_the_environment_it_is_asked_from() {
    // Git goes by an author and a committer named in its environment
    // before what the repository says, and the daemon's environment is
    // whatever it was started in. Each is taken out, asked plainly and
    // asked as a key: a variable a command is told to do without is one it
    // names with nothing to hand on.
    let dir = std::path::Path::new("/a/project");
    for git in [kernel::git::git(dir), kernel::git::git_as_key(dir, "https://example.invalid/shop.git")] {
        let without: Vec<String> = git
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            without,
            ["GIT_AUTHOR_EMAIL", "GIT_AUTHOR_NAME", "GIT_COMMITTER_EMAIL", "GIT_COMMITTER_NAME"],
            "the four that name who commits, and nothing else is taken out"
        );
    }
    assert_eq!(kernel::git::WHO.len(), 4);
}

#[test]
fn asked_as_a_key_git_is_told_it_has_no_helper_and_then_that_it_has_this_program() {
    let git = kernel::git::git_as_key(std::path::Path::new("/a/project"), "https://example.invalid/shop.git");
    let (args, env) = asked(&git);
    // As it is asked without one, and then the two things, in this order:
    // the first is what shuts out whoever runs the daemon.
    let (plain, _) = asked(&kernel::git::git(std::path::Path::new("/a/project")));
    assert_eq!(args[..plain.len()], plain[..]);
    assert_eq!(
        args[plain.len()..],
        ["-c", "credential.helper=", "-c", "credential.helper=!\"$FACTORY_CLI\" credential"]
    );
    // Which remote the key is for is said beside it; the key itself is not
    // here at all: whoever starts the command hands it over as it starts.
    assert!(env.contains(&("FACTORY_REMOTE".to_string(), "https://example.invalid/shop.git".to_string())));
    assert!(env.iter().all(|(name, _)| name != kernel::git::KEY), "{env:?}");
    assert_eq!((kernel::git::KEY, kernel::git::REMOTE), ("FACTORY_REMOTE_KEY", "FACTORY_REMOTE"));
}

#[test]
fn a_key_is_for_a_remote_reached_over_https_and_no_other() {
    for address in ["https://example.invalid/shop.git", "http://127.0.0.1:8080/shop.git"] {
        assert!(kernel::git::takes_a_key(address), "{address}");
    }
    for address in [
        "git@example.invalid:shop.git",
        "ssh://example.invalid/shop.git",
        "/srv/shop.git",
        "file:///srv/shop.git",
        "",
    ] {
        assert!(!kernel::git::takes_a_key(address), "{address}");
    }
}

#[test]
fn a_worktree_whose_bookkeeping_was_taken_away_as_it_was_added_is_known_from_what_git_said() {
    use kernel::git::unmade_under;
    // As git says it where another's upkeep took away its folder of the
    // worktree, or the folder of them all, in the moment it made it.
    for gone in [
        "fatal: could not open '.git/worktrees/shop-14/locked' for writing: No such file or directory",
        "Preparing worktree\nfatal: could not open '/a/project/.git/worktrees/shop-1/locked' for writing: No such file or directory",
        "fatal: could not create directory of '.git/worktrees/shop-14': No such file or directory",
        "fatal: could not create leading directories of '.git/worktrees/shop-14': No such file or directory",
    ] {
        assert!(unmade_under(gone), "{gone}");
    }
    // Anything else is why it was not added.
    for other in [
        "fatal: could not open '.git/worktrees/shop-14/locked' for writing: Permission denied",
        "fatal: could not open '.lanes/shop-14/notes.md' for writing: No such file or directory",
        "fatal: '.lanes/shop-14' already exists",
        "fatal: a branch named 'lane/shop-14' already exists",
        "fatal: Unable to create '/a/project/.git/index.lock': File exists.",
        "",
    ] {
        assert!(!unmade_under(other), "{other}");
    }
}

#[test]
fn a_lock_git_was_refused_is_read_from_what_git_said_and_nothing_else_is_taken_for_one() {
    use kernel::git::lock_met;
    // As git says it of an index, of a branch and of the repository's settings.
    let index = "fatal: Unable to create '/a/project/.git/index.lock': File exists.\n\nAnother git process seems to be running in this repository";
    assert_eq!(lock_met(index).as_deref(), Some("/a/project/.git/index.lock"));
    let branch = "error: cannot lock ref 'refs/heads/lane/shop-1': Unable to create '/a/project/.git/refs/heads/lane/shop-1.lock': File exists.";
    assert_eq!(lock_met(branch).as_deref(), Some("/a/project/.git/refs/heads/lane/shop-1.lock"));
    let settings = "error: could not lock config file .git/config: File exists";
    assert_eq!(lock_met(settings).as_deref(), Some(".git/config.lock"));
    // What is in the way for another reason is not a lock to wait for.
    for other in [
        "fatal: Unable to create '/a/project/.git/index.lock': Permission denied",
        "error: Your local changes to the following files would be overwritten by merge:\n  index.lock",
        "CONFLICT (content): Merge conflict in a.txt",
        "",
    ] {
        assert_eq!(lock_met(other), None, "{other}");
    }
    // And everything asked takes no lock it can do without.
    let git = kernel::git::git(std::path::Path::new("/a/project"));
    let told = git.get_envs().find(|(name, _)| *name == "GIT_OPTIONAL_LOCKS").and_then(|(_, value)| value);
    assert_eq!(told.and_then(|value| value.to_str()), Some("0"));
}

#[test]
fn every_scope_the_system_checks_is_in_one_area_and_holding_the_area_holds_each_of_them() {
    let areas = kernel::principal::areas();
    // Every scope is there once: as an area that is one thing, or as something done in one.
    let mut listed: Vec<String> = Vec::new();
    for area in &areas {
        if area.does.is_some() {
            listed.push(area.area.to_string());
        }
        listed.extend(area.verbs.iter().map(|verb| format!("{}:{}", area.area, verb.verb)));
        assert!(area.does.is_some() || !area.verbs.is_empty(), "{} allows nothing", area.area);
    }
    let mut checked: Vec<String> =
        kernel::principal::SCOPES.iter().map(|(scope, _)| scope.to_string()).collect();
    listed.sort();
    checked.sort();
    assert_eq!(listed, checked);
    // No area is listed twice, and they come in the order they are written.
    let names: Vec<&str> = areas.iter().map(|area| area.area).collect();
    assert_eq!(names[..5], ["admin", "projects", "files", "channels", "inbox"]);
    assert_eq!(names.len(), names.iter().collect::<std::collections::BTreeSet<_>>().len());
    // What is shown of an area is what a credential is held to there.
    let board = areas.iter().find(|area| area.area == "board").unwrap();
    assert_eq!(board.verbs.iter().map(|verb| verb.verb).collect::<Vec<_>>(), ["read", "write"]);
    let holds = |scopes: &[&str]| Principal {
        kind: PrincipalKind::Agent,
        id: "a".into(),
        name: "a".into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    };
    let whole = holds(&["board"]);
    assert!(board.verbs.iter().all(|verb| whole.can(&format!("board:{}", verb.verb))));
    let reads = holds(&["board:read"]);
    assert!(reads.can("board:read") && !reads.can("board:write"));
    // What an agent usually holds is made of scopes there are.
    for scope in kernel::principal::AGENT_SCOPES {
        let area = scope.split(':').next().unwrap();
        assert!(names.contains(&area), "{scope}");
    }
}

#[test]
fn an_agents_folders_start_at_the_top_or_home_and_never_climb() {
    use kernel::walled::folders;
    for (path, valid) in [
        ("/a", true),
        ("~", true),
        ("~/x", true),
        ("x", false),
        ("../x", false),
        ("/a/../b", false),
        ("~/a/../b", false),
        (r#"["/a""#, false),
        ("", true),
    ] {
        let result = folders(&[path.to_owned()], "may read");
        assert_eq!(result.is_ok(), valid, "{path:?} gave {result:?}");
    }
    let paths = ["", " ", " ~/x ", "~/x", "/a"].map(str::to_owned);
    assert_eq!(folders(&paths, "may change").unwrap(), ["~/x", "/a"]);
}
