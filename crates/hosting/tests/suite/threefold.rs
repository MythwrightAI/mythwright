//! A wall made by three holders, one inside another (`hosting::wall::apart`):
//! whatever a program at work puts in the way as it is made, no file or folder of
//! the person's is made, emptied or shown by it.
//!
//! None of these goes by luck. What a program would do in the moment between the
//! planning of a wall and its start is done by the test there, each time: a wall
//! made by one holder fails each of them each time. What races a start for real
//! is played apart, and not here.
//!
//! Unix's alone, as `walls.rs` is; and what is asked of the system needs one that
//! holds a wall, and says so where there is none.
#![cfg(unix)]

use std::ffi::OsString;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use hosting::wall::apart::Plan;
use hosting::{Apart, Ruled, Shown, Shows, Walls};
use kernel::Principal;
use serde_json::json;

use crate::refused::{command, held};
use crate::walls::{program, put, scratch};
use crate::{Rig, step};

/// The person's home with files nothing names, an agent's own home and a folder
/// to work in.
struct World {
    dir: PathBuf,
    home: PathBuf,
    own: PathBuf,
    work: PathBuf,
}

impl World {
    fn new(name: &str) -> World {
        let dir = scratch(&format!("threefold-{name}"));
        let (home, own, work) = (dir.join("home"), dir.join("slots/one/home"), dir.join("work"));
        put(&home.join(".tool/sign-in"), "a stand-in for a sign-in");
        put(&home.join("secret/which"), "the person's");
        put(&own.join(".tool/which"), "its own");
        std::fs::create_dir_all(&work).unwrap();
        World { dir, home, own, work }
    }

    /// What an agent's program is shown, with its sign-in in its own home.
    fn shown(&self) -> Shown {
        let mut shown = Shown::starting_in(&self.work);
        shown.never(&self.home);
        shown.change(&self.work);
        shown.put(&self.own, &self.home);
        shown.share_in(&self.home, Path::new(".tool/sign-in"));
        shown
    }

    /// Every file and folder of the person's, with what is in it.
    fn persons(&self) -> Vec<(PathBuf, String)> {
        fn all(folder: &Path, found: &mut Vec<(PathBuf, String)>) {
            for entry in std::fs::read_dir(folder).unwrap().flatten() {
                let path = entry.path();
                found.push((path.clone(), std::fs::read_to_string(&path).unwrap_or_default()));
                if path.is_dir() {
                    all(&path, found);
                }
            }
        }
        let mut found = Vec::new();
        all(&self.home, &mut found);
        found.sort();
        found
    }

    /// The ways there are to say `to` in a link that a holder follows while it
    /// makes a wall, when the device and what is laid are at paths of its own.
    fn ways_to(&self, to: &Path) -> Vec<PathBuf> {
        let (bare, up) = (to.strip_prefix("/").unwrap(), PathBuf::from("../".repeat(40)));
        let roots = ["oldroot", "newroot"];
        let mut ways = vec![to.to_path_buf(), up.join(bare)];
        ways.extend(roots.iter().map(|root| Path::new("/").join(root).join(bare)));
        ways.extend(roots.iter().map(|root| up.join(root).join(bare)));
        ways
    }

    /// Plans a wall that shows `shown`, does `meanwhile`, and starts it: whether
    /// the program ran, and what it said. Nothing of the person's is another.
    fn starts(&self, walls: &Walls, shown: &Shown, script: &str, meanwhile: impl FnOnce()) -> (bool, String) {
        let args = walls.held(shown).unwrap();
        let before = self.persons();
        meanwhile();
        let ran = start(&args, script);
        assert_eq!(self.persons(), before, "something of the person's is another: {ran:?}");
        ran
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn start(args: &[OsString], script: &str) -> (bool, String) {
    let ran = Command::new(&args[0])
        .args(&args[1..])
        .args(["/bin/sh", "-c", script])
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr));
    (ran.status.success(), said.trim().to_string())
}

