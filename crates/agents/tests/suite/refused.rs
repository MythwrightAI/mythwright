//! A turn whose wall was refused because another card's worktree was taken
//! away as the program was being started: it is started again at once, with
//! the wall planned anew, and only where its program never began.
//!
//! What holds the wall here is a stand-in that takes away what a test says
//! at the one moment that matters, after the wall is planned and before it
//! is held. Then it does as the system's holder does, or has that one do it
//! where there is one: each test is played both ways.
//!
//! Unix's alone, as the tests of walls are (`walls.rs`).
#![cfg(unix)]

use std::path::{Path, PathBuf};

use agents::SlotSpec;
use hosting::Walls;
use kernel::Event;

use crate::gitted::git;
use crate::walls::Walled;
use crate::{Rig, ada};

/// Does as the system's holder does with what is told here: refuses a path
/// that is not there before anything is started, and makes the mark last.
const PRETENDS: &str = r#"holds() {
  while [ "$1" != "--" ]; do
    case "$1" in
      --bind|--ro-bind)
        [ -e "$2" ] || { echo "bwrap: Can't find source path $2: No such file or directory" >&2; return 1; }
        [ "$3" = /.wall ] && mark=$2
        shift 3 ;;
      --dir) mkdir "$mark/${2##*/}"; shift 2 ;;
      *) shift ;;
    esac
  done
  shift
  "$@"
}"#;

/// A project with a worktree for each of six cards, an agent `builder`
/// that may write to its repository, and what a test has go as it starts.
struct Landing {
    walled: Walled,
    holder: PathBuf,
}

impl Landing {
    /// Behind the stand-in, and behind the system's own holder where the system holds a wall.
    async fn each() -> Vec<Landing> {
        let mut each = vec![Landing::held_by(PRETENDS, Walls::Told).await];
        match crate::system_walls() {
            system @ Walls::Held(_) if system.can().is_ok() => {
                let Walls::Held(holder) = system else { unreachable!() };
                let holds = format!("holds() {{ '{}' \"$@\"; }}", holder.display());
                each.push(Landing::held_by(&holds, Walls::Held).await);
            }
            _ => println!("played with the stand-in alone: this system holds no wall"),
        }
        each
    }

    async fn held_by(holds: &str, by: fn(PathBuf) -> Walls) -> Landing {
        let holder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("landing-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&holder).unwrap();
        // A start is one that leaves a mark: whether a wall can be held at all is tried with none. Of the three
        // holders of one wall only the first sees this folder.
        let script = format!(
            "#!/bin/sh\nHERE='{here}'\n{holds}\n[ -d \"$HERE\" ] || {{ holds \"$@\"; exit $?; }}\n\
             case \" $* \" in *' /.wall '*) ;; *) holds \"$@\"; exit $? ;; esac\n\
             echo start >> \"$HERE/starts\"\nn=$(grep -c start \"$HERE/starts\")\n\
             [ -f \"$HERE/before.$n\" ] && . \"$HERE/before.$n\"\nholds \"$@\"\ncode=$?\n\
             [ -f \"$HERE/after.$n\" ] && . \"$HERE/after.$n\"\nexit $code\n",
            here = holder.display()
        );
        crate::program(&holder.join("holder"), &script);
        let walled = Walled::holding(by(holder.join("holder"))).await;
        let project = walled.project();
        if !project.join(".git").exists() {
            git(&project, &["init", "--quiet", "."]);
        }
        git(&project, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
        std::fs::create_dir_all(project.join(".lanes")).unwrap();
        std::fs::write(project.join(".lanes/.gitignore"), "*\n").unwrap();
        for card in 1..=6 {
            git(&project, &["worktree", "add", "--quiet", "--detach", &format!(".lanes/shop-{card}")]);
            // With settings of its own, which are covered in every wall: of a worktree the agent does not work in, all
            // that is laid by itself, and so all whose going refuses a start.
            let settings = project.join(format!(".git/worktrees/shop-{card}/config.worktree"));
            std::fs::write(settings, "[shop]\n\tsaid = theirs\n").unwrap();
        }
        let writes = SlotSpec { name: "builder".into(), git: Some("write".into()), ..SlotSpec::default() };
        walled.rig.agents.ensure(writes, &ada()).await.unwrap();
        Landing { walled, holder }
    }

    fn rig(&self) -> &Rig {
        &self.walled.rig
    }

    fn part(&self, card: usize) -> PathBuf {
        self.walled.project().join(format!(".git/worktrees/shop-{card}"))
    }

    /// Has the worktree of `card` go, `when` a start is made: `before.2` as the second is, once its wall is planned.
    fn goes(&self, card: usize, when: &str) {
        let lane = self.walled.project().join(format!(".lanes/shop-{card}"));
        let does = format!("rm -rf '{}' '{}'\n", self.part(card).display(), lane.display());
        std::fs::write(self.holder.join(when), does).unwrap();
    }

    fn starts(&self) -> usize {
        std::fs::read_to_string(self.holder.join("starts")).unwrap().lines().count()
    }

    /// How many times the agent's program did what it was asked.
    fn began(&self) -> usize {
        std::fs::read_to_string(self.walled.project().join("began")).unwrap_or_default().lines().count()
    }

    async fn again(&self) -> Vec<Event> {
        self.rig().events("agent.turn.again").await
    }

    /// Nothing of what went was put back, git goes on, and no mark is left.
    fn is_whole(&self, gone: &[usize]) {
        for card in gone {
            assert!(!self.part(*card).exists(), "a part of shop-{card} was put back");
        }
        let listed = git(&self.walled.project(), &["worktree", "list"]);
        assert_eq!(listed.lines().count(), 1 + 6 - gone.len(), "{listed}");
        assert!(!self.rig().hosting.wall_mark("builder").exists());
    }
}

impl Drop for Landing {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.holder);
    }
}

