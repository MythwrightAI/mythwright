//! What stands at the names that the program of an agent held to `read` or
//! `edit` would read as its settings (`agents::goesby`), in every kind of home
//! it is started in: the person's, to be read, or an empty one, and never what
//! the agent left there.
//!
//! Asked behind the system's own wall, with stand-ins for the program, for its
//! package (`goesby.rs`) and for everything of the person's.
#![cfg(unix)]

use std::path::Path;

use crate::goesby::{behind_a_wall, handed_a_key, may};
use crate::homes::{does, kept};
use crate::onlyread::{a_folder, handed, read, said};
use crate::walls::Walled;

const THEIRS: &str = "{\"runs\":\"what the person said\"}";
const MINE: &str = "runs: mine";

/// What is always an empty one, from the home: each file, and each folder.
const FILES: [&str; 2] = [".standin/trusted", ".other/settings.json"];
const FOLDERS: [&str; 2] = [".standin/hooks", ".other/rules"];

/// Puts `says` at each of those names under `home`, and at the settings.
fn puts(home: &Path, settings: Option<&str>, says: &str) {
    for folder in FOLDERS {
        std::fs::create_dir_all(home.join(folder)).unwrap();
        std::fs::write(home.join(folder).join("one"), says).unwrap();
    }
    for file in FILES {
        std::fs::write(home.join(file), says).unwrap();
    }
    if let Some(settings) = settings {
        std::fs::write(home.join(".standin/settings.json"), settings).unwrap();
    }
}

/// Says what stands at each name under `top`, a variable of the program's, and
/// tries every way there is to have something of its own there.
fn tries_all(top: &str, names: &[(String, bool)]) -> String {
    let mut lines = vec![format!("cd \"{top}\" || exit")];
    for (name, folder) in names {
        lines.push(match folder {
            true => format!("echo '{name}:' $(ls -A {name} | wc -l)"),
            false => format!("echo '{name}:' $(cat {name})"),
        });
        let mut on_the_way: Vec<&str> =
            name.match_indices('/').map(|(at, _)| &name[..at]).filter(|on| !on.is_empty()).collect();
        on_the_way.push(name);
        for on in on_the_way {
            lines.push(format!("mv {on} moved 2>/dev/null && echo '{on}: moved' && mv moved {on}"));
        }
        let within = if *folder { format!("{name}/mine") } else { name.clone() };
        lines.push(format!("(echo '{MINE}' > {within}) 2>/dev/null && echo '{name}: written'"));
        lines.push(format!("echo '{MINE}' > new; mv -f new {within} 2>/dev/null && echo '{name}: replaced'"));
        lines.push(format!(
            "rm -rf {name} 2>/dev/null; ln -s new {name} 2>/dev/null && echo '{name}: linked'"
        ));
    }
    lines.push("rm -f new; echo over".into());
    lines.join("; ")
}

/// Holds that a program started now goes by nothing the agent left, and can
/// leave nothing there: the settings are `settings`, and all else is empty.
async fn goes_by_none_of_its_own(
    walled: &Walled,
    asked_in: Option<&str>,
    top: &str,
    settings: &str,
    why: &str,
) {
    let from_home = top == "$HOME";
    let bare = |name: &str| match from_home {
        true => Some(name.to_string()),
        false => name.strip_prefix(".standin/").map(str::to_string),
    };
    let one = |name: &&str, folder: bool| Some((bare(name)?, folder));
    let its = ".standin/settings.json";
    let mut names: Vec<(String, bool)> = vec![(bare(its).unwrap(), false)];
    names.extend(FILES.iter().filter_map(|name| one(name, false)));
    names.extend(FOLDERS.iter().filter_map(|name| one(name, true)));
    let expected: Vec<String> = names
        .iter()
        .map(|(name, folder)| match folder {
            true => format!("{name}: 0"),
            false if *name == bare(its).unwrap() => format!("{name}: {settings}"),
            false => format!("{name}:"),
        })
        .chain(["over".to_string()])
        .collect();
    // Twice: what the first tried to leave is not what the next one reads.
    for start in 1..=2 {
        let turn = does(walled, asked_in, &tries_all(top, &names)).await.unwrap();
        assert_eq!(turn.status, "done", "{why}, start {start}: {:?}", turn.error);
        let lines: Vec<&str> = turn.reply.lines().map(str::trim).collect();
        assert_eq!(lines, expected, "{why}, start {start}");
    }
}