#[test]
fn a_link_put_where_something_is_laid_has_nothing_made_where_it_leads_and_the_program_never_runs() {
    let Some(walls) = held() else { return };
    let world = World::new("link");
    let place = world.own.join(".tool/sign-in");
    for way in world.ways_to(&world.home.join("made")) {
        let ran = world.starts(&walls, &world.shown(), "echo ran > ran", || {
            let _ = std::fs::remove_file(&place);
            symlink(&way, &place).unwrap();
        });
        assert!(!ran.0, "{}: {}", way.display(), ran.1);
        assert!(!world.work.join("ran").exists());
        std::fs::remove_file(&place).unwrap();
    }
    // With nobody in the way it makes the place itself, and starts.
    let (ran, said) =
        world.starts(&walls, &world.shown(), &format!("cat '{}/.tool/sign-in'", world.home.display()), || ());
    assert_eq!((ran, said.as_str()), (true, "a stand-in for a sign-in"));
}

#[test]
fn a_folder_swapped_for_a_link_before_the_start_is_not_shown_for_what_the_link_leads_to() {
    let Some(walls) = held() else { return };
    let world = World::new("swapped");
    let pointed = world.dir.join("pointed");
    std::fs::create_dir_all(&pointed).unwrap();
    // Nothing else of that home is shown, which would stop the start for a reason of its own.
    let mut shown = Shown::starting_in(&world.work);
    shown.change(&world.work);
    shown.put_in_place_of(&world.own.join(".tool"), &pointed);
    let script = format!("cat '{}/which'", pointed.display());
    let (ran, said) = world.starts(&walls, &shown, &script, || ());
    assert_eq!((ran, said.as_str()), (true, "its own"));
    let (ran, said) = world.starts(&walls, &shown, &script, || {
        std::fs::rename(world.own.join(".tool"), world.own.join(".aside")).unwrap();
        symlink(world.home.join("secret"), world.own.join(".tool")).unwrap();
    });
    assert!(!ran && !said.contains("the person's"), "{said}");
    assert!(said.contains(&format!("`{}`", world.own.join(".tool").display())), "it says which: {said}");
}

#[test]
fn a_file_in_a_folder_an_agent_may_change_is_shown_by_its_own_name_and_never_by_a_link() {
    let Some(walls) = held() else { return };
    let world = World::new("own-name");
    // The folder is reached through a link that no agent may change, as `/home` is one on some systems.
    let (folder, led) = (world.dir.join("slots/one"), world.dir.join("led"));
    symlink(world.dir.join("slots"), &led).unwrap();
    put(&folder.join("token"), "its own key");
    let shown = || {
        let mut shown = Shown::starting_in(&world.work);
        shown.change(&world.work);
        shown.read_within(&led.join("one"), Path::new("token"));
        shown
    };
    let script = format!("cat '{}'", folder.join("token").display());
    let planned = shown();
    assert_eq!(world.starts(&walls, &planned, &script, || ()), (true, "its own key".to_string()));
    // A link in the file's place, put there once the wall is planned or before it.
    let link = || {
        let _ = std::fs::remove_file(folder.join("token"));
        symlink(world.home.join("secret/which"), folder.join("token")).unwrap();
    };
    let (ran, said) = world.starts(&walls, &planned, &script, link);
    assert!(!ran && !said.contains("the person's") && said.contains("is a link"), "{said}");
    let (ran, said) = world.starts(&walls, &shown(), &script, || ());
    assert!(!ran && !said.contains("the person's") && said.contains("is a link"), "{said}");
}

/// A sign-in that is a whole folder, shown to be changed: what another agent may
/// not touch, at a path anybody knows while one holder makes the wall.
fn with_a_folder_to_sign_in_by(world: &World) -> Shown {
    let mut shown = Shown::starting_in(&world.work);
    shown.never(&world.home);
    shown.change(&world.work);
    shown.put(&world.own, &world.home);
    shown.share_in(&world.home, Path::new(".tool"));
    shown
}

