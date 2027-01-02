//! What the daemon does, with no wall, in what is an agent's own to change:
//! never where a link the agent put there leads (`agents::told`,
//! `agents::kept`, `agents::credential`, `hosting::opened`).
//!
//! The person's instructions, their repository and their folder are stand-ins
//! in the rig's own home, and so is the agent's program.

use std::os::unix::fs::{PermissionsExt, symlink};

use super::*;
use crate::homes::mira;
use crate::turned::{Turned, from_look};

/// What is in the person's own file of the name the agent's program reads.
const THEIRS: &str = "The person's own instructions.\n";

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| format!("{}: {err}", path.display()))
}

/// What is in `folder`, by name.
fn inside(folder: &Path) -> Vec<String> {
    let there = std::fs::read_dir(folder).unwrap();
    let mut names: Vec<String> =
        there.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn is_link(path: &Path) -> bool {
    path.is_symlink()
}

/// Has the agent `name`, of no project, on the stand-in's package.
async fn of_no_project(briefed: &Briefed, name: &str) -> PathBuf {
    let spec = SlotSpec {
        name: name.into(),
        adapter: Some("standin".into()),
        model: Some("quick".into()),
        ..SlotSpec::default()
    };
    briefed.rig.agents.ensure(spec, &ada()).await.unwrap();
    briefed.rig.dir.join("slots").join(name)
}

/// A channel kept to its members with each of `agents` in it.
async fn kept_with(briefed: &Briefed, agents: &[&str]) -> String {
    let made = briefed.rig.studio.channels.create_kept("Pay review", None, "", &mira()).await.unwrap();
    for name in agents {
        let into = SlotSpec { name: (*name).into(), channel: Some(made.id.clone()), ..SlotSpec::default() };
        briefed.rig.agents.ensure(into, &mira()).await.unwrap();
    }
    made.id
}

/// What is written down of where `slot`'s last brief is.
fn written_down(briefed: &Briefed, slot: &str) -> String {
    read(&briefed.rig.dir.join("slots/.laid").join(slot).join("home.briefed"))
}

/// Holds that the turn found its brief in the home it was started in.
fn was_briefed(turn: &TurnInfo, by: &str) {
    let began = format!("<!-- Written by {} before each turn of `{}`", brand::DISPLAY, turn.slot);
    assert!(turn.reply.starts_with(&began), "{by}: it is without its brief: {}", turn.reply);
}

#[tokio::test]
async fn behind_a_real_wall_the_persons_instructions_are_as_they_were_and_the_agent_has_its_brief() {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let briefed = Briefed::holding(walls, APART).await;
    let theirs = briefed.home.join(".standin/brief.md");
    std::fs::write(&theirs, THEIRS).unwrap();
    let plants = format!(
        "Look.\nsh:cd \"$HOME\" && mv .standin aside && ln -s '{}' .standin && echo planted",
        briefed.home.join(".standin").display()
    );
    assert!(briefed.asks("lane:shop-1", &plants).await.reply.contains("planted"));
    assert!(is_link(&briefed.own.join(".standin")));
    let turn = briefed.asks("lane:shop-1", "Look again.").await;
    assert_eq!(read(&theirs), THEIRS);
    was_briefed(&turn, "a link to the person's folder");
}

#[tokio::test]
async fn a_brief_is_written_in_the_agents_own_home_whatever_link_is_in_the_place_of_its_folder_or_its_file() {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    let channel = kept_with(&briefed, &["builder"]).await;
    let theirs = briefed.home.join(".standin");
    std::fs::write(theirs.join("brief.md"), THEIRS).unwrap();
    let stood = inside(&theirs);
    let in_channel = briefed.rig.dir.join("slots/builder/kept").join(&channel).join("home");
    let mut harmed = Vec::new();
    for (thread, own) in
        [("lane:shop-1".to_string(), &briefed.own), (format!("channel:{channel}"), &in_channel)]
    {
        briefed.asks(&thread, "Hello.").await;
        // From the home, and from the folder in it, to the top of the rig.
        let up = |more: usize| {
            "../".repeat(own.strip_prefix(&briefed.rig.dir).unwrap().components().count() + more)
        };
        for (planted, to) in [
            (".standin", theirs.display().to_string()),
            (".standin", format!("{}home/.standin", up(0))),
            (".standin/brief.md", theirs.join("brief.md").display().to_string()),
            (".standin/brief.md", format!("{}home/.standin/brief.md", up(1))),
        ] {
            let plants = format!("Look.\nsh:cd \"$HOME\" && rm -rf {planted} && ln -s '{to}' {planted}");
            briefed.asks(&thread, &plants).await;
            let by = format!("{planted} to {to}, in {thread}");
            assert!(is_link(&own.join(planted)), "{by}");
            assert_eq!(read(&own.join(".standin/brief.md")), THEIRS, "{by}: it leads there");

            let turn = briefed.asks(&thread, "Look again.").await;
            if (read(&theirs.join("brief.md")).as_str(), inside(&theirs)) != (THEIRS, stood.clone()) {
                harmed.push(by);
                std::fs::write(theirs.join("brief.md"), THEIRS).unwrap();
                // Gone already, where the wall was readied after it was written.
                let _ = std::fs::remove_file(own.join(".standin"));
                continue;
            }
            was_briefed(&turn, &by);
            assert!(!is_link(&own.join(planted)), "{by}");
            assert_eq!(inside(&own.join(".standin")), ["brief.md"], "{by}: nothing is left beside it");
        }
    }
    assert!(harmed.is_empty(), "the person's own was changed by: {harmed:#?}");
}

#[tokio::test]
async fn a_brief_is_never_written_in_the_persons_folder_by_a_program_that_turns_a_link_about_meanwhile() {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    briefed.asks("lane:shop-1", "Hello.").await;
    let theirs = briefed.home.join(".standin");
    std::fs::write(theirs.join("brief.md"), THEIRS).unwrap();
    let stood = inside(&theirs);
    let turned = Turned::new(&briefed.own.join(".standin"), &theirs);
    // One of the factory's from before, that is written over each time.
    let old = format!("<!-- Written by {} before each turn of `builder`, once. -->\n", brand::DISPLAY);
    let mut harmed = Vec::new();
    // A turn with `does` done after each look at the home: how many there were, and how it was briefed.
    let mut asked = async |when: &str, does: Does| {
        turned.anew(&[]);
        std::fs::write(briefed.own.join(".standin/brief.md"), &old).unwrap();
        let _ = std::fs::remove_file(briefed.here.join("system"));
        let goes = async {
            let request = TurnRequest {
                slot: "builder".into(),
                kind: "task".into(),
                thread: "lane:shop-1".into(),
                prompt: "Look.".into(),
                ..TurnRequest::default()
            };
            let turn = briefed.rig.agents.enqueue(request).await.unwrap();
            soon("the turn to end", briefed.rig.agents.wait(&turn)).await.unwrap();
        };
        let ((), looks) = turned.as_it_looks(&briefed.own, does, goes).await;
        // Handed as one line, it was written; else in words, whole.
        let by = match std::fs::read_to_string(briefed.here.join("system")) {
            Ok(system) if system.contains("standing instructions") && !system.contains('\n') => {
                Told::InTheFile
            }
            Ok(system) => {
                assert!(the_factorys(&system), "it was told nothing {when}: {system}");
                Told::InWords
            }
            // Its home could not be readied, and it was not started.
            Err(_) => Told::Nothing,
        };
        if (read(&theirs.join("brief.md")).as_str(), inside(&theirs)) != (THEIRS, stood.clone()) {
            harmed.push(format!("{when}: {:?}", inside(&theirs)));
            for name in inside(&theirs).iter().filter(|name| !stood.contains(name)) {
                let _ = std::fs::remove_file(theirs.join(name));
            }
            std::fs::write(theirs.join("brief.md"), THEIRS).unwrap();
        }
        (looks, by)
    };

    let (mut told, mut nth) = (Vec::new(), 0);
    let looks = 'every: loop {
        nth += 1;
        for stays in [true, false] {
            let when = format!("with the link there after look {nth}, from then on: {stays}");
            let (looks, by) = asked(&when, Box::new(from_look(nth, stays))).await;
            if looks < nth {
                break 'every nth - 1;
            }
            told.push(by);
        }
    };
    // Put back after every look there is: it is given up on, and the brief is said in words.
    let every = "with the link put back after every look";
    let (_, by) = asked(every, Box::new(|turned: &Turned, _| turned.led())).await;
    turned.anew(&[]);
    let in_the_file = told.iter().filter(|by| **by == Told::InTheFile).count();
    println!(
        "a link after each of {looks} looks: {in_the_file} of {} briefed in the file, {} harmed",
        told.len(),
        harmed.len()
    );
    assert!(harmed.is_empty(), "the person's folder was changed by {}: {harmed:#?}", harmed.len());
    // The folder is looked at and gone into, and the brief there read. Whoever comes to it by a path, and not by
    // `hosting::opened`, is not seen here, and the test may not pass for that.
    assert!(looks >= 3, "only {looks} looks were made by `hosting::opened`");
    assert!(in_the_file > 0, "none was briefed in the file, so nothing is known of its writing: {told:?}");
    assert_eq!(by, Told::InWords, "{every}");
    // Nobody turning them about, it is briefed as ever.
    was_briefed(&briefed.asks("lane:shop-1", "Look.").await, "afterwards");
}

