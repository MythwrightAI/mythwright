//! Walls: what a program started here is shown of the device.
//!
//! Unix's alone: a wall is held by a program of that system's
//! (`bubblewrap`), told in that system's paths what to show, and what
//! stands in for it here is a file of its shell made a program by its
//! mode. Nothing holds a wall on Windows.
#![cfg(unix)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use hosting::{Shown, Walls};

/// A folder of a test's own, with what the test puts in it.
pub(crate) fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("walls-{name}-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

pub(crate) fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A program to be run, made without this process ever holding it open for
/// writing. These tests share a process with others that start programs,
/// and a program being started holds a copy of every file its parent has
/// open until it is under way: one started in the instant such a file was
/// being written kept it open so, and the system then refused to run it
/// ("Text file busy").
pub(crate) fn program(path: &Path, does: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let made = std::process::Command::new("sh")
        .args(["-c", "printf %s \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", does])
        .arg(path)
        .status()
        .unwrap();
    assert!(made.success());
}

/// Something that stands in for the program that holds a wall: it is told
/// what the real one is, and starts the command as it is.
pub(crate) fn stand_in(dir: &Path) -> Walls {
    let holder = dir.join("holder");
    program(&holder, "#!/bin/sh\nwhile [ \"$1\" != \"--\" ]; do shift; done\nshift\nexec \"$@\"\n");
    Walls::Told(holder)
}

/// Where in what the holder is told `words` are, one after another.
pub(crate) fn place(told: &[OsString], words: &[&Path]) -> Option<usize> {
    let words: Vec<OsString> = words.iter().map(|word| word.as_os_str().to_os_string()).collect();
    told.windows(words.len()).position(|window| window == words.as_slice())
}

fn told(told: &[OsString], how: &str, what: &Path) -> Option<usize> {
    place(told, &[Path::new(how), what, what])
}

#[test]
fn what_is_said_of_a_folder_holds_for_everything_in_it_that_nothing_nearer_speaks_of() {
    let dir = scratch("nearer");
    let (work, kept, hidden) = (dir.join("work"), dir.join("work/.git"), dir.join("work/.git/key"));
    put(&hidden, "a key");
    let walls = stand_in(&dir);

    // Said in the other order than they hold: the nearer still holds.
    let mut shown = Shown::starting_in(&work);
    shown.hide(&hidden);
    shown.read(&kept);
    shown.change(&work);
    let args = walls.behind(&shown).unwrap();

    let changed = told(&args, "--bind", &work).expect("its work may be changed");
    let read = told(&args, "--ro-bind", &kept).expect("the folder within it may only be read");
    let gone = place(&args, &[Path::new("--ro-bind"), Path::new("/dev/null"), &hidden])
        .expect("the file is not shown");
    assert!(changed < read && read < gone, "the nearer is said later: {args:?}");
    // It is started where it works, and the command follows as it is.
    assert_eq!(
        &args[args.len() - 3..],
        ["--chdir".into(), work.clone().into_os_string(), OsString::from("--")]
    );
    // The network is the device's: nothing takes it away.
    assert!(!args.iter().any(|word| word == "--unshare-net" || word == "--unshare-all"));
    // And what is not there is left out, where it was to be read or changed.
    let mut shown = Shown::starting_in(&work);
    shown.read(&dir.join("nothing"));
    shown.change(&dir.join("nothing-else"));
    let args = walls.behind(&shown).unwrap();
    assert!(!args.iter().any(|word| word.to_string_lossy().contains("nothing")), "{args:?}");
}

#[test]
fn a_folder_that_is_never_shown_whole_is_refused_by_whatever_would_show_it() {
    let dir = scratch("never");
    let (home, data) = (dir.join("home"), dir.join("home/factory"));
    put(&data.join("secret"), "the factory's own");
    put(&home.join("tools/bin/tool"), "a tool");
    let walls = stand_in(&dir);

    for whole in [&home, &dir, &data] {
        let mut shown = Shown::starting_in(&home.join("tools"));
        shown.never(&home);
        shown.never(&data);
        shown.read(whole);
        let refused = walls.behind(&shown).unwrap_err();
        assert!(refused.contains("cannot be shown behind a wall"), "{refused}");
        assert!(refused.contains(&whole.display().to_string()), "{refused}");
    }
    // What is in one of them is shown, where it was itself named.
    let mut shown = Shown::starting_in(&home.join("tools"));
    shown.never(&home);
    shown.read(&home.join("tools"));
    assert!(walls.behind(&shown).is_ok());

    // A folder on the path that would show one of them is left out, and
    // so is one that is another system's; the rest are there to read.
    let mut shown = Shown::starting_in(&home.join("tools"));
    shown.never(&home);
    let path = std::env::join_paths([&home, &home.join("tools/bin"), Path::new("/mnt/elsewhere")]).unwrap();
    shown.path(path.to_str().unwrap());
    let args = walls.behind(&shown).unwrap();
    assert!(told(&args, "--ro-bind", &home.join("tools/bin")).is_some(), "{args:?}");
    assert!(told(&args, "--ro-bind", &home).is_none(), "{args:?}");
    assert!(!args.iter().any(|word| word == "/mnt/elsewhere"), "{args:?}");
}

/// A home with a sign-in in it that is a link to `target`, shown under a
/// home of a program's own, where the factory's data is `data`.
pub(crate) fn linked(dir: &Path, data: &Path, target: &Path) -> (Shown, PathBuf) {
    let (home, own) = (dir.join("home"), data.join("slots/one/home"));
    let name = home.join(".tool/sign-in");
    for folder in [name.parent().unwrap(), &own, &dir.join("work")] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let _ = std::fs::remove_file(&name);
    std::os::unix::fs::symlink(target, &name).unwrap();
    let mut shown = Shown::starting_in(&dir.join("work"));
    shown.never(data);
    shown.never(&home);
    shown.put(&own, &home);
    shown.share_in(&home, Path::new(".tool/sign-in"));
    (shown, name)
}

#[test]
fn a_shared_link_shows_nothing_that_is_never_shown_and_an_ordinary_one_still_works() {
    let dir = scratch("linked");
    let home = dir.join("home");
    // The data where it ordinarily is, in the home.
    let data = home.join("share/factory");
    put(&data.join("tls/secret"), "a stand-in for the factory's own");
    put(&home.join("elsewhere/sign-in"), "a stand-in for a sign-in");
    put(&dir.join("outside/sign-in"), "another");
    let walls = stand_in(&dir);

    let mut let_through = Vec::new();
    for target in [&data, &data.join("tls/secret"), &home.join("share"), &home, &dir, Path::new("/")] {
        let (shown, name) = linked(&dir, &data, target);
        match walls.behind(&shown) {
            Ok(args) => {
                let bound = place(&args, &[Path::new("--bind"), target, &name]).is_some();
                let_through.push(format!("{} (bound to be changed: {bound})", target.display()));
            }
            Err(why) => {
                for part in [&name, target] {
                    assert!(why.contains(&format!("`{}`", part.display())), "{why}");
                }
                assert!(why.contains("cannot be shown behind a wall"), "{why}");
            }
        }
    }
    assert!(let_through.is_empty(), "shown through a link: {let_through:#?}");

    // One file of the home, or of anywhere else, is what a sign-in is.
    for target in [&home.join("elsewhere/sign-in"), &dir.join("outside/sign-in")] {
        let (shown, name) = linked(&dir, &data, target);
        let args = walls.behind(&shown).unwrap();
        assert!(place(&args, &[Path::new("--bind"), target, &name]).is_some(), "{args:?}");
    }
    // A home kept inside the data (a factory that is its own test) is
    // nearer than the data is: a sign-in in it is an ordinary one, and
    // what is beside that home is the factory's still.
    let (shown, _) = linked(&dir, &dir, &home.join("elsewhere/sign-in"));
    assert!(walls.behind(&shown).is_ok());
    let (shown, _) = linked(&dir, &dir, &dir.join("outside/sign-in"));
    assert!(walls.behind(&shown).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_entry_only_read_in_a_folder_to_change_is_held_there_with_each_folder_on_the_way_to_it() {
    let dir = scratch("only-read");
    let (home, own, work) = (dir.join("home"), dir.join("slots/one/home"), dir.join("work"));
    let tool = home.join(".tool");
    put(&tool.join("settings"), "its settings");
    put(&tool.join("deep/er/settings"), "more of them");
    for folder in [&own, &work] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let walls = stand_in(&dir);
    let starting = || {
        let mut shown = Shown::starting_in(&work);
        shown.never(&home);
        shown.put(&own, &home);
        shown
    };

    // In a home of its own only the entry is shown, to be read: what else
    // is made in the folder it is in there is that home's.
    let mut shown = starting();
    shown.share_in_to_read(&home, Path::new(".tool/deep/er/settings"));
    shown.share_in_to_read(&home, Path::new(".tool/not-there"));
    let args = walls.behind(&shown).unwrap();
    assert!(told(&args, "--ro-bind", &tool.join("deep/er/settings")).is_some(), "{args:?}");
    assert!(told(&args, "--bind", &tool.join("deep")).is_none(), "{args:?}");
    assert!(!args.iter().any(|word| word.to_string_lossy().contains("not-there")), "{args:?}");

    // Where the folder itself is shown to be changed, each folder on the way
    // is shown over itself, before what is in it, so that none is renamed.
    let mut of_a_home = starting();
    of_a_home.share_in(&home, Path::new(".tool"));
    of_a_home.share_in_to_read(&home, Path::new(".tool/deep/er/settings"));
    let mut added = starting();
    added.share_in_to_read(&home, Path::new(".tool/deep/er/settings"));
    added.share_in_to_read(&home, Path::new(".tool/not-there"));
    added.change(&tool);
    // Also where one of the program's own is shown at that very place, and
    // the folder that was added is over it.
    let mut over = starting();
    over.put_in_place_of(&own.join(".tool"), &tool);
    over.share_in_to_read(&tool, Path::new("deep/er/settings"));
    over.change(&tool);
    for shown in [of_a_home, added, over] {
        let args = walls.behind(&shown).unwrap();
        let at = |how: &str, what: &Path| told(&args, how, what).unwrap_or_else(|| panic!("{args:?}"));
        // What holds is what is bound last at a place.
        let last = place(&args, &[Path::new("--bind"), &tool, &tool]).unwrap_or_else(|| panic!("{args:?}"));
        let own = place(&args, &[Path::new("--bind"), &own.join(".tool"), &tool]);
        assert!(own.is_none_or(|own| own < last), "{args:?}");
        let places = [last, at("--bind", &tool.join("deep")), at("--bind", &tool.join("deep/er"))];
        assert!(
            places.is_sorted() && places[2] < at("--ro-bind", &tool.join("deep/er/settings")),
            "{args:?}"
        );
        assert!(!args.iter().any(|word| word.to_string_lossy().contains("not-there")), "{args:?}");
    }

    // A link there, or on the way there, could be replaced: it is refused.
    std::os::unix::fs::symlink(tool.join("settings"), tool.join("linked")).unwrap();
    std::os::unix::fs::symlink(tool.join("deep"), tool.join("aside")).unwrap();
    for (entry, link) in [("linked", "linked"), ("aside/er/settings", "aside")] {
        let mut shown = starting();
        shown.change(&tool);
        shown.share_in_to_read(&home, &Path::new(".tool").join(entry));
        let why = walls.behind(&shown).unwrap_err();
        assert!(why.contains(&format!("`{}` is a link", tool.join(link).display())), "{why}");
        // In a home of the program's own the same link is followed.
        let mut shown = starting();
        shown.share_in_to_read(&home, &Path::new(".tool").join(entry));
        let args = walls.behind(&shown).unwrap();
        let leads_to = tool.join(entry).canonicalize().unwrap();
        assert!(place(&args, &[Path::new("--ro-bind"), &leads_to, &tool.join(entry)]).is_some(), "{args:?}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_a_program_is_pointed_at_is_its_own_there_and_a_link_in_it_is_followed_as_one_in_the_home_is() {
    let dir = scratch("in-place");
    let home = dir.join("home");
    // The data where it ordinarily is, and each place such a folder may be:
    // in the home, outside it and in the data.
    let data = home.join("share/factory");
    let own = data.join("slots/one/home");
    put(&data.join("tls/secret"), "a stand-in for the factory's own");
    put(&home.join("elsewhere/sign-in"), "a stand-in for a sign-in");
    put(&home.join(".tool/history"), "what the person asked");
    std::fs::create_dir_all(own.join(".tool")).unwrap();
    std::fs::create_dir_all(dir.join("work")).unwrap();
    let walls = stand_in(&dir);
    let starting = || {
        let mut shown = Shown::starting_in(&dir.join("work"));
        shown.never(&data);
        shown.never(&home);
        shown.put(&own, &home);
        shown
    };
    for folder in [home.join(".tool"), dir.join("outside/tool"), data.join("signins/team")] {
        put(&folder.join("settings"), "its settings");
        let name = folder.join("sign-in");
        let shown = |target: &Path| {
            let _ = std::fs::remove_file(&name);
            std::os::unix::fs::symlink(target, &name).unwrap();
            let mut shown = starting();
            shown.put_in_place_of(&own.join(".tool"), &folder);
            shown.share_in(&folder, Path::new("sign-in"));
            shown.share_in_to_read(&folder, Path::new("settings"));
            shown.share_in_to_read(&folder, Path::new("not-there"));
            walls.behind(&shown)
        };
        let target = home.join("elsewhere/sign-in");
        let args = shown(&target).unwrap();
        assert!(place(&args, &[Path::new("--bind"), &own.join(".tool"), &folder]).is_some(), "{args:?}");
        assert!(place(&args, &[Path::new("--bind"), &folder, &folder]).is_none(), "{args:?}");
        assert!(place(&args, &[Path::new("--bind"), &target, &name]).is_some(), "{args:?}");
        assert!(told(&args, "--ro-bind", &folder.join("settings")).is_some(), "{args:?}");
        assert!(!args.iter().any(|word| word.to_string_lossy().contains("not-there")), "{args:?}");
        for target in [&data, &data.join("tls/secret"), &home.join("share"), &home, Path::new("/")] {
            let why = shown(target).expect_err(&target.to_string_lossy());
            for part in [&name, target] {
                assert!(why.contains(&format!("`{}`", part.display())), "{why}");
            }
        }
    }
    // One that is the home, or holds it or the data, is no such folder.
    for folder in [&home, &home.join("share"), &dir] {
        let mut shown = starting();
        shown.put_in_place_of(&own.join(".tool"), folder);
        let why = walls.behind(&shown).unwrap_err();
        assert!(why.contains(&format!("`{}` cannot be shown", folder.display())), "{why}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn what_a_holder_makes_to_lay_a_file_on_is_told_from_what_anybody_else_does() {
    use hosting::opened::{Folder, Is};
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("laid-on");
    let own = dir.join("slots/one/home");
    let file = own.join(".tool/neither");
    put(&file, "");
    let tool = Folder::at(&own.join(".tool")).unwrap();
    let is = |name: &str| tool.is(name.as_ref()).unwrap();
    let of_mode = |mode| std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
    for (mode, left) in [(0o644, false), (0o400, false), (0o555, false), (0o444, true)] {
        of_mode(mode);
        assert_eq!(is("neither") == Is::Left, left, "{mode:o}");
    }
    let link = own.join(".tool/link");
    std::os::unix::fs::symlink(&file, &link).unwrap();
    assert_eq!((is("link"), is("not-there")), (Is::Link, Is::Nothing));
    of_mode(0o644);
    std::fs::write(&file, "something").unwrap();
    of_mode(0o444);
    assert_eq!(is("neither"), Is::Other);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_shared_link_never_shows_the_settings_of_whoever_runs_the_daemon() {
    // Where the settings are is one thing for the whole process, so the
    // test is played by one of its own that is told a folder made here.
    const NAME: &str = "walls::a_shared_link_never_shows_the_settings_of_whoever_runs_the_daemon";
    const PLAYED: &str = "WALLS_PLAYED_IN";
    let Some(dir) = std::env::var_os(PLAYED).map(PathBuf::from) else {
        let dir = scratch("settings");
        let played = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--nocapture"])
            .env(brand::env_var("CONFIG"), dir.join("home/.config/settings"))
            .env(PLAYED, &dir)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&played.stdout);
        assert!(played.status.success() && said.contains("1 passed"), "{said}");
        std::fs::remove_dir_all(dir).unwrap();
        return;
    };
    let settings = dir.join("home/.config/settings");
    put(&settings.join("session"), "a stand-in for a session");
    let walls = stand_in(&dir);
    for target in [&settings, &settings.join("session"), &dir.join("home/.config")] {
        let (shown, _) = linked(&dir, &dir.join("data"), target);
        let why = walls.behind(&shown).unwrap_err();
        assert!(why.contains(&format!("`{}`", target.display())), "{why}");
    }
}

#[test]
fn a_credential_in_a_folder_that_was_added_is_not_shown_unless_it_was_named() {
    let dir = scratch("credentials");
    let toolchain = dir.join("toolchain");
    put(&toolchain.join("bin/tool"), "a tool");
    put(&toolchain.join("credentials.toml"), "a token to publish with");
    put(&toolchain.join("registry/.netrc"), "another");
    put(&toolchain.join("registry/index"), "what was fetched");
    let walls = stand_in(&dir);
    let null = Path::new("/dev/null");
    let hidden =
        |args: &[OsString], file: &Path| place(args, &[Path::new("--ro-bind"), null, file]).is_some();

    let mut shown = Shown::starting_in(&dir);
    shown.read(&toolchain);
    shown.without_credentials(&toolchain);
    let args = walls.behind(&shown).unwrap();
    assert!(hidden(&args, &toolchain.join("credentials.toml")), "{args:?}");
    assert!(hidden(&args, &toolchain.join("registry/.netrc")), "{args:?}");
    assert!(!hidden(&args, &toolchain.join("registry/index")) && !hidden(&args, &toolchain.join("bin/tool")));

    // Named, it is what was meant.
    let mut shown = Shown::starting_in(&dir);
    shown.read(&toolchain);
    shown.read(&toolchain.join("credentials.toml"));
    shown.without_credentials(&toolchain);
    let args = walls.behind(&shown).unwrap();
    assert!(!hidden(&args, &toolchain.join("credentials.toml")), "{args:?}");
    assert!(hidden(&args, &toolchain.join("registry/.netrc")));
}

#[test]
fn the_program_that_is_run_is_shown_wherever_it_is_and_what_a_link_to_it_leads_to() {
    let dir = scratch("program");
    let (bin, real) = (dir.join("bin"), dir.join("installed/tool/1.2/bin/tool.js"));
    put(&real, "#!/bin/sh\necho ran\n");
    put(&dir.join("installed/tool/1.2/lib/part"), "what it is made of");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(&real, bin.join("tool")).unwrap();
    let walls = stand_in(&dir);
    let path = bin.to_str().unwrap();

    // Found along the path: the file the link leads to is shown.
    let mut shown = Shown::starting_in(&dir);
    shown.program("tool", path, &[]);
    let args = walls.behind(&shown).unwrap();
    assert!(told(&args, "--ro-bind", &real).is_some(), "{args:?}");
    assert!(told(&args, "--ro-bind", &dir.join("installed/tool/1.2")).is_none());

    // One that is a file among several says how far its own files go.
    let mut shown = Shown::starting_in(&dir);
    shown.program("tool", path, &["..".to_string()]);
    let args = walls.behind(&shown).unwrap();
    assert!(told(&args, "--ro-bind", &dir.join("installed/tool/1.2")).is_some(), "{args:?}");

    // Never so far as to show a folder that is not shown whole.
    let mut shown = Shown::starting_in(&dir);
    shown.never(&dir.join("installed"));
    shown.program("tool", path, &["../../..".to_string()]);
    let args = walls.behind(&shown).unwrap();
    assert!(told(&args, "--ro-bind", &dir.join("installed")).is_none(), "{args:?}");
    assert!(told(&args, "--ro-bind", &real).is_some());

    // And one named by where it is, is that file.
    let mut shown = Shown::starting_in(&dir);
    shown.program(real.to_str().unwrap(), "", &[]);
    assert!(told(&walls.behind(&shown).unwrap(), "--ro-bind", &real).is_some());
}

#[test]
fn a_file_a_program_is_only_to_read_is_laid_before_the_mark_and_never_where_a_changed_folder_holds_it() {
    let dir = scratch("required");
    let (work, file, at) = (dir.join("work"), dir.join("kept/of/one"), Path::new("/.one"));
    put(&work.join("notes"), "its work");
    put(&file, "what it may do");
    let walls = stand_in(&dir);
    let shows = |more: &dyn Fn(&mut Shown)| {
        let mut shown = Shown::starting_in(&work);
        shown.change(&work);
        shown.read_at(&file, at);
        more(&mut shown);
        let marked = shown.marks(&dir.join("marks")).unwrap();
        (walls.behind(&shown), marked)
    };

    // The mark is the last thing laid: with it there, so was the file.
    let (args, _marked) = shows(&|shown| shown.read(&dir.join("kept")));
    let args = args.unwrap();
    let laid = place(&args, &[Path::new("--ro-bind"), &file, at]).expect("it is shown to be read");
    let mark = place(&args, &[Path::new("--bind"), &dir.join("marks")]).expect("it leaves its mark");
    let after = args[mark..].iter().filter(|word| *word == "--bind" || *word == "--ro-bind").count();
    assert!(laid < mark && after == 1, "{args:?}");

    // Said through a link, it is laid from where it is: what lays it follows none.
    let link = dir.join("link");
    std::os::unix::fs::symlink(dir.join("kept"), &link).unwrap();
    let mut through = Shown::starting_in(&work);
    through.read_at(&link.join("of/one"), at);
    let args = walls.behind(&through).unwrap();
    assert!(place(&args, &[Path::new("--ro-bind"), &file, at]).is_some(), "{args:?}");

    // By a folder it may change it would have a second name there, to write to: the folder it is in, one
    // around that, a link to one, and one shown in another's place.
    for folder in [dir.join("kept/of"), dir.join("kept"), link] {
        let why = shows(&|shown| shown.change(&folder)).0.unwrap_err();
        assert!(
            why.contains("cannot be shown to be changed") && why.contains(file.to_str().unwrap()),
            "{why}"
        );
    }
    let why = shows(&|shown| shown.put(&dir.join("kept"), &dir.join("home"))).0.unwrap_err();
    assert!(
        why.contains(&format!("`{}` cannot be shown to be changed", dir.join("home").display())),
        "{why}"
    );
}

#[test]
fn a_wall_that_cannot_be_held_says_why_and_is_never_the_open_device_instead() {
    let dir = scratch("cannot");
    let shown = Shown::starting_in(&dir);

    let missing = Walls::Held(dir.join("no-such-program"));
    let why = missing.can().unwrap_err();
    assert!(why.contains("bubblewrap") && why.contains("no-such-program"), "{why}");
    assert_eq!(missing.behind(&shown).unwrap_err(), why);

    // One that is there and is refused says what the system said.
    let refused = dir.join("refused");
    program(&refused, "#!/bin/sh\necho 'setting up uid map: Permission denied' >&2\nexit 1\n");
    let why = Walls::Held(refused).can().unwrap_err();
    assert!(why.contains("setting up uid map: Permission denied"), "{why}");
    assert!(why.contains("the system would not let it"), "{why}");

    let open = Walls::Open;
    assert!(open.can().unwrap_err().contains("holding no walls"));
    assert!(open.behind(&shown).is_err());
}

/// Runs `script` behind a real wall showing `shown`, and gives what it printed.
fn behind(walls: &Walls, shown: &Shown, home: &Path, script: &str) -> String {
    let args = walls.held(shown).unwrap();
    let output = std::process::Command::new(&args[0])
        .args(&args[1..])
        .args(["/bin/sh", "-c", script])
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("HOME", home)
        .output()
        .unwrap();
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

#[test]
fn behind_a_wall_a_program_reads_what_it_was_shown_changes_what_it_may_and_finds_nothing_else() {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        // Said, and not counted as held: the tests above hold what is asked
        // of the system wherever they run; this one needs it to answer.
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let dir = scratch("real");
    let (work, home, own) = (dir.join("project/lane"), dir.join("home"), dir.join("slot/home"));
    put(&dir.join("project/README.md"), "the project");
    put(&dir.join("project/.git/config"), "[core]");
    put(&work.join("notes.txt"), "its work");
    put(&dir.join("data/secret"), "the factory's own");
    put(&home.join(".ssh/id_rsa"), "a private key");
    put(&home.join(".toolchain/bin/tool"), "a tool");
    put(&home.join(".toolchain/credentials.toml"), "a token");
    std::fs::create_dir_all(&own).unwrap();

    let mut shown = Shown::starting_in(&work);
    shown.never(&home);
    shown.never(&dir.join("data"));
    shown.put(&own, &home);
    shown.read(&dir.join("project"));
    shown.change(&work);
    shown.read(&home.join(".toolchain"));
    shown.without_credentials(&home.join(".toolchain"));

    let at = |path: &str| dir.join(path).display().to_string();
    let script = format!(
        "pwd
         cat {readme} && echo ' :read'
         cat {tool} && echo ' :read'
         echo more >> notes.txt && echo 'its work :changed'
         echo made > \"$HOME\"/made && echo 'its home :changed'
         cat {secret} 2>/dev/null || echo 'the secret :not there'
         cat {key} 2>/dev/null || echo 'the key :not there'
         test -s {token} || echo 'the token :not shown'
         echo x 2>/dev/null >> {readme} || echo 'the project :not changed'
         echo x 2>/dev/null >> {config} || echo 'the repository :not changed'
         echo x 2>/dev/null > {planted} || echo 'the toolchain :not changed'
         ls /proc | grep -c '^[0-9]'",
        readme = at("project/README.md"),
        tool = at("home/.toolchain/bin/tool"),
        secret = at("data/secret"),
        key = at("home/.ssh/id_rsa"),
        token = at("home/.toolchain/credentials.toml"),
        config = at("project/.git/config"),
        planted = at("home/.toolchain/planted"),
    );
    let said = behind(&walls, &shown, &home, &script);
    let lines: Vec<&str> = said.lines().map(str::trim).collect();
    assert_eq!(lines[0], work.display().to_string(), "{said}");
    for expected in [
        "the project :read",
        "a tool :read",
        "its work :changed",
        "its home :changed",
        "the secret :not there",
        "the key :not there",
        "the token :not shown",
        "the project :not changed",
        "the repository :not changed",
        "the toolchain :not changed",
    ] {
        assert!(lines.contains(&expected), "expected `{expected}` in:\n{said}");
    }
    // It sees the processes it started and no others.
    let processes: usize = lines.last().unwrap().parse().unwrap_or(usize::MAX);
    assert!(processes < 10, "{said}");
    // What it changed is changed for real, and its home is its own folder.
    assert_eq!(std::fs::read_to_string(work.join("notes.txt")).unwrap(), "its workmore\n");
    assert_eq!(std::fs::read_to_string(own.join("made")).unwrap(), "made\n");
    assert!(!home.join("made").exists() && !home.join(".toolchain/planted").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_walled_build_starts_while_another_environment_is_checked_out_again() {
    use hosting::repository::{self, Git};

    let project = scratch("builds");
    let git = |args: &[&str]| {
        let ran = kernel::git::git(&project).args(args).output().unwrap();
        assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
    };
    git(&["init", "--quiet"]);
    git(&[
        "-c",
        "user.name=Ada",
        "-c",
        "user.email=ada@example.invalid",
        "commit",
        "--allow-empty",
        "-m",
        "first",
    ]);
    let add = |at: &str| git(&["worktree", "add", "--detach", at, "HEAD"]);
    add(".builds/dev");
    add(".builds/review");
    let build = |name: &str| {
        let mut shown = Shown::starting_in(&project.join(".builds").join(name));
        shown.change(&project);
        repository::show(&mut shown, Git::Write, &project, None);
        shown
    };
    let dev = build("dev");
    let args = stand_in(&project).behind(&dev).unwrap();
    let parts = project.join(".git/worktrees");
    assert!(told(&args, "--ro-bind", &parts.join("dev/commondir")).is_some());
    assert!(!args.iter().any(|word| Path::new(word).starts_with(parts.join("review"))));

    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped real wall: {why}");
        std::fs::remove_dir_all(project).unwrap();
        return;
    }
    let start = |shown: &Shown| {
        let said = behind(
            &walls,
            shown,
            &project,
            "test \"$(ls ../../.git/worktrees)\" = \"$(basename \"$PWD\")\" &&
             git rev-parse --verify HEAD >/dev/null && git rev-parse --is-inside-work-tree",
        );
        assert_eq!(said.trim(), "true");
    };
    // Hold the first wall's plan across removal, then race its start
    // against git putting the second worktree back.
    for _ in 0..16 {
        let dev = build("dev");
        git(&["worktree", "remove", "--force", ".builds/review"]);
        std::thread::scope(|scope| {
            scope.spawn(|| add(".builds/review"));
            start(&dev);
        });
        std::thread::scope(|scope| {
            scope.spawn(|| start(&build("review")));
            start(&build("dev"));
        });
    }
    std::fs::remove_dir_all(project).unwrap();
}