#[test]
fn a_link_in_a_folder_that_is_only_read_here_and_another_may_change_makes_nothing_in_the_sign_ins_folder() {
    let Some(walls) = held() else { return };
    // Beside the home, and in it, where a project often is.
    for shared in ["shared/a/b/c/d", "home/shop/a/b/c"] {
        let world = World::new("only-read");
        let shared = world.dir.join(shared);
        put(&shared.join("in/key"), "kept from this one");
        let mut shown = with_a_folder_to_sign_in_by(&world);
        shown.read(&shared);
        shown.hide(&shared.join("in/key"));
        let (ran, said) = world.starts(&walls, &shown, &format!("cat '{}/in/key'", shared.display()), || ());
        assert!(!said.contains("kept from this one") && !ran, "{said}");
        for way in world.ways_to(&world.home.join(".tool")) {
            std::fs::rename(shared.join("in"), world.dir.join("aside")).unwrap();
            // Of the folder on the way, whose link leads to where the holder then makes the file.
            let args = walls.held(&shown).unwrap();
            let before = world.persons();
            symlink(&way, shared.join("in")).unwrap();
            let (ran, said) = start(&args, "echo ran");
            std::fs::remove_file(shared.join("in")).unwrap();
            assert_eq!(world.persons(), before, "{} made something: {said}", way.display());
            assert!(!ran, "{}: {said}", way.display());
            std::fs::rename(world.dir.join("aside"), shared.join("in")).unwrap();
        }
    }
}

#[test]
fn a_link_in_a_shared_folder_that_leads_to_the_sign_ins_folder_makes_no_folder_in_it() {
    let Some(walls) = held() else { return };
    for shared in ["shared/a/b/c/d", "home/shop/a/b/c"] {
        let world = World::new("shared");
        let shared = world.dir.join(shared);
        // One that is hidden, and one that is put together apart and laid in the shared one by the last holder.
        for name in ["in/days", "in/tools"] {
            std::fs::create_dir_all(shared.join(name)).unwrap();
        }
        std::fs::create_dir_all(world.dir.join("tools")).unwrap();
        for apart in [false, true] {
            let mut shown = with_a_folder_to_sign_in_by(&world);
            shown.change(&shared);
            match apart {
                false => shown.hide(&shared.join("in/days")),
                true => shown.put_in_place_of(&world.dir.join("tools"), &shared.join("in/tools")),
            }
            assert!(world.starts(&walls, &shown, "echo ran", || ()).0);
            for way in world.ways_to(&world.home.join(".tool")) {
                let args = walls.held(&shown).unwrap();
                std::fs::rename(shared.join("in"), world.dir.join("aside")).unwrap();
                let before = world.persons();
                symlink(&way, shared.join("in")).unwrap();
                let (_, said) = start(&args, "echo ran");
                std::fs::remove_file(shared.join("in")).unwrap();
                assert_eq!(world.persons(), before, "{} made something: {said}", way.display());
                std::fs::rename(world.dir.join("aside"), shared.join("in")).unwrap();
            }
        }
    }
}

#[tokio::test]
async fn a_link_one_command_left_in_its_home_makes_nothing_where_it_leads_and_does_not_stop_the_next() {
    if held().is_none() {
        return;
    }
    let world = World::new("command");
    let rig = Rig::holding(crate::system_walls()).await;
    let settings = world.home.join(".tools/settings");
    put(&settings, "its settings");
    rig.hosting.keeps_apart(Apart {
        data: world.dir.join("data"),
        home: Some(world.home.clone()),
        settings: world.dir.join("settings"),
        ..Apart::default()
    });
    let shows = Shows { reads: vec![settings.clone()], toolchains: false, ..Shows::default() };
    rig.hosting.judged_by(Arc::new(move |_: Principal, _| {
        let shows = shows.clone();
        Box::pin(async move { Ruled::Walled { owner: false, shows } })
    }));
    let before = world.persons();
    let bare = world.home.join("secret").strip_prefix("/").unwrap().to_path_buf();
    for root in ["/oldroot", "/newroot", "/"] {
        let to = Path::new(root).join(&bare);
        let leaves =
            format!("mv \"$HOME/.tools\" \"$HOME/.was\" && ln -s '{}' \"$HOME/.tools\"", to.display());
        let run = command(&rig, json!({ "run": leaves })).await;
        assert!(step(&run, "one").error.is_none(), "{:?}", step(&run, "one").error);
        let run =
            command(&rig, json!({ "run": "cat \"$HOME/.tools/settings\"; rm -rf \"$HOME/.was\"" })).await;
        assert_eq!(world.persons(), before, "it made something of the person's through {root}");
        assert!(step(&run, "one").error.is_none(), "{:?}", step(&run, "one").error);
        assert_eq!(step(&run, "one").output["stdout"], "its settings");
    }
}

