//! Where a command says that it works (`cwd`): in its project's folder, or
//! in one that its project's setting shows it, as the setting shows it, and
//! nowhere else, however the folder is written; asked of a step, of a
//! service each time it is started, of its health check, and of a step a
//! hub sent to this device.
//!
//! As `later.rs`: asked of the system's own holder, where there is one. The
//! home and the factory's data are folders the test makes.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hosting::{Apart, Ruled, Shows};
use kernel::{Cancel, Source, fields};
use runner::RunInfo;
use serde_json::{Value, json};
use tokio::io::AsyncReadExt;

use crate::later::with_a_file;
use crate::plan::{plan, step as decided};
use crate::refused::{Project, command, held};
use crate::without::pipe;
use crate::{Rig, soon, step, user};

/// What a command does where it works, for as much of it as it may.
const TAKES: &str = "cat secret; echo x > planted; echo x >> secret; rm -rf .git; true";

/// A factory whose project is the rig's folder, and what is beside it.
struct Beside {
    rig: Rig,
    project: Project,
    /// A folder with another project in it (`other`, a repository), a home and
    /// the factory's data, each with something of its own.
    around: Project,
    /// What the project's setting shows, and to whom.
    ruled: Arc<Mutex<Ruled>>,
}

fn shows(reads: &[&Path], changes: &[&Path]) -> Ruled {
    let all = |folders: &[&Path]| folders.iter().map(|folder| folder.to_path_buf()).collect();
    Ruled::Walled {
        owner: true,
        shows: Shows { reads: all(reads), changes: all(changes), ..Shows::default() },
    }
}

impl Beside {
    /// Nothing where this system holds no wall.
    async fn made() -> Option<Beside> {
        held()?;
        let rig = Rig::holding(crate::system_walls()).await;
        let project = Project::at(&rig.dir, &[]);
        with_a_file(&project);
        let around = Project::with(&[]);
        for file in ["other/secret", "other/in/secret", "home/.ssh/secret", "data/journals/secret"] {
            let file = around.0.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "theirs\n").unwrap();
        }
        around.git(&["init", "--quiet", "other"]);
        let beside = Beside { rig, project, around, ruled: Arc::new(Mutex::new(shows(&[], &[]))) };
        beside.told();
        Some(beside)
    }

    /// Tells the factory what its commands are kept from, and what the setting shows: again once it was started again.
    fn told(&self) {
        self.rig.hosting.keeps_apart(Apart {
            data: self.at("data"),
            home: Some(self.at("home")),
            settings: self.at("home/.config/factory"),
            ..Apart::default()
        });
        let ruled = self.ruled.clone();
        self.rig.hosting.judged_by(Arc::new(move |_, _| {
            let ruled = ruled.lock().unwrap().clone();
            Box::pin(async move { ruled })
        }));
    }

    fn rules(&self, ruled: Ruled) {
        *self.ruled.lock().unwrap() = ruled;
    }

    fn at(&self, name: &str) -> PathBuf {
        self.around.0.join(name)
    }

    /// Runs `script` as a step of the project that says it works in `cwd`.
    async fn works(&self, cwd: &Path, script: &str) -> RunInfo {
        command(&self.rig, json!({ "run": script, "cwd": cwd })).await
    }

    /// Why a command that says it works in `cwd` is not started, though it is there; nothing beside the project was
    /// read or changed for it.
    async fn refused(&self, cwd: &Path) -> String {
        let before = all_in(&self.around.0);
        let run = self.works(cwd, TAKES).await;
        assert!(all_in(&self.around.0) == before, "{}: something was changed", cwd.display());
        why(&run, cwd)
    }
}

/// Why the step of `run` was not started: its program began nothing and printed nothing.
fn why(run: &RunInfo, cwd: &Path) -> String {
    let one = step(run, "one");
    let why =
        one.error.clone().unwrap_or_else(|| panic!("{}: it was started: {:?}", cwd.display(), one.output));
    assert!(why.contains(" is not started: "), "{}: {why}", cwd.display());
    why
}

