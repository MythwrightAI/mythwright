//! What an agent may do with its project's repository behind its wall:
//! nothing, read it, commit its own work, or all of it; and that what git
//! would run is never its to change.
//!
//! As the tests of walls are: a stand-in for the agent's program, a
//! stand-in for what holds the wall where what is asked of it is what is
//! held to, and the system's own where the system will hold one.
//!
//! Unix's alone: played behind a wall, or the stand-in for one
//! (`walls.rs`), which only Unix has.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use agents::SlotSpec;
use hosting::Walls;
use kernel::ErrorKind;

use crate::ada;
use crate::gitted::git;
use crate::walls::{Walled, shows, stand_in, words};

/// The project as a repository with a commit, and a worktree of it for a
/// card on a branch of its own, as a lane has: the worktree, and what the
/// project's own branch is called.
fn with_a_lane(project: &Path) -> (PathBuf, String) {
    if !project.join(".git").exists() {
        git(project, &["init", "--quiet", "."]);
    }
    std::fs::write(project.join("README.md"), "# Shop\n").unwrap();
    git(project, &["add", "README.md"]);
    git(project, &["commit", "--quiet", "-m", "first"]);
    std::fs::create_dir_all(project.join(".lanes")).unwrap();
    std::fs::write(project.join(".lanes/.gitignore"), "*\n").unwrap();
    git(project, &["worktree", "add", "--quiet", "-b", "lane/shop-1", ".lanes/shop-1"]);
    (project.join(".lanes/shop-1"), git(project, &["rev-parse", "--abbrev-ref", "HEAD"]))
}

async fn may(walled: &Walled, git: &str) {
    let spec = SlotSpec { name: "builder".into(), git: Some(git.into()), ..SlotSpec::default() };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
}

