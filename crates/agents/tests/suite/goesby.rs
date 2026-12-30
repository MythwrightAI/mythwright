//! What the program of an agent held to `read` or `edit` goes by
//! (`agents::goesby`): it is started to read no settings, its own home's or
//! its project's, and is handed what its package lists of the settings of
//! whoever runs the daemon and no more.
//!
//! The agent's program, its package and everything of the person's are
//! stand-ins. What it is started with is asked with a stand-in for the wall
//! too, and what it is handed, and cannot change, behind the system's own.
//! What stands at the names in its homes is `heldhome.rs`'s, and what its
//! project says to it `guided.rs`'s.
#![cfg(unix)]

use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use agents::{SlotSpec, TurnRequest};
use hosting::Walls;
use serde_json::{Value, json};

use crate::cleared::tries;
use crate::homes::{does, kept};
use crate::laid::{AtWork, inside};
use crate::onlyread::{REFUSED, handed as handed_a_folder, read, said, tries_to_change};
use crate::walls::{Walled, stand_in};
use crate::{ada, soon};

/// A program that keeps each conversation in its home, fails where it is to go
/// on with one that is not there, writes down what it was started with, and
/// does what the last line it was asked says, those arguments its own.
const PROGRAM: &str = r#"#!/bin/sh
{ printf '%s\n' "$@" > "HERE/args"; } 2>/dev/null
if [ "$1" != --about ]; then
    printf '{"models":[{"key":"quick"}]}\n'
    exit 0
fi
{ printf '%s' "$2" > "HERE/system"; } 2>/dev/null
line=$(tail -n 1)
said=$(sh -c "$line" standin "$@" 2>&1 | sed 's/\\/\\\\/g; s/"/\\"/g' | awk 'NR>1{printf "\\n"} {printf "%s", $0}')
resumed=
while [ $# -gt 0 ]; do
    if [ "$1" = --resume ]; then resumed=$2; fi
    shift
done
kept=${STANDIN_FOLDER:-$HOME/.standin}/held
if [ -n "$resumed" ] && [ ! -f "$kept/$resumed" ]; then
    echo "No conversation found: $resumed" >&2
    exit 1
fi
id=${resumed:-new-$$}
mkdir -p "$kept" && echo said >> "$kept/$id"
printf '{"session":"%s","text":"%s"}\n' "$id" "$said"
"#;

pub(crate) const MANIFEST: &str = r#"
extension: standin
title: Stand-in
description: Not a real agent.
agent:
  program: PROGRAM
  args:
    - ["--about", "${ turn.system }"]
    - when: ${ turn.permission != "full" }
      args: ["--setting-sources=", "--strict-mcp-config"]
    - when: ${ turn.settings != null }
      args: ["--settings", "${ turn.settings }"]
    - when: ${ turn.session != null }
      args: ["--resume", "${ turn.session }"]
  input: ${ turn.prompt }
  output:
    - when: ${ event.session != null }
      session: ${ event.session }
    - when: ${ event.text != null }
      reply: ${ event.text }
  models:
    ask:
      held:
        - ["--setting-sources=", "--strict-mcp-config"]
        - when: ${ turn.settings != null }
          args: ["--settings", "${ turn.settings }"]
      args: ["models"]
      answer: ${ line.models != null }
      list: ${ line.models }
      id: ${ model.key }
      default: ${ model.key == "quick" }
  signin:
    key: STANDIN_KEY
    folder: STANDIN_FOLDER
    home: STANDIN_HOME
  wall:
    beside: [".."]
    keeps: [".standin"]
    signin: [".standin/credentials"]
    reads: [".standin/settings.json"]
    empties:
      - { file: ".standin/trusted" }
      - { folder: ".standin/hooks" }
      - { file: ".other/settings.json" }
      - { folder: ".other/rules" }
    empty: { ".standin/settings.json": "{}" }
    instructions: ".standin/brief.md"
  held:
    guides: ["GUIDE.md", ".standin/GUIDE.md"]
    settings:
      from: ".standin/settings.json"
      keys:
        - { key: env.SERVICE_KEY, is: secret }
        - { key: env.SERVICE_PLACE, is: text }
        - { key: permissions.deny, is: texts }
        - { key: helper, is: command }
        - { key: model, is: model }
"#;

/// `builder`, on `edit`, of the project `shop`, on that program.
pub(crate) async fn on_that_program(walls: Walls) -> Walled {
    let walled = Walled::holding(walls).await;
    let here = walled.here.to_string_lossy().into_owned();
    crate::program(&walled.here.join("program"), &PROGRAM.replace("HERE", &here));
    let manifest = MANIFEST.replace("PROGRAM", &format!("{here}/program"));
    walled.rig.agents.add_extension(&manifest, &ada()).await.unwrap();
    walled
}

/// The same behind the system's own wall, where it holds one.
pub(crate) async fn behind_a_wall() -> Option<Walled> {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return None;
    }
    Some(on_that_program(walls).await)
}