/// Every file in `folder` and what is in it, and every folder and link.
fn all_in(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    for at in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
        if at.is_dir() && !at.is_symlink() {
            all.extend(all_in(&at));
        }
        let holds = if at.is_file() { std::fs::read(&at).unwrap() } else { Vec::new() };
        all.insert(at, holds);
    }
    all
}

#[tokio::test]
async fn a_command_works_in_no_folder_that_neither_its_project_nor_the_setting_names() {
    let Some(beside) = Beside::made().await else { return };
    let (project, other) = (&beside.project.0, beside.at("other"));
    // As the project is called, with more after it: a name is not a path.
    let longer = PathBuf::from(format!("{}-more", project.display()));
    symlink(&other, project.join("led")).unwrap();
    symlink(other.join("in"), project.join("led-in")).unwrap();
    std::fs::create_dir(&longer).unwrap();
    let up = Path::new("..").join(beside.around.0.file_name().unwrap()).join("other");

    // Whoever meets it is told which folder, and what to do; and nobody is sent to add one that no setting may name.
    let add = ["What its commands are shown", "`shell`", "help wall"];
    let never = ["never shown to a command"];
    let mut wrong = Vec::new();
    for (cwd, whole, told) in [
        (other.clone(), other.clone(), &add[..]),
        (other.join("in"), other.join("in"), &add),
        (up.clone(), other.clone(), &add),
        (project.join(&up).join("in"), other.join("in"), &add),
        ("led".into(), other.clone(), &add),
        ("led/in".into(), other.join("in"), &add),
        ("led-in".into(), other.join("in"), &add),
        (longer.clone(), longer.clone(), &add),
        // A folder in the home of whoever runs the factory is one a setting may name, and the home is not.
        (beside.at("home/.ssh"), beside.at("home/.ssh"), &add),
        (beside.at("home"), beside.at("home"), &never),
        (beside.at("data"), beside.at("data"), &never),
        (beside.at("data/journals"), beside.at("data/journals"), &never),
        (beside.around.0.clone(), beside.around.0.clone(), &never),
        ("/".into(), "/".into(), &never),
    ] {
        // Put back each time, so that one let through does not hide the next.
        std::fs::write(other.join("secret"), "theirs\n").unwrap();
        let before = all_in(&beside.around.0);
        let run = beside.works(&cwd, TAKES).await;
        let changed = all_in(&beside.around.0) != before;
        let why = step(&run, "one").error.clone().unwrap_or_else(|| "it was started".into());
        let says = [" is not started: ", &*format!("`{}`", whole.display())];
        let said = says.iter().chain(told).all(|says| why.contains(says));
        if changed || !said || why.contains("`shell`") != (told == add) {
            wrong.push(format!("{} (changed: {changed}): {why}", cwd.display()));
        }
    }
    let _ = std::fs::remove_dir_all(&longer);
    assert!(wrong.is_empty(), "{wrong:#?}");

    // One that is not there is said to be so, as it always was.
    for cwd in ["nowhere".into(), beside.at("nowhere")] {
        let run = beside.works(&cwd, "echo began").await;
        let said = format!("the working directory {} does not exist", project.join(&cwd).display());
        assert_eq!(step(&run, "one").error.as_deref(), Some(&*said));
    }
}

