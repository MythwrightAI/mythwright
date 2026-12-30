//! Where a wall's holder makes what it lays something on in an agent's own
//! home, and what is written down of it (`agents::cleared`, `agents::laid`):
//! never by way of a link the agent put there, and only what it made is taken
//! away again.
//!
//! Asked behind the system's own wall, as `cleared.rs` is, with stand-ins for
//! the program and for everything of the person's.
#![cfg(unix)]

use std::io::Write;
use std::path::{Path, PathBuf};

use agents::{SlotSpec, TurnInfo, TurnRequest};
use hosting::Walls;

use crate::cleared::{
    BEFORE, NOW, an_empty_one_only_read, is_left, own, starts_behind, starts_by_writing, tries,
};
use crate::homes::{does, kept, kept_with, mira};
use crate::onlyread::{a_folder, handed, read, said};
use crate::walls::Walled;
use crate::{ada, soon};

/// What is in `folder`, by name.
pub(crate) fn inside(folder: &Path) -> Vec<String> {
    let there = std::fs::read_dir(folder).unwrap();
    let mut names: Vec<String> =
        there.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// The ways there are to say `to` in a link: whole; from the link by `../`,
/// more of them than there are folders; and each of the two as the holder has
/// this device while it sets a wall up, which is another place then.
fn ways_to_say(to: &Path) -> [PathBuf; 4] {
    let bare = to.strip_prefix("/").unwrap();
    let up = PathBuf::from("../".repeat(40));
    [to.to_path_buf(), up.join(bare), Path::new("/oldroot").join(bare), up.join("oldroot").join(bare)]
}

#[tokio::test]
async fn a_link_the_agent_put_in_its_home_has_nothing_made_where_it_leads() {
    let (mut made, mut astray) = (Vec::new(), Vec::new());
    for (planted, name) in [(".standin", ""), (".standin/credentials", "a-name-of-its-choosing")] {
        for way in 0..4 {
            let Some(walled) = starts_by_writing(NOW).await else { return };
            walled.on_full("builder").await;
            let theirs = walled.home.join("elsewhere");
            std::fs::create_dir_all(&theirs).unwrap();
            let link = &ways_to_say(&theirs.join(name))[way];
            let plants = format!(
                "cd \"$HOME\" && mv .standin aside && (test {planted} = .standin || mkdir .standin) && \
                 ln -s '{}' {planted} && echo planted",
                link.display()
            );
            said(&does(&walled, None, &plants).await.unwrap(), &["planted"]);
            assert!(own(&walled).join(planted).is_symlink());
            let turn = does(&walled, None, "cat \"$HOME/.standin/credentials\"").await.unwrap();
            let by = format!("{planted}, way {way}");
            if !inside(&theirs).is_empty() {
                made.push(format!("{by}: {:?}", inside(&theirs)));
            }
            // It is signed in as ever, with a folder of its own there.
            if turn.reply != "the person's own sign-in" || own(&walled).join(planted).is_symlink() {
                astray.push(format!("{by}: {} {:?} {:?}", turn.status, turn.reply, turn.error));
            }
        }
    }
    assert!(made.is_empty(), "made in the person's folder: {made:#?}\nand came to: {astray:#?}");
    assert!(astray.is_empty(), "{astray:#?}");
}

/// A turn of `builder`'s that does `first`, says so in its project, and then
/// waits to be told to go on; and does `then`.
pub(crate) struct AtWork {
    turn: String,
    gate: PathBuf,
}

impl AtWork {
    pub(crate) async fn begun(walled: &Walled, first: &str, then: &str) -> AtWork {
        let (gate, asked) = (walled.project().join("gate"), walled.project().join("asked"));
        let request = TurnRequest {
            slot: "builder".into(),
            kind: "task".into(),
            thread: "lane:shop-1".into(),
            prompt: format!(
                "Please see to this.\n{first}; mkfifo gate && echo asked > asked && read go < gate; {then}"
            ),
            ..TurnRequest::default()
        };
        let turn = walled.rig.agents.enqueue(request).await.unwrap();
        crate::outlives::until(&walled.rig, &asked, |file| read(file).ends_with('\n')).await;
        AtWork { turn, gate }
    }

    /// The turn's id.
    pub(crate) fn id(&self) -> &str {
        &self.turn
    }

    pub(crate) async fn goes_on(self, walled: &Walled) -> TurnInfo {
        // Open both ways, which waits for nobody, and until the turn is over:
        // what is written is lost where nobody has it open.
        let mut lets_go = std::fs::File::options().read(true).write(true).open(&self.gate).unwrap();
        lets_go.write_all(b"go on\n").unwrap();
        let turn = soon("the turn to end", walled.rig.agents.wait(&self.turn)).await.unwrap();
        drop(lets_go);
        turn
    }
}

#[tokio::test]
async fn a_link_is_taken_away_under_a_program_at_work_there_which_keeps_what_it_was_shown() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    walled.on_full("builder").await;
    let theirs = walled.home.join("elsewhere");
    std::fs::create_dir_all(&theirs).unwrap();
    let plants = format!(
        "cd \"$HOME\" && mv .standin aside && ln -s '/oldroot{}' .standin; cd - > /dev/null",
        theirs.display()
    );
    let at_work = AtWork::begun(&walled, &plants, "cat \"$HOME/aside/credentials\"").await;
    assert!(own(&walled).join(".standin").is_symlink());
    assert!(tries(&walled).await.ok);
    assert_eq!(inside(&theirs), [""; 0]);
    assert!(own(&walled).join(".standin").is_dir() && !own(&walled).join(".standin").is_symlink());
    said(&at_work.goes_on(&walled).await, &["the person's own sign-in"]);
}