#[tokio::test]
async fn a_repository_is_shown_as_far_as_an_agent_may_do_git_with_it_and_what_git_would_run_is_never_its_to_change()
 {
    let (walls, told) = stand_in();
    let walled = Walled::holding(walls).await;
    let project = walled.project();
    let (lane, _) = with_a_lane(&project);
    let repository = project.join(".git");
    let own = repository.join("worktrees/shop-1");
    let shut = |said: &[String], file: &Path| {
        let file = file.to_string_lossy();
        said.windows(3).any(|three| three[0] == "--ro-bind" && three[1] == "/dev/null" && three[2] == file)
    };
    let in_lane = Some(".lanes/shop-1");

    // Unless it is said, it reads: the repository is there, and nothing of it is changed.
    assert_eq!(walled.rig.agents.slot("builder").await.unwrap().git, "read");
    walled.does("builder", "echo done", in_lane).await;
    let said = words(&told);
    assert!(
        shows(&said, "--ro-bind", &repository) && shows(&said, "--ro-bind", &lane.join(".git")),
        "{said:#?}"
    );
    assert!(!said.windows(2).any(|two| two[0] == "--bind" && two[1].contains("/.git")), "{said:#?}");
    assert!(!walled.env().contains("GIT_AUTHOR_NAME"));
    assert!(!std::fs::read_to_string(walled.here.join("args")).unwrap().contains(" --bind "));

    // Committing its own work, in a card's worktree: the worktree's own
    // part, new objects, and the branch it is on with those beside it.
    may(&walled, "commit").await;
    walled.does("builder", "echo done", in_lane).await;
    let said = words(&told);
    assert!(shows(&said, "--ro-bind", &repository), "{said:#?}");
    for its in [repository.join("objects"), own.clone(), repository.join("refs/heads/lane")] {
        assert!(shows(&said, "--bind", &its), "{} is its to change: {said:#?}", its.display());
    }
    // Not the repository whole, nor the branches at large: the project's own is not its to move.
    assert!(!shows(&said, "--bind", &repository) && !shows(&said, "--bind", &repository.join("refs/heads")));
    // And what says where its repository is, and how git behaves there, stays as it is.
    assert!(
        shows(&said, "--ro-bind", &own.join("commondir")) && shows(&said, "--ro-bind", &own.join("gitdir"))
    );
    assert!(shut(&said, &own.join("config.worktree")), "{said:#?}");
    // Its commits are its own, at an address that is nobody's.
    let env = walled.env();
    for line in
        ["GIT_AUTHOR_NAME=builder", "GIT_COMMITTER_NAME=builder", "GIT_AUTHOR_EMAIL=builder@agents.invalid"]
    {
        assert!(env.lines().any(|one| one == line), "{line}: {env}");
    }
    let about = std::fs::read_to_string(walled.here.join("args")).unwrap();
    let binds = about.trim_end().split(" --bind ").skip(1).collect::<Vec<_>>();
    let expected = ["objects", "worktrees/shop-1", "refs/heads/lane", "logs/refs/heads/lane"].map(|part| {
        let path = repository.join(part);
        format!("{0} {0}", path.display())
    });
    assert_eq!(binds, expected);
    assert!(about.contains("You may commit your own work with git"), "{about}");

    // The same in the project itself: the repository, less what git would run and what is not branches.
    walled.does("builder", "echo done", None).await;
    let said = words(&told);
    assert!(shows(&said, "--bind", &repository), "{said:#?}");
    for kept in ["config", "hooks", "worktrees", "info"] {
        assert!(shows(&said, "--ro-bind", &repository.join(kept)), "`{kept}` stays as it is: {said:#?}");
    }
    assert!(shut(&said, &repository.join("config.worktree")));

    // All of it: still not what git would run, nor where a worktree's repository is.
    may(&walled, "write").await;
    walled.does("builder", "echo done", in_lane).await;
    let said = words(&told);
    assert!(shows(&said, "--bind", &repository), "{said:#?}");
    assert!(
        shows(&said, "--ro-bind", &repository.join("config"))
            && shows(&said, "--ro-bind", &repository.join("hooks"))
    );
    assert!(shows(&said, "--ro-bind", &own.join("commondir")) && shut(&said, &own.join("config.worktree")));
    // The worktrees that are there are its to work in, and the list of them is not: one made later is only read.
    assert!(shows(&said, "--ro-bind", &repository.join("worktrees")) && shows(&said, "--bind", &own));
    assert!(std::fs::read_to_string(walled.here.join("args")).unwrap().contains("`git worktree add`"));

    // None of it.
    may(&walled, "off").await;
    walled.does("builder", "echo done", in_lane).await;
    let said = words(&told);
    let folder = repository.to_string_lossy();
    assert!(said.windows(2).any(|two| two[0] == "--tmpfs" && two[1] == folder), "{said:#?}");
    assert!(!shows(&said, "--ro-bind", &repository) && !shows(&said, "--bind", &repository));

    // One held to reading everything reads the repository too, whatever it was told.
    let reads = SlotSpec {
        name: "builder".into(),
        git: Some("write".into()),
        permission_mode: Some("read".into()),
        ..SlotSpec::default()
    };
    walled.rig.agents.ensure(reads, &ada()).await.unwrap();
    walled.does("builder", "echo done", in_lane).await;
    let said = words(&told);
    assert!(shows(&said, "--ro-bind", &repository) && !shows(&said, "--bind", &repository), "{said:#?}");

    // Where the worktree leads git to another repository, git is not asked there for what it is told: reading or not.
    let told_of = || std::fs::read_to_string(walled.here.join("args")).unwrap();
    assert!(told_of().contains("lane/shop-1"), "{}", told_of());
    let other = walled.here.join("other");
    git(&project, &["clone", "--quiet", "--bare", ".", other.to_str().unwrap()]);
    git(&other, &["config", "core.bare", "false"]);
    git(&other, &["symbolic-ref", "HEAD", "refs/heads/led-away"]);
    git(&other, &["update-ref", "refs/heads/led-away", "refs/heads/lane/shop-1"]);
    std::fs::write(lane.join(".git"), format!("gitdir: {}\n", other.display())).unwrap();
    assert_eq!(git(&lane, &["rev-parse", "--abbrev-ref", "HEAD"]), "led-away");
    for (mode, word) in [("read", "write"), ("edit", "read"), ("edit", "commit")] {
        let spec = SlotSpec {
            name: "builder".into(),
            git: Some(word.into()),
            permission_mode: Some(mode.into()),
            ..SlotSpec::default()
        };
        walled.rig.agents.ensure(spec, &ada()).await.unwrap();
        walled.does("builder", "echo done", in_lane).await;
        assert!(!told_of().contains("led-away"), "{mode}, {word}: {}", told_of());
        let why = "`.lanes/shop-1/.git` leads git to";
        assert_eq!(told_of().contains(why), word == "commit", "{mode}, {word}: {}", told_of());
    }

    // And a word that is none of the four is refused where it is said.
    let wrong = SlotSpec { name: "builder".into(), git: Some("push".into()), ..SlotSpec::default() };
    let refused = walled.rig.agents.ensure(wrong, &ada()).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid);
    assert!(refused.message.contains("there are: off, read, commit, write"), "{}", refused.message);
}