#[tokio::test]
async fn a_command_works_anywhere_in_its_project_and_in_a_cards_lane_and_a_builds_folder() {
    let Some(beside) = Beside::made().await else { return };
    let project = &beside.project;
    project.git(&["worktree", "add", "--quiet", "-B", "lane/shop-1", ".lanes/shop-1"]);
    project.git(&["worktree", "add", "--quiet", "--detach", ".builds/dev", "HEAD"]);
    std::fs::create_dir_all(project.0.join("src/in")).unwrap();
    symlink("src/in", project.0.join("led")).unwrap();
    for cwd in ["", ".", "src", "src/../src/in", "led", ".lanes/shop-1", ".builds/dev"] {
        for cwd in [PathBuf::from(cwd), project.0.join(cwd)] {
            let run = beside.works(&cwd, "echo built > built && cat built && pwd -P").await;
            let whole = project.0.join(&cwd).canonicalize().unwrap();
            let said = format!("built\n{}", whole.display());
            assert_eq!(step(&run, "one").error, None, "{}", cwd.display());
            assert_eq!(step(&run, "one").output["stdout"], said, "{}", cwd.display());
            std::fs::remove_file(whole.join("built")).unwrap();
        }
    }
    // Where the lanes are is a link: what is said is what is in the way, and not that a setting could show it.
    std::fs::rename(project.0.join(".lanes"), beside.at("lanes")).unwrap();
    symlink(beside.at("lanes"), project.0.join(".lanes")).unwrap();
    let why = beside.refused(Path::new(".lanes/shop-1")).await;
    assert!(why.contains("`.lanes` in the project is a link, and has to be a folder"), "{why}");
}

#[tokio::test]
async fn a_command_works_in_a_folder_the_setting_names_and_is_shown_what_that_says_and_no_more() {
    let Some(beside) = Beside::made().await else { return };
    let does = "cat secret; echo x > made && echo made; rm -f made; test -e ../secret || echo alone";
    let named = beside.at("other/in");
    symlink(&named, beside.rig.path("led")).unwrap();
    std::fs::create_dir(named.join("deep")).unwrap();
    std::fs::write(named.join("deep/secret"), "theirs\n").unwrap();
    let of = |run: &RunInfo| (step(run, "one").error.clone(), step(run, "one").output["stdout"].clone());

    beside.rules(shows(&[], &[&named]));
    for cwd in [named.clone(), "led".into()] {
        assert_eq!(of(&beside.works(&cwd, does).await), (None, json!("theirs\nmade\nalone")));
    }
    // Only read, as the setting has it: working there gives nobody more.
    beside.rules(shows(&[&named], &[]));
    for cwd in [named.clone(), "led".into()] {
        assert_eq!(of(&beside.works(&cwd, does).await), (None, json!("theirs\nalone")));
    }
    let run = beside.works(&named.join("deep"), "cat secret; echo x > made && echo made; true").await;
    assert_eq!(of(&run), (None, json!("theirs")));
    // One in the home is one a setting may name.
    beside.rules(shows(&[&beside.at("home/.ssh")], &[]));
    assert_eq!(of(&beside.works(&beside.at("home/.ssh"), "cat secret").await), (None, json!("theirs")));

    // It names that folder and not the one around it, nor what is beside it; and a file shows no folder.
    beside.rules(shows(&[&beside.at("other/secret")], &[&named]));
    for cwd in ["other", "home/.ssh"] {
        let why = beside.refused(&beside.at(cwd)).await;
        assert!(why.contains("`shell`"), "{why}");
    }
    // What is never shown is not by being named, as ever.
    beside.rules(shows(&[], &[&beside.at("data/journals")]));
    let run = beside.works(&beside.at("data/journals"), TAKES).await;
    assert!(step(&run, "one").error.as_deref().unwrap().contains("never shown to a command"));
}

#[tokio::test]
async fn the_owners_command_is_held_too_unless_the_setting_says_it_runs_with_no_wall() {
    let Some(beside) = Beside::made().await else { return };
    // Whoever is said to be the owner here is walled as anybody (`shows`).
    beside.refused(&beside.at("other/in")).await;
    beside.rules(Ruled::Open("its owner said so".into()));
    let run = beside.works(&beside.at("other/in"), "cat secret; echo x > planted").await;
    assert_eq!(
        (step(&run, "one").error.clone(), &step(&run, "one").output["stdout"]),
        (None, &json!("theirs"))
    );
    assert!(beside.at("other/in/planted").is_file());
}