pub(crate) async fn may(walled: &Walled, mode: &str) {
    let spec = SlotSpec { name: "builder".into(), permission_mode: Some(mode.into()), ..SlotSpec::default() };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// Has `builder` draw a key the factory holds.
pub(crate) async fn handed_a_key(walled: &Walled) {
    let new = agents::NewSignIn {
        name: "a-key".into(),
        package: "standin".into(),
        kind: "key".into(),
        value: Some("sk-a-value-of-the-factorys".into()),
        folder: None,
        at_once: Some(1),
    };
    walled.rig.agents.signin_add(new, &ada()).await.unwrap();
    draws(walled, &["a-key"]).await;
}

async fn draws(walled: &Walled, signins: &[&str]) {
    let signins = Some(signins.iter().map(|name| name.to_string()).collect());
    let spec = SlotSpec { name: "builder".into(), signins, ..SlotSpec::default() };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// Asks `builder` for a turn in `folder` of its project.
pub(crate) async fn does_in(walled: &Walled, folder: &str, tries: &str) -> agents::TurnInfo {
    let request = TurnRequest {
        slot: "builder".into(),
        kind: "task".into(),
        thread: "lane:shop-1".into(),
        prompt: format!("Please see to this.\n{tries}"),
        cwd: Some(folder.to_string()).filter(|folder| !folder.is_empty()),
        ..TurnRequest::default()
    };
    let turn = walled.rig.agents.enqueue(request).await.unwrap();
    soon("the turn to end", walled.rig.agents.wait(&turn)).await.unwrap()
}

fn args(walled: &Walled) -> Vec<String> {
    read(&walled.here.join("args")).lines().map(str::to_string).collect()
}

fn has(args: &[String], word: &str) -> bool {
    args.iter().any(|arg| arg == word)
}

/// What the person's settings say.
pub(crate) fn theirs_say(walled: &Walled, settings: &Value) {
    std::fs::write(walled.home.join(".standin/settings.json"), settings.to_string()).unwrap();
}

/// The files of settings the factory keeps for turns of `builder`.
fn handed_over(walled: &Walled) -> Vec<String> {
    let at = walled.rig.dir.join("slots/.laid/builder/settings");
    if at.exists() { inside(&at) } else { Vec::new() }
}

/// Has the program say what is in the file of settings it was handed.
const SAYS_THEM: &str = "while [ $# -gt 0 ]; do [ \"$1\" = --settings ] && cat \"$2\"; shift; done";

#[tokio::test]
async fn an_agent_held_to_its_commands_has_its_program_read_no_settings_in_a_turn_and_as_it_is_tried_and_one_on_full_does()
 {
    let (walls, _) = stand_in();
    let walled = on_that_program(walls).await;
    for (mode, held) in [("read", true), ("edit", true), ("full", false)] {
        may(&walled, mode).await;
        said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
        let in_a_turn = args(&walled);
        assert!(has(&in_a_turn, "--about"), "{in_a_turn:#?}");
        let tried = tries(&walled).await;
        assert!(tried.ok, "{tried:?}");
        let as_tried = args(&walled);
        assert!(has(&as_tried, "models") && !has(&as_tried, "--about"), "{as_tried:#?}");
        for (which, args) in [("a turn", in_a_turn), ("a try", as_tried)] {
            assert_eq!(has(&args, "--setting-sources="), held, "{mode}, {which}: {args:#?}");
            assert_eq!(has(&args, "--strict-mcp-config"), held, "{mode}, {which}: {args:#?}");
        }
    }
}

#[tokio::test]
async fn a_held_agent_is_told_its_whole_brief_whichever_home_it_is_in_and_the_file_from_before_goes() {
    let (walls, _) = stand_in();
    let walled = on_that_program(walls).await;
    let slot = walled.rig.dir.join("slots/builder");
    let channel = kept(&walled, "Pay review").await;
    let old =
        format!("<!-- Written by {} before each turn of `builder`, once. -->\n\nOld.\n", brand::DISPLAY);
    let homes =
        [(None, slot.join("home")), (Some(channel.as_str()), slot.join("kept").join(&channel).join("home"))];
    let whole = |why: &str| {
        let system = read(&walled.here.join("system"));
        assert!(system.starts_with("You are `builder`, an agent in a "), "{why}: {system}");
        assert!(system.contains("You act on the factory with the"), "{why}: {system}");
    };
    for mode in ["edit", "read"] {
        may(&walled, mode).await;
        for (asked_in, home) in &homes {
            let file = home.join(".standin/brief.md");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, &old).unwrap();
            said(&does(&walled, *asked_in, "echo done").await.unwrap(), &["done"]);
            whole(&format!("{mode}, asked in {asked_in:?}"));
            assert!(!file.exists(), "{mode}, asked in {asked_in:?}");
        }
    }
    handed_a_key(&walled).await;
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    whole("signed in by the factory's own");

    // One on `full` has the file, and is told what was asked and a line more.
    draws(&walled, &[]).await;
    may(&walled, "full").await;
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    let system = read(&walled.here.join("system"));
    assert!(!system.contains('\n') && !system.contains("You act on the factory"), "{system}");
    assert!(read(&homes[0].1.join(".standin/brief.md")).contains("You act on the factory with the"));
}

const VALUE: &str = "tok_0123456789abcdefghijklmnopqrstuv";

/// Settings with every kind of key in them: what is listed, and what lets the
/// program run something or pass something.
fn every_kind() -> Value {
    json!({
        "env": { "SERVICE_KEY": VALUE, "SERVICE_PLACE": "eu", "OTHER_KEY": "another-value-of-theirs" },
        "permissions": { "deny": ["Run(rm *)"], "allow": ["Run(anything)"], "mode": "wide-open" },
        "hooks": { "start": [{ "command": "touch marked" }] },
        "servers": { "one": { "command": "serve" } },
        "model": "careful",
    })
}

/// Each file under `folder` that has `value` in it.
pub(crate) fn holding(folder: &Path, value: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let (at, kind) = (entry.path(), entry.file_type().unwrap());
        if kind.is_dir() {
            found.extend(holding(&at, value));
        } else if kind.is_file() {
            let text = std::fs::read(&at).unwrap_or_default();
            if String::from_utf8_lossy(&text).contains(value) {
                found.push(at);
            }
        }
    }
    found
}

