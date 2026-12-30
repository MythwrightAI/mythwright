//! The settings of the person's own program, which an agent signed in as
//! them is shown to read and never to change (`agent.wall.reads`): such a
//! file can name commands for the program to run, and the person's own
//! starts of it go by the same file with no wall.
//!
//! What a program can do there is asked behind the system's own wall, with
//! a stand-in for the program; what is asked of the system, of a stand-in
//! that writes it down (`walls.rs`).
//!
//! A folder such a program is pointed at in place of its usual one, by a
//! variable the daemon was started with or by a sign-in the factory holds, is
//! laid out as a home is: the agent's own, with the sign-in and the settings
//! of the real one in it, so that nothing else an agent does there reaches
//! the person's program or another agent.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use agents::{SlotSpec, TurnInfo, TurnRequest};
use serde_json::json;

use crate::homes::{does, kept};
use crate::walls::{Walled, shows, stand_in, words};
use crate::{ada, soon};

/// A package that says its sign-in, and apart from it what is only read.
const TOLD_APART: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    \
                          signin: [\".standin/credentials\"]\n    \
                          reads: [\".standin/settings\", \".standin/not-there\"]\n";

/// The same with settings deeper in, for a folder that is added whole.
const DEEP: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    \
                    signin: [\".standin/credentials\"]\n    \
                    reads: [\".standin/settings\", \".standin/deep/er/settings\", \".standin/not-yet\"]\n";

const THEIRS: &str = "runs: what the person said\n";

/// Tries every way there is to have something else at `file`, written from a
/// variable of the program's (`$HOME/…`), and says of each whether it was let.
pub(crate) fn tries_to_change(file: &str) -> String {
    let at = format!("\"{file}\"");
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

pub(crate) const REFUSED: &[&str] =
    &["written: refused", "added to: refused", "replaced: refused", "linked: refused", "taken away: refused"];

pub(crate) fn said(turn: &TurnInfo, expected: &[&str]) {
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    for expected in expected {
        let there = turn.reply.lines().any(|line| line.trim() == *expected);
        assert!(there, "expected `{expected}` in:\n{}", turn.reply);
    }
}

pub(crate) fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// `builder`, given `folder` of the device to change besides its work.
fn may_change(folder: &str) -> SlotSpec {
    SlotSpec { name: "builder".into(), changes: Some(vec![folder.into()]), ..SlotSpec::default() }
}

/// Has each of `agents` draw `folder`, which the factory holds for them.
pub(crate) async fn handed(walled: &Walled, folder: &Path, agents: &[&str]) {
    let new = agents::NewSignIn {
        name: "team".into(),
        package: "standin".into(),
        kind: "folder".into(),
        value: None,
        folder: Some(folder.to_string_lossy().into_owned()),
        at_once: Some(1),
    };
    walled.rig.agents.signin_add(new, &ada()).await.unwrap();
    for agent in agents {
        let signins = Some(vec!["team".into()]);
        let draws = SlotSpec { name: agent.to_string(), signins, ..SlotSpec::default() };
        walled.rig.agents.ensure(draws, &ada()).await.unwrap();
    }
}

/// A folder of its own for a program to be pointed at, outside the factory's.
pub(crate) fn a_folder() -> PathBuf {
    let folder =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pointed-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&folder).unwrap();
    folder.canonicalize().unwrap()
}

/// A program that keeps each conversation in the folder it is pointed at,
/// and fails where it is asked to carry on one that is not there. It does
/// what the last line it was asked says first.
const REMEMBERS: &str = r#"#!/bin/sh
if [ "$1" = models ]; then
    printf '{"models":[{"key":"quick"}]}\n'
    exit 0
fi
sh -c "$(tail -n 1)" >/dev/null 2>&1
resumed=
while [ $# -gt 0 ]; do
    if [ "$1" = --resume ]; then resumed=$2; fi
    shift
done
if [ -n "$resumed" ] && [ ! -f "$STANDIN_FOLDER/held/$resumed" ]; then
    echo "No conversation found: $resumed" >&2
    exit 1
fi
id=${resumed:-new-$$}
mkdir -p "$STANDIN_FOLDER/held" && echo said >> "$STANDIN_FOLDER/held/$id"
printf '{"session":"%s","text":"%s"}\n' "$id" "$id"
"#;

/// Has the stand-in be that program, and its package say so.
async fn remembers(walled: &Walled) {
    crate::program(&walled.here.join("program"), REMEMBERS);
    let installed =
        std::fs::read_to_string(walled.rig.dir.join("extensions/standin/extension.yaml")).unwrap();
    let says = installed
        .replace(
            "  input: ",
            "    - when: ${ turn.session != null }\n      args: [\"--resume\", \"${ turn.session }\"]\n  input: ",
        )
        .replace(
            "  output:\n",
            "  output:\n    - when: ${ event.session != null }\n      session: ${ event.session }\n",
        );
    assert_ne!(says, installed);
    walled.rig.agents.add_extension(&says, &ada()).await.unwrap();
}

/// Where the factory keeps what a program remembers of `does`'s conversation.
const CONVERSATION: &str = "builder/lane:shop-1";

/// What `builder`, whose program is pointed at `folder` (`$STANDIN_FOLDER`),
/// and `sibling`, pointed there too, can do in it. `was` is what a program
/// from before kept of a conversation held there.
async fn only_its_sign_in_reaches(walled: &Walled, folder: &Path, was: serde_json::Value) {
    for name in ["builder", "sibling"] {
        walled.on_full(name).await;
    }
    let (signin, settings) = (folder.join("credentials"), folder.join("settings"));
    std::fs::write(&signin, "the sign-in\n").unwrap();
    std::fs::write(folder.join("unnamed"), THEIRS).unwrap();
    let holds = || {
        let mut names: Vec<_> =
            std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        names
    };
    let there = holds();
    let own = walled.rig.dir.join("slots/builder/home/.standin");

    // It makes the settings while there are none, writes over some its
    // package does not name, and makes another file beside them.
    let makes = "cd \"$STANDIN_FOLDER\"; cat credentials; for file in settings unnamed beside; do \
                 echo 'runs: mine' > $file; done; echo 'made: here'";
    said(&does(walled, None, makes).await.unwrap(), &["the sign-in", "made: here"]);
    assert_eq!(holds(), there, "what the agent made is not in the folder it is pointed at");
    assert_eq!(read(&folder.join("unnamed")), THEIRS);
    // Another agent finds none of it, nor what is there and no sign-in.
    let looks = "cd \"$STANDIN_FOLDER\"; for file in settings unnamed beside; do \
                 cat $file 2>/dev/null || echo \"$file: not there\"; done";
    let sibling = walled.does("sibling", looks, None).await;
    said(&sibling, &["settings: not there", "unnamed: not there", "beside: not there"]);
    // Its own is there again in its next turn, and is in its home.
    let again = does(walled, None, looks).await.unwrap();
    assert_eq!(again.reply.lines().filter(|line| *line == "runs: mine").count(), 3, "{}", again.reply);
    assert_eq!(read(&own.join("beside")), "runs: mine\n");

    // Settings that are there are read, and changed in no way there is.
    std::fs::write(&settings, THEIRS).unwrap();
    let turn = does(walled, None, &tries_to_change("$STANDIN_FOLDER/settings")).await.unwrap();
    println!("{}", turn.reply);
    said(&turn, REFUSED);
    assert_eq!(turn.reply.lines().filter(|line| *line == THEIRS.trim()).count(), 2, "{}", turn.reply);
    assert_eq!(read(&settings), THEIRS);

    // Its sign-in it renews where it is, for whoever else signs in by it.
    said(
        &does(walled, None, "echo renewed > \"$STANDIN_FOLDER/credentials\" && echo ok").await.unwrap(),
        &["ok"],
    );
    assert_eq!(read(&signin), "renewed\n");
    said(&walled.does("sibling", "cat \"$STANDIN_FOLDER/credentials\"", None).await, &["renewed"]);

    // One that is a link into the home is shown, and renewed where it is.
    let in_the_home = walled.home.join(".standin/credentials");
    std::fs::remove_file(&signin).unwrap();
    std::os::unix::fs::symlink(&in_the_home, &signin).unwrap();
    let reads =
        "cat \"$STANDIN_FOLDER/credentials\"; echo; echo 'renewed there' > \"$STANDIN_FOLDER/credentials\"";
    said(&does(walled, None, reads).await.unwrap(), &["the person's own sign-in"]);
    assert_eq!(read(&in_the_home), "renewed there\n");
    // One that leads to the factory's data is refused.
    let secret = walled.rig.dir.join("tls/secret");
    std::fs::create_dir_all(secret.parent().unwrap()).unwrap();
    std::fs::write(&secret, "the factory's own").unwrap();
    std::fs::remove_file(&signin).unwrap();
    std::os::unix::fs::symlink(&secret, &signin).unwrap();
    let turn = does(walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "failed", "{}", turn.reply);
    let why = turn.error.unwrap();
    assert!(why.contains(&format!("`{}`", signin.display())) && why.contains("never shown"), "{why}");
    std::fs::remove_file(&signin).unwrap();
    std::fs::write(&signin, "the sign-in\n").unwrap();

    // A link it puts where its own folder is shows it nothing: on the
    // device that link leads to the person's keys.
    let keys = walled.home.join(".ssh");
    let plants = format!(
        "mv \"$HOME/.standin\" \"$HOME/aside\" && ln -s '{}' \"$HOME/.standin\" && echo planted",
        keys.display()
    );
    said(&does(walled, None, &plants).await.unwrap(), &["planted"]);
    let looks = "cd \"$STANDIN_FOLDER\"; test -e id_rsa || echo 'the keys: not there'; echo mine > planted";
    said(&does(walled, None, looks).await.unwrap(), &["the keys: not there"]);
    assert!(!keys.join("planted").exists() && own.join("planted").exists());

    // A conversation a program from before held in the folder itself is
    // begun again there once, and carried on from then.
    remembers(walled).await;
    std::fs::create_dir_all(folder.join("held")).unwrap();
    std::fs::write(folder.join("held/old"), "said\n").unwrap();
    walled.rig.journal.kv_set("agent.session", CONVERSATION, &was).await.unwrap();
    let first = does(walled, None, "true").await.unwrap();
    assert_eq!(first.status, "done", "{:?}", first.error);
    assert!(first.reply.starts_with("new-"), "{}", first.reply);
    let second = does(walled, None, "true").await.unwrap();
    assert_eq!((second.status, second.reply), ("done".to_string(), first.reply), "{:?}", second.error);
}

/// The folder the daemon is told to have its program keep its things in, for
/// the test called `test`. What the daemon was started with is one thing for
/// the whole process, so the test is played by one of its own that is told a
/// folder: here, where there is none, it has been played once this returns.
pub(crate) fn named_to_the_daemon(test: &str) -> Option<PathBuf> {
    const NAMES_IT: &str = "STANDIN_FOLDER";
    if let Some(folder) = std::env::var_os(NAMES_IT) {
        return Some(PathBuf::from(folder));
    }
    let folder = a_folder();
    let played = std::process::Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env(NAMES_IT, &folder)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&played.stdout);
    let failed = String::from_utf8_lossy(&played.stderr);
    assert!(played.status.success() && said.contains("1 passed"), "{said}\n{failed}");
    std::fs::remove_dir_all(folder).unwrap();
    None
}

#[tokio::test]
async fn behind_a_real_wall_only_a_sign_in_reaches_a_folder_named_to_the_daemon() {
    const NAME: &str = "onlyread::behind_a_real_wall_only_a_sign_in_reaches_a_folder_named_to_the_daemon";
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let Some(folder) = named_to_the_daemon(NAME) else { return };
    let walled = Walled::holding(walls).await;
    walled.package_says(TOLD_APART).await;
    walled.rig.agent("sibling", "standin").await;
    // Nor is what the program keeps in the person's home shown whole there.
    std::fs::write(walled.home.join(".standin/history"), "the person's").unwrap();
    let looks = "cat \"$HOME/.standin/history\" 2>/dev/null || echo 'not there'";
    said(&does(&walled, None, looks).await.unwrap(), &["not there"]);
    let was = json!({ "session": "old", "program": "standin", "home": "theirs" });
    only_its_sign_in_reaches(&walled, &folder, was).await;
}

#[tokio::test]
async fn behind_a_real_wall_only_a_sign_in_reaches_a_folder_the_factory_hands_out() {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let (walled, folder) = (Walled::holding(walls).await, a_folder());
    walled.package_says(TOLD_APART).await;
    walled.rig.agent("sibling", "standin").await;
    handed(&walled, &folder, &["builder", "sibling"]).await;
    let was = json!({ "session": "old", "program": "standin", "home": "own", "signin": "team" });
    only_its_sign_in_reaches(&walled, &folder, was).await;
    std::fs::remove_dir_all(folder).unwrap();
}

#[tokio::test]
async fn a_turn_a_program_from_before_began_in_the_folder_itself_leaves_no_conversation_to_carry_on() {
    let (walls, _) = stand_in();
    let (mut walled, folder) = (Walled::holding(walls).await, a_folder());
    walled.package_says(TOLD_APART).await;
    remembers(&walled).await;
    handed(&walled, &folder, &["builder"]).await;
    let outlives = SlotSpec { name: "builder".into(), outlives: Some(true), ..SlotSpec::default() };
    walled.rig.agents.ensure(outlives, &ada()).await.unwrap();
    let (asked, hold) = (walled.rig.dir.join("asked"), walled.rig.dir.join("hold"));
    crate::standin::hold(&hold);
    let (at, held) = (asked.to_string_lossy().into_owned(), hold.to_string_lossy().into_owned());
    let waits = crate::standin::argv(&["append", &at, "asked", "held", &held, "builder"]);
    let waits: Vec<String> = waits.iter().map(|word| format!("'{word}'")).collect();
    let conversation = |walled: &Walled| {
        let journal = walled.rig.journal.clone();
        async move { journal.kv_get("agent.session", CONVERSATION).await.unwrap() }
    };

    // Whether it was begun by a program from before is not known of a turn
    // that is taken up, where nothing says how the conversation was held.
    let request = TurnRequest {
        slot: "builder".into(),
        kind: "task".into(),
        thread: "lane:shop-1".into(),
        prompt: format!("Please see to this.\n{}", waits.join(" ")),
        ..TurnRequest::default()
    };
    for carried_on in [false, true] {
        let _ = std::fs::remove_file(&asked);
        let turn = walled.rig.agents.enqueue(request.clone()).await.unwrap();
        crate::outlives::until(&walled.rig, &asked, |file| read(file).ends_with('\n')).await;
        walled.rig.restart().await;
        crate::standin::pass(&hold, 1);
        let turn = soon("the turn to end", walled.rig.agents.wait(&turn)).await.unwrap();
        assert_eq!((turn.status.as_str(), turn.restarts), ("done", 1), "{:?}", turn.error);
        assert_eq!(conversation(&walled).await.is_some(), carried_on);
        // The next is begun here, and what it holds is carried on.
        let next = does(&walled, None, "true").await.unwrap();
        assert_eq!(next.reply == turn.reply, carried_on, "{} after {}", next.reply, turn.reply);
        assert_eq!(conversation(&walled).await.unwrap()["home"], "in place");
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[tokio::test]
async fn behind_a_real_wall_a_program_reads_the_persons_settings_from_every_home_and_changes_only_its_sign_in()
 {
    let walls = crate::system_walls();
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
    walled.on_full("builder").await;
    // Each home has an older settings file of its own from before.
    let slot = walled.rig.dir.join("slots/builder");
    let homes =
        [(None, slot.join("home")), (Some(channel.as_str()), slot.join("kept").join(&channel).join("home"))];
    for (_, own) in &homes {
        std::fs::create_dir_all(own.join(".standin")).unwrap();
        std::fs::write(own.join(".standin/settings"), "runs: something older\n").unwrap();
    }

    for (asked_in, own) in &homes {
        let turn = does(&walled, *asked_in, &tries_to_change("$HOME/.standin/settings")).await.unwrap();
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
async fn behind_a_real_wall_settings_in_a_folder_the_agent_was_given_to_change_are_only_read_there() {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    walled.package_says(DEEP).await;
    walled.rig.agents.ensure(may_change("~/.standin"), &ada()).await.unwrap();
    let theirs = walled.home.join(".standin");
    std::fs::create_dir_all(theirs.join("deep/er")).unwrap();
    for file in ["settings", "deep/er/settings"] {
        std::fs::write(theirs.join(file), THEIRS).unwrap();
    }

    for file in ["settings", "deep/er/settings"] {
        let turn = does(&walled, None, &tries_to_change(&format!("$HOME/.standin/{file}"))).await.unwrap();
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

    // The rest is what somebody gave it to change; and settings that are not
    // there yet can be made in it, as the guide says.
    let rest = "echo renewed > \"$HOME/.standin/credentials\" && echo 'its sign-in: renewed'; \
                echo beside > \"$HOME/.standin/deep/er/beside\" && echo 'beside them: written'; \
                echo made > \"$HOME/.standin/not-yet\" && echo 'not there yet: made'";
    let all = ["its sign-in: renewed", "beside them: written", "not there yet: made"];
    said(&does(&walled, None, rest).await.unwrap(), &all);
    assert_eq!(read(&theirs.join("credentials")), "renewed\n");
    assert_eq!(read(&theirs.join("deep/er/beside")), "beside\n");
    // Once it is there, it is only read as the others are.
    let turn = does(&walled, None, &tries_to_change("$HOME/.standin/not-yet")).await.unwrap();
    said(&turn, REFUSED);
    assert_eq!(read(&theirs.join("not-yet")), "made\n");
}

#[tokio::test]
async fn settings_that_are_a_link_are_shown_at_the_name_the_program_reads_and_refused_where_they_lead_to_the_factorys_own()
 {
    let (walls, told) = stand_in();
    let walled = Walled::holding(walls).await;
    walled.package_says(TOLD_APART).await;
    walled.on_full("builder").await;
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
    walled.package_says(TOLD_APART).await;
    walled.rig.agents.ensure(may_change("~/.standin"), &ada()).await.unwrap();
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
async fn a_folder_named_to_the_daemon_or_handed_from_the_factory_is_the_agents_own_with_the_sign_in_in_it() {
    let (walls, told) = stand_in();
    let walled = Walled::holding(walls).await;
    walled.on_full("builder").await;
    let rig = &walled.rig;
    // A variable every test is started with, which the package is made to
    // name; what stands for a sign-in and settings there are files of this
    // crate, which nothing here writes: the stand-in for a wall only writes
    // down what it was told.
    let wall = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\"]\n    signin: [\".standin/src\"]\n    \
                reads: [\".standin/Cargo.toml\", \".standin/not-there\"]\n";
    // The one its program would use in its home, shown there.
    let own = rig.dir.canonicalize().unwrap().join("slots/builder/home/.standin");
    let laid_out = |args: &[String], folder: &Path| {
        let shown: Vec<&Path> = args
            .windows(3)
            .filter(|three| three[0] == "--bind" && Path::new(&three[2]) == folder)
            .map(|three| Path::new(&three[1]))
            .collect();
        assert_eq!(shown, [own.as_path()], "{args:#?}");
        assert!(shows(args, "--bind", &folder.join("src")), "{args:#?}");
        assert!(shows(args, "--ro-bind", &folder.join("Cargo.toml")), "{args:#?}");
        assert!(!args.iter().any(|word| word.contains("not-there")), "{args:#?}");
    };
    walled.package_says(wall).await;
    let installed = std::fs::read_to_string(rig.dir.join("extensions/standin/extension.yaml")).unwrap();
    let named = installed.replace("without: [STANDIN_PROFILE]", "without: [CARGO_MANIFEST_DIR]");
    assert_ne!(named, installed);
    rig.agents.add_extension(&named, &ada()).await.unwrap();
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
    laid_out(&words(&told), &folder);

    // A folder the factory hands its agents to sign in with is so too, kept
    // here in the factory's own data.
    rig.agents.add_extension(&installed, &ada()).await.unwrap();
    let team = rig.dir.join("agents-own-sign-in");
    std::fs::create_dir_all(team.join("src")).unwrap();
    std::fs::write(team.join("Cargo.toml"), THEIRS).unwrap();
    handed(&walled, &team, &["builder"]).await;
    let turn = does(&walled, None, "echo done").await.unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let args = words(&told);
    laid_out(&args, &team.canonicalize().unwrap());
    assert!(!args.iter().any(|word| Path::new(word).starts_with(walled.home.join(".standin"))), "{args:#?}");
}