#[tokio::test]
async fn a_step_with_no_project_works_in_its_home_and_nowhere_outside_it() {
    let Some(beside) = Beside::made().await else { return };
    let alone = |with: Value| plan("alone", &[], vec![decided("one", "shell", with)], json!({}));
    let run = beside.rig.run(alone(json!({ "run": "mkdir -p in && pwd -P" })), json!({})).await;
    let home = PathBuf::from(step(&run, "one").output["stdout"].as_str().unwrap());
    let run = beside.rig.run(alone(json!({ "run": "echo x > made", "cwd": "in" })), json!({})).await;
    assert_eq!(step(&run, "one").error, None);
    assert!(home.join("in/made").is_file());

    let before = all_in(&beside.around.0);
    symlink(beside.at("other"), home.join("led")).unwrap();
    for cwd in [beside.at("other"), beside.at("home/.ssh"), "..".into(), "led".into(), beside.rig.dir.clone()]
    {
        let run = beside.rig.run(alone(json!({ "run": TAKES, "cwd": cwd })), json!({})).await;
        // It has no setting for anybody to change.
        let why = why(&run, &cwd);
        assert!(why.contains("in a home of its own") && !why.contains("`shell`"), "{}: {why}", cwd.display());
    }
    assert!(all_in(&beside.around.0) == before);
}

/// What a step a hub sent here came to: what it printed, or why it was not started.
async fn sent(beside: &Beside, project: &str, with: Value) -> Result<String, String> {
    let call = runner::RemoteCall {
        action: "shell".into(),
        args: fields(with),
        principal: user(),
        project: Some(project.into()),
        origin: Source::actor("user:ada"),
        attempt: 1,
        env: BTreeMap::new(),
        secrets: BTreeMap::new(),
        cancel: Cancel::new(),
        on_log: Arc::new(|_, _| {}),
    };
    let ended = beside.rig.engine.run_remote(call).await;
    ended.map(|said| said["stdout"].as_str().unwrap().to_string()).map_err(|err| err.message)
}

#[tokio::test]
async fn a_step_a_hub_sends_is_held_the_same_and_one_of_a_project_not_here_works_in_its_home() {
    let Some(beside) = Beside::made().await else { return };
    let dir = beside.rig.dir.clone();
    beside.rig.engine.set_workdirs(Arc::new(move |project| (project == Some("shop")).then(|| dir.clone())));
    let before = all_in(&beside.around.0);
    let works = sent(&beside, "shop", json!({ "run": "pwd -P" })).await;
    assert_eq!(works, Ok(beside.rig.dir.canonicalize().unwrap().display().to_string()));
    for project in ["shop", "elsewhere"] {
        let ended = sent(&beside, project, json!({ "run": TAKES, "cwd": beside.at("other/in") })).await;
        assert!(ended.as_ref().is_err_and(|why| why.contains(" is not started: ")), "{project}: {ended:?}");
    }
    assert!(all_in(&beside.around.0) == before);

    // The folder the daemon was started in is no project's: one that has none here is not shown it.
    let works = PathBuf::from(sent(&beside, "elsewhere", json!({ "run": "pwd -P" })).await.unwrap());
    assert_ne!(works, std::env::current_dir().unwrap().canonicalize().unwrap());
    assert!(works.starts_with(beside.rig.path(".run/homes").canonicalize().unwrap()), "{}", works.display());
}

/// Starts a service of the project that says it works in `cwd`, writes there, and ends each time `go` is written to.
/// Each check of its health that finds it at work says so in `asked`, and ends once `answer` is written to.
async fn serves(beside: &Beside, cwd: &Path) -> (runner::Applied, RunInfo) {
    let run = format!("{TAKES}; read -r told < '{}'; exit 1", beside.rig.path("go").display());
    // Healthy only once the service has written, which its check does not wait for.
    let check = format!(
        "echo x > checked; test -e planted && echo asked > '{}' && read -r told < '{}'",
        beside.rig.path("asked").display(),
        beside.rig.path("answer").display()
    );
    let health = json!({ "cmd": check, "interval": "100ms", "timeout": "1m", "unhealthy_after": 1 });
    let with = json!({
        "name": "web", "run": run, "cwd": cwd, "health": health, "restart": "always", "restart_backoff": "1ms",
    });
    let started = plan("serves", &[], vec![decided("one", "service.start", with)], json!({}));
    let asked = runner::Apply { project: Some("shop".into()), ..beside.rig.request(started, json!({})) };
    let applied = beside.rig.engine.apply(asked).await.unwrap();
    let run = beside.rig.finished(&applied).await;
    (applied, run)
}

