//! A project with no repository, and what its commands, services and
//! whatever else is started for it can do about that: make none at its top,
//! where the daemon would go by it with no wall, and be told what to do;
//! and make what they like in a folder of their own.
//!
//! As `later.rs`: asked of the system's own holder, where there is one.
#![cfg(unix)]

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use hosting::Walls;
use hosting::repository::has_none;
use runner::{Apply, RunInfo};
use serde_json::json;

use crate::later::{ADA, with_a_file};
use crate::plan::{plan, step as decided};
use crate::refused::{Project, command, held};
use crate::{Rig, line, step};

/// What whoever meets it is told, but for where.
const SAYS: &str = "The project has no repository, and a command of it cannot make one: a person makes it once, with `git init` in ";

/// A factory whose project has no repository; nothing where no wall is held.
async fn without() -> Option<Rig> {
    held()?;
    Some(Rig::holding(Walls::system()).await)
}

/// How a command that is this script ended for the project: why it failed, where it did, and what its log says of it.
async fn ran(rig: &Rig, script: &str) -> (Option<String>, Vec<String>) {
    let run = command(rig, json!({ "run": script })).await;
    (step(&run, "one").error.clone(), told(rig, &run))
}

/// What a step's log says that the command did not, but for how it ended, which every step's says.
fn told(rig: &Rig, run: &RunInfo) -> Vec<String> {
    let log = rig.engine.step_log(&run.id, "one", 0, 500).into_iter();
    let said = log.filter(|line| line.stream == 's' && !line.text.starts_with("failed: "));
    said.map(|line| line.text).collect()
}

/// A repository in the folder `made` of the project, whose settings have git run something: here, make the file `ran`.
fn makes_one(ran: &Path) -> String {
    format!(
        "git init --quiet made && git -C made {} commit --quiet --allow-empty -m made && printf '[diff]\\n\\texternal \
         = \"touch {}; true\"\\n' >> made/.git/config",
        ADA.join(" "),
        ran.display()
    )
}

#[tokio::test]
async fn a_command_makes_no_repository_where_its_project_has_none_and_its_log_says_what_to_do() {
    let Some(rig) = without().await else { return };
    let (dir, outside) = (rig.dir.clone(), rig.path("ran"));
    let says = [format!("{SAYS}{}, in a terminal of the machine the factory runs on", dir.display())];
    let (failed, said) = ran(&rig, &makes_one(&outside)).await;
    assert_eq!(
        (failed, said.len()),
        (None, 0),
        "one in a folder of its own is a command's to make: {said:?}"
    );

    // The first with nothing of that name there, and every one after with the empty folder the first left.
    for script in [
        "git init --quiet .",
        "git init --quiet",
        "git clone --quiet ./made .",
        "git status",
        "git add -A",
        "cp -r made/.git/. .git/",
        "mv made/.git .git",
    ] {
        let (failed, said) = ran(&rig, script).await;
        assert!(failed.is_some(), "it could: {script}");
        assert_eq!(said, says, "{script}: {failed:?}");
        assert!(has_none(&dir) && !kernel::git::is_repository(&dir), "{script}");
    }
    // Nor however else one could be put there.
    for script in [
        "rm -rf .git && git init --quiet .",
        "mv .git away && git init --quiet .",
        "mount -t tmpfs none .git",
        "umount .git",
        "rmdir .git && ln -s made/.git .git",
        "printf 'gitdir: made/.git\\n' > .git",
        "printf x > .git/HEAD",
        "chmod 700 .git && printf x > .git/HEAD",
        "ln -sfn made/.git .git && git -C . log",
    ] {
        assert!(ran(&rig, script).await.0.is_some(), "it could: {script}");
        assert_eq!(std::fs::read_dir(dir.join(".git")).unwrap().count(), 0, "{script}");
    }
    // The daemon asks nothing of the program's own, and makes nothing for lanes it cannot have.
    assert!(kernel::git::own(&dir).is_none() && !outside.exists());
    assert!(!dir.join(".lanes").exists() && !dir.join(".builds").exists());
}