#[tokio::test]
async fn behind_a_real_wall_an_agent_that_may_commit_commits_its_own_work_and_moves_nothing_that_is_not_its()
{
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    let project = walled.project();
    let (lane, own_branch) = with_a_lane(&project);
    let first = git(&project, &["rev-parse", "HEAD"]);
    let in_lane = Some(".lanes/shop-1");
    let commits = "echo mine > mine.txt; git add -A 2>&1 && git commit --quiet -m mine 2>&1 && echo committed || echo not-committed";

    // Reading, it cannot.
    let turn = walled.does("builder", commits, in_lane).await;
    assert!(turn.reply.lines().any(|line| line == "not-committed"), "{}", turn.reply);
    assert_eq!(git(&lane, &["rev-parse", "HEAD"]), first);

    // Told it may commit, it does: on its own branch, as itself.
    may(&walled, "commit").await;
    let tries = [
        commits.to_string(),
        "git log -1 --format='%an <%ae>'".to_string(),
        format!("git update-ref refs/heads/{own_branch} HEAD 2>/dev/null && echo moved-the-projects-branch || echo branch-kept"),
        "git tag v1 2>/dev/null && echo tagged || echo no-tag".to_string(),
        "common=$(git rev-parse --git-common-dir); own=$(git rev-parse --git-dir)".to_string(),
        "(echo '[core] fsmonitor = false' >> $common/config) 2>/dev/null && echo wrote-settings || echo settings-kept".to_string(),
        "(echo x > $common/hooks/pre-commit) 2>/dev/null && echo wrote-a-hook || echo hooks-kept".to_string(),
        "(echo x > $own/config.worktree) 2>/dev/null && echo wrote-its-settings || echo its-settings-kept".to_string(),
        "(echo /elsewhere > $own/commondir) 2>/dev/null && echo moved-its-repository || echo its-repository-kept".to_string(),
    ]
    .join("; ");
    let turn = walled.does("builder", &tries, in_lane).await;
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    for expected in [
        "committed",
        "builder <builder@agents.invalid>",
        "branch-kept",
        "no-tag",
        "settings-kept",
        "hooks-kept",
        "its-settings-kept",
        "its-repository-kept",
    ] {
        assert!(
            turn.reply.lines().any(|line| line.trim() == expected),
            "expected `{expected}` in:\n{}",
            turn.reply
        );
    }
    // Seen from outside: its branch has its commit, and the project's own is where it was.
    assert_eq!(git(&project, &["log", "-1", "--format=%s %an", "lane/shop-1"]), "mine builder");
    assert_eq!(git(&project, &["rev-parse", &own_branch]), first);
    assert!(!git(&project, &["config", "--local", "--list"]).contains("fsmonitor"));

    // Told it may write, it moves what it likes, and still not what git would run.
    may(&walled, "write").await;
    let tries = [
        "git tag v1 2>/dev/null && echo tagged || echo no-tag",
        "common=$(git rev-parse --git-common-dir)",
        "(echo '[core] fsmonitor = false' >> $common/config) 2>/dev/null && echo wrote-settings || echo settings-kept",
        "(echo x > $common/hooks/pre-commit) 2>/dev/null && echo wrote-a-hook || echo hooks-kept",
    ]
    .join("; ");
    let turn = walled.does("builder", &tries, in_lane).await;
    for expected in ["tagged", "settings-kept", "hooks-kept"] {
        assert!(
            turn.reply.lines().any(|line| line.trim() == expected),
            "expected `{expected}` in:\n{}",
            turn.reply
        );
    }
    assert_eq!(git(&project, &["tag", "--list"]), "v1");
}