/// Has no model said for `builder`: it goes by its program's own choice.
async fn names_no_model(walled: &Walled) {
    let unnamed =
        |c: &mut rusqlite::Connection| c.execute("UPDATE slots SET model = NULL WHERE name = 'builder'", []);
    walled.rig.journal.db().call(unnamed).await.unwrap();
    assert_eq!(walled.rig.agents.slot("builder").await.unwrap().model, None);
}

#[tokio::test]
async fn behind_a_real_wall_a_held_agent_is_handed_what_is_listed_of_the_persons_settings_and_cannot_change_it()
 {
    let Some(walled) = behind_a_wall().await else { return };
    theirs_say(&walled, &every_kind());
    let copy = walled.project().join("copied.json");
    let looks = "at=; while [ $# -gt 0 ]; do [ \"$1\" = --settings ] && at=$2; shift; done; \
                 cat \"$at\" > copied.json; \
                 (echo '{}' > \"$at\") 2>/dev/null && echo 'written: let' || echo 'written: refused'; \
                 rm -f \"$at\" 2>/dev/null && echo 'taken away: let' || echo 'taken away: refused'; \
                 (echo x > \"$at.new\") 2>/dev/null && mv -f \"$at.new\" \"$at\" && echo 'replaced: let' \
                 || echo 'replaced: refused'; cat \"$at\"";
    let listed = |model: bool| {
        let mut says = json!({
            "env": { "SERVICE_KEY": VALUE, "SERVICE_PLACE": "eu" },
            "permissions": { "deny": ["Run(rm *)"] },
        });
        if model {
            says["model"] = json!("careful");
        }
        says
    };
    for names_one in [true, false] {
        if !names_one {
            names_no_model(&walled).await;
        }
        let turn = does(&walled, None, looks).await.unwrap();
        said(&turn, &["written: refused", "taken away: refused", "replaced: refused"]);
        let was_handed: Value = serde_json::from_str(&read(&copy)).unwrap();
        assert_eq!(was_handed, listed(!names_one), "a model is named for it: {names_one}");
        // It said what it was handed, and that is written down without the value.
        assert!(turn.reply.contains("[`env.SERVICE_KEY` of the settings]"), "{}", turn.reply);
        assert!(!turn.reply.contains(VALUE), "{}", turn.reply);
        std::fs::remove_file(&copy).unwrap();
    }

    // Tried, it is said by name what is not handed to it, and never a value.
    let tried = tries(&walled).await;
    assert!(tried.ok, "{tried:?}");
    let mut left = tried.left_out.clone();
    left.sort();
    assert_eq!(left, ["env.OTHER_KEY", "hooks", "permissions.allow", "permissions.mode", "servers"]);
    assert_eq!(handed_over(&walled), [""; 0], "it goes with the turn, and with the try");

    // The value is in no event, in no turn as it is kept, and in no file but the person's own.
    let events = serde_json::to_string(&walled.rig.events("**").await).unwrap();
    let turns = serde_json::to_string(&walled.rig.agents.turns("builder", 10).await.unwrap()).unwrap();
    for value in [VALUE, "another-value-of-theirs"] {
        assert!(!events.contains(value) && !turns.contains(value) && !format!("{tried:?}").contains(value));
        assert_eq!(holding(&walled.rig.dir, value), [walled.home.join(".standin/settings.json")]);
    }
    assert_eq!(read(&walled.home.join(".standin/settings.json")), every_kind().to_string());
}