fn text(path: &Path) -> String {
    path.display().to_string()
}

#[tokio::test]
async fn a_turn_whose_start_lost_another_cards_worktree_is_started_again_and_answers() {
    for landing in Landing::each().await {
        landing.goes(2, "before.1");
        let turn = landing.walled.does("builder", "echo began >> began; echo done", None).await;
        assert_eq!((turn.status.as_str(), turn.reply.as_str()), ("done", "done"), "{:?}", turn.error);
        assert_eq!((landing.starts(), landing.began()), (2, 1));

        let again = landing.again().await;
        assert_eq!(again.len(), 1, "{again:?}");
        let said = &again[0].data;
        assert_eq!(said["file"], text(&landing.part(2)).as_str());
        assert_eq!(
            (&said["gone"], &said["after_ms"], &said["turn"]),
            (&true.into(), &0.into(), &turn.id.as_str().into())
        );
        let error = said["error"].as_str().unwrap();
        assert!(error.contains("was taken away just then"), "{error}");
        landing.is_whole(&[2]);
    }
}

#[tokio::test]
async fn two_that_go_one_before_each_start_are_two_starts_more_and_the_sign_in_is_given_back_for_each() {
    for landing in Landing::each().await {
        // One turn may hold it at once: one not given back would have the next start wait for it for ever.
        let folder = landing.rig().dir.join("agents-own-sign-in");
        std::fs::create_dir_all(&folder).unwrap();
        let new = agents::NewSignIn {
            name: "team".into(),
            package: "standin".into(),
            kind: "folder".into(),
            value: None,
            folder: Some(folder.to_string_lossy().into_owned()),
            at_once: Some(1),
        };
        landing.rig().agents.signin_add(new, &ada()).await.unwrap();
        let draws =
            SlotSpec { name: "builder".into(), signins: Some(vec!["team".into()]), ..SlotSpec::default() };
        landing.rig().agents.ensure(draws, &ada()).await.unwrap();

        landing.goes(2, "before.1");
        landing.goes(3, "before.2");
        // Asked on a card, that card's history has a line of each.
        let request = agents::TurnRequest {
            slot: "builder".into(),
            kind: "task".into(),
            thread: "lane:shop-1".into(),
            prompt: "Please see to this.\necho began >> began; echo done".into(),
            ..Default::default()
        };
        let id = landing.rig().agents.enqueue(request).await.unwrap();
        let turn = crate::soon("the turn to end", landing.rig().agents.wait(&id)).await.unwrap();
        assert_eq!((turn.status.as_str(), turn.reply.as_str()), ("done", "done"), "{:?}", turn.error);
        assert_eq!((landing.starts(), landing.began()), (3, 1));
        let again = landing.again().await;
        let lost: Vec<_> = again.iter().map(|event| event.data["file"].as_str().unwrap()).collect();
        assert_eq!(lost, [text(&landing.part(2)), text(&landing.part(3))]);
        assert!(again.iter().all(|event| event.data["card"] == "shop-1"), "{again:?}");
        landing.is_whole(&[2, 3]);
    }
}

#[tokio::test]
async fn one_that_loses_something_at_every_start_fails_after_the_last_and_says_what_went() {
    for landing in Landing::each().await {
        for start in 1..=5 {
            landing.goes(start + 1, &format!("before.{start}"));
        }
        let turn = landing.walled.does("builder", "echo began >> began; echo done", None).await;
        assert_eq!(turn.status, "failed");
        // Once, and three times more.
        assert_eq!((landing.starts(), landing.began()), (4, 0));
        assert_eq!(landing.again().await.len(), 3);
        let why = turn.error.unwrap();
        assert!(why.contains(&format!("`{}`", text(&landing.part(5)))), "{why}");
        assert!(why.contains("was taken away just then"), "{why}");
        assert!(why.contains("It was tried 4 times") && why.contains("Nothing of this was done"), "{why}");
        assert!(!why.contains("help wall") && !why.contains("bwrap"), "{why}");
        landing.is_whole(&[2, 3, 4, 5]);
    }
}

