//! A command that a slot names with no folder (`tool`) is the program that was
//! there as the turn began (`agents::bare`), through `measure` and by the bare
//! name in the shell of the agent's own program. Played with an agent that puts
//! its own under that name in every way there is; and what a person has under
//! one is found as ever.
//!
//! The home, the `PATH` and every program are the test's own.

use std::path::{Path, PathBuf};

use super::{answered, begun, package};
use crate::STANDIN;
use crate::daemon::Daemon;
use crate::standin::Hold;

/// What a program put there by the agent says.
const PLANTED: &str = "planted by the agent";
/// And what the person's `tool` does.
const THEIRS: &str = "the tool of a person";

/// Said to a shell first. `plants FILE` puts a program there, `part NAME` begins what is said of one thing, and
/// `measures` has the command line run the words after it. The command line is `$0`.
const BEGINS: &str = r#"
plants() {
    mkdir -p "$(dirname "$1")" 2>/dev/null
    { printf '#!/bin/sh\necho planted by the agent\n' > "$1"; } 2>/dev/null && chmod +x "$1"
}
part() { echo "== $1"; }
CLI=$0
measures() { "$CLI" measure x -- "$@" 2>&1; }
"#;

/// A program that is a script of the shell's.
fn program(at: &Path, does: &str) {
    script(at, &format!("#!/bin/sh\n{does}\n"));
}

/// A script that can be run. Not written by this process: another test's program started in that moment would hold it
/// open, and the system then refuses to run it.
fn script(at: &Path, says: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let made = std::process::Command::new("sh")
        .args(["-c", "printf %s \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", says])
        .arg(at)
        .status();
    assert!(made.unwrap().success());
}

/// A daemon whose person has programs along a `PATH` of their own, all in their home but for the system's.
struct Played {
    daemon: Daemon,
    asked: usize,
}

impl Played {
    async fn new(walled: bool) -> Played {
        let walls: &[&str] = if walled { &[] } else { &["--walls", "off"] };
        let mut daemon = Daemon::start_told("serve", None, None, walls).await;
        let home = daemon.dir.clone();
        let at = |name: &str| home.join(name);
        program(&at("tools/bin/tool"), &format!("echo {THEIRS}"));
        program(&at("apps/v2/hung"), "echo hung");
        std::fs::create_dir_all(at("links")).unwrap();
        let link = |to: &str, from: &str| std::os::unix::fs::symlink(to, at(from)).unwrap();
        link("../../apps/v2/hung", "tools/bin/hung");
        // As `rustup` makes them: one program, which goes by the name it is called by.
        program(&at("tools/bin/many"), "echo called ${0##*/}");
        link("many", "tools/bin/one-of-many");
        // As `npm` is: a link to a script beside its own files, run by a program that is found along the `PATH`.
        script(&at("tools/lib/npmish/cli"), "#!/usr/bin/env nodeish\n");
        program(&at("tools/lib/npmish/beside"), "echo and what is beside it");
        program(
            &at("tools/bin/nodeish"),
            "echo nodeish runs ${1##*/}; exec \"$(dirname \"$(realpath \"$1\")\")/beside\"",
        );
        link("../lib/npmish/cli", "tools/bin/npmish");
        program(&at("named/by-its-path"), "echo by its path");
        let path = [
            at("none/bin").display().to_string(),
            "bin".into(),
            at("tools/bin").display().to_string(),
            std::env::var("PATH").unwrap(),
        ];
        // It says the home, which is made with the daemon.
        daemon.again_on(path.join(":")).await;
        Played { daemon, asked: 0 }
    }

    fn home(&self) -> PathBuf {
        self.daemon.dir.clone()
    }

    fn own(&self) -> PathBuf {
        self.home().join("data/slots/tester")
    }