#[test]
fn behind_the_wall_nothing_is_open_and_what_is_started_meanwhile_has_nothing_of_it() {
    let Some(walls) = held() else { return };
    let world = World::new("open");
    let list = "for one in /proc/self/fd/*; do readlink \"$one\"; done; true";
    let named = world.dir.display().to_string();
    let over = AtomicBool::new(false);
    let (mut ran, mut said) = (Vec::new(), Vec::new());
    std::thread::scope(|scope| {
        let others = scope.spawn(|| {
            let mut others = Vec::new();
            while !over.load(Ordering::Relaxed) || others.is_empty() {
                let ran = Command::new("/bin/sh").args(["-c", list]).output().unwrap();
                others.push(String::from_utf8_lossy(&ran.stdout).into_owned());
            }
            others
        });
        let place = world.own.join(".tool/sign-in");
        for nth in 0..24 {
            // Also where nothing is started in the end, since there is no file of the person's any more.
            let args = walls.held(&world.shown()).unwrap();
            let signin = world.home.join(".tool/sign-in");
            if nth % 2 == 1 {
                std::fs::remove_file(&signin).unwrap();
            }
            let one = start(&args, list);
            put(&signin, "a stand-in for a sign-in");
            let _ = std::fs::remove_file(&place);
            ran.push(one.0);
            said.extend(one.0.then_some(one.1));
        }
        over.store(true, Ordering::Relaxed);
        said.extend(others.join().unwrap());
    });
    assert!((0..24).all(|nth| ran[nth] == (nth % 2 == 0)), "{ran:?}");
    let open: Vec<&String> = said.iter().filter(|said| said.contains(&named)).collect();
    assert!(open.is_empty(), "something of the wall is open behind it, or in a program beside it: {open:#?}");
}

#[test]
fn a_device_that_is_given_opens_behind_the_wall_as_a_device() {
    let Some(walls) = held() else { return };
    let world = World::new("device");
    // One the holder's own devices have not got, where this device has it; else one of those laid over itself.
    let device = ["/dev/fuse", "/dev/zero"].into_iter().find(|device| Path::new(device).exists()).unwrap();
    let mut shown = world.shown();
    shown.device(Path::new(device));
    let (ran, said) =
        world.starts(&walls, &shown, &format!("test -c {device} && exec 3<{device} && echo open"), || ());
    assert_eq!((ran, said.as_str()), (true, "open"), "{device}");
}

#[test]
fn a_wall_that_shows_the_whole_device_to_read_and_a_folder_to_change_is_made_the_same_way() {
    let Some(walls) = held() else { return };
    let world = World::new("whole");
    let (shop, kept) = (world.dir.join("shop"), world.dir.join("shop/.kept"));
    put(&kept.join("settings"), "its settings");
    let mut lays: Vec<OsString> = ["--ro-bind", "/", "/", "--dev", "/dev"].map(OsString::from).into();
    for (how, at) in [("--bind", &shop), ("--bind", &kept), ("--ro-bind", &kept.join("settings"))] {
        lays.extend([how.into(), at.into(), at.into()]);
    }
    let args = walls.held_as(lays.clone(), Vec::new()).unwrap();
    let before = world.persons();
    let script = format!(
        "cat '{home}/secret/which' && echo > /dev/null && echo x > /dev/shm/x && echo made > '{kept}/made' && \
         for one in '{home}/secret/which' '{home}/made' '{kept}/settings'; do \
         (echo x > \"$one\") 2>/dev/null && echo \"$one is written\"; done; true",
        home = world.home.display(),
        kept = kept.display()
    );
    assert_eq!(start(&args, &script), (true, "the person's".to_string()));
    assert_eq!(std::fs::read_to_string(kept.join("made")).unwrap(), "made\n");
    // The folder that something is laid in, swapped for a link to the person's once it was planned.
    std::fs::rename(&kept, world.dir.join("aside")).unwrap();
    symlink(world.home.join(".tool"), &kept).unwrap();
    let (ran, said) = start(&args, "echo ran");
    assert!(!ran && said.contains("is a link"), "{said}");
    assert_eq!(world.persons(), before);
    // What it cannot take apart it does not take.
    lays.extend(["--bind-try", "/a", "/b"].map(OsString::from));
    assert!(walls.held_as(lays, Vec::new()).unwrap_err().contains("--bind-try"));
}