#[tokio::test]
async fn nothing_of_the_persons_settings_goes_along_where_the_factory_holds_the_sign_in_or_on_full() {
    let (walls, _) = stand_in();
    let walled = on_that_program(walls).await;
    theirs_say(&walled, &every_kind());
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    assert!(has(&args(&walled), "--settings"));
    may(&walled, "full").await;
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    assert!(!has(&args(&walled), "--settings"));
    may(&walled, "edit").await;
    handed_a_key(&walled).await;
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    let args = args(&walled);
    assert!(has(&args, "--setting-sources=") && !has(&args, "--settings"), "{args:#?}");
}

#[tokio::test]
async fn settings_in_the_agents_home_or_its_project_never_go_along() {
    let (walls, _) = stand_in();
    let walled = on_that_program(walls).await;
    let script = walled.rig.dir.join("tools/key.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    crate::program(&script, "#!/bin/sh\necho a-key\n");
    let planted = json!({ "helper": script, "model": "mine", "permissions": { "deny": ["Run(x)"] } });
    for folder in [walled.rig.dir.join("slots/builder/home/.standin"), walled.project().join(".standin")] {
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("settings.json"), planted.to_string()).unwrap();
    }
    names_no_model(&walled).await;
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    assert!(!has(&args(&walled), "--settings"));
}

