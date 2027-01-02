//! Which program a bare name of a slot's commands is for one turn
//! (`agents::bare`): looked for once, and started only while it is that file.
//!
//! What a wall holds of it is the hosting suite's (`heldinown.rs`), and all of it
//! together, with an agent that tries, the command line's (`allowedrun.rs`).
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use agents::bare::{Bare, Refused};
use hosting::wall::asitis::NotHeld;

/// A folder of a test's own with these programs in it.
fn programs(files: &[&str]) -> PathBuf {
    let top =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("bare-{}", &kernel::id::secret()[..12]));
    for file in files {
        let file = top.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    top
}

fn said(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn a_name_is_started_only_while_the_file_at_its_path_is_the_one_that_was_there_as_the_turn_began() {
    // As a turn's origin keeps it: `tool` was found, `hung` could not be held, and `none` was nowhere.
    let bare: Bare = serde_json::from_value(serde_json::json!({
        "path": "/a:/b",
        "left_out": ["/home/you/.local/bin", "bin"],
        "names": {
            "tool": { "at": { "at": "/a/tool", "file": [1, 7] } },
            "hung": { "not_held": { "why": "it leads elsewhere" } },
            "none": "nowhere",
        },
    }))
    .unwrap();
    let at = |path: &str| Some(PathBuf::from(path));
    let another = || Err(Refused::Another("/a/tool".into()));
    let in_its_own = |path: &str| Err(Refused::InItsOwn(path.into()));
    // What is at `/a/tool` now, and the programs that are where nothing is looked for.
    for (what, command, file, runs, wanted) in [
        ("the same file", "tool", Some((1, 7)), &[][..], Ok(at("/a/tool"))),
        ("another file", "tool", Some((1, 8)), &[], another()),
        ("the same number on another device", "tool", Some((2, 7)), &[], another()),
        ("none any more", "tool", None, &[], another()),
        ("whatever the agent has of its name", "tool", Some((1, 7)), &["bin/tool"], Ok(at("/a/tool"))),
        ("nor in its place", "tool", None, &["bin/tool"], another()),
        (
            "one that is not held",
            "hung",
            None,
            &["bin/hung"],
            Err(Refused::NotHeld("it leads elsewhere".into())),
        ),
        ("one that was nowhere", "none", None, &[], Err(Refused::Nowhere)),
        (
            "one it has in its own home",
            "none",
            None,
            &["/home/you/.local/bin/none", "bin/none"],
            in_its_own("/home/you/.local/bin/none"),
        ),
        ("one where it works", "none", None, &["bin/none"], in_its_own("bin/none")),
        ("one that is not known", "other", None, &[], Err(Refused::Nowhere)),
        ("a path from the top", "/a/tool", None, &[], Ok(None)),
        ("a path from where it works", ".venv/bin/tool", None, &[], Ok(None)),
    ] {
        let runs = |place: &Path| runs.contains(&place.to_str().unwrap());
        assert_eq!(bare.starts(command, &|_| file, &runs), wanted, "{what}");
    }
}

/// With an empty `PATH` a shell looks where it is run, which is where the agent works.
#[tokio::test]
async fn a_link_on_the_path_to_a_folder_that_no_path_can_say_leaves_a_held_turn_the_rest_of_it() {
    let Some(walled) = crate::ceiling::held().await else { return };
    // The factory's own folder is the first on every turn's.
    let bin = walled.rig.dir.join("bin");
    let odd = walled.rig.dir.join("a:b");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::rename(&bin, &odd).unwrap();
    std::os::unix::fs::symlink(&odd, &bin).unwrap();
    let turn = walled.does("builder", "echo \"on $PATH\"", None).await;
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let path = turn.reply.lines().find_map(|line| line.trim().strip_prefix("on ")).unwrap_or_default();
    let folders: Vec<&str> = path.split(':').collect();
    assert!(folders.contains(&"/usr/bin") && folders.iter().all(|one| one.starts_with('/')), "{turn:?}");
}

#[test]
fn each_name_is_the_first_program_along_the_path_that_is_held_and_no_turn_is_stopped_by_one() {
    let top = programs(&["one/tool", "two/tool", "two/hung", "one/hung", "one/led", "two/led", "one/mine"]);
    std::fs::write(top.join("one/plain"), "not a program").unwrap();
    let path = std::env::join_paths(["one", "none", "two"].map(|folder| top.join(folder))).unwrap();
    let mut asked = Vec::new();
    let mut holds = |file: &Path| {
        asked.push(file.strip_prefix(&top).unwrap().to_str().unwrap().to_string());
        // The first `hung` is shut, so that nothing runs by it; `led` is another's to change.
        match file.strip_prefix(&top).unwrap().to_str().unwrap() {
            "one/hung" => Err(NotHeld { why: "nothing is there".into(), shut: true }),
            "one/led" => Err(NotHeld { why: "it may be changed".into(), shut: false }),
            "one/mine" => Err(NotHeld { why: "only shut".into(), shut: true }),
            _ => Ok(()),
        }
    };
    let commands = said(&[
        "tool one",
        "tool two",
        "hung",
        "led x",
        "mine",
        "plain",
        "missing --all",
        "/one/tool x",
        "in/tool",
    ]);
    let bare = Bare::found(&commands, path.into_string().unwrap(), Vec::new(), &mut holds);
    assert_eq!(asked, ["one/tool", "one/hung", "two/hung", "one/led", "one/mine"], "each name once");

    assert_eq!(bare.starts_now("tool"), Ok(Some(top.join("one/tool"))));
    assert_eq!(bare.starts_now("hung"), Ok(Some(top.join("two/hung"))), "as a shell goes on to the next");
    assert_eq!(bare.starts_now("led"), Err(Refused::NotHeld("it may be changed".into())));
    assert_eq!(bare.starts_now("mine"), Err(Refused::NotHeld("only shut".into())));
    for nowhere in ["plain", "missing"] {
        assert_eq!(bare.starts_now(nowhere), Err(Refused::Nowhere), "{nowhere}");
    }
    // Its program is let run no name by itself that another could stand for.
    let can: Vec<&String> = commands.iter().filter(|command| bare.can_run(command)).collect();
    assert_eq!(can, ["tool one", "tool two", "hung", "plain", "missing --all", "/one/tool x", "in/tool"]);

    // Installed again, it is another; and what is written down is read back the same.
    let kept: Bare = serde_json::from_str(&serde_json::to_string(&bare).unwrap()).unwrap();
    std::fs::rename(top.join("two/tool"), top.join("one/tool")).unwrap();
    assert_eq!(kept.starts_now("tool"), Err(Refused::Another(top.join("one/tool"))));
    std::fs::remove_dir_all(top).unwrap();
}