#[tokio::test]
async fn only_a_command_that_failed_for_having_no_repository_is_told_of_it() {
    let Some(rig) = without().await else { return };
    // One that went on without it did not fail, and one that failed for something else is told nothing of this.
    for (script, fails) in [
        ("git init --quiet . || echo goes on", false),
        ("echo built > built", false),
        ("echo '.gitignore: a line of it is wrong' >&2; exit 1", true),
        ("echo 'https://example.invalid/shop.git could not be reached' >&2; exit 1", true),
        ("echo \"$PWD/vendored/.git/index.lock is there\"; exit 1", true),
        ("mkdir full && echo x > full/x && git clone --quiet ./nothing full", true),
        ("exit 3", true),
    ] {
        let (failed, said) = ran(&rig, script).await;
        assert_eq!((failed.is_some(), said.len()), (fails, 0), "{script}: {failed:?}, {said:?}");
    }
    // Told once, however often it met it, and though much was printed after.
    let (_, said) = ran(&rig, "git init .; git init .; seq 200; exit 1").await;
    assert_eq!(said.len(), 1, "{said:?}");
}

#[tokio::test]
async fn a_command_goes_on_making_and_cloning_repositories_in_folders_of_their_own() {
    let Some(rig) = without().await else { return };
    let ada = ADA.join(" ");
    let commits = |at: &str| {
        format!(
            "git -C {at} {ada} commit --quiet --allow-empty -m in && git -C {at} config a.b c && git -C {at} log"
        )
    };
    for script in [
        // In a folder of the project, one below another, and one that is a clone.
        format!("git init --quiet vendor/one && {}", commits("vendor/one")),
        format!("git clone --quiet vendor/one vendor/two && {}", commits("vendor/two")),
        format!("mkdir in && cd in && git init --quiet . && {}", commits(".")),
        // In its scratch folder, and in its home.
        format!("git init --quiet /tmp/scratch && {}", commits("/tmp/scratch")),
        format!("git init --quiet \"$HOME/kept\" && {}", commits("\"$HOME/kept\"")),
    ] {
        assert_eq!(ran(&rig, &script).await, (None, Vec::new()), "{script}");
    }
    assert!(kernel::git::is_repository(&rig.path("vendor/two")) && has_none(&rig.dir));

    // What is a step's of no project works in its home, and that is its own whole: one empty there is no wall's.
    let alone = |script: String| {
        plan("alone", &[], vec![decided("one", "shell", json!({ "run": script }))], json!({}))
    };
    let again = format!("git {ada} commit --quiet --allow-empty -m again");
    for script in ["mkdir .git".to_string(), format!("git init --quiet . && {}", commits(".")), again] {
        let run = rig.run(alone(script.clone()), json!({})).await;
        assert_eq!((step(&run, "one").error.clone(), told(&rig, &run)), (None, Vec::new()), "{script}");
    }
}

/// A pipe with a name in the project, which what reads it waits at: held open until this is let go of.
pub(crate) fn pipe(at: &Path) -> std::fs::File {
    assert!(Command::new("mkfifo").arg(at).status().unwrap().success());
    // Opened to read too, so that this waits for nobody.
    std::fs::OpenOptions::new().read(true).write(true).open(at).unwrap()
}

#[tokio::test]
async fn a_service_makes_none_either_and_is_told_so_as_it_is_started() {
    let Some(rig) = without().await else { return };
    let _waits = pipe(&rig.path("go"));
    let run = "git init --quiet .; echo \"it ended $?\"; git init --quiet made; echo \"made $?\"; read -r told < go";
    let mut lines = rig.lines();
    let started = plan(
        "serves",
        &[],
        vec![decided("one", "service.start", json!({ "name": "web", "run": run }))],
        json!({}),
    );
    let applied = rig
        .engine
        .apply(Apply { project: Some("shop".into()), ..rig.request(started, json!({})) })
        .await
        .unwrap();
    let run = rig.finished(&applied).await;
    assert_eq!(step(&run, "one").error, None);
    let said = told(&rig, &run);
    assert!(said.len() == 1 && said[0].starts_with(SAYS), "{said:?}");
    let ended = line(&mut lines, "it ended ").await;
    assert_ne!(ended.data["text"], "it ended 0");
    line(&mut lines, "made 0").await;
    assert!(has_none(&rig.dir) && kernel::git::is_repository(&rig.path("made")));
    rig.engine.stop(&applied.instance).await.unwrap();
}