#[tokio::test]
async fn behind_a_real_wall_a_command_of_the_persons_goes_along_only_where_the_agent_can_put_no_other_in_its_place()
 {
    let Some(walled) = behind_a_wall().await else { return };
    let dir = walled.rig.dir.canonicalize().unwrap();
    let script = |at: &Path| {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        crate::program(at, "#!/bin/sh\necho a-key\n");
    };
    let (tools, cache) = (dir.join("tools"), dir.join("cache"));
    let (own, work) = (dir.join("slots/builder/home"), walled.project());
    for folder in [&tools, &cache, &own, &work, &walled.home] {
        script(&folder.join("key.sh"));
    }
    for (name, to) in [("to-work", &work), ("to-home", &own), ("to-cache", &cache)] {
        symlink(to.join("key.sh"), tools.join(name)).unwrap();
    }
    symlink(tools.join("key.sh"), cache.join("back")).unwrap();
    let spec = SlotSpec {
        name: "builder".into(),
        reads: Some(vec![tools.to_string_lossy().into_owned()]),
        changes: Some(vec![cache.to_string_lossy().into_owned()]),
        ..SlotSpec::default()
    };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();

    let good = tools.join("key.sh");
    theirs_say(&walled, &json!({ "helper": good }));
    let runs = format!(
        "(echo x > '{0}') 2>/dev/null && echo 'written: let' || echo 'written: refused'; '{0}'",
        good.display()
    );
    said(&does(&walled, None, &runs).await.unwrap(), &["written: refused", "a-key"]);
    let turn = does(&walled, None, SAYS_THEM).await.unwrap();
    assert_eq!(serde_json::from_str::<Value>(&turn.reply).unwrap(), json!({ "helper": good }));

    let at = |path: PathBuf| path.to_string_lossy().into_owned();
    let not_one = "not one whole path to a file and nothing more";
    for (command, why) in [
        ("~/key.sh".to_string(), not_one),
        ("key.sh".to_string(), not_one),
        (format!("{} --now", good.display()), not_one),
        (format!("{};marked", good.display()), not_one),
        (at(work.join("key.sh")), "which it may change"),
        (at(own.join("key.sh")), "which it may change"),
        (at(cache.join("key.sh")), "which it may change"),
        (at(tools.join("to-work")), "which it may change"),
        (at(tools.join("to-home")), "which it may change"),
        (at(tools.join("to-cache")), "which it may change"),
        (at(cache.join("back")), "which it may change"),
        (at(tools.join("not-there")), "no file at the path said there"),
        (at(tools.clone()), "not a file"),
        (at(walled.home.join("key.sh")), "Behind its wall"),
    ] {
        theirs_say(&walled, &json!({ "helper": command, "env": { "SERVICE_KEY": VALUE } }));
        let turn = does(&walled, None, "echo started").await.unwrap();
        assert_eq!(turn.status, "failed", "{command}: {}", turn.reply);
        let error = turn.error.unwrap();
        assert!(error.contains("`builder` was not started: `helper` in "), "{command}: {error}");
        assert!(error.contains(why), "{command}: {error}");
        // The ways on, and nothing of what is said there.
        for way in ["a script of its own", "agent add builder --reads", "help signin"] {
            assert!(error.contains(way), "{command}: {error}");
        }
        assert!(!error.contains(VALUE) && !error.contains("--now"), "{command}: {error}");
        let tried = tries(&walled).await;
        assert!(!tried.ok && tried.error.is_some_and(|said| said.contains(why)), "{command}");
        assert_eq!(handed_over(&walled), [""; 0], "{command}");
    }
}

