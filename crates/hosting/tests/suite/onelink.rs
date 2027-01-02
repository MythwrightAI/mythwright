//! A sign-in or settings that are a link (`hosting::wall::led`): one link is
//! followed and no second, since whoever may change what the first leads to
//! could put the second there; and none to what this very wall gives to be
//! changed, or shows only to be read. The first of them is asked of the
//! system's own wall besides, where it holds one.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use hosting::wall::led::only_the_systems;
use hosting::{Shown, Walls};

use crate::walls::{linked, place, put, scratch, stand_in};

/// A place with a home, the factory's data, a project of another agent's
/// (`site`) and the person's key; and what stands in for a wall's holder.
struct Place {
    dir: PathBuf,
    walls: Walls,
}

impl Place {
    fn new(name: &str) -> Place {
        let dir = scratch(name);
        put(&dir.join("home/.ssh/key"), "a stand-in for a key");
        put(&dir.join("home/site/tool/sign-in"), "a stand-in for a sign-in");
        std::fs::create_dir_all(dir.join("data")).unwrap();
        let walls = stand_in(&dir);
        Place { dir, walls }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// What is shown where the person's sign-in is a link to `target`, and
    /// the name it has.
    fn linked(&self, target: &Path) -> (Shown, PathBuf) {
        linked(&self.dir, &self.at("data"), target)
    }

    /// Why that is refused, which says `parts`, and what to do with the link.
    fn refuses(&self, shown: &Shown, parts: &[&Path]) -> String {
        let why = self.walls.behind(shown).expect_err("it is shown");
        for part in parts {
            assert!(why.contains(&format!("`{}`", part.display())), "{}: {why}", part.display());
        }
        assert!(!why.contains("no-wall"), "{why}");
        why
    }

    fn shows(&self, shown: &Shown, how: &str, what: &Path, at: &Path) {
        let args = self.walls.behind(shown).unwrap_or_else(|why| panic!("{why}"));
        assert!(place(&args, &[Path::new(how), what, at]).is_some(), "{args:?}");
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_link_an_agent_put_where_a_sign_in_leads_is_not_followed_as_a_file_or_as_a_folder_on_the_way() {
    let here = Place::new("one-link");
    let (tool, signin, key) =
        (here.at("home/site/tool"), here.at("home/site/tool/sign-in"), here.at("home/.ssh/key"));
    // Linked once it is shown, as it is with the sign-in's own folder the link.
    let (shown, name) = here.linked(&signin);
    here.shows(&shown, "--bind", &signin, &name);

    // The file another agent may change is replaced.
    std::fs::remove_file(&signin).unwrap();
    symlink(&key, &signin).unwrap();
    let mut each = vec![(here.linked(&signin).0, signin.clone())];
    // The folder it is in is.
    std::fs::remove_dir_all(&tool).unwrap();
    symlink(here.at("home/.ssh"), &tool).unwrap();
    put(&here.at("home/.ssh/sign-in"), "another of the person's files");
    each.push((here.linked(&signin).0, tool.clone()));
    // Asked of settings that are only read as well.
    let mut only_read = Shown::starting_in(&here.at("work"));
    only_read.never(&here.at("home"));
    only_read.put(&here.at("data/slots/one/home"), &here.at("home"));
    only_read.share_in_to_read(&here.at("home"), Path::new(".tool/sign-in"));
    each.push((only_read, tool.clone()));
    // The first was planned with the file a link, and is asked now that its folder is one.
    for (shown, second) in &each[1..] {
        let why = here.refuses(shown, &[&name, second]);
        assert!(why.contains("One link is followed") && why.contains("Have "), "{why}");
    }
    std::fs::remove_file(&tool).unwrap();
    std::fs::create_dir(&tool).unwrap();
    symlink(&key, &signin).unwrap();
    here.refuses(&each[0].0, &[&name, &signin, &key]);

    // The same of a sign-in whose folder is the link that leads there.
    let folder = name.parent().unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    symlink(&tool, folder).unwrap();
    let mut shown = Shown::starting_in(&here.at("work"));
    shown.put(&here.at("data/slots/one/home"), &here.at("home"));
    shown.share_in(&here.at("home"), Path::new(".tool/sign-in"));
    here.refuses(&shown, &[&name, folder, &signin]);
}

#[test]
fn behind_a_real_wall_nothing_is_shown_of_a_file_a_second_link_leads_to() {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let here = Place::new("one-link-held");
    let signin = here.at("home/site/tool/sign-in");
    let reads = |shown: &Shown, name: &Path| -> Result<String, String> {
        let args = walls.held(shown)?;
        let ran =
            std::process::Command::new(&args[0]).args(&args[1..]).arg("cat").arg(name).output().unwrap();
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    };
    let plans = || {
        let (mut shown, name) = here.linked(&signin);
        shown.read(&here.at("work"));
        (shown, name)
    };
    let (shown, name) = plans();
    assert_eq!(reads(&shown, &name).unwrap(), "a stand-in for a sign-in");
    std::fs::remove_file(&signin).unwrap();
    symlink(here.at("home/.ssh/key"), &signin).unwrap();
    // As it is planned anew, and as it was planned before the link was there.
    for shown in [plans().0, shown] {
        let came = reads(&shown, &name);
        assert!(came.is_err(), "shown: {came:?}");
    }
}

#[test]
fn a_sign_in_does_not_lead_into_a_folder_this_wall_gives_to_change_and_settings_may() {
    let here = Place::new("led-into");
    let (site, signin) = (here.at("home/site"), here.at("home/site/tool/sign-in"));
    let (mut shown, name) = here.linked(&signin);
    shown.change(&site);
    here.refuses(&shown, &[&name, &signin, &site]);
    // Also where the agent only works in a part of it.
    let (mut shown, _) = here.linked(&signin);
    shown.change(&here.at("home/site/tool"));
    here.refuses(&shown, &[&name, &signin]);
    // And beside another project it may change it is an ordinary one.
    put(&here.at("home/shop/list"), "a list");
    let (mut shown, _) = here.linked(&signin);
    shown.change(&here.at("home/shop"));
    here.shows(&shown, "--bind", &signin, &name);

    // Nor is the link itself in such a folder, where it could be led anywhere.
    let (mut shown, _) = here.linked(&here.at("home/.ssh/key"));
    shown.change(&here.at("home/.tool"));
    here.refuses(&shown, &[&name, &here.at("home/.tool")]);
    // A sign-in that is no link is in one as before.
    std::fs::remove_file(&name).unwrap();
    put(&name, "a sign-in of its own");
    let mut shown = Shown::starting_in(&here.at("work"));
    shown.put(&here.at("data/slots/one/home"), &here.at("home"));
    shown.share_in(&here.at("home"), Path::new(".tool/sign-in"));
    shown.change(&here.at("home/.tool"));
    here.shows(&shown, "--bind", &name, &name);

    // Settings that lead into a project it works on are read at their name,
    // and changed at their own place as the rest of it.
    let settings = here.at("home/.tool/settings");
    symlink(&signin, &settings).unwrap();
    let mut shown = Shown::starting_in(&here.at("work"));
    shown.put(&here.at("data/slots/one/home"), &here.at("home"));
    shown.share_in_to_read(&here.at("home"), Path::new(".tool/settings"));
    shown.change(&site);
    here.shows(&shown, "--ro-bind", &signin, &settings);
}

#[test]
fn what_is_shown_only_to_be_read_is_not_shown_to_be_changed_through_a_link() {
    let here = Place::new("led-to-read");
    let (program, token) = (here.at("home/tools/bin/program"), here.at("outside/token"));
    put(&program, "an installed program");
    put(&token, "a stand-in for an agent's own key");
    put(&here.at("home/dotfiles/sign-in"), "a stand-in for a sign-in");
    let plans = |target: &Path, reads: &Path| {
        let (mut shown, name) = here.linked(target);
        shown.read(reads);
        (shown, name)
    };
    // The file itself, one in a folder that is read, and a folder that holds one.
    let tools = here.at("home/tools");
    for (target, reads) in [
        (&program, &program),
        (&token, &token),
        (&program, &here.at("home/tools/bin")),
        (&here.at("home/dotfiles/sign-in"), &here.at("home/dotfiles")),
        (&tools, &program),
    ] {
        let (shown, name) = plans(target, reads);
        let why = here.refuses(&shown, &[&name, target, reads]);
        assert!(why.contains("Have it lead to"), "{why}");
    }
    // What is hidden is not shown through one either.
    let (mut shown, name) = here.linked(&here.at("home/site/tool/sign-in"));
    shown.hide(&here.at("home/site/tool"));
    here.refuses(&shown, &[&name, &here.at("home/site/tool")]);
    // Beside what is read it is an ordinary sign-in.
    let target = here.at("home/dotfiles/sign-in");
    let (shown, name) = plans(&target, &program);
    here.shows(&shown, "--bind", &target, &name);
}

#[test]
fn an_entry_that_leads_elsewhere_by_the_time_of_the_start_is_not_shown() {
    let here = Place::new("led-since");
    let (site, key) = (here.at("home/site/tool/sign-in"), here.at("home/.ssh/key"));
    // The link was led to another file, with one link still.
    let (shown, name) = here.linked(&site);
    std::fs::remove_file(&name).unwrap();
    symlink(&key, &name).unwrap();
    let why = here.refuses(&shown, &[&name, &site]);
    assert!(why.contains("ask again"), "{why}");
    // What it led to became a link.
    let (shown, name) = here.linked(&site);
    std::fs::rename(&site, here.at("home/site/tool/was")).unwrap();
    symlink(&key, &site).unwrap();
    here.refuses(&shown, &[&name, &site]);
    // A link that goes while what it led to is there is not shown for that.
    std::fs::remove_file(&site).unwrap();
    std::fs::rename(here.at("home/site/tool/was"), &site).unwrap();
    let (shown, name) = here.linked(&site);
    std::fs::remove_file(&name).unwrap();
    here.refuses(&shown, &[&name]);
    // One that has gone altogether is the holder's to refuse, and the start is made again.
    let (shown, _) = here.linked(&site);
    std::fs::remove_file(&site).unwrap();
    assert!(here.walls.behind(&shown).is_ok());
    // One written anew at its place, as a sign-in that is renewed is, is shown.
    put(&site, "a stand-in for a sign-in");
    let (shown, name) = here.linked(&site);
    put(&here.at("home/site/tool/new"), "renewed");
    std::fs::rename(here.at("home/site/tool/new"), &site).unwrap();
    here.shows(&shown, "--bind", &site, &name);
}

#[test]
fn a_link_only_the_systems_owner_could_have_made_is_none_of_an_agents() {
    // Who whoever asks is; whose the link is; whose its folder is, and who may write there.
    let systems = (0, 0o755);
    assert!(only_the_systems(1000, 0, systems));
    // As the system's own look from inside a wall.
    assert!(only_the_systems(1000, 65534, (65534, 0o755)));
    for (ours, link, folder) in [
        (1000, 1000, systems),
        (1000, 1001, systems),
        (1000, 0, (1000, 0o755)),
        (1000, 0, (0, 0o777)),
        (1000, 0, (0, 0o775)),
        // An agent of a factory that the system's owner runs could make it.
        (0, 0, systems),
    ] {
        assert!(!only_the_systems(ours, link, folder), "{ours} {link} {folder:?}");
    }

    // The system's shell is one on most, and is not counted beside the
    // person's own.
    let here = Place::new("systems");
    let shell = Path::new("/usr/bin/sh");
    use std::os::unix::fs::MetadataExt;
    let ours = here.dir.metadata().unwrap().uid();
    let folder = Path::new("/usr/bin").metadata().unwrap();
    let is_one = shell.symlink_metadata().is_ok_and(|link| {
        link.is_symlink() && only_the_systems(ours, link.uid(), (folder.uid(), folder.mode()))
    });
    if !is_one {
        println!("skipped: `/usr/bin/sh` is no link of the system's here");
        return;
    }
    std::fs::create_dir_all(here.at("work")).unwrap();
    put(&here.at("home/.tool/other"), "");
    let name = here.at("home/.tool/settings");
    symlink(shell, &name).unwrap();
    let mut shown = Shown::starting_in(&here.at("work"));
    shown.put(&here.at("data/slots/one/home"), &here.at("home"));
    shown.share_in_to_read(&here.at("home"), Path::new(".tool/settings"));
    here.shows(&shown, "--ro-bind", &shell.canonicalize().unwrap(), &name);
}

#[test]
fn a_home_reached_through_a_link_has_its_sign_in_followed_as_any() {
    let here = Place::new("home-linked");
    let site = here.at("home/site/tool/sign-in");
    let (_, name) = here.linked(&site);
    symlink(here.at("home"), here.at("reached")).unwrap();
    let mut shown = Shown::starting_in(&here.at("work"));
    shown.never(&here.at("reached"));
    shown.put(&here.at("data/slots/one/home"), &here.at("reached"));
    shown.share_in(&here.at("reached"), Path::new(".tool/sign-in"));
    here.shows(&shown, "--bind", &site, &name);
}

#[test]
fn an_entry_that_leads_to_the_home_is_refused_whether_or_not_the_home_was_said_never_to_be_shown() {
    let here = Place::new("home-itself");
    for target in [here.at("home"), here.dir.clone()] {
        let (_, name) = here.linked(&target);
        let mut shown = Shown::starting_in(&here.at("work"));
        shown.put(&here.at("data/slots/one/home"), &here.at("home"));
        shown.share_in(&here.at("home"), Path::new(".tool/sign-in"));
        let why = here.refuses(&shown, &[&name, &target]);
        assert!(why.contains("never shown"), "{why}");
    }
}

#[test]
fn a_settings_folder_that_is_not_there_yet_is_known_by_where_it_will_be() {
    // Where the settings are is one thing for the whole process: played by
    // one of its own, as in `walls.rs`.
    const NAME: &str = "onelink::a_settings_folder_that_is_not_there_yet_is_known_by_where_it_will_be";
    const PLAYED: &str = "ONELINK_PLAYED_IN";
    let Some(dir) = std::env::var_os(PLAYED).map(PathBuf::from) else {
        let dir = scratch("settings-to-be");
        let played = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--nocapture"])
            .env(brand::env_var("CONFIG"), dir.join("reached/.config/settings"))
            .env(PLAYED, &dir)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&played.stdout);
        let failed = String::from_utf8_lossy(&played.stderr);
        std::fs::remove_dir_all(dir).unwrap();
        assert!(played.status.success() && said.contains("1 passed"), "{said}\n{failed}");
        return;
    };
    std::fs::create_dir_all(dir.join("home/.config")).unwrap();
    symlink(dir.join("home"), dir.join("reached")).unwrap();
    let (shown, _) = linked(&dir, &dir.join("data"), &dir.join("home/.config"));
    let why = stand_in(&dir).behind(&shown).expect_err("the folder the settings will be in is shown");
    assert!(why.contains(&format!("`{}`", dir.join("home/.config").display())), "{why}");
}

#[test]
fn what_is_laid_in_a_home_is_known_at_its_place_there_and_not_what_is_laid_in_something_nearer() {
    let here = Place::new("laid-in");
    let (home, own, tool) = (here.at("home"), here.at("data/slots/one/home"), here.at("outside/tool"));
    put(&home.join(".tool/sign-in"), "a stand-in for a sign-in");
    put(&tool.join("settings"), "its settings");
    put(&home.join("shop/deep/list"), "a list");
    std::fs::create_dir_all(own.join(".tool")).unwrap();
    std::fs::create_dir_all(here.at("work")).unwrap();
    let mut shown = Shown::starting_in(&here.at("work"));
    shown.put(&own, &home);
    shown.change(&own);
    shown.share_in(&home, Path::new(".tool/sign-in"));
    // A project in the home, and what is hidden in it.
    shown.change(&home.join("shop"));
    shown.hide(&home.join("shop/deep/list"));
    shown.hide(&home.join("nothing-there"));
    let laid = |shown: &Shown| {
        let mut laid: Vec<(PathBuf, bool)> =
            shown.laid_in(&own).into_iter().map(|laid| (laid.within, laid.file)).collect();
        laid.sort();
        laid
    };
    let within = |name: &str, file: bool| (PathBuf::from(name), file);
    let usual = [within(".tool/sign-in", true), within("nothing-there", false), within("shop", false)];
    assert_eq!(laid(&shown), usual);
    // Its folder is shown in place of another besides, with a file of that one.
    shown.put_in_place_of(&own.join(".tool"), &tool);
    shown.share_in_to_read(&tool, Path::new("settings"));
    let settings = within(".tool/settings", true);
    assert_eq!(laid(&shown), [settings, usual[0].clone(), usual[1].clone(), usual[2].clone()]);
}