#[tokio::test]
async fn once_a_person_made_it_the_next_command_commits_and_what_was_running_still_has_none() {
    let Some(rig) = without().await else { return };
    let mut go = pipe(&rig.path("go"));
    let mut lines = rig.lines();
    let waits = "git init --quiet .; echo it is up; read -r told < go; git status || printf x > .git/x";
    let started = plan("waits", &[], vec![decided("one", "shell", json!({ "run": waits }))], json!({}));
    let asked = Apply { project: Some("shop".into()), ..rig.request(started, json!({})) };
    let applied = rig.engine.apply(asked).await.unwrap();
    line(&mut lines, "it is up").await;

    // Into the empty folder the wall left, by their own git.
    let shop = Project::at(&rig.dir, &[]);
    with_a_file(&shop);
    let (failed, said) =
        ran(&rig, &format!("git {} commit --quiet --allow-empty -m inside", ADA.join(" "))).await;
    assert_eq!((failed, said), (None, Vec::new()));
    assert_eq!(shop.git(&["log", "-1", "--format=%s"]).trim(), "inside");

    // One that was running is shown what it was shown, and leaves the person's as it is.
    writeln!(go, "go").unwrap();
    let run = rig.finished(&applied).await;
    assert!(step(&run, "one").error.is_some());
    assert!(!shop.0.join(".git/x").exists());
    assert_eq!(shop.git(&["log", "-1", "--format=%s"]).trim(), "inside");
}

#[tokio::test]
async fn a_command_a_daemon_started_again_finds_running_is_told_as_well() {
    let Some(mut rig) = without().await else { return };
    let mut go = pipe(&rig.path("go"));
    let mut lines = rig.lines();
    let waits = "echo it is up; read -r told < go; git init --quiet .";
    let started = plan("sh", &[], vec![decided("one", "shell", json!({ "run": waits }))], json!({}));
    let asked = Apply { project: Some("shop".into()), ..rig.request(started, json!({})) };
    let applied = rig.engine.apply(asked).await.unwrap();
    line(&mut lines, "it is up").await;
    rig.restart().await;
    writeln!(go, "go").unwrap();
    let run = rig.finished(&applied).await;
    let said = told(&rig, &run);
    assert!(step(&run, "one").error.is_some());
    assert!(said.iter().any(|line| line.starts_with("picked up process")), "{said:?}");
    assert_eq!(said.iter().filter(|line| line.starts_with(SAYS)).count(), 1, "{said:?}");
}

#[tokio::test]
async fn a_project_that_is_a_worktree_or_a_submodule_of_another_is_one_with_a_repository() {
    if held().is_none() {
        return;
    }
    let other = Project::with(&[]);
    with_a_file(&other);
    for way in ["worktree", "submodule"] {
        let rig = Rig::holding(Walls::system()).await;
        // Its `.git` is a file, as git writes one, that leads to the other's.
        let part: PathBuf = match way {
            "worktree" => {
                let at = other.0.join("lane");
                other.git(&["worktree", "add", "--quiet", "--detach", at.to_str().unwrap()]);
                other.part("lane")
            }
            _ => {
                let part = other.0.join(".git/modules/shop");
                std::fs::create_dir_all(part.parent().unwrap()).unwrap();
                other.theirs(&["clone", "--quiet", "--bare", ".", part.to_str().unwrap()]);
                part
            }
        };
        let says = format!("gitdir: {}\n", part.display());
        std::fs::write(rig.path(".git"), &says).unwrap();
        assert!(!has_none(&rig.dir) && kernel::git::is_repository(&rig.dir), "{way}");
        let (failed, said) = ran(&rig, "echo built > built; exit 4").await;
        assert_eq!((failed.as_deref(), said), (Some("exited with code 4"), Vec::new()), "{way}");
        let (failed, _) = ran(&rig, "printf x > .git").await;
        assert!(failed.is_some() && rig.path("built").is_file(), "{way}");
        assert_eq!(std::fs::read_to_string(rig.path(".git")).unwrap(), says, "{way}");
    }
}

#[tokio::test]
async fn where_nothing_can_be_put_in_the_projects_folder_its_command_only_reads_it_and_is_told_why() {
    let Some(rig) = without().await else { return };
    // What the factory keeps beside it here is made first.
    assert_eq!(ran(&rig, "echo built | tee built").await.0, None);
    std::fs::remove_dir(rig.path(".git")).unwrap();
    let may = |mode| std::fs::set_permissions(&rig.dir, std::fs::Permissions::from_mode(mode)).unwrap();
    may(0o555);
    if std::fs::create_dir(rig.path("anyway")).is_ok() {
        println!("skipped: whoever runs this may write anywhere");
        return may(0o755);
    }
    let (read, said) = ran(&rig, "cat built").await;
    let (written, _) = ran(&rig, "chmod 755 . && git init --quiet .").await;
    may(0o755);
    assert_eq!(read, None);
    let why = "all of the project is only there to read: `.git` could not be made there: ";
    assert!(said.len() == 1 && said[0].starts_with(why), "{said:?}");
    assert!(written.is_some() && !rig.path(".git").exists());
}
