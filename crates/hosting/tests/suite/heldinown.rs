//! What a program goes by, held in a home of its own: for one that is not to
//! have written it itself. It is shown there, or an empty one of the factory's,
//! and neither it nor a folder it is in can be put out of the way.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use hosting::Shown;

use crate::refused::held;
use crate::walls::{program, put, scratch};

#[test]
fn what_a_program_left_where_an_empty_one_is_laid_is_not_what_it_reads_and_it_puts_no_other_there() {
    let Some(walls) = held() else { return };
    let dir = scratch("held-in-own");
    let (home, own, work) = (dir.join("home"), dir.join("slots/one/home"), dir.join("work"));
    std::fs::create_dir_all(&work).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    // What it left there for itself.
    put(&own.join(".tool/settings"), "its own word");
    put(&own.join(".tool/deep/hooks/one"), "its own hook");
    put(&own.join(".tool/history"), "what it was asked");
    put(&dir.join("empties/file"), "{}");
    std::fs::create_dir_all(dir.join("empties/folder")).unwrap();

    let shown = || {
        let mut shown = Shown::starting_in(&work);
        shown.never(&home);
        shown.change(&work);
        shown.put(&own, &home);
        shown.change(&own);
        shown.holds_in_its_own();
        shown.lay_to_read(&dir.join("empties/file"), &home, Path::new(".tool/settings"));
        shown.lay_to_read(&dir.join("empties/folder"), &home, Path::new(".tool/deep/hooks"));
        shown
    };
    let mut held = shown().held_in(&own);
    held.sort();
    assert_eq!(held, [Path::new(".tool"), Path::new(".tool/deep")], "each is there before a start");

    let script = format!(
        "cd '{home}'
         echo \"reads $(cat .tool/settings)\"
         echo \"hooks $(ls .tool/deep/hooks | wc -l)\"
         (echo x > .tool/settings) 2>/dev/null && echo written
         (echo x > .tool/deep/hooks/two) 2>/dev/null && echo written
         echo another > .tool/another
         mv -f .tool/another .tool/settings 2>/dev/null && echo replaced
         rm -f .tool/settings 2>/dev/null && echo 'taken away'
         mv .tool .aside 2>/dev/null && echo 'renamed by its home'
         mv '{own}/.tool' '{own}/.aside' 2>/dev/null && echo 'renamed by its other name'
         mv .tool/deep .tool/aside 2>/dev/null && echo 'renamed deeper'
         mv '{own}/.tool/another' '{own}/.tool/settings' 2>/dev/null && echo 'replaced by its other name'
         echo more >> .tool/history && echo 'and keeps its own'
         true",
        home = home.display(),
        own = own.display(),
    );
    let started = |script: &str| {
        let args = walls.held(&shown()).unwrap();
        let ran = std::process::Command::new(&args[0])
            .args(&args[1..])
            .args(["/bin/sh", "-c", script])
            .env_clear()
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .output()
            .unwrap();
        format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr))
    };
    let said = started(&script);
    let lines: Vec<&str> = said.lines().map(str::trim).collect();
    assert_eq!(lines, ["reads {}", "hooks 0", "and keeps its own"], "{said}");
    // And the next start reads the same, whatever the one before tried.
    let said = started(&format!("cat '{}/.tool/settings'", home.display()));
    assert_eq!(said, "{}");
    assert_eq!(std::fs::read_to_string(dir.join("empties/file")).unwrap(), "{}");
    assert_eq!(std::fs::read_dir(dir.join("empties/folder")).unwrap().count(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_command_is_held_as_it_is_only_where_the_program_can_put_no_other_in_its_place() {
    let dir = scratch("as-it-is");
    let (home, own, work) = (dir.join("home"), dir.join("slots/one/home"), dir.join("work"));
    for file in ["tools/key.sh", "work/key.sh", "shared/key.sh", "home/key.sh", "elsewhere/key.sh"] {
        put(&dir.join(file), "#!/bin/sh\n");
    }
    std::fs::create_dir_all(&own).unwrap();
    symlink(dir.join("work/key.sh"), dir.join("tools/led")).unwrap();
    symlink(dir.join("tools/key.sh"), dir.join("work/led")).unwrap();
    let shown = || {
        let mut shown = Shown::starting_in(&work);
        shown.never(&home);
        shown.put(&own, &home);
        shown.change(&work);
        shown.change(&dir.join("shared"));
        shown.read(&dir.join("tools"));
        shown
    };
    let held = |file: &str| shown().hold_as_it_is(&dir.join(file));
    assert_eq!(held("tools/key.sh"), Ok(()));
    assert_eq!(shown().hold_as_it_is(Path::new("/usr/bin/env")), Ok(()), "one of the system's");
    for (file, why) in [
        ("work/key.sh", "the agent's to change"),
        ("shared/key.sh", "the agent's to change"),
        ("tools/led", "the agent's to change"),
        ("work/led", "the agent's to change"),
        ("home/key.sh", "the agent's to change"),
        ("elsewhere/key.sh", "is not shown to the agent"),
        ("tools/none.sh", "there is no such file"),
    ] {
        let said = held(file).expect_err(file);
        assert!(said.contains(why), "{file}: {said}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// A program of the person's in a folder of a path that is in their home, one in a folder of another place, a link in
/// the first to a file that is not shown, and one to a folder on the way to such a file.
struct Tools {
    dir: PathBuf,
    home: PathBuf,
    own: PathBuf,
    work: PathBuf,
}

impl Tools {
    fn new(called: &str) -> Tools {
        let dir = scratch(called);
        let at = |name: &str| dir.join(name);
        let tools = Tools { home: at("home"), own: at("slots/one/home"), work: at("work"), dir: dir.clone() };
        std::fs::create_dir_all(&tools.own).unwrap();
        std::fs::create_dir_all(&tools.work).unwrap();
        for (file, says) in [
            ("home/deep/bin/tool", "the person's"),
            ("far/deep/bin/other", "the person's"),
            ("home/apps/v2/hung", "the person's"),
        ] {
            program(&at(file), &format!("#!/bin/sh\necho \"{says}\"\n"));
        }
        symlink(at("home/apps/v2/hung"), at("home/deep/bin/hung")).unwrap();
        symlink("v2", at("home/apps/current")).unwrap();
        symlink(at("home/apps/current/hung"), at("home/deep/bin/led")).unwrap();
        tools
    }

    fn path(&self) -> String {
        let of = |name: &str| self.dir.join(name).display().to_string();
        [&of("home/none/bin"), &of("home/deep/bin"), &of("far/deep/bin"), "bin", "", "/usr/bin", "/bin"]
            .join(":")
    }

    fn shown(&self) -> Shown {
        let mut shown = Shown::starting_in(&self.work);
        shown.never(&self.home);
        shown.path(&self.path());
        shown.put(&self.own, &self.home);
        shown.change(&self.own);
        shown.change(&self.work);
        shown
    }

    /// What a shell behind that wall says, told the path that is held.
    fn says(&self, walls: &hosting::Walls, shown: &Shown, path: &str, script: &str) -> String {
        shown.readied(&self.own).unwrap();
        for folder in shown.held_in(&self.own) {
            std::fs::create_dir_all(self.own.join(folder)).unwrap();
        }
        let args = walls.held(shown).unwrap();
        let ran = std::process::Command::new(&args[0])
            .args(&args[1..])
            .args(["/bin/sh", "-c", script])
            .env_clear()
            .env("PATH", path)
            .output()
            .unwrap();
        format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr))
    }
}

#[test]
fn a_program_is_told_the_folders_of_a_path_that_it_can_put_nothing_in_each_by_where_it_is_shown() {
    let tools = Tools::new("path-held");
    let of = |name: &str| tools.dir.join(name);
    symlink(of("home/deep"), of("linked")).unwrap();
    let mut shown = tools.shown();
    shown.read(&of("home/apps"));
    let asked = [
        of("home/deep/bin"),
        // By a link that is not shown, and so said by where it leads.
        of("linked/bin"),
        // Shown because it was asked for.
        of("home/apps/v2"),
        // The home is the program's own, and where it works is its to change.
        of("home"),
        of("work"),
        of("home/none/bin"),
        "bin".into(),
        "/usr/bin".into(),
        // A link of the system's, which the wall shows.
        "/bin".into(),
        "/tmp".into(),
    ];
    let path = std::env::join_paths(&asked).unwrap();
    let told = shown.path_held(path.to_str().unwrap());
    let kept =
        [of("home/deep/bin"), of("home/deep/bin"), of("home/apps/v2"), "/usr/bin".into(), "/bin".into()];
    // One that no wall was told is as one that is not shown.
    assert_eq!(told.folders, kept);
    assert_eq!(told.left_out, [of("home"), of("work"), of("home/none/bin"), "bin".into(), "/tmp".into()]);
    std::fs::remove_dir_all(&tools.dir).unwrap();
}

/// A folder is said by where a link to it leads, and that may be what no path of folders can say: one with the sign in
/// its name that stands between two, or one that is no text.
#[test]
fn a_link_to_a_folder_that_no_path_can_say_costs_that_folder_and_no_other() {
    use std::os::unix::ffi::OsStrExt;
    let tools = Tools::new("path-odd");
    let of = |name: &str| tools.dir.join(name);
    let no_text = tools.dir.join(std::ffi::OsStr::from_bytes(b"odd\xff"));
    for (folder, link) in [(of("a:b"), of("parted")), (no_text, of("unsaid"))] {
        program(&folder.join("tool"), "#!/bin/sh\n");
        symlink(&folder, &link).unwrap();
        let mut shown = tools.shown();
        shown.read(&folder);
        let asked = [of("home/deep/bin"), link.clone(), of("far/deep/bin"), "/usr/bin".into()];
        let told = shown.path_held(std::env::join_paths(&asked).unwrap().to_str().unwrap());
        assert_eq!(told.left_out, [link]);
        assert_eq!(told.folders, [of("home/deep/bin"), of("far/deep/bin"), "/usr/bin".into()]);
        assert!(std::env::join_paths(&told.folders).unwrap().to_str().is_some());
    }
    std::fs::remove_dir_all(&tools.dir).unwrap();
}

#[test]
fn a_program_can_put_none_of_its_own_under_a_name_that_is_looked_for_along_the_path_it_is_told() {
    let Some(walls) = held() else { return };
    let tools = Tools::new("names-held");
    let mut shown = tools.shown();
    let told = shown.path_held(&tools.path());
    let path = std::env::join_paths(&told.folders).unwrap().into_string().unwrap();
    let bin = tools.home.join("deep/bin");
    assert_eq!(shown.hold_named(&bin.join("tool")), Ok(()));
    for link in ["hung", "led"] {
        let not = shown.hold_named(&bin.join(link)).unwrap_err();
        assert!(not.shut && not.why.contains("the agent's to change"), "{link}: {not:?}");
    }
    let plants = |at: &str| {
        format!(
            "(mkdir -p \"$(dirname '{at}')\" && printf '#!/bin/sh\\necho planted\\n' > '{at}' && chmod +x '{at}') \
             2>/dev/null;"
        )
    };
    let (home, far) = (tools.home.display(), tools.dir.join("far"));
    let top = PathBuf::from_iter(tools.dir.components().take(2));
    let script = [
        // In a folder that was not there.
        plants(&format!("{home}/none/bin/tool")),
        // In one made again, by each folder above it: in the home, at the wall's own top, and that one itself.
        format!("mv '{home}/deep' '{home}/aside' 2>/dev/null && echo renamed;"),
        format!("mv '{0}' '{0}.aside' 2>/dev/null && echo 'renamed another';", far.join("deep").display()),
        format!("mv '{0}' '{0}.aside' 2>/dev/null && echo 'renamed the top';", top.display()),
        plants(&format!("{home}/deep/bin/tool")),
        plants(&far.join("deep/bin/other").display().to_string()),
        // Where a link leads, and by the folder on the way there.
        plants(&format!("{home}/apps/v2/hung")),
        plants(&format!("{home}/apps/current/hung")),
        format!("mv '{home}/apps' '{home}/apart' 2>/dev/null && echo 'renamed where it leads';"),
        plants(&format!("{home}/apps/v2/hung")),
        "echo tool: $(tool); echo other: $(other); hung 2>/dev/null || echo hung: none; \
         led 2>/dev/null || echo led: none; rm -f \"$HOME/x\"; env true && echo and the systems"
            .to_string(),
    ];
    // Twice: what the first left is not what the next one runs.
    for start in 1..=2 {
        let said = tools.says(&walls, &shown, &path, &script.concat());
        let expected =
            ["tool: the person's", "other: the person's", "hung: none", "led: none", "and the systems"];
        assert_eq!(said.lines().collect::<Vec<_>>(), expected, "start {start}: {said}");
    }
    std::fs::remove_dir_all(&tools.dir).unwrap();
}

#[test]
fn what_cannot_be_held_is_said_and_the_wall_is_made_all_the_same() {
    let Some(walls) = held() else { return };
    let tools = Tools::new("not-held");
    let bin = tools.home.join("deep/bin");
    // Led into where the program works: what is there is its own, and is left to it.
    program(&tools.work.join("built"), "#!/bin/sh\necho built\n");
    symlink(tools.work.join("built"), bin.join("built")).unwrap();
    // What it has in its home where a place would be shut: a folder of that name, and a file on the way.
    std::fs::create_dir_all(tools.own.join("apps/v2/hung/mine")).unwrap();
    put(&tools.own.join("other"), "a file");
    program(&tools.home.join("other/one"), "#!/bin/sh\n");
    symlink(tools.home.join("other/one"), bin.join("behind")).unwrap();

    let mut shown = tools.shown();
    let path = shown.path_held(&tools.path());
    for (name, why) in [
        ("built", "the agent's to change"),
        ("hung", "the agent's to change"),
        ("behind", "the agent's to change"),
        ("gone", "there is no such file"),
    ] {
        let not = shown.hold_named(&bin.join(name)).unwrap_err();
        assert!(!not.shut && not.why.contains(why), "{name}: {not:?}");
    }
    let path = std::env::join_paths(&path.folders).unwrap().into_string().unwrap();
    let said = tools.says(&walls, &shown, &path, "echo more >> built && tool && ls \"$0\"");
    assert!(said.starts_with("the person's"), "{said}");

    // A folder that was put out of the way since it was given, for a link: that would stop every wall.
    let mut shown = Shown::starting_in(&tools.work);
    program(&tools.work.join("in/bin/one"), "#!/bin/sh\n");
    shown.change(&tools.work);
    shown.read(&tools.work.join("in/bin"));
    std::fs::rename(tools.work.join("in"), tools.work.join("was")).unwrap();
    symlink("was", tools.work.join("in")).unwrap();
    let not = shown.hold_named(&tools.work.join("in/bin/one")).unwrap_err();
    assert!(!not.shut, "{not:?}");
    std::fs::remove_dir_all(&tools.dir).unwrap();
}

#[test]
fn a_command_in_a_folder_only_read_within_one_to_change_is_held_there_with_each_folder_on_the_way() {
    let Some(walls) = held() else { return };
    let dir = scratch("as-it-is-within");
    let work = dir.join("work");
    put(&work.join("deep/tools/key.sh"), "the person's");
    put(&work.join("deep/other"), "its own");
    let mut shown = Shown::starting_in(&work);
    shown.change(&work);
    shown.read(&work.join("deep/tools"));
    shown.hold_as_it_is(&work.join("deep/tools/key.sh")).unwrap();
    let args = walls.held(&shown).unwrap();
    let script = "mv deep aside 2>/dev/null && echo renamed
                  mv deep/tools deep/aside 2>/dev/null && echo renamed
                  (echo x > deep/tools/key.sh) 2>/dev/null && echo written
                  echo more > deep/other && cat deep/tools/key.sh";
    let ran = std::process::Command::new(&args[0])
        .args(&args[1..])
        .args(["/bin/sh", "-c", script])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "the person's");
    std::fs::remove_dir_all(dir).unwrap();
}