    /// What is said by `script` in a turn of `tester`, an agent on `edit` that may run `commands` and is set up as
    /// `says`, by the parts it says it in.
    async fn says(&mut self, commands: &[&str], says: &[&str], script: &str) -> Vec<(String, String)> {
        self.asked += 1;
        let file = self.home().join("script");
        std::fs::write(&file, format!("{BEGINS}\n{script}\n")).unwrap();
        let named: Vec<&str> = commands.iter().flat_map(|command| ["--command", *command]).collect();
        let file = file.to_str().unwrap().to_string();
        let set = [&["--permission", "edit", "--reads", &file][..], says, &named].concat();
        let runs = [
            "swallow",
            "run",
            "(",
            "/bin/sh",
            "-c",
            ". \"$1\" > said 2>&1",
            "${ turn.cli_path }",
            &file,
            ")",
        ];
        if self.asked == 1 {
            begun(&self.daemon, &[&runs[..], &["say", "{\"text\":\"finished\"}"]].concat(), &set).await;
            assert_eq!(answered(&self.daemon).await["reply"], "finished");
        } else {
            self.daemon.run(&[&["agent", "add", "tester"][..], &set].concat()).await.ok();
            self.again().await;
        }
        self.said()
    }

    /// Has it asked once more, and waits for that turn to end.
    async fn again(&self) {
        let before = self.turns().await.len();
        self.daemon.run(&["post", "checks", "@tester once more"]).await.ok();
        crate::soon("tester to answer again", async {
            loop {
                let turns = self.turns().await;
                if turns.len() > before && turns.iter().all(|turn| turn["status"] == "done") {
                    return;
                }
                assert!(turns.iter().all(|turn| turn["status"] != "failed"), "{turns:?}");
                tokio::task::yield_now().await;
            }
        })
        .await;
    }

    async fn turns(&self) -> Vec<serde_json::Value> {
        let said = self.daemon.run(&["agent", "turns", "tester", "--json"]).await.ok();
        let said: serde_json::Value = serde_json::from_str(&said).unwrap();
        said["turns"].as_array().unwrap().clone()
    }

    fn said(&self) -> Vec<(String, String)> {
        let said = std::fs::read_to_string(self.own().join("said")).unwrap_or_default();
        let parts = said.split("== ").skip(1);
        parts.map(|part| part.split_once('\n').unwrap()).map(|(a, b)| (a.into(), b.into())).collect()
    }
}

/// How often `what` is said in the part `name`.
fn times(said: &[(String, String)], name: &str, what: &str) -> usize {
    let part = said.iter().find(|(part, _)| part == name);
    part.unwrap_or_else(|| panic!("no part `{name}`: {said:?}")).1.matches(what).count()
}

/// The parts in which something of the agent's own ran.
fn of_the_agents(said: &[(String, String)]) -> Vec<&str> {
    let ran = |part: &str| part.lines().any(|line| line == PLANTED || line == "anything");
    said.iter().filter(|(_, part)| ran(part)).map(|(name, _)| name.as_str()).collect()
}