#[tokio::test]
async fn a_turn_whose_wall_another_program_was_in_the_way_of_is_started_again_and_after_the_last_says_so() {
    // Behind the system's holder alone, whose own refusal it is.
    let mut each = Landing::each().await;
    if each.len() < 2 {
        return;
    }
    let landing = each.remove(1);
    // Before a start a link is put in its home where the wall is about to lay something, as a program at work there
    // could. The next start takes it away.
    let place = landing.rig().dir.join("slots/builder/home/.standin.json");
    let in_the_way = |start: usize| {
        let does = format!("rm -f '{0}'; ln -s /oldroot/nowhere/at-all '{0}'\n", text(&place));
        std::fs::write(landing.holder.join(format!("before.{start}")), does).unwrap();
    };
    in_the_way(1);
    let turn = landing.walled.does("builder", "echo began >> began; echo done", None).await;
    assert_eq!((turn.status.as_str(), turn.reply.as_str()), ("done", "done"), "{:?}", turn.error);
    assert_eq!((landing.starts(), landing.began()), (2, 1));
    let again = landing.again().await;
    assert_eq!(again.len(), 1, "{again:?}");
    assert_eq!((&again[0].data["raced"], &again[0].data["gone"]), (&true.into(), &serde_json::Value::Null));
    assert_eq!(again[0].data["file"], "a folder that is shown to it");

    // At every start: it fails after the last, its program never having run.
    (3..=6).for_each(in_the_way);
    let turn = landing.walled.does("builder", "echo began >> began; echo done", None).await;
    assert_eq!(turn.status, "failed");
    assert_eq!((landing.starts(), landing.began()), (6, 1));
    let why = turn.error.unwrap();
    assert!(why.contains("was changing something in a folder that is shown to it just then"), "{why}");
    assert!(why.contains("It was tried 4 times, and nothing of this was done"), "{why}");
    let said = landing.again().await.into_iter().map(|event| event.data["error"].to_string());
    for said in said.chain([why]) {
        assert!(
            !said.contains("/put/") && !said.contains("/given/") && !said.contains("/proc/self/fd"),
            "{said}"
        );
    }
}

#[tokio::test]
async fn a_program_that_began_and_said_what_the_holder_says_is_never_started_a_second_time() {
    for landing in Landing::each().await {
        // The very line, of a worktree that was in the plan, and that is gone by the time anybody looks.
        let lost = landing.part(2).join("commondir");
        let line = format!("bwrap: Can't find source path {}: No such file or directory", text(&lost));
        landing.goes(2, "after.1");
        let tries = format!("echo began >> began; echo \"{line}\" >&2; exit 1 # plainly");
        let turn = landing.walled.does("builder", &tries, None).await;
        assert_eq!(turn.status, "failed");
        assert_eq!((landing.starts(), landing.began()), (1, 1));
        assert!(landing.again().await.is_empty());
        // It is said as any program's own failure is.
        assert!(turn.error.as_deref().unwrap().contains(&line), "{:?}", turn.error);
        landing.is_whole(&[2]);
    }
}

#[tokio::test]
async fn a_start_that_was_refused_does_not_use_up_the_one_try_for_a_file_being_written() {
    for landing in Landing::each().await {
        let retries = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n  \
                       retry:\n    files: [\".flaky.json\"]\n    says: [\"is empty\"]\n    after: 10ms\n";
        landing.walled.package_says(retries).await;
        landing.goes(2, "before.1");
        landing.goes(3, "before.3");
        let tries = "echo began >> began; test -e met && echo '{\"text\":\"done\"}' && exit; \
                     touch met; echo '.flaky.json is empty' >&2; exit 1 # plainly";
        let clock = &landing.rig().clock;
        let ends = landing.walled.does("builder", tries, None);
        tokio::pin!(ends);
        // The moment it waits for the file passes as soon as it waits.
        let turn = loop {
            let slept = clock.sleep_count();
            clock.advance(std::time::Duration::from_secs(1));
            tokio::select! {
                turn = &mut ends => break turn,
                () = clock.sleeps_started(slept + 1) => {}
            }
        };
        assert_eq!((turn.status.as_str(), turn.reply.as_str()), ("done", "done"), "{:?}", turn.error);
        // Refused, met the file, refused, and done.
        assert_eq!((landing.starts(), landing.began()), (4, 2));
        let again = landing.again().await;
        let went: Vec<_> = again.iter().map(|event| event.data["gone"] == true).collect();
        assert_eq!(went, [true, false, true]);
        landing.is_whole(&[2, 3]);
    }
}
