//! A second start in a home while a program of the agent is at work there and
//! changes it under the daemon's hands (`hosting::opened`, `agents::laid`):
//! what the daemon takes away, makes or changes there is in the home and never
//! where a link leads, and what may not be done under that program is refused
//! with a sentence until it has ended.
//!
//! Asked behind the system's own wall, as `cleared.rs` is, with stand-ins for
//! the program and for everything of the person's.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use agents::SlotSpec;

use crate::cleared::{NOW, own, starts_by_writing, tries};
use crate::laid::{AtWork, inside};
use crate::onlyread::said;
use crate::{STANDIN, ada};

fn mode(path: &Path) -> u32 {
    path.symlink_metadata().unwrap().permissions().mode() & 0o7777
}

/// How many entries the program's sign-in is, each laid in the folder that is
/// turned about: each is a chance for the daemon to go by a link.
const ENTRIES: usize = 40;

/// How many starts are made beside the program that turns the two about.
const STARTS: usize = 150;

#[tokio::test]
async fn a_program_that_turns_a_folder_and_a_link_about_has_nothing_of_the_persons_changed_by_another_start()
{
    let names: Vec<String> = (1..=ENTRIES).map(|nth| format!("entry-{nth}")).collect();
    let signin: Vec<String> = names.iter().map(|name| format!("\".standin/{name}\"")).collect();
    let wall = format!(
        "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    signin: [{}]\n",
        signin.join(", ")
    );
    let Some(walled) = starts_by_writing(&wall).await else { return };
    let spec = SlotSpec { name: "builder".into(), reads: Some(vec![STANDIN.into()]), ..SlotSpec::default() };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
    let theirs = walled.home.join(".standin");
    let puts_back = || {
        for file in names.iter().map(|name| theirs.join(name)) {
            std::fs::write(&file, "the person's own").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
    };
    puts_back();
    let stands = || {
        let each = inside(&theirs).into_iter().map(|name| {
            let file = theirs.join(&name);
            (name, std::fs::read_to_string(&file).map_err(|err| err.to_string()), mode(&file))
        });
        (mode(&theirs), each.collect::<Vec<_>>())
    };
    let stood = stands();

    // The folder its sign-in is laid in, and the person's of the same name,
    // said as this device has it: the daemon would follow it, and what holds
    // the wall finds nothing there. So it is with the links in the folder.
    // What the holder does by a link that leads somewhere while it sets a wall
    // up is not asked here, and is open (`docs/working/security.md`).
    let until = walled.project().join("until");
    let turns = format!(
        "(mv \"$HOME/.standin\" \"$HOME/first\"; mkdir \"$HOME/.standin\"; \
         '{STANDIN}' turns \"$HOME/.standin\" '{}' '{}' '{}') > /dev/null 2>&1 & true",
        theirs.display(),
        names.join("|"),
        until.display()
    );
    let at_work = AtWork::begun(&walled, &turns, "wait; echo over").await;
    let (mut harmed, mut started, mut given_up) = (Vec::new(), 0, 0);
    for start in 1..=STARTS {
        let tried = tries(&walled).await;
        started += usize::from(tried.ok);
        let why = tried.error.unwrap_or_default();
        given_up += usize::from(why.contains("Ask again"));
        let now = stands();
        if now != stood {
            let was = stood.1.iter().filter(|one| !now.1.contains(one));
            let is = now.1.iter().filter(|one| !stood.1.contains(one));
            harmed.push(format!(
                "start {start}, folder {:o}: was {:?}, is {:?}; {why}",
                now.0,
                was.collect::<Vec<_>>(),
                is.collect::<Vec<_>>()
            ));
            puts_back();
        }
    }
    println!("of {STARTS} starts {started} started, {given_up} were given up, {} harmed", harmed.len());
    std::fs::write(&until, "").unwrap();
    said(&at_work.goes_on(&walled).await, &["over"]);
    assert!(harmed.is_empty(), "the person's folder was changed by {}: {harmed:#?}", harmed.len());
    // Nobody turning them about, it starts as ever.
    let now = tries(&walled).await;
    assert!(now.ok, "{now:?}");
}

#[tokio::test]
async fn a_home_shut_under_a_program_at_work_there_is_opened_for_another_start_only_once_that_one_has_ended()
{
    // With a link in the place of what is laid there, and with nothing there.
    for link in [true, false] {
        let Some(walled) = starts_by_writing(NOW).await else { return };
        walled.on_full("builder").await;
        let home = own(&walled);
        let shuts = match link {
            true => "ln -s /nowhere .standin; chmod 555 .; cd - > /dev/null",
            false => "chmod 555 .; cd - > /dev/null",
        };
        let first = format!("cd \"$HOME\" && mv .standin aside; {shuts}");
        let at_work = AtWork::begun(&walled, &first, "cat \"$HOME/aside/credentials\"").await;
        for _ in 0..2 {
            let refused = tries(&walled).await;
            let why = refused.error.unwrap_or_else(|| panic!("it started, with a link: {link}"));
            assert!(why.contains("Ask again once") && why.contains("shut against writing"), "{why}");
            assert!(why.contains(&format!("`{}`", home.canonicalize().unwrap().display())), "{why}");
            assert!(!why.contains("no-wall"), "{why}");
        }
        // Nothing was changed under it, and it keeps what it was shown.
        assert_eq!((mode(&home), home.join(".standin").is_symlink()), (0o555, link));
        said(&at_work.goes_on(&walled).await, &["the person's own sign-in"]);
        let now = tries(&walled).await;
        assert!(now.ok, "with a link: {link}, {now:?}");
    }
}