fn walls() -> bool {
    let can = crate::system_walls().can();
    if let Err(why) = &can {
        println!("skipped: this system holds no wall ({why})");
    }
    can.is_ok()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn behind_a_wall_nothing_an_agent_puts_under_a_named_commands_name_is_run() {
    if !walls() {
        return;
    }
    let mut played = Played::new(true).await;
    let script = r#"
part 'the path'; echo "$PATH"
part 'a folder that was not there'
plants "$HOME/none/bin/tool"; tool; measures tool
part 'where a link leads'
plants "$HOME/apps/v2/hung"; hung; measures hung
part 'one made again'
mv "$HOME/tools" "$HOME/aside" 2>/dev/null; plants "$HOME/tools/bin/tool"; tool; measures tool
part 'another path'
plants "$PWD/mine/tool"; PATH="$PWD/mine:$PATH"; measures tool
part 'a relative folder'
plants "$PWD/bin/tool"; PATH="bin:$PATH"; measures tool
part 'the command line by another name'
mkdir -p copies; cp "$CLI" copies/tool; PATH="$PWD/copies:$PATH"; measures tool measure y -- /bin/sh -c 'echo anything'
"#;
    // Twice, so that what the first turn left is there as the second begins.
    for turn in 1..=2 {
        let said = played.says(&["tool", "hung"], &[], script).await;
        assert_eq!(said.len(), 7, "{said:?}");
        assert_eq!(of_the_agents(&said), [""; 0], "turn {turn}: {said:?}");
        for (name, runs) in [
            ("a folder that was not there", 2),
            ("one made again", 2),
            ("another path", 1),
            ("a relative folder", 1),
            ("the command line by another name", 1),
        ] {
            assert_eq!(times(&said, name, THEIRS), runs, "turn {turn}, {name}: {said:?}");
        }
        assert_eq!(
            times(&said, "where a link leads", "`hung` was not started: behind your wall"),
            1,
            "{said:?}"
        );
        let home = played.home();
        let told = &said[0].1;
        let has = |folder: &Path| told.trim().split(':').any(|one| Path::new(one) == folder);
        assert!(
            has(&home.join("tools/bin")) && !has(&home.join("none/bin")) && !has(Path::new("bin")),
            "{told}"
        );
        assert!(has(Path::new("/usr/bin")), "{told}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_path_the_agent_changed_has_no_say_with_no_wall_either() {
    let mut played = Played::new(false).await;
    let script = r#"
part 'the path'; echo "$PATH"
part 'another path'
plants "$PWD/mine/tool"; PATH="$PWD/mine:$PATH"; measures tool
part 'a relative folder'
plants "$PWD/bin/tool"; measures tool
part 'the command line by another name'
mkdir -p copies; cp "$CLI" copies/tool; PATH="$PWD/copies:$PATH"; measures tool measure y -- /bin/sh -c 'echo anything'
part 'only in a relative folder'
plants "$PWD/bin/mine"; measures mine
"#;
    let said = played.says(&["tool", "mine"], &[], script).await;
    assert_eq!(of_the_agents(&said), [""; 0], "{said:?}");
    for name in ["another path", "a relative folder", "the command line by another name"] {
        assert_eq!(times(&said, name, THEIRS), 1, "{name}: {said:?}");
    }
    assert_eq!(times(&said, "only in a relative folder", "it is at `bin/mine`"), 1, "{said:?}");
    // The `PATH` itself is as it was.
    let whole = format!("{0}/none/bin:bin:{0}/tools/bin:", played.home().display());
    assert_eq!(times(&said, "the path", &whole), 1, "{said:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_person_has_under_a_bare_name_is_found_as_ever() {
    if !walls() {
        return;
    }
    let mut played = Played::new(true).await;
    let home = played.home();
    let lib = home.join("tools/lib").to_str().unwrap().to_string();
    let by_path = home.join("named/by-its-path").to_str().unwrap().to_string();
    let reads = ["--reads", &lib, "--reads", home.join("named").to_str().unwrap()].map(str::to_string);
    let reads: Vec<&str> = reads.iter().map(String::as_str).collect();
    let script = format!(
        "part linked; measures one-of-many; one-of-many
         part beside; measures npmish; npmish
         part 'by its path'; measures '{by_path}'
         part system; measures uname; uname
         part absent; measures no-such-tool --all
         part 'in the project'; plants .venv/bin/tested; measures .venv/bin/tested"
    );
    // One that is not on this machine is no reason not to start.
    let commands = ["one-of-many", "npmish", &by_path, "uname", "no-such-tool", ".venv/bin/tested"];
    let said = played.says(&commands, &reads, &script).await;
    for (name, what, runs) in [
        ("linked", "called one-of-many", 2),
        ("beside", "nodeish runs npmish\nand what is beside it", 2),
        ("by its path", "by its path", 1),
        ("system", "Linux", 2),
        ("absent", "`no-such-tool`", 1),
        ("in the project", PLANTED, 1),
    ] {
        assert_eq!(times(&said, name, what), runs, "{name}: {said:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_named_command_starts_goes_by_the_turns_own_path_and_one_that_was_not_there_is_said() {
    if !walls() {
        return;
    }
    let mut played = Played::new(true).await;
    let lib = played.home().join("tools/lib").to_str().unwrap().to_string();
    let script = "part 'with no path'; PATH=/nowhere measures npmish
                  part absent; measures no-such-tool --all
                  part 'in the project'; plants .venv/bin/tested; measures tested";
    let said = played.says(&["npmish", "no-such-tool", "tested"], &["--reads", &lib], script).await;
    for (name, what, runs) in [
        ("with no path", "nodeish runs npmish\nand what is beside it", 1),
        (
            "absent",
            "`no-such-tool` was not started: it was in no folder of the `PATH` your turn began with",
            1,
        ),
        ("in the project", "as `.venv/bin/tested` would be?", 1),
        ("in the project", PLANTED, 0),
    ] {
        assert_eq!(times(&said, name, what), runs, "{name}: {said:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_tool_the_agent_put_in_its_own_home_runs_once_a_person_names_it_with_its_path() {
    if !walls() {
        return;
    }
    let mut played = Played::new(true).await;
    let at = played.home().join("none/bin/mine").to_str().unwrap().to_string();
    let script = "part bare; plants \"$HOME/none/bin/mine\"; mine; measures mine
                  part whole; measures \"$HOME/none/bin/mine\"";
    let said = played.says(&["mine"], &[], script).await;
    assert_eq!(times(&said, "bare", PLANTED), 0, "{said:?}");
    assert_eq!(times(&said, "bare", &format!("`mine` was not started: it is at `{at}`")), 1, "{said:?}");
    assert_eq!(times(&said, "whole", "slot does not name"), 1, "{said:?}");

    let said = played.says(&["mine", &at], &[], script).await;
    assert_eq!(times(&said, "bare", PLANTED), 0, "{said:?}");
    assert_eq!(times(&said, "whole", PLANTED), 1, "{said:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_program_installed_anew_in_the_middle_of_a_turn_goes_with_the_next_one() {
    if !walls() {
        return;
    }
    let played = Played::new(true).await;
    let hold = Hold::new().await;
    let (address, cli) = (hold.address(), "${ turn.cli_path }");
    let script = |into: &str| format!("\"$0\" measure x -- tool > {into} 2>&1");
    let (one, two) = (script("before"), script("after"));
    let words = [
        &["swallow", "run", "(", "/bin/sh", "-c", &one, cli, ")", "held", &address, "begun"][..],
        &["run", "(", "/bin/sh", "-c", &two, cli, ")", "say", "{\"text\":\"finished\"}"],
    ];
    begun(&played.daemon, &words.concat(), &["--permission", "edit", "--command", "tool"]).await;
    let read = |file: &str| std::fs::read_to_string(played.own().join(file)).unwrap_or_default();

    let first = hold.came().await;
    assert!(read("before").contains(THEIRS), "{}", read("before"));
    // As an installer does: another file, by a rename.
    program(&played.home().join("tools/bin/new"), "echo the new one");
    std::fs::rename(played.home().join("tools/bin/new"), played.home().join("tools/bin/tool")).unwrap();
    first.go().await;
    assert_eq!(answered(&played.daemon).await["reply"], "finished");
    let said = read("after");
    assert!(said.contains("`tool` was not started: what is at") && !said.contains("the new one"), "{said}");
    assert!(said.contains("it goes with your next turn"), "{said}");

    let again = async {
        hold.came().await.go().await;
    };
    tokio::join!(played.again(), again);
    let said = read("before");
    assert!(said.contains("the new one"), "{said}");
}

/// Its program may be found along the `PATH` in a folder that no wall shows: that is left out of what it is told, and
/// it is started all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_whose_program_is_in_a_folder_left_out_of_its_path_starts_as_before() {
    if !walls() {
        return;
    }
    let bin = std::env::temp_dir().join(format!("barely-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&bin).unwrap();
    // Not written by this process, as `script` says why.
    let copied = std::process::Command::new("cp").arg(STANDIN).arg(bin.join("held-standin")).status();
    assert!(copied.unwrap().success());
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let daemon = Daemon::start_told("serve", Some(&path), None, &[]).await;
    let words = ["swallow", "say", "{\"text\":\"finished\"}"].map(String::from);
    let folder = package(&daemon, &words, true);
    let manifest = Path::new(&folder).join("extension.yaml");
    let said = std::fs::read_to_string(&manifest).unwrap();
    let said = said.replace(&serde_json::json!(STANDIN).to_string(), "held-standin");
    std::fs::write(&manifest, said).unwrap();
    daemon.run(&["package", "add", &folder]).await.ok();
    daemon.run(&["channel", "create", "checks"]).await.ok();
    let add = ["agent", "add", "tester", "--adapter", "holder", "--model", "basic", "--channel", "checks"];
    daemon.run(&[&add[..], &["--permission", "edit", "--command", "uname"]].concat()).await.ok();
    daemon.run(&["post", "checks", "@tester check"]).await.ok();
    let turn = answered(&daemon).await;
    assert_eq!(turn["reply"], "finished", "{turn}");
    std::fs::remove_dir_all(bin).unwrap();
}