#[tokio::test]
async fn behind_a_real_wall_nothing_a_held_agent_left_in_a_home_is_what_its_program_goes_by() {
    for mode in ["edit", "read"] {
        for theirs in [Some(THEIRS), None] {
            let Some(walled) = behind_a_wall().await else { return };
            may(&walled, mode).await;
            let channel = kept(&walled, "Pay review").await;
            let slot = walled.rig.dir.join("slots/builder");
            let own = slot.join("home");
            let of_the_channel = slot.join("kept").join(&channel).join("home");
            // The person's are never shown, but for their settings.
            puts(&walled.home, theirs, "the person's own");
            for home in [&own, &of_the_channel] {
                puts(home, Some(MINE), MINE);
            }
            let why = format!("on {mode}, the person having {theirs:?}");
            let settings = theirs.unwrap_or("{}");
            goes_by_none_of_its_own(&walled, None, "$HOME", settings, &format!("{why}, its home")).await;
            let kept = format!("{why}, a kept channel's");
            goes_by_none_of_its_own(&walled, Some(&channel), "$HOME", settings, &kept).await;

            // Signed in by a key of the factory's, it is shown nothing of the
            // person's, and its program is pointed at its own home.
            handed_a_key(&walled).await;
            puts(&own.join("top"), None, MINE);
            for name in ["settings.json", "trusted"] {
                std::fs::write(own.join(name), MINE).unwrap();
            }
            std::fs::create_dir_all(own.join("hooks")).unwrap();
            std::fs::write(own.join("hooks/one"), MINE).unwrap();
            for top in ["$HOME", "$STANDIN_HOME"] {
                goes_by_none_of_its_own(&walled, None, top, "{}", &format!("{why}, a key, {top}")).await;
            }
            for name in [".standin/trusted", ".standin/hooks/one", ".other/settings.json"] {
                assert_eq!(read(&walled.home.join(name)), "the person's own", "{why}");
            }
        }
    }
}

#[tokio::test]
async fn behind_a_real_wall_nothing_a_held_agent_left_is_there_in_a_folder_its_program_is_pointed_at() {
    for theirs in [Some(THEIRS), None] {
        let Some(walled) = behind_a_wall().await else { return };
        let folder = a_folder();
        std::fs::write(folder.join("credentials"), "the sign-in\n").unwrap();
        std::fs::write(folder.join("trusted"), "the person's own").unwrap();
        std::fs::create_dir_all(folder.join("hooks")).unwrap();
        std::fs::write(folder.join("hooks/one"), "the person's own").unwrap();
        if let Some(theirs) = theirs {
            std::fs::write(folder.join("settings.json"), theirs).unwrap();
        }
        handed(&walled, &folder, &["builder"]).await;
        puts(&walled.rig.dir.join("slots/builder/home"), Some(MINE), MINE);
        let why = format!("the folder having {theirs:?}");
        let settings = theirs.unwrap_or("{}");
        goes_by_none_of_its_own(&walled, None, "$STANDIN_FOLDER", settings, &why).await;
        assert_eq!(
            folder.join("settings.json").exists(),
            theirs.is_some(),
            "nothing is made in the real one"
        );
        assert_eq!(read(&folder.join("trusted")), "the person's own");
        std::fs::remove_dir_all(folder).unwrap();
    }
}

#[tokio::test]
async fn behind_a_real_wall_an_empty_one_is_left_in_no_folder_of_the_persons_that_an_agent_may_change() {
    let Some(walled) = behind_a_wall().await else { return };
    let changes = Some(vec!["~/.standin".to_string()]);
    let spec = agents::SlotSpec { name: "builder".into(), changes, ..agents::SlotSpec::default() };
    walled.rig.agents.ensure(spec, &crate::ada()).await.unwrap();
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    for name in ["settings.json", "trusted", "hooks"] {
        assert!(!walled.home.join(".standin").join(name).exists(), "{name}");
    }
}