#[tokio::test]
async fn an_empty_file_only_read_that_a_program_made_itself_is_there_after_each_start_in_every_kind_of_home()
{
    let Some(walled) = starts_by_writing(NOW).await else { return };
    let channel = kept(&walled, "Pay review").await;
    let mut gone = Vec::new();
    let folder = a_folder();
    std::fs::write(folder.join("credentials"), "the sign-in\n").unwrap();
    for (kind, asked_in, at) in [
        ("its ordinary home", None, "$HOME/.standin"),
        ("a kept channel's", Some(channel.as_str()), "$HOME/.standin"),
        ("the folder in place of one it is handed", None, "$STANDIN_FOLDER"),
    ] {
        if at == "$STANDIN_FOLDER" {
            walled.rig.agents.leave_channel(&channel, "builder", &mira()).await.unwrap();
            handed(&walled, &folder, &["builder"]).await;
        }
        said(&does(&walled, asked_in, "echo first").await.unwrap(), &["first"]);
        let makes = format!("cd \"{at}\"; rm -f mine; : > mine; chmod 444 mine; stat -c '%s %a' mine");
        said(&does(&walled, asked_in, &makes).await.unwrap(), &["0 444"]);
        for start in 1..=2 {
            let looks = format!("test -f \"{at}/mine\" && echo there || echo gone");
            let turn = does(&walled, asked_in, &looks).await.unwrap();
            assert_eq!(turn.status, "done", "{:?}", turn.error);
            if turn.reply != "there" {
                gone.push(format!("{kind}, start {start}"));
            }
        }
    }
    std::fs::remove_dir_all(folder).unwrap();
    assert!(gone.is_empty(), "what the program made itself was taken away: {gone:#?}");
}

/// A package that keeps settings in another folder too.
const NAMES_ANOTHER: &str = "  wall:\n    beside: [\"..\"]\n    \
                             keeps: [\".standin\", \".standin.json\", \".other\"]\n    \
                             signin: [\".standin/credentials\"]\n    \
                             reads: [\".standin/settings\", \".other/deep/settings\"]\n";

#[tokio::test]
async fn what_was_laid_before_a_package_or_an_agents_row_was_changed_is_cleared_wherever_it_is() {
    let Some(walled) = starts_by_writing(NAMES_ANOTHER).await else { return };
    let reads = |reads: &[&str]| SlotSpec {
        name: "builder".into(),
        reads: Some(reads.iter().map(|read| read.to_string()).collect()),
        ..SlotSpec::default()
    };
    walled.rig.agents.ensure(reads(&["~/tool.conf"]), &ada()).await.unwrap();
    for file in [".other/deep/settings", "tool.conf"] {
        let theirs = walled.home.join(file);
        std::fs::create_dir_all(theirs.parent().unwrap()).unwrap();
        std::fs::write(&theirs, "the person's\n").unwrap();
    }
    let shows = "cat \"$HOME/.other/deep/settings\" \"$HOME/tool.conf\" | sort -u";
    said(&does(&walled, None, shows).await.unwrap(), &["the person's"]);
    is_left(&own(&walled).join(".other/deep/settings"));
    is_left(&own(&walled).join("tool.conf"));

    walled.package_says(NOW).await;
    walled.rig.agents.ensure(reads(&[]), &ada()).await.unwrap();
    for file in [".other/deep/settings", "tool.conf"] {
        let makes = format!("echo mine > \"$HOME/{file}\" && echo made");
        said(&does(&walled, None, &makes).await.unwrap(), &["made"]);
        assert_eq!(read(&own(&walled).join(file)), "mine\n");
        assert_eq!(read(&walled.home.join(file)), "the person's\n");
    }
}