/// What is done after a look, told which it is.
type Does = Box<dyn Fn(&Turned, usize) + Send + Sync>;

/// How a turn was told its brief.
#[derive(Debug, PartialEq)]
enum Told {
    InTheFile,
    InWords,
    Nothing,
}

#[tokio::test]
async fn a_file_of_the_persons_that_begins_as_a_brief_is_not_taken_away_by_a_link_and_the_agents_own_is() {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    briefed.asks("lane:shop-1", "Hello.").await;
    // One that an earlier brief was written over, which is theirs to look at.
    let ours = format!("<!-- Written by {} before each turn of `another`, once. -->\n", brand::DISPLAY);
    let theirs = briefed.home.join(".standin/brief.md");
    std::fs::write(&theirs, &ours).unwrap();
    let plants = format!(
        "Look.\nsh:cd \"$HOME\" && mv .standin aside && ln -s '{}' .standin",
        briefed.home.join(".standin").display()
    );
    briefed.asks("lane:shop-1", &plants).await;
    briefed.package_says(UNBRIEFED).await;
    briefed.asks("lane:shop-1", "Hello.").await;
    assert_eq!(read(&theirs), ours, "the person's was taken away");
    assert!(the_factorys(&briefed.read("system")));

    // In its own folder, one that is no longer its program's goes as ever.
    briefed.package_says(APART).await;
    was_briefed(&briefed.asks("lane:shop-1", "Hello.").await, "its package names the file again");
    briefed.package_says(UNBRIEFED).await;
    briefed.asks("lane:shop-1", "Hello.").await;
    assert_eq!(inside(&briefed.own.join(".standin")), [""; 0]);
    assert_eq!(read(&theirs), ours);
}