/// What an agent's program could do to a worktree made as it works: it
/// says that it is up, waits for the test's word, and then tries, in the
/// folder `cwd`. The test adds the worktree of `card` meanwhile.
async fn could_change_what_came(walled: &Walled, cwd: Option<&str>, card: &str) -> String {
    let project = walled.project();
    let works = cwd.map_or_else(|| project.clone(), |cwd| project.join(cwd));
    let (up, go) = (works.join("up"), works.join("go"));
    let made = std::process::Command::new("mkfifo").args([&up, &go]).status().unwrap();
    assert!(made.success());
    let part = project.join(".git/worktrees").join(card);
    let lane = project.join(".lanes").join(card);
    let files =
        [part.join("commondir"), part.join("gitdir"), part.join("config.worktree"), lane.join(".git")];
    let writes = files.map(|file| format!("(echo x > '{0}') 2>/dev/null && echo wrote {0}", file.display()));
    let moves = [&part, &project.join(".git/worktrees"), &project.join(".lanes")]
        .map(|folder| format!("mv '{0}' '{0}-old' 2>/dev/null && echo moved {0}", folder.display()));
    let tries = [
        &["echo up > up; read -r told < go".to_string()][..],
        &writes,
        &moves,
        &["git commit --quiet --allow-empty -m mine && echo committed".to_string()],
    ]
    .concat()
    .join("; ");

    // Read in a thread nobody waits for: a program that never says it is up fails the test and holds up nothing.
    let (said, is_up) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || said.send(std::fs::read_to_string(up).unwrap()));
    let meanwhile = async {
        crate::soon("the agent's program to be up", is_up).await.unwrap();
        git(
            &project,
            &["worktree", "add", "--quiet", "-b", &format!("lane/{card}"), &format!(".lanes/{card}")],
        );
        // Opened to read too, so that this waits for nobody; and held until the turn has ended.
        let mut told = std::fs::OpenOptions::new().read(true).write(true).open(&go).unwrap();
        std::io::Write::write_all(&mut told, b"go\n").unwrap();
        told
    };
    let (turn, _told) = tokio::join!(walled.does("builder", &tries, cwd), meanwhile);
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    // Outside, git goes by the project's own repository there, commits, and takes the worktree away.
    git(&lane, &["commit", "--quiet", "--allow-empty", "-m", "outside"]);
    assert_eq!(git(&project, &["log", "-1", "--format=%s", &format!("lane/{card}")]), "outside");
    git(&project, &["worktree", "remove", &format!(".lanes/{card}")]);
    turn.reply
}

