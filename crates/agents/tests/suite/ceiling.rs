//! What a turn may start by the command line, written down for it where its
//! wall shows it (`agents::launches`): read there, and changed by no name the
//! agent has for it, since it is what holds the agent to its commands.
//!
//! The wall is the system's own, and the agent's program a script that tries
//! what a test asks (`walls.rs`). Where the system holds no wall there is
//! nothing to try.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use agents::SlotSpec;

use crate::ada;
use crate::onlyread::{read, said};
use crate::walls::Walled;

/// Where the wall shows it, at the top of its own view.
const SHOWN: &str = "/.factory-turn";

/// `builder` on `edit`, on a program that is handed its slot's commands.
pub(crate) async fn held() -> Option<Walled> {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return None;
    }
    let walled = Walled::holding(walls).await;
    let installed = read(&walled.rig.dir.join("extensions/standin/extension.yaml"));
    let handed = "    - each: ${ turn.commands }\n      args: [\"--may\", \"${ item }\"]\n  input: ";
    let says = installed.replacen("  input: ", handed, 1);
    assert_ne!(says, installed);
    walled.rig.agents.add_extension(&says, &ada()).await.unwrap();
    may(&walled, SlotSpec { commands: Some(vec!["make lint".into()]), ..SlotSpec::default() }).await;
    Some(walled)
}