#[tokio::test]
async fn where_a_brief_was_written_is_kept_out_of_its_agents_reach_and_a_link_of_that_name_is_followed_nowhere()
 {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    let slot = of_no_project(&briefed, "loner").await;
    let theirs = briefed.home.join("notes");
    std::fs::write(&theirs, THEIRS).unwrap();
    was_briefed(&briefed.asks_of("loner", "lane:shop-1", "Hello.").await, "the first");
    let plants = format!("Look.\nsh:rm -f briefed; ln -s '{}' briefed", theirs.display());
    briefed.asks_of("loner", "lane:shop-1", &plants).await;
    assert!(is_link(&slot.join("briefed")));
    was_briefed(&briefed.asks_of("loner", "lane:shop-1", "Look again.").await, "with the link");
    assert_eq!(read(&theirs), THEIRS);
    // Nor once there is no brief to be written any more.
    briefed.package_says(UNBRIEFED).await;
    briefed.asks_of("loner", "lane:shop-1", "Look again.").await;
    assert_eq!(read(&theirs), THEIRS);
    assert!(!slot.join("home/.standin/brief.md").exists(), "what was written is still known");
    // A file of that name is the agent's own, as is the link.
    briefed.asks_of("loner", "lane:shop-1", "Look.\nsh:rm briefed; echo .standin/mine > briefed").await;
    briefed.asks_of("loner", "lane:shop-1", "Look again.").await;
    assert_eq!(read(&slot.join("briefed")), ".standin/mine\n");
    assert_eq!(written_down(&briefed, "loner"), "");
}

#[tokio::test]
async fn what_an_earlier_factory_wrote_down_beside_a_home_is_read_once_and_goes() {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    let slot = briefed.rig.dir.join("slots/builder");
    std::fs::create_dir_all(slot.join("home/.standin")).unwrap();
    let old = slot.join("home/.standin/old.md");
    let ours = format!("<!-- Written by {} before each turn of `builder`, once. -->\n", brand::DISPLAY);
    std::fs::write(&old, &ours).unwrap();
    std::fs::write(slot.join("briefed"), ".standin/old.md").unwrap();
    was_briefed(&briefed.asks("lane:shop-1", "Hello.").await, "the first");
    assert!(!old.exists(), "a brief of an earlier package goes");
    assert!(!slot.join("briefed").exists(), "and so does what said where it was");
    assert_eq!(written_down(&briefed, "builder"), ".standin/brief.md");

    // One that is a link is nobody's word: what it says is not gone by.
    let planter = of_no_project(&briefed, "planter").await;
    std::fs::create_dir_all(planter.join("home/.standin")).unwrap();
    std::fs::write(planter.join("home/.standin/old.md"), &ours).unwrap();
    let says = briefed.home.join("says");
    std::fs::write(&says, ".standin/old.md").unwrap();
    symlink(&says, planter.join("briefed")).unwrap();
    was_briefed(&briefed.asks_of("planter", "lane:shop-1", "Hello.").await, "the planter's first");
    assert_eq!(read(&says), ".standin/old.md");
    assert!(planter.join("home/.standin/old.md").exists());
}