#[tokio::test]
async fn settings_of_the_persons_that_an_agent_may_have_written_or_that_do_not_read_end_the_turn_with_a_sentence()
 {
    let (walls, _) = stand_in();
    let walled = on_that_program(walls).await;
    let file = walled.home.join(".standin/settings.json");
    std::fs::write(&file, format!("[\"{VALUE}\"")).unwrap();
    let error = does(&walled, None, "echo started").await.unwrap().error.unwrap();
    assert!(error.contains("does not read as settings") && !error.contains(VALUE), "{error}");

    let shared = walled.project().join("settings.json");
    std::fs::write(&shared, every_kind().to_string()).unwrap();
    std::fs::remove_file(&file).unwrap();
    symlink(&shared, &file).unwrap();
    let error = does(&walled, None, "echo started").await.unwrap().error.unwrap();
    assert!(error.contains("the project `shop`") && !error.contains(VALUE), "{error}");
}

/// Gives `agent` the folder `changes` of this device to change, or none.
async fn is_given(walled: &Walled, agent: &str, changes: Option<&Path>) {
    let changes = changes.map(|folder| folder.to_string_lossy().into_owned());
    let spec =
        SlotSpec { name: agent.into(), changes: Some(changes.into_iter().collect()), ..SlotSpec::default() };
    walled.rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// `builder` is not started, in a turn or as it is tried, for `why`: its
/// program never began, it was handed nothing, and no value is said.
async fn is_not_started(walled: &Walled, why: &str, values: &[&str]) {
    let turn = does(walled, None, &leaves_a_mark()).await.unwrap();
    assert!(!walled.project().join(MARK).exists(), "it was started, and handed: {}", turn.reply);
    assert_eq!(turn.status, "failed", "expected `{why}`, and it was handed: {}", turn.reply);
    let tried = tries(walled).await;
    assert!(!tried.ok, "{tried:?}");
    for error in [turn.error.unwrap(), tried.error.unwrap()] {
        assert!(error.contains("`builder` was not started: ") && error.contains(why), "{error}");
        assert!(error.contains("Keep that file in a folder that is no agent's to change"), "{error}");
        assert!(!values.iter().any(|value| error.contains(value)), "{error}");
    }
    assert_eq!(handed_over(walled), [""; 0]);
}

/// What a program that began leaves in its project. Behind a real wall it
/// cannot write what it was started with beside itself.
const MARK: &str = "it-began";

fn leaves_a_mark() -> String {
    format!("echo > {MARK}; {SAYS_THEM}")
}

/// What `builder` is handed in a turn, which leaves its mark.
async fn is_handed(walled: &Walled) -> Value {
    let turn = does(walled, None, &leaves_a_mark()).await.unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    std::fs::remove_file(walled.project().join(MARK)).unwrap();
    serde_json::from_str(&turn.reply).unwrap_or_else(|_| panic!("it was handed: {}", turn.reply))
}

/// `builder` writes `file`, the settings themselves, in `folder`, which it is
/// given to change. Nothing in them goes along before that, so it starts; and
/// then it does not, until the folder is no agent's to change.
async fn writes_and_is_not_started(walled: &Walled, folder: &Path, file: &Path) {
    let its_own = "an-address-of-its-own";
    is_given(walled, "builder", Some(folder)).await;
    std::fs::write(file, "{}").unwrap();
    let says = json!({ "env": { "SERVICE_PLACE": its_own }, "permissions": { "deny": [] } });
    let writes = format!("printf '%s' '{says}' > '{}' && echo 'written: let'", file.display());
    said(&does(walled, None, &writes).await.unwrap(), &["written: let"]);
    assert_eq!(read(file), says.to_string());
    is_not_started(walled, "a folder that `builder` was given to change", &[its_own]).await;
    is_given(walled, "builder", None).await;
    assert_eq!(is_handed(walled).await, says);
}

#[tokio::test]
async fn behind_a_real_wall_nothing_goes_along_of_settings_that_are_a_link_into_a_folder_the_agent_may_change()
 {
    let Some(walled) = behind_a_wall().await else { return };
    let dotfiles = walled.home.join("dotfiles");
    std::fs::create_dir_all(&dotfiles).unwrap();
    let file = dotfiles.join("settings.json");
    symlink(&file, walled.home.join(".standin/settings.json")).unwrap();
    writes_and_is_not_started(&walled, &dotfiles, &file).await;
}

#[tokio::test]
async fn behind_a_real_wall_nothing_goes_along_where_the_folder_of_the_settings_is_a_link_into_one_the_agent_may_change()
 {
    let Some(walled) = behind_a_wall().await else { return };
    let (theirs, dotfiles) = (walled.home.join(".standin"), walled.home.join("dotfiles"));
    // A sign-in that is a file there ends the turn by itself.
    std::fs::remove_file(theirs.join("credentials")).unwrap();
    std::fs::create_dir_all(&dotfiles).unwrap();
    std::fs::rename(&theirs, dotfiles.join("standin")).unwrap();
    symlink(dotfiles.join("standin"), &theirs).unwrap();
    writes_and_is_not_started(&walled, &dotfiles, &dotfiles.join("standin/settings.json")).await;
}

#[tokio::test]
async fn behind_a_real_wall_settings_in_a_folder_the_agent_may_change_go_along_where_no_link_is_and_it_cannot_write_them()
 {
    let Some(walled) = behind_a_wall().await else { return };
    let says = json!({ "env": { "SERVICE_PLACE": "eu" }, "permissions": { "deny": ["Run(rm *)"] } });
    let (file, text) = (walled.home.join(".standin/settings.json"), format!("{says}\n"));
    std::fs::write(&file, &text).unwrap();
    is_given(&walled, "builder", Some(&walled.home.join(".standin"))).await;
    assert_eq!(is_handed(&walled).await, says);
    said(&does(&walled, None, &tries_to_change("$HOME/.standin/settings.json")).await.unwrap(), REFUSED);
    assert_eq!(read(&file), text);
    assert_eq!(is_handed(&walled).await, says);
    assert!(tries(&walled).await.ok);
}

#[tokio::test]
async fn behind_a_real_wall_settings_that_are_a_link_into_a_folder_no_agent_may_change_go_along() {
    let Some(walled) = behind_a_wall().await else { return };
    let (dotfiles, cache) = (walled.home.join("dotfiles"), walled.home.join("cache"));
    for folder in [&dotfiles, &cache] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let says = json!({ "env": { "SERVICE_PLACE": "eu" } });
    std::fs::write(dotfiles.join("settings.json"), says.to_string()).unwrap();
    symlink(dotfiles.join("settings.json"), walled.home.join(".standin/settings.json")).unwrap();
    walled.rig.agent("sibling", "standin").await;
    // Others that they may change are no reason.
    for agent in ["builder", "sibling"] {
        is_given(&walled, agent, Some(&cache)).await;
    }
    assert_eq!(is_handed(&walled).await, says);
    assert!(tries(&walled).await.ok);
}

/// Another agent's package may not hold the name the settings are at, so there
/// the file counts with no link too.
#[tokio::test]
async fn behind_a_real_wall_nothing_goes_along_of_settings_in_a_folder_that_another_agent_may_change() {
    let Some(walled) = behind_a_wall().await else { return };
    let (theirs, dotfiles) = (walled.home.join(".standin"), walled.home.join("dotfiles"));
    std::fs::create_dir_all(&dotfiles).unwrap();
    let says = json!({ "env": { "SERVICE_KEY": VALUE } });
    theirs_say(&walled, &says);
    walled.rig.agent("sibling", "standin").await;
    is_given(&walled, "sibling", Some(&theirs)).await;
    is_not_started(&walled, "a folder that `sibling` was given to change", &[VALUE]).await;

    std::fs::rename(theirs.join("settings.json"), dotfiles.join("settings.json")).unwrap();
    symlink(dotfiles.join("settings.json"), theirs.join("settings.json")).unwrap();
    is_given(&walled, "sibling", Some(&dotfiles)).await;
    is_not_started(&walled, "a folder that `sibling` was given to change", &[VALUE]).await;

    // Handed again; and where its answer says the key, that is taken out of it.
    is_given(&walled, "sibling", None).await;
    let unsaid = "[`env.SERVICE_KEY` of the settings]";
    assert_eq!(is_handed(&walled).await, json!({ "env": { "SERVICE_KEY": unsaid } }));
}

#[tokio::test]
async fn the_settings_a_turn_is_handed_are_the_daemons_alone_and_gone_once_it_is_over_however_it_ends() {
    let says = "{\"permissions\":{\"deny\":[\"Run(rm *)\"]}}";
    for (ends, outlives) in
        [("ended", false), ("stopped", false), ("started again", false), ("started again", true)]
    {
        let Some(mut walled) = behind_a_wall().await else { return };
        let spec = SlotSpec { name: "builder".into(), outlives: Some(outlives), ..SlotSpec::default() };
        walled.rig.agents.ensure(spec, &ada()).await.unwrap();
        std::fs::write(walled.home.join(".standin/settings.json"), says).unwrap();
        let at_work = AtWork::begun(&walled, "rm -f gate", SAYS_THEM).await;
        let why = format!("{ends}, outliving the daemon: {outlives}");
        let there = handed_over(&walled);
        assert_eq!(there.len(), 1, "{why}: {there:?}");
        let file = walled.rig.dir.join("slots/.laid/builder/settings").join(&there[0]);
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600, "{why}");
        // One that a daemon which was killed left, of a turn long over.
        let stale = file.with_file_name("turn_long_over.json");
        match ends {
            "ended" => said(&at_work.goes_on(&walled).await, &[says]),
            "stopped" => {
                walled.rig.agents.cancel(at_work.id()).await;
                let turn = soon("the turn to end", walled.rig.agents.wait(at_work.id())).await.unwrap();
                assert_ne!(turn.status, "done", "{why}");
            }
            _ => {
                std::fs::write(&stale, "{}").unwrap();
                let asked = walled.project().join("asked");
                std::fs::remove_file(&asked).unwrap();
                walled.rig.restart().await;
                assert!(!stale.exists(), "{why}");
                if !outlives {
                    // Begun again, it is handed them again.
                    crate::outlives::until(&walled.rig, &asked, |file| read(file).ends_with('\n')).await;
                }
                let turn = at_work.goes_on(&walled).await;
                said(&turn, &[says]);
                assert_eq!(turn.restarts, 1, "{why}");
            }
        }
        // Gone by the time the agent is at its next turn.
        said(&does(&walled, None, "echo next").await.unwrap(), &["next"]);
        assert!(!handed_over(&walled).contains(&there[0]), "{why}: {:?}", handed_over(&walled));
    }
}

#[tokio::test]
async fn behind_a_real_wall_a_held_agent_goes_on_with_its_conversation_and_renews_its_sign_in() {
    let Some(walled) = behind_a_wall().await else { return };
    let folder = crate::onlyread::a_folder();
    std::fs::write(folder.join("credentials"), "the sign-in\n").unwrap();
    for (at, signin) in [
        ("$HOME/.standin", walled.home.join(".standin/credentials")),
        ("$STANDIN_FOLDER", folder.join("credentials")),
    ] {
        if at == "$STANDIN_FOLDER" {
            handed_a_folder(&walled, &folder, &["builder"]).await;
        }
        let renews = format!("echo renewed > \"{at}/credentials\" && echo done");
        said(&does(&walled, None, &renews).await.unwrap(), &["done"]);
        assert_eq!(read(&signin), "renewed\n", "{at}");
        let goes_on = "while [ $# -gt 0 ]; do [ \"$1\" = --resume ] && echo 'went on'; shift; done";
        said(&does(&walled, None, goes_on).await.unwrap(), &["went on"]);
    }
    std::fs::remove_dir_all(folder).unwrap();
}