#[test]
fn a_program_ends_as_it_would_with_the_code_it_ends_with_or_the_signal_that_ended_it() {
    let Some(walls) = held() else { return };
    let world = World::new("ends");
    let args = walls.held(&world.shown()).unwrap();
    for (script, code) in [("exit 7", 7), ("kill -9 $$", 137), ("no-such-program 2>/dev/null", 127)] {
        let ran = Command::new(&args[0]).args(&args[1..]).args(["/bin/sh", "-c", script]).status().unwrap();
        assert_eq!(ran.code(), Some(code), "{script}");
    }
}

/// Every way there is to have a wall show or cover something, by its name: those
/// that give the folder `folder`, in which something else can be laid, and those
/// that do not.
const GIVES: &[&str] = &[
    "read",
    "change",
    "put",
    "put_in_place_of",
    "share_in",
    "share_in_to_read",
    "read_within",
    "path",
    "program",
    // What a repository's own folder is given by, which is only within the crate: as `change`.
    "change_lane_git",
];
const GIVES_NONE: &[&str] = &[
    "device",
    "hide",
    "hide_within",
    "shut",
    "without_credentials",
    "marks",
    // Only within the crate too: an empty folder of the wall's own, as `hide`.
    "private",
    // Said of the whole wall, and nothing laid by it.
    "never",
    "offline",
    "starting_in",
];

/// Has `shown` told by the way of that name, of the test's folder `dir`.
fn told_by(way: &str, shown: &mut Shown, dir: &Path) {
    let (folder, own, named) = (dir.join("folder"), dir.join("own"), Path::new("folder"));
    match way {
        "read" => shown.read(&folder),
        "change" | "change_lane_git" => shown.change(&folder),
        "put" => shown.put(&own, &folder),
        "put_in_place_of" => shown.put_in_place_of(&own, &folder),
        "share_in" => shown.share_in(dir, named),
        "share_in_to_read" => shown.share_in_to_read(dir, named),
        "read_within" => shown.read_within(dir, named),
        "path" => shown.path(folder.to_str().unwrap()),
        "program" => shown.program(folder.join("file").to_str().unwrap(), "", &[".".to_string()]),
        "device" => shown.device(Path::new("/dev/null")),
        "hide" | "private" => shown.hide(&folder),
        "hide_within" => shown.hide_within(dir, named),
        "shut" => shown.shut(&dir.join("none")),
        "without_credentials" => shown.without_credentials(&folder),
        "marks" => std::mem::forget(shown.marks(&dir.join("marks")).unwrap()),
        "never" => shown.never(&dir.join("elsewhere")),
        "offline" => shown.offline(),
        "starting_in" => {}
        other => panic!("{other} is told nowhere here"),
    }
}