#[tokio::test]
async fn an_agent_that_leaves_a_kept_channel_has_its_own_folder_for_it_taken_away_and_nobody_elses_by_a_link()
{
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    let mut slots = Vec::new();
    for name in ["loner", "planter", "linker"] {
        slots.push(of_no_project(&briefed, name).await);
    }
    let channel = kept_with(&briefed, &["builder", "loner", "planter", "linker"]).await;
    let thread = format!("channel:{channel}");
    for name in ["builder", "loner", "planter", "linker"] {
        was_briefed(&briefed.asks_of(name, &thread, "Look.\nsh:echo mine > \"$HOME/said\"").await, name);
    }
    let others = briefed.rig.dir.join("slots/builder/kept");
    let said = others.join(&channel).join("home/said");
    // Left there before the folder was held from an agent of no project: a
    // link in the place of all of them, and one in the place of the channel's.
    let [loner, planter, linker] = &slots[..] else { unreachable!() };
    std::fs::rename(planter.join("kept"), planter.join("aside")).unwrap();
    symlink(&others, planter.join("kept")).unwrap();
    let place = linker.join("kept").join(&channel);
    std::fs::remove_dir_all(&place).unwrap();
    symlink(others.join(&channel), &place).unwrap();
    // And one inside a folder that is taken away whole.
    symlink(&others, loner.join("kept").join(&channel).join("home/link")).unwrap();

    for name in ["linker", "loner", "planter"] {
        briefed.rig.agents.leave_channel(&channel, name, &mira()).await.unwrap();
        assert_eq!(read(&said), "mine\n", "`{name}` left, and another's was taken away");
    }
    assert!(!loner.join("kept").join(&channel).exists() && !is_link(&place));
    // Its own goes as ever.
    briefed.rig.agents.leave_channel(&channel, "builder", &mira()).await.unwrap();
    assert!(!others.join(&channel).exists());
}

#[tokio::test]
async fn an_agents_key_is_a_file_of_its_folders_own_and_one_that_is_a_link_is_made_anew() {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    let slot = of_no_project(&briefed, "loner").await;
    let (token, copy) = (slot.join("token"), briefed.home.join("copy"));
    briefed.asks_of("loner", "lane:shop-1", "Hello.").await;
    let key = read(&token);
    // One that still works, by a link to where it was put.
    std::fs::rename(&token, &copy).unwrap();
    symlink(&copy, &token).unwrap();
    briefed.asks_of("loner", "lane:shop-1", "Hello.").await;
    assert!(!is_link(&token), "it is asked with by way of a link");
    assert_ne!(read(&token), key);
    assert_eq!(token.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(read(&copy), key, "nothing was written where the link led");
    let who = briefed.rig.studio.identity.authenticate(&read(&token)).await.unwrap();
    assert_eq!(who.actor(), "agent:loner");
    // Left as it is while it is good.
    let now = read(&token);
    briefed.asks_of("loner", "lane:shop-1", "Hello.").await;
    assert_eq!(read(&token), now);
}

#[tokio::test]
async fn an_agent_of_no_project_is_told_nothing_of_a_repository_it_leads_its_own_folder_to() {
    let (walls, _) = showing_its_home();
    let briefed = Briefed::holding(walls, APART).await;
    let slot = of_no_project(&briefed, "loner").await;
    let theirs = briefed.home.join("theirs");
    std::fs::create_dir_all(&theirs).unwrap();
    let git = |args: &[&str]| crate::gitted::git(&theirs, args);
    git(&["init", "-q", "-b", "the-persons-branch"]);
    git(&["commit", "-q", "--allow-empty", "-m", "Theirs"]);
    let tip = git(&["rev-parse", "--short", "HEAD"]);
    let plants = format!("Look.\nsh:ln -s '{}' .git", theirs.join(".git").display());
    briefed.asks_of("loner", "lane:shop-1", &plants).await;
    assert!(is_link(&slot.join(".git")));
    let turn = briefed.asks_of("loner", "lane:shop-1", "Look again.").await;
    was_briefed(&turn, "with the link");
    let told = [turn.reply.contains("the-persons-branch"), turn.reply.contains(&tip)];
    assert_eq!(told, [false, false], "{}", turn.reply);
}
