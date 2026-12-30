//! What a program goes by, held in a home of its own: for one that is not to
//! have written it itself. It is shown there, or an empty one of the factory's,
//! and neither it nor a folder it is in can be put out of the way.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::Path;

use hosting::Shown;

use crate::refused::held;
use crate::walls::{put, scratch};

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