#[test]
fn every_folder_that_something_is_laid_in_is_put_together_apart_however_it_is_given() {
    // Read from the source, so that a new way to give something is given here too.
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/wall");
    let mut said: Vec<String> = Vec::new();
    for file in ["../wall.rs", "laid.rs", "refused.rs", "led.rs", "apart.rs", "opens.rs"] {
        let text = std::fs::read_to_string(top.join(file)).unwrap();
        for line in text.lines().filter(|line| {
            line.contains("fn ") && line.contains("&mut self, ") || line.contains("-> Shown {")
        }) {
            let name = line.split("fn ").nth(1).and_then(|rest| rest.split('(').next());
            // What the others are made of.
            said.extend(
                name.filter(|name| !["give", "share", "say", "lays"].contains(name)).map(str::to_string),
            );
        }
        if text.contains("pub fn offline(&mut self)") {
            said.push("offline".into());
        }
    }
    said.sort();
    let mut known: Vec<&str> = GIVES.iter().chain(GIVES_NONE).copied().collect();
    known.sort();
    assert_eq!(said, known, "a way to show something is new or gone: say here what it gives");

    let dir = scratch("threefold-ways");
    for name in known {
        put(&dir.join("folder/in/file"), "laid over");
        put(&dir.join("folder/file"), "a program");
        std::fs::create_dir_all(dir.join("own/in")).unwrap();
        let mut shown = Shown::starting_in(&dir);
        told_by(name, &mut shown, &dir);
        // Something is laid in what it gave.
        shown.hide(&dir.join("folder/in/file"));
        let plan = Plan::read(&Walls::Told(dir.join("holder")).behind(&shown).unwrap());
        let plan = plan.unwrap_or_else(|why| panic!("{name}: {why}"));
        let apart = plan.apart(&|from| from.is_dir());
        let wanted = if GIVES.contains(&name) { vec![dir.join("folder")] } else { Vec::new() };
        assert_eq!(apart, wanted, "{name}");
        // Given to be changed it is so with nothing laid in it too.
        let mut alone = Shown::starting_in(&dir);
        told_by(name, &mut alone, &dir);
        let words = Walls::Told(dir.join("holder")).behind(&alone).unwrap();
        let changed =
            words.windows(3).any(|three| three[0] == "--bind" && Path::new(&three[2]) == dir.join("folder"));
        let apart = Plan::read(&words).unwrap().apart(&|from| from.is_dir());
        // A program has its own file laid in the folder it is in.
        assert_eq!(apart.contains(&dir.join("folder")), changed || name == "program", "{name}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_homes_and_what_of_the_persons_is_written_are_laid_after_all_that_has_nothing_to_do_with_them() {
    let words = |said: &str| -> Vec<OsString> { said.split_whitespace().map(OsString::from).collect() };
    let plan = "/usr/bin/bwrap --unshare-user --proc /proc --dev /dev --tmpfs /tmp --ro-bind /usr /usr \
                --bind /own /ada --bind /srv/shop /srv/shop --bind /keep/sign /ada/.sign \
                --ro-bind /srv/shop/.lanes /srv/shop/.lanes --bind /srv/shop/.lanes/one /srv/shop/.lanes/one \
                --ro-bind /dev/null /srv/shop/.lanes/one/key --bind /ada/tea /ada/tea --tmpfs /ada/tea/days \
                --remount-ro /ada/tea/days --bind /marks /.wall --dir /.wall/whole --remount-ro /.wall --chdir /srv/shop --";
    let plan = Plan::read(&words(plan)).unwrap();
    let handed: Vec<_> = (0..plan.opens().len())
        .map(|nth| hosting::wall::apart::Handed { number: (nth + 10).to_string(), folder: true })
        .collect();
    let told = plan.threefold(&handed, &["/ada".into(), "/ada/.sign".into()], "secret");
    let ends: Vec<usize> = (0..told.len()).filter(|nth| told[*nth] == "--").collect();
    assert_eq!(ends.len(), 3, "three holders: {told:?}");
    let binds = |told: &[OsString]| -> Vec<(String, String)> {
        let binds = told.windows(3).filter(|three| three[0].to_string_lossy().ends_with("bind"));
        binds.map(|three| (three[1].to_string_lossy().into(), three[2].to_string_lossy().into())).collect()
    };
    // The last lays the folders in this order: the shop and what is in it, the home for what is in that, and the
    // sign-in when nothing is left that a link could lead to it from.
    let last: Vec<String> = binds(&told[ends[1]..]).into_iter().map(|(_, at)| at).collect();
    assert_eq!(
        last,
        [
            "/usr",
            "/srv/shop",
            "/srv/shop/.lanes",
            "/srv/shop/.lanes/one",
            "/ada",
            "/ada/tea",
            "/ada/.sign",
            "/.wall"
        ]
    );
    // No holder is told a path of the device's but the system's, and the first is handed all else by its number.
    for (from, _) in binds(&told) {
        let own = [
            "/usr",
            "/bin",
            "/sbin",
            "/lib",
            "/etc",
            "/opt",
            "/nix",
            "/snap",
            "/given/secret/",
            "/put/secret/",
            "/dev/null",
        ];
        assert!(own.iter().any(|own| from.starts_with(own)), "{from}: {told:?}");
    }
    // Its mark is the last thing it is told but for where it works.
    assert_eq!(told[told.len() - 10..].iter().filter(|word| *word == "/.wall").count(), 2, "{told:?}");
    // A word that is not known stops it, and is said.
    for unknown in ["--overlay /a /b /c", "--bind-try /a /b", "--remount-ro /a", "--symlink /a /b"] {
        let why = Plan::read(&words(&format!("/usr/bin/bwrap --tmpfs /tmp {unknown} --"))).unwrap_err();
        assert!(why.contains(unknown.split(' ').next().unwrap()), "{why}");
    }
}

#[test]
fn a_system_that_cannot_hold_this_wall_is_told_which_step_is_missing_and_nothing_is_started() {
    let Some(_) = held() else { return };
    let dir = scratch("threefold-cannot");
    let shown = Shown::starting_in(&dir);
    let refuses = |name: &str, script: &str, parts: &[&str]| {
        let holder = dir.join(name);
        program(&holder, &format!("#!/bin/sh\n{script}\nexec /usr/bin/bwrap \"$@\"\n"));
        let walls = Walls::Held(holder);
        let why = walls.can().unwrap_err();
        for part in parts {
            assert!(why.contains(part), "{name}: no `{part}` in: {why}");
        }
        // It is never made of fewer instead.
        assert_eq!(walls.held(&shown).unwrap_err(), why);
        why
    };
    let none = refuses(
        "none",
        "echo 'bwrap: setting up uid map: Permission denied' >&2; exit 1",
        &["the system would not let it", "setting up uid map: Permission denied"],
    );
    let help = format!("`{} help wall`", brand::CLI);
    let old = "case \" $* \" in *--version*) echo 'bubblewrap 0.4.0'; exit 0 ;; *bind-fd*) echo 'bwrap: Unknown \
               option --bind-fd' >&2; exit 1 ;; esac";
    let old = refuses("old", old, &["is too old", "bubblewrap 0.4.0", "update it", &help]);
    // Seen from within a wall there is a holder there already.
    let one = "case \"$0 $*\" in /holds/*|*--unshare-user*--unshare-user*) echo 'bwrap: No permissions to create a \
               new namespace' >&2; exit 1 ;; esac";
    let one =
        refuses("one", one, &["hold one wall and no wall within a wall", "No permissions to create", &help]);
    assert!(none != old && old != one);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_wall_is_made_through_one_door_and_tests_have_the_systems_by_one_way() {
    fn rust(folder: &Path, found: &mut Vec<PathBuf>) {
        for path in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                rust(&path, found);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust(&crates, &mut files);
    // Written so that this file does not say them.
    let (plans, tells, systems) =
        ([".beh", "ind(&"].concat(), ["Walls::T", "old("].concat(), ["Walls::sys", "tem()"].concat());
    let mut wrong = Vec::new();
    for file in files {
        let named = file.strip_prefix(&crates).unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&file).unwrap();
        let shipped = named.contains("/src/") && !named.starts_with("hosting/src/wall");
        if shipped && text.lines().any(|line| line.contains("alls") && line.contains(&plans)) {
            wrong.push(format!("{named} asks for the plan of a wall: what is started is `Walls::held`"));
        }
        if shipped && text.contains(&tells) {
            wrong.push(format!("{named} has a wall that nothing holds, which is a test's"));
        }
        // Only where the suite says what makes its walls: with nothing said, a test would be passed over.
        let helper = named.ends_with("suite/main.rs") || named.ends_with("suite/rig.rs");
        if named.contains("/tests/") && !helper && text.contains(&systems) {
            wrong.push(format!(
                "{named} holds the system's walls by itself: `crate::system_walls()` says what makes them"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