#[tokio::test]
async fn a_service_is_started_in_no_such_folder_the_first_time() {
    let Some(beside) = Beside::made().await else { return };
    symlink(beside.at("other/in"), beside.rig.path("led")).unwrap();
    let before = all_in(&beside.around.0);
    for cwd in [beside.at("other/in"), beside.at("home/.ssh"), beside.at("data/journals"), "led".into()] {
        let (_, run) = serves(&beside, &cwd).await;
        why(&run, &cwd);
        assert!(beside.rig.hosting.services().is_empty());
    }
    assert!(all_in(&beside.around.0) == before);
}

/// Waits for a `topic` of the service's with a reason that is `wanted`. Where none comes, every reason it gave is said.
async fn said(beside: &Beside, topic: &str, wanted: impl Fn(&str) -> bool) {
    let reason = |event: &kernel::Event| event.data["reason"].as_str().unwrap_or_default().to_string();
    let comes = beside.rig.event(topic, |event| wanted(&reason(event)));
    if tokio::time::timeout(Duration::from_secs(25), comes).await.is_err() {
        let all = beside.rig.events("service.*").await;
        let all: Vec<_> = all.iter().map(|event| (event.topic.clone(), reason(event))).collect();
        panic!("no `{topic}` with the reason that is waited for: {all:#?}");
    }
}

#[tokio::test]
async fn a_service_is_started_again_in_no_such_folder_and_its_health_is_not_asked_there() {
    // Its folder is one it was kept with by a program from before; or one that has become a link since.
    for kept in [true, false] {
        let Some(mut beside) = Beside::made().await else { return };
        let mut go = pipe(&beside.rig.path("go"));
        // Kept open to write in too, so that what reads it waits for a check, and not for one that writes.
        let (_open, mut answer) = (pipe(&beside.rig.path("asked")), pipe(&beside.rig.path("answer")));
        let mut asked =
            tokio::net::unix::pipe::OpenOptions::new().open_receiver(beside.rig.path("asked")).unwrap();
        let mut under_way = async || {
            soon("a check of its health", asked.read_exact(&mut [0; "asked\n".len()])).await.unwrap();
        };
        let sub = beside.rig.path("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("secret"), "its own\n").unwrap();
        let (applied, run) = serves(&beside, Path::new("sub")).await;
        assert_eq!(step(&run, "one").error, None);
        under_way().await;
        writeln!(answer, "well").unwrap();
        said(&beside, "service.healthy", |_| true).await;
        assert!(sub.join("planted").is_file() && sub.join("checked").is_file());
        // The next is held until the folder is another: one planned in between would fail for a reason of its own, and
        // that it is unhealthy is said once only.
        under_way().await;

        let before = all_in(&beside.around.0);
        let elsewhere = beside.at("other/in");
        if kept {
            let to = elsewhere.display().to_string();
            let written =
                beside.rig.journal.db().call(move |db| db.execute("UPDATE services SET cwd = ?1", [to]));
            assert_eq!(written.await.unwrap(), 1);
            beside.rig.restart().await;
            beside.told();
        } else {
            std::fs::rename(&sub, beside.rig.path("sub-was")).unwrap();
            symlink(&elsewhere, &sub).unwrap();
        }
        writeln!(answer, "well").unwrap();
        let says = |why: &str| {
            why.contains(" is not started: ") && why.contains(&format!("`{}`", elsewhere.display()))
        };
        said(&beside, "service.unhealthy", says).await;
        writeln!(go, "go").unwrap();
        said(&beside, "service.failed", says).await;
        assert!(all_in(&beside.around.0) == before, "kept: {kept}");
        beside.rig.engine.stop(&applied.instance).await.unwrap();
    }
}