/// What is written down of `builder`'s home for `kept`, or its ordinary one:
/// what was made there, from its top; nothing, where there is no record.
fn record(walled: &Walled, kept: Option<&str>) -> Option<Vec<String>> {
    let of = walled.rig.dir.join("slots/.laid/builder");
    let at = match kept {
        Some(kept) => of.join("kept").join(format!("{kept}.json")),
        None => of.join("home.json"),
    };
    Some(serde_json::from_str(&std::fs::read_to_string(at).ok()?).unwrap())
}

#[tokio::test]
async fn a_home_from_before_there_were_records_is_cleared_by_the_wide_rule_at_its_first_start_and_never_again()
 {
    // With a program at work there at that first start too, whose end is waited for.
    for at_work in [false, true] {
        let Some(walled) = starts_by_writing(NOW).await else { return };
        walled.on_full("builder").await;
        let left = own(&walled).join(".standin/left-from-before");
        let one = match at_work {
            true => Some(AtWork::begun(&walled, "true", "echo done").await),
            false => None,
        };
        std::fs::create_dir_all(left.parent().unwrap()).unwrap();
        an_empty_one_only_read(&left);
        let _ = std::fs::remove_file(walled.rig.dir.join("slots/.laid/builder/home.json"));
        assert!(tries(&walled).await.ok);
        assert_eq!(left.exists(), at_work);
        let written = record(&walled, None).expect("a home has a record from its first start");
        assert!(written.contains(&".standin/credentials".to_string()), "{written:?}");
        if let Some(one) = one {
            assert_eq!(one.goes_on(&walled).await.status, "done");
            assert!(tries(&walled).await.ok);
            assert!(!left.exists(), "it goes once nobody is at work there");
        }
        // The same made there since is the program's own.
        an_empty_one_only_read(&left);
        assert!(tries(&walled).await.ok && tries(&walled).await.ok);
        is_left(&left);
        // Nothing laid at all, the record is there, and empty.
        std::fs::remove_file(walled.home.join(".standin/credentials")).unwrap();
        assert!(tries(&walled).await.ok);
        assert!(!own(&walled).join(".standin/credentials").exists());
        assert_eq!(record(&walled, None).unwrap(), [""; 0]);
        assert!(tries(&walled).await.ok);
        is_left(&left);
    }
}