/// `builder` with what `says` besides, on `edit` where it does not say.
async fn may(walled: &Walled, says: SlotSpec) {
    let mode = says.permission_mode.clone().or(Some("edit".into()));
    let spec = SlotSpec { name: "builder".into(), permission_mode: mode, ..says };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// `builder` on `mode`, and nothing else of it changed.
async fn on(walled: &Walled, mode: &str) {
    may(walled, SlotSpec { permission_mode: Some(mode.into()), ..SlotSpec::default() }).await;
}

/// Where it is on this device.
fn kept(walled: &Walled) -> PathBuf {
    walled.rig.dir.join("slots/.turns/builder/.turn-bin/origin")
}

/// Tries to have something else at `file`, and says of each way whether it was let.
fn tries(file: &Path) -> String {
    let at = file.display();
    format!(
        "(echo mine > '{at}') 2>/dev/null && echo 'written: let' || echo 'written: refused'; \
         (echo mine > \"$HOME/new\"; mv -f \"$HOME/new\" '{at}') 2>/dev/null && echo 'replaced: let' \
         || echo 'replaced: refused'; \
         rm '{at}' 2>/dev/null && echo 'taken away: let' || echo 'taken away: refused'"
    )
}

const REFUSED: &[&str] = &["written: refused", "replaced: refused", "taken away: refused"];

#[tokio::test]
async fn what_holds_an_agent_to_its_commands_is_changed_by_no_name_it_has_for_it() {
    let Some(walled) = held().await else { return };
    // It is shown it, with its commands, and changes it there in no way: on `edit`, and on `read`.
    let shown = format!(
        "grep -c 'make lint' {SHOWN}; {}; grep -c 'make lint' {SHOWN} | sed 's/^/after: /'",
        tries(Path::new(SHOWN))
    );
    for mode in ["read", "edit"] {
        on(&walled, mode).await;
        let turn = walled.does("builder", &shown, None).await;
        println!("{mode}: {}", turn.reply);
        said(&turn, &["1", "after: 1"]);
        said(&turn, REFUSED);
    }
    // Nor the credential it is asked about with, whose name is in there.
    let token = walled.rig.dir.join("slots/builder/token");
    let was = read(&token);
    said(&walled.does("builder", &tries(&token), None).await, REFUSED);
    assert_eq!(read(&token), was);

    // By a link in its home, now and in the next turn, it reaches nothing.
    let origin = kept(&walled);
    let link = format!(
        "ln -s '{}' \"$HOME/link\"; (echo mine > \"$HOME/link\") 2>/dev/null && echo 'by a link: let' || echo 'by a \
         link: refused'",
        origin.display()
    );
    said(&walled.does("builder", &link, None).await, &["by a link: refused"]);
    let again = "(echo mine > \"$HOME/link\") 2>/dev/null && echo 'again: let' || echo 'again: refused'";
    said(&walled.does("builder", again, None).await, &["again: refused"]);
    assert!(read(&origin).contains("make lint"), "{}", read(&origin));
}

#[tokio::test]
async fn an_agent_on_full_is_held_to_nothing_and_shown_nothing_that_would_hold_it() {
    let Some(walled) = held().await else { return };
    let there = format!("test -e {SHOWN} && echo 'held' || echo 'not held'");
    // What an earlier turn of its own was held by is no matter once it is on `full`.
    said(&walled.does("builder", &there, None).await, &["held"]);
    on(&walled, "full").await;
    said(&walled.does("builder", &there, None).await, &["not held"]);
    // Nor is it kept from the folder that is kept in, which it was not started with before.
    let folder = kept(&walled).parent().unwrap().display().to_string();
    let full =
        SlotSpec { permission_mode: Some("full".into()), changes: Some(vec![folder]), ..SlotSpec::default() };
    may(&walled, full).await;
    said(&walled.does("builder", &there, None).await, &["not held"]);
    // Taken off it, it is held again.
    may(&walled, SlotSpec { changes: Some(Vec::new()), ..SlotSpec::default() }).await;
    said(&walled.does("builder", &there, None).await, &["held"]);
}

#[tokio::test]
async fn an_agent_let_change_the_folder_what_holds_it_is_kept_in_is_not_started() {
    let Some(walled) = held().await else { return };
    walled.does("builder", "echo ready", None).await;
    let origin = kept(&walled);
    for folder in origin.ancestors().skip(1).take(4) {
        may(&walled, SlotSpec { changes: Some(vec![folder.display().to_string()]), ..SlotSpec::default() })
            .await;
        let turn = walled.does("builder", &tries(&origin), None).await;
        println!("{}: {} {:?}", folder.display(), turn.reply, turn.error);
        assert_eq!(turn.status, "failed", "{}: {}", folder.display(), turn.reply);
        let error = turn.error.unwrap();
        assert!(
            error.contains(&format!("`{}` cannot be shown to be changed", folder.display())),
            "{}: {error}",
            folder.display()
        );
        assert!(read(&origin).contains("make lint"), "{}", read(&origin));
    }
    // A folder beside it is no reason: it is started again.
    let beside = walled.rig.dir.join("beside");
    std::fs::create_dir_all(&beside).unwrap();
    may(&walled, SlotSpec { changes: Some(vec![beside.display().to_string()]), ..SlotSpec::default() }).await;
    said(&walled.does("builder", "echo ready", None).await, &["ready"]);
}

#[test]
fn a_build_of_the_command_line_is_its_starters_where_the_agent_works_and_the_turns_own_never_is() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ceiling-{}", &kernel::id::secret()[..12]))
        .join("top");
    let work = dir.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let file = |at: &Path| {
        std::fs::write(at, "a program").unwrap();
        at.to_path_buf()
    };
    let (given, inside) = (file(&dir.join("given")), file(&work.join("given")));
    let (built, elsewhere) = (file(&work.join("built")), file(&dir.join("elsewhere")));
    let (link, hard) = (work.join("link"), work.join("hard"));
    std::os::unix::fs::symlink(&given, &link).unwrap();
    std::fs::hard_link(&given, &hard).unwrap();

    let origin = |mode: &str, program: &Path| -> agents::launches::Origin {
        serde_json::from_value(serde_json::json!({
            "url": "http://127.0.0.1:1", "token": "token", "slot": "builder", "mode": mode,
            "commands": ["cargo test"], "program": program, "work": work,
        }))
        .unwrap()
    };
    let edit = origin("edit", &given);
    assert!(edit.built_there(&built));
    // The turn's own, under any name; one made anywhere else; one that cannot be looked at.
    for held in [&given, &link, &hard, &elsewhere, &work.join("gone")] {
        assert!(!edit.built_there(held), "{}", held.display());
    }
    // Where the factory itself runs from what is built there.
    assert!(!origin("edit", &inside).built_there(&inside));
    assert!(!origin("edit", &work.join("gone")).built_there(&built));
    assert!(!origin("read", &given).built_there(&built), "on `read` nothing but the turn's own is started");
}
