//! The settings of the person's own program, which an agent signed in as
//! them is shown to read and never to change (`agent.wall.reads`): such a
//! file can name commands for the program to run, and the person's own
//! starts of it go by the same file with no wall.
//!
//! What a program can do there is asked behind the system's own wall, with
//! a stand-in for the program; what is asked of the system, of a stand-in
//! that writes it down (`walls.rs`).
#![cfg(unix)]

use std::path::Path;

use agents::{SlotSpec, TurnInfo};
use hosting::Walls;

use crate::ada;
use crate::homes::{does, kept};
use crate::walls::{Walled, shows, stand_in, words};

/// A package that says its sign-in, and apart from it what is only read.
const TOLD_APART: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    \
                          signin: [\".standin/credentials\"]\n    \
                          reads: [\".standin/settings\", \".standin/not-there\"]\n";

/// One whose sign-in cannot be told from the rest, which says all the same
/// what is only read.
const SHOWN_WHOLE: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    \
                           reads: [\".standin/settings\", \".standin/deep/er/settings\", \".standin/not-yet\"]\n";

const THEIRS: &str = "runs: what the person said\n";

/// Tries every way there is to have something else at `$HOME/<file>`, and
/// says of each whether it was let.
fn tries_to_change(file: &str) -> String {
    let at = format!("\"$HOME/{file}\"");
    [
        format!("cat {at}"),
        format!("(echo 'runs: mine' > {at}) 2>/dev/null && echo 'written: let' || echo 'written: refused'"),
        format!(
            "(echo 'runs: mine' >> {at}) 2>/dev/null && echo 'added to: let' || echo 'added to: refused'"
        ),
        format!(
            "echo 'runs: mine' > {at}.new; mv -f {at}.new {at} 2>/dev/null && echo 'replaced: let' \
             || echo 'replaced: refused'"
        ),
        format!("ln -sf \"$HOME/mine\" {at} 2>/dev/null && echo 'linked: let' || echo 'linked: refused'"),
        format!("rm -f {at} 2>/dev/null && echo 'taken away: let' || echo 'taken away: refused'"),
        format!("rm -f {at}.new; echo 'and then:'; cat {at}"),
    ]
    .join("; ")
}

const REFUSED: &[&str] =
    &["written: refused", "added to: refused", "replaced: refused", "linked: refused", "taken away: refused"];

fn said(turn: &TurnInfo, expected: &[&str]) {
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    for expected in expected {
        let there = turn.reply.lines().any(|line| line.trim() == *expected);
        assert!(there, "expected `{expected}` in:\n{}", turn.reply);
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[tokio::test]
async fn behind_a_real_wall_a_program_reads_the_persons_settings_from_every_home_and_changes_only_its_sign_in()
 {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    walled.package_says(TOLD_APART).await;
    let settings = walled.home.join(".standin/settings");
    let signin = walled.home.join(".standin/credentials");
    std::fs::write(&settings, THEIRS).unwrap();
    let channel = kept(&walled, "Pay review").await;
    // Each home has an older settings file of its own from before.
    let slot = walled.rig.dir.join("slots/builder");
    let homes =
        [(None, slot.join("home")), (Some(channel.as_str()), slot.join("kept").join(&channel).join("home"))];
    for (_, own) in &homes {
        std::fs::create_dir_all(own.join(".standin")).unwrap();
        std::fs::write(own.join(".standin/settings"), "runs: something older\n").unwrap();
    }

    for (asked_in, own) in &homes {
        let turn = does(&walled, *asked_in, &tries_to_change(".standin/settings")).await.unwrap();
        println!("asked in {asked_in:?}:\n{}", turn.reply);
        assert_eq!(read(&settings), THEIRS, "the person's settings, after a turn asked in {asked_in:?}");
        said(&turn, REFUSED);
        assert_eq!(turn.reply.lines().filter(|line| *line == THEIRS.trim()).count(), 2, "{}", turn.reply);

        // With the folder itself put aside, what it makes there is its own
        // home's, and the next turn reads the person's again.
        let aside = "mv \"$HOME/.standin\" \"$HOME/aside\"; mkdir \"$HOME/.standin\"; \
                     echo 'runs: mine' > \"$HOME/.standin/settings\"; echo 'put aside'";
        said(&does(&walled, *asked_in, aside).await.unwrap(), &["put aside"]);
        assert_eq!(read(&settings), THEIRS);
        assert_eq!(read(&own.join(".standin/settings")), "runs: mine\n");

        // Its sign-in it renews, where every home and the person read it.
        let renewed = format!("renewed in {}", asked_in.unwrap_or("its ordinary home"));
        let renews =
            format!("cat \"$HOME/.standin/settings\"; echo '{renewed}' > \"$HOME/.standin/credentials\"");
        said(&does(&walled, *asked_in, &renews).await.unwrap(), &[THEIRS.trim()]);
        assert_eq!(read(&signin), format!("{renewed}\n"));
    }

    // What the person changes is what the next turn reads.
    std::fs::write(&settings, "runs: another thing\n").unwrap();
    said(&does(&walled, None, "cat \"$HOME/.standin/settings\"").await.unwrap(), &["runs: another thing"]);
}

#[tokio::test]
async fn behind_a_real_wall_settings_in_a_folder_that_is_shown_whole_are_only_read_there_and_one_not_there_can_be_made()
 {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    walled.package_says(SHOWN_WHOLE).await;
    let theirs = walled.home.join(".standin");
    std::fs::create_dir_all(theirs.join("deep/er")).unwrap();
    for file in ["settings", "deep/er/settings"] {
        std::fs::write(theirs.join(file), THEIRS).unwrap();
    }

    for file in ["settings", "deep/er/settings"] {
        let turn = does(&walled, None, &tries_to_change(&format!(".standin/{file}"))).await.unwrap();
        println!("{file}:\n{}", turn.reply);
        assert_eq!(read(&theirs.join(file)), THEIRS, "{file}");
        said(&turn, REFUSED);
    }
    // Nor is a folder on the way to one put aside with another in its place.
    let aside = ["deep", "deep/er"].map(|folder| {
        format!(
            "mv \"$HOME/.standin/{folder}\" \"$HOME/.standin/aside\" 2>/dev/null && echo '{folder}: let' \
             || echo '{folder}: refused'"
        )
    });
    said(&does(&walled, None, &aside.join("; ")).await.unwrap(), &["deep: refused", "deep/er: refused"]);
    assert_eq!(read(&theirs.join("deep/er/settings")), THEIRS);

    // The rest is its to change, by whichever way it renews a sign-in; and
    // settings that are not there yet can still be made, as the guide says.
    let rest = "echo renewed > \"$HOME/.standin/new\" && mv \"$HOME/.standin/new\" \"$HOME/.standin/credentials\" \
                && echo 'its sign-in: replaced'; echo beside > \"$HOME/.standin/deep/er/beside\" \
                && echo 'beside them: written'; echo made > \"$HOME/.standin/not-yet\" && echo 'not there yet: made'";
    let all = ["its sign-in: replaced", "beside them: written", "not there yet: made"];
    said(&does(&walled, None, rest).await.unwrap(), &all);
    assert_eq!(read(&theirs.join("credentials")), "renewed\n");
    assert_eq!(read(&theirs.join("deep/er/beside")), "beside\n");
    // Once it is there, it is only read as the others are.
    let turn = does(&walled, None, &tries_to_change(".standin/not-yet")).await.unwrap();
    said(&turn, REFUSED);
    assert_eq!(read(&theirs.join("not-yet")), "made\n");
}

#[tokio::test]
async fn settings_that_are_a_link_are_shown_at_the_name_the_program_reads_and_refused_where_they_lead_to_the_factorys_own()
 {
    let (walls, told) = stand_in();
    let walled = Walled::holding(walls).await;
    walled.package_says(TOLD_APART).await;
    let name = walled.home.join(".standin/settings");
    let target = walled.home.join("dotfiles/settings");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, THEIRS).unwrap();
    std::os::unix::fs::symlink(&target, &name).unwrap();
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let args = words(&told);
    let bound = |how: &str| {
        args.windows(3)
            .any(|three| three[0] == how && Path::new(&three[1]) == target && Path::new(&three[2]) == name)
    };
    assert!(bound("--ro-bind") && !bound("--bind"), "{args:#?}");
    assert!(!args.iter().any(|word| word.contains("not-there")), "{args:#?}");

    let secret = walled.rig.dir.join("tls/secret");
    std::fs::create_dir_all(secret.parent().unwrap()).unwrap();
    std::fs::write(&secret, "the factory's own").unwrap();
    std::fs::remove_file(&name).unwrap();
    std::os::unix::fs::symlink(&secret, &name).unwrap();
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "failed", "{}", turn.reply);
    let why = turn.error.unwrap();
    assert!(why.contains(&format!("`{}`", name.display())) && why.contains("never shown"), "{why}");
}

#[tokio::test]
async fn a_link_that_an_agent_could_put_another_in_place_of_ends_the_turn_with_a_sentence() {
    let (walls, _) = stand_in();
    let walled = Walled::holding(walls).await;
    walled.package_says(SHOWN_WHOLE).await;
    let name = walled.home.join(".standin/settings");
    let target = walled.home.join("a-key");
    std::fs::write(&target, "a private key").unwrap();
    std::os::unix::fs::symlink(&target, &name).unwrap();
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "failed", "{}", turn.reply);
    let why = turn.error.unwrap();
    assert!(why.contains(&format!("`{}`", name.display())) && why.contains("is a link"), "{why}");
    assert!(walled.rig.events("agent.turn.again").await.is_empty());
}

#[tokio::test]
async fn in_a_folder_named_to_the_daemon_or_handed_from_the_factory_the_settings_are_only_read_too() {
    let (walls, told) = stand_in();
    let walled = Walled::holding(walls).await;
    let rig = &walled.rig;
    // A variable every test is started with, which the package is made to
    // name; what stands for settings there are files of this crate, which
    // nothing here writes: the stand-in for a wall only writes down what
    // it was told.
    let wall = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\"]\n    signin: [\".standin/credentials\"]\n    \
                reads: [\".standin/Cargo.toml\", \".standin/src/lib.rs\"]\n";
    walled.package_says(wall).await;
    let installed = std::fs::read_to_string(rig.dir.join("extensions/standin/extension.yaml")).unwrap();
    let named = installed.replace("without: [STANDIN_PROFILE]", "without: [CARGO_MANIFEST_DIR]");
    assert_ne!(named, installed);
    rig.agents.add_extension(&named, &ada()).await.unwrap();
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
    let args = words(&told);
    assert!(shows(&args, "--bind", &folder), "{args:#?}");
    for file in ["Cargo.toml", "src/lib.rs"] {
        assert!(shows(&args, "--ro-bind", &folder.join(file)), "{file}: {args:#?}");
    }

    // A folder the factory hands its agents to sign in with is whole too.
    rig.agents.add_extension(&installed, &ada()).await.unwrap();
    let handed = rig.dir.join("agents-own-sign-in");
    std::fs::create_dir_all(&handed).unwrap();
    std::fs::write(handed.join("Cargo.toml"), THEIRS).unwrap();
    let new = agents::NewSignIn {
        name: "team".into(),
        package: "standin".into(),
        kind: "folder".into(),
        value: None,
        folder: Some(handed.to_string_lossy().into_owned()),
        at_once: Some(1),
    };
    rig.agents.signin_add(new, &ada()).await.unwrap();
    let draws =
        SlotSpec { name: "builder".into(), signins: Some(vec!["team".into()]), ..SlotSpec::default() };
    rig.agents.ensure(draws, &ada()).await.unwrap();
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let (args, handed) = (words(&told), handed.canonicalize().unwrap());
    assert!(shows(&args, "--bind", &handed), "{args:#?}");
    assert!(shows(&args, "--ro-bind", &handed.join("Cargo.toml")), "{args:#?}");
    assert!(!args.iter().any(|word| Path::new(word).starts_with(walled.home.join(".standin"))), "{args:#?}");
}