#[tokio::test]
async fn a_daemon_stopped_after_it_wrote_down_what_is_laid_and_before_the_start_leaves_nothing_in_the_way() {
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("stops-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    let stops = dir.join("stops");
    crate::program(
        &dir.join("holder"),
        &format!("#!/bin/sh\n[ -e '{}' ] && exit 1\nexec /usr/bin/bwrap \"$@\"\n", stops.display()),
    );
    let Some(mut walled) = starts_behind(Walls::Held(dir.join("holder")), BEFORE).await else { return };
    assert!(walled.rig.hosting.walls().can().is_ok());
    std::fs::write(walled.home.join(".standin/id"), "the person's id\n").unwrap();
    std::fs::write(&stops, "").unwrap();
    assert_eq!(does(&walled, None, "echo started").await.unwrap().status, "failed");
    // It is written down before anything is made there: too much, never too little.
    let written = record(&walled, None).expect("it is written before the start");
    assert!(written.contains(&".standin/id".to_string()), "{written:?}");
    assert!(!own(&walled).join(".standin/id").exists());

    std::fs::remove_file(&stops).unwrap();
    walled.rig.restart().await;
    walled.package_says(NOW).await;
    let makes = "echo started; echo mine > \"$HOME/.standin.json\" && cat \"$HOME/.standin.json\"";
    said(&does(&walled, None, makes).await.unwrap(), &["started", "mine"]);
    assert_eq!(read(&own(&walled).join(".standin/id")), "an id of its own\n");
    let written = record(&walled, None).unwrap();
    assert!(!written.contains(&".standin/id".to_string()), "its line goes with it: {written:?}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn what_is_written_down_of_a_home_is_not_shown_to_its_agent_and_goes_with_the_home() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    let channel = kept(&walled, "Pay review").await;
    let records = walled.rig.dir.join("slots/.laid/builder");
    let writes = format!(
        "test -e '{0}/home.json' && echo 'its record: there'; mkdir -p '{0}' 2>/dev/null; \
         echo '[]' > '{0}/home.json'; echo done",
        records.display()
    );
    for asked_in in [None, Some(channel.as_str()), None] {
        assert_eq!(does(&walled, asked_in, &writes).await.unwrap().reply, "done");
    }
    for kept in [None, Some(channel.as_str())] {
        // Its settings too: one held to its commands is laid an empty one.
        let laid = [".standin/credentials", ".standin/settings"];
        assert_eq!(record(&walled, kept).unwrap(), laid, "{kept:?}");
    }
    walled.rig.agents.leave_channel(&channel, "builder", &mira()).await.unwrap();
    assert!(record(&walled, Some(&channel)).is_none() && record(&walled, None).is_some());
    let rig = &walled.rig;
    rig.agents.remove("builder", &ada(), &rig.engine, false).await.unwrap();
    assert!(!records.exists());
}

#[tokio::test]
async fn an_agent_with_no_project_never_makes_the_folder_that_its_kept_channels_homes_are_in() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    // One that finds nothing there, and one that left a link there before that was held.
    for name in ["homebody", "planter"] {
        let spec = SlotSpec {
            name: name.into(),
            adapter: Some("standin".into()),
            model: Some("quick".into()),
            ..SlotSpec::default()
        };
        walled.rig.agents.ensure(spec, &ada()).await.unwrap();
        let slot = walled.rig.dir.join("slots").join(name);
        let mine = slot.join("mine");
        std::fs::create_dir_all(&mine).unwrap();
        if name == "planter" {
            std::os::unix::fs::symlink("mine", slot.join("kept")).unwrap();
        }
        let plants = "mkdir kept; echo planted > kept/planted; mkdir -p kept/planted-folder/home; \
                      mv kept aside; ln -s mine kept; rm -rf kept; echo \"in it: $(ls kept)\"";
        let turn = walled.does(name, plants, None).await;
        println!("{name}: {}", turn.reply);
        let there = slot.join("kept");
        assert!(there.is_dir() && !there.is_symlink(), "{name}: {}", turn.reply);
        assert_eq!((inside(&there), slot.join("aside").exists()), (vec![], false), "{name}: {}", turn.reply);
        said(&turn, &["in it:"]);

        let channel = kept_with(&walled, name, &format!("Pay review of {name}")).await;
        let request = TurnRequest {
            slot: name.into(),
            kind: "task".into(),
            thread: format!("channel:{channel}"),
            prompt: "Please see to this.\necho kept > \"$HOME/said\"; ls \"$HOME\" .".into(),
            ..TurnRequest::default()
        };
        let turn = walled.rig.agents.enqueue(request).await.unwrap();
        let turn = soon("the turn to end", walled.rig.agents.wait(&turn)).await.unwrap();
        assert_eq!(turn.status, "done", "{:?}", turn.error);
        assert!(!turn.reply.contains("planted"), "{}", turn.reply);
        assert_eq!(inside(&there), [channel.as_str()]);
        assert_eq!(read(&there.join(&channel).join("home/said")), "kept\n");
        assert_eq!(inside(&mine), [""; 0], "{name}");
        // And none of it is there for a turn of anything else.
        let turn = walled.does(name, "echo \"in it: $(ls kept)\"", None).await;
        said(&turn, &["in it:"]);
    }
}

#[tokio::test]
async fn a_link_in_a_home_its_agent_shut_against_writing_shows_it_nothing_either() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    walled.on_full("builder").await;
    let folder = a_folder();
    std::fs::write(folder.join("credentials"), "the sign-in\n").unwrap();
    handed(&walled, &folder, &["builder"]).await;
    let keys = walled.home.join(".ssh");
    let plants = format!(
        "cd \"$HOME\" && mv .standin aside && ln -s '{}' .standin && chmod 555 . && echo planted",
        keys.display()
    );
    said(&does(&walled, None, &plants).await.unwrap(), &["planted"]);
    let looks =
        "test -e \"$STANDIN_FOLDER/id_rsa\" && echo 'the keys: there' || cat \"$STANDIN_FOLDER/credentials\"";
    let turn = does(&walled, None, looks).await.unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    said(&turn, &["the sign-in"]);
    assert_eq!(inside(&keys), ["id_rsa"]);
}