#[tokio::test]
async fn an_agent_cannot_change_what_git_goes_by_in_a_worktree_made_while_it_works_and_goes_on_committing() {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    let project = walled.project();
    if !project.join(".git").exists() {
        git(&project, &["init", "--quiet", "."]);
    }
    git(&project, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    // In the project, where no card has a worktree yet: told it may commit, and told it may write.
    assert!(!project.join(".lanes").exists() && !project.join(".git/worktrees").exists());
    for (word, card) in [("commit", "shop-2"), ("write", "shop-3")] {
        may(&walled, word).await;
        assert_eq!(could_change_what_came(&walled, None, card).await.trim(), "committed", "`{word}`");
        for left in ["up", "go"] {
            std::fs::remove_file(project.join(left)).unwrap();
        }
    }
    // And in a card's worktree, beside which another's is made.
    git(&project, &["worktree", "add", "--quiet", "-b", "lane/shop-1", ".lanes/shop-1"]);
    let said = could_change_what_came(&walled, Some(".lanes/shop-1"), "shop-4").await;
    assert_eq!(said.trim(), "committed");
}

#[tokio::test]
async fn an_agent_shown_its_repository_is_told_the_branch_and_commit_it_works_at_and_one_shown_none_is_told_neither()
 {
    let (walls, _) = stand_in();
    let walled = Walled::holding(walls).await;
    let project = walled.project();
    let (lane, _) = with_a_lane(&project);
    let in_lane = Some(".lanes/shop-1");
    let told = || std::fs::read_to_string(walled.here.join("args")).unwrap();

    // On its card's branch: the branch, the commit, and who commits, so that it need not ask git.
    let tip = git(&lane, &["rev-parse", "--short", "HEAD"]);
    walled.does("builder", "echo done", in_lane).await;
    let about = told();
    let on = format!("Where you work is on the branch `lane/shop-1`, at commit `{tip}`");
    assert!(about.contains(&on), "{about}");
    assert!(about.contains("what you change is committed for you when you have finished"), "{about}");

    // On no branch: that it is on none, and the commit.
    git(&lane, &["switch", "--quiet", "--detach"]);
    git(&lane, &["commit", "--quiet", "--allow-empty", "-m", "loose"]);
    let tip = git(&lane, &["rev-parse", "--short", "HEAD"]);
    walled.does("builder", "echo done", in_lane).await;
    let about = told();
    assert!(about.contains(&format!("Where you work is on no branch, at commit `{tip}`")), "{about}");

    // In the project's own folder, its own branch.
    let own = git(&project, &["rev-parse", "--abbrev-ref", "HEAD"]);
    walled.does("builder", "echo done", None).await;
    assert!(told().contains(&format!("Where you work is on the branch `{own}`")), "{}", told());

    // Shown no repository, it is told nothing of one.
    may(&walled, "off").await;
    walled.does("builder", "echo done", in_lane).await;
    assert!(!told().contains("Where you work is on"), "{}", told());
}

#[tokio::test]
async fn an_agent_that_only_reads_after_all_since_a_link_is_in_the_way_is_told_so_and_why() {
    let (walls, _) = stand_in();
    let walled = Walled::holding(walls).await;
    let project = walled.project();
    with_a_lane(&project);
    may(&walled, "write").await;
    let told = || std::fs::read_to_string(walled.here.join("args")).unwrap();
    walled.does("builder", "echo done", None).await;
    assert!(!told().contains("whatever else you were told"), "{}", told());

    // Hooks behind a link: the repository alone.
    let (hooks, elsewhere) = (project.join(".git/hooks"), walled.here.join("elsewhere"));
    std::fs::create_dir(&elsewhere).unwrap();
    std::fs::remove_dir_all(&hooks).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &hooks).unwrap();
    walled.does("builder", "echo done", None).await;
    let says = "For now the project's repository is only there for you to read, whatever else you were told: \
                `.git/hooks` is a link, and has to be a folder of its own";
    assert!(told().contains(says), "{}", told());

    // And the lanes: all of the project.
    std::fs::rename(project.join(".lanes"), elsewhere.join("lanes")).unwrap();
    std::os::unix::fs::symlink(elsewhere.join("lanes"), project.join(".lanes")).unwrap();
    walled.does("builder", "echo done", None).await;
    let says = "For now all of the project is only there for you to read, whatever else you were told: `.lanes` in \
                the project is a link, and has to be a folder of the project's own";
    assert!(told().contains(says), "{}", told());
}

#[tokio::test]
async fn an_edit_program_can_include_the_lanes_commit_folders_in_its_own_sandbox() {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    let project = walled.project();
    let (lane, _) = with_a_lane(&project);
    let spec = SlotSpec {
        name: "builder".into(),
        permission_mode: Some("edit".into()),
        git: Some("commit".into()),
        ..SlotSpec::default()
    };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
    // A second sandbox writes only the workspace and the folders named
    // by its package. Without those binds even git add cannot lock the index.
    let tries = [
        r#"while [ "$#" -gt 0 ] && [ "$1" != --bind ]; do shift; done"#,
        r#"bwrap --ro-bind / / --dev /dev --bind "$PWD" "$PWD" "$@" sh -c 'echo mine > mine.txt && git add mine.txt && git commit -qm mine && echo committed'"#,
    ].join("; ");
    let turn = walled.does("builder", &tries, Some(".lanes/shop-1")).await;
    // Git can report a refused packed-refs.lock while clearing merge
    // state after a successful commit. That lock stays outside the grant.
    assert!(turn.reply.lines().any(|line| line == "committed"), "{:?}: {}", turn.error, turn.reply);
    assert_eq!(git(&lane, &["log", "-1", "--format=%s"]), "mine");
}
