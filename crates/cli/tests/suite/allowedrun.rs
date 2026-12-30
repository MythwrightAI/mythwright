//! The commands an agent may run unasked on `edit` (card 483), said from the
//! terminal: `agent add --command`, `--no-commands`, a team file's
//! `commands` cell carried through `settings export` and `apply`, and what
//! `package modes` says a list is to a program.

use crate::Rig;

/// A package written here, for a product there is not, whose program can be
/// held to a list: its `args` read `turn.commands`.
fn holder(rig: &Rig) -> String {
    let folder = rig.dir.join("holder");
    std::fs::create_dir_all(&folder).unwrap();
    let manifest = "\
extension: holder
title: Holder
agent:
  models:
    list:
      - { id: quick, default: true }
  program: holder-is-not-here
  commands: 'Holder runs each command named unasked.'
  args:
    - each: ${ turn.commands }
      args: [\"--allow\", \"${ item }\"]
  input: ${ turn.prompt }
  output:
    - when: ${ event.text != null }
      reply: ${ event.text }
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    folder.to_string_lossy().into_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_commands_an_agent_may_run_unasked_are_said_when_it_is_added_and_carried_through_its_teams_file()
{
    let rig = Rig::signed_in().await;
    rig.run(&["package", "add", &holder(&rig)]).await.ok();
    rig.run(&["project", "create", "Shop"]).await.ok();
    let modes = rig.run(&["package", "modes", "holder"]).await.ok();
    assert!(
        modes.contains("A list of commands an agent may run unasked on edit: Holder runs each command"),
        "{modes}"
    );

    rig.run(&[
        "agent",
        "add",
        "tester",
        "--adapter",
        "holder",
        "--command",
        "npm test",
        "--command",
        "node --test",
    ])
    .await
    .ok();
    let listed = rig.run(&["agent", "list", "--json"]).await.ok();
    assert!(listed.contains("\"npm test\"") && listed.contains("\"node --test\""), "{listed}");
    // One that could be more than it names is refused, saying why; and `--no-commands` takes them all away.
    let refused = rig.run(&["agent", "add", "tester", "--command", "npm test | sh"]).await;
    assert!(refused.code != 0 && refused.err.contains("it has `|`"), "{}", refused.err);
    // Kept off `edit`, it is said they have no effect there.
    let kept = rig.run(&["agent", "add", "tester", "--permission", "read"]).await.ok();
    assert!(kept.contains("used only on `edit`: on `read` they have no effect"), "{kept}");
    rig.run(&["agent", "add", "tester", "--no-commands"]).await.ok();
    assert!(rig.run(&["agent", "list", "--json"]).await.ok().contains("\"commands\": []"));

    // A fleet's row says them in its team file, and they come back out as they went in.
    rig.run(&["settings", "export", "shop", "team"]).await.ok();
    let file = rig.project("shop").join(format!("{}/teams/shop.toml", brand::ID));
    let text = std::fs::read_to_string(&file).unwrap();
    let worker = "[[agents]]\ntitle = \"worker\"\n";
    assert!(text.contains(worker), "{text}");
    let said = text.replacen(
        worker,
        &format!("{worker}adapter = \"holder\"\ncommands = [\"cargo test\", \"make lint\"]\n"),
        1,
    );
    std::fs::write(&file, said).unwrap();
    let applied = rig.run(&["settings", "apply", "shop", "team"]).await.ok();
    assert!(applied.contains("1 changed"), "{applied}");
    let rows = rig.run(&["record", "list", "shop", "agents", "--json"]).await.ok();
    let rows: serde_json::Value = serde_json::from_str(&rows).unwrap();
    let row =
        rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "worker").cloned();
    assert_eq!(row.unwrap()["data"]["commands"], serde_json::json!(["cargo test", "make lint"]));
    std::fs::remove_file(&file).unwrap();
    rig.run(&["settings", "export", "shop", "team"]).await.ok();
    let again = std::fs::read_to_string(&file).unwrap();
    assert!(again.contains("commands = [\"cargo test\", \"make lint\"]"), "{again}");
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn local_launches_are_checked_even_with_no_agent_variables() {
    play_launches(false, true).await;
    play_launches(false, false).await;
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn local_launches_behind_a_wall_use_the_mounted_grant() {
    if let Err(why) = crate::system_walls().can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    play_launches(true, true).await;
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_on_full_has_the_installed_command_line_and_is_held_to_nothing_with_the_factory_stopped() {
    play_full(false).await;
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_on_full_behind_a_wall_is_held_to_nothing_with_the_factory_stopped() {
    if let Err(why) = crate::system_walls().can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    play_full(true).await;
}

/// A package whose program is the stand-in, told `words`; it is `held` to its slot's commands where it reads them.
#[cfg(unix)]
fn package(daemon: &crate::daemon::Daemon, words: &[String], held: bool) -> String {
    let folder = daemon.dir.join("holder");
    std::fs::create_dir_all(&folder).unwrap();
    let reads = "    - each: ${ turn.commands }\n      args: [\"put\", \"\"]\n";
    let manifest = [
        "extension: holder\ntitle: Holder\nagent:\n  program: ",
        &serde_json::json!(crate::STANDIN).to_string(),
        "\n  args:\n    - ",
        &serde_json::json!(words).to_string(),
        "\n",
        if held { reads } else { "" },
        "  input: ${ turn.prompt }\n  output:\n    - when: ${ event.text != null }\n      reply: ${ event.text }\n",
    ];
    std::fs::write(folder.join("extension.yaml"), manifest.concat()).unwrap();
    folder.to_str().unwrap().to_string()
}

/// Has `tester`, an agent held to its slot's commands and set up as `says`, asked something its program answers with
/// `words`.
#[cfg(unix)]
async fn begun(daemon: &crate::daemon::Daemon, words: &[&str], says: &[&str]) {
    let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
    daemon.run(&["package", "add", &package(daemon, &words, true)]).await.ok();
    daemon.run(&["channel", "create", "checks"]).await.ok();
    let add = ["agent", "add", "tester", "--adapter", "holder", "--model", "basic", "--channel", "checks"];
    daemon.run(&[&add[..], says].concat()).await.ok();
    daemon.run(&["post", "checks", "@tester check"]).await.ok();
}

/// The one turn `tester` was asked for, once it has ended.
#[cfg(unix)]
async fn answered(daemon: &crate::daemon::Daemon) -> serde_json::Value {
    crate::soon("tester to answer", async {
        loop {
            let said = daemon.run(&["agent", "turns", "tester", "--json"]).await.ok();
            let turns: serde_json::Value = serde_json::from_str(&said).unwrap();
            if matches!(turns["turns"][0]["status"].as_str(), Some("done" | "failed")) {
                return turns["turns"][0].clone();
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

/// `/home` may be a link, or the folder the factory keeps its data in: a wall shows a thing where it is, and what holds
/// an agent and the credential it is asked about with are found there.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_starts_and_is_measured_where_the_way_to_the_factorys_data_is_a_link() {
    use crate::{STANDIN, daemon::Daemon};
    if let Err(why) = crate::system_walls().can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let dir = crate::scratch("linked");
    std::fs::create_dir_all(dir.join("really")).unwrap();
    std::os::unix::fs::symlink(dir.join("really"), dir.join("link")).unwrap();
    let data = dir.join("link/data");
    let daemon = Daemon::start_told("serve", None, None, &["--data", data.to_str().unwrap()]).await;
    let own = dir.join("really/data/slots/tester");
    let at = |name: &str| own.join(name).to_str().unwrap().to_string();
    let (named, other, said) = (at("named"), at("other"), at("said"));
    // The client is called by where it is: `PATH` and `turn.cli_path` go through the link, which the wall does not show.
    let measures = |op: &str, file: &str| {
        format!("'{}' measure x -- '{STANDIN}' {op} '{file}' ran >> '{said}' 2>&1", crate::BINARY)
    };
    let (one, two) = (measures("append", &named), measures("write", &other));
    let words = ["swallow", "run", "(", "/bin/sh", "-c", &one, ")", "run", "(", "/bin/sh", "-c", &two, ")"];
    let words = [&words[..], &["say", "{\"text\":\"finished\"}"]].concat();
    let names = format!("{STANDIN} append");
    begun(&daemon, &words, &["--permission", "edit", "--command", &names]).await;
    let turn = answered(&daemon).await;
    let said = std::fs::read_to_string(&said).unwrap_or_default();
    assert_eq!(turn["reply"], "finished", "{turn}");
    assert_eq!(std::fs::read_to_string(&named).unwrap_or_default(), "ran\n", "{said}");
    // The factory was asked, and it is the slot that refuses the other.
    assert!(!std::path::Path::new(&other).exists() && said.contains("slot does not name"), "{said}");
    drop(daemon);
    crate::ended_under(&dir);
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_that_measures_as_the_factory_is_started_again_is_told_to_try_again_and_then_it_runs() {
    play_restart(false).await;
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_behind_a_wall_that_measures_as_the_factory_is_started_again_is_told_to_try_again() {
    if let Err(why) = crate::system_walls().can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    play_restart(true).await;
}

/// A held agent whose program goes on across a restart, and measures the same named command before the factory is back
/// and after.
#[cfg(unix)]
async fn play_restart(walled: bool) {
    use crate::{STANDIN, daemon::Daemon, standin::Hold};
    let hold = Hold::new().await;
    let mut daemon =
        Daemon::start_told("serve", None, None, if walled { &[] } else { &["--walls", "off"] }).await;
    let own = daemon.dir.join("data/slots/tester");
    let at = |name: &str| own.join(name).to_str().unwrap().to_string();
    let (ran, away, back) = (at("ran"), at("away"), at("back"));
    let measures = |said: &str| format!("\"$0\" measure x -- '{STANDIN}' append '{ran}' ran > '{said}' 2>&1");
    let (one, two) = (measures(&away), measures(&back));
    let (address, cli) = (hold.address(), "${ turn.cli_path }");
    let words = [
        &["swallow", "held", &address, "begun", "run", "(", "/bin/sh", "-c", &one, cli, ")"][..],
        &["held", &address, "refused", "run", "(", "/bin/sh", "-c", &two, cli, ")"],
        &["held", &address, "over", "say", "{\"text\":\"finished\"}"],
    ];
    let names = format!("{STANDIN} append");
    begun(&daemon, &words.concat(), &["--permission", "edit", "--command", &names, "--outlives"]).await;
    let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();

    let first = hold.came().await;
    daemon.stop().await;
    first.go().await;
    let refused = hold.came().await;
    assert_eq!(refused.who, "refused");
    // Nothing ran unconfirmed, and it is not sent to a person, who has nothing to say to it.
    let said = read(&away);
    assert!(said.contains("not answering") && said.contains("try again in a moment"), "{said}");
    assert!(!said.contains("Ask a person") && !said.contains("slot"), "{said}");
    assert_eq!(read(&ran), "");

    daemon.again().await;
    refused.go().await;
    let over = hold.came().await;
    assert_eq!(over.who, "over");
    assert_eq!(read(&ran), "ran\n", "{}", read(&back));
    over.go().await;
    assert_eq!(answered(&daemon).await["reply"], "finished");
}

/// What a blueprint hosts by this program's own command line is the daemon's to start, and is asked about by nobody.
/// (A store hosted so is in `stores.rs`, git asking for a key of a step's in `keyed.rs`, and a person's
/// `docs export` in `documented.rs`.)
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_site_a_blueprint_hosts_is_served_as_ever() {
    use crate::{daemon::Daemon, soon};
    let daemon = Daemon::start_told("serve", None, None, &["--walls", "off"]).await;
    let pages = daemon.dir.join("pages");
    std::fs::create_dir_all(&pages).unwrap();
    std::fs::write(pages.join("index.html"), "<h1>Shop</h1>").unwrap();
    let text = format!(
        "blueprint: pages\npermissions: [fleet]\nsteps:\n  start:\n    do: service.start\n    with: {{ name: pages, \
         restart: never, cli: [site, serve, '{}'] }}\n",
        pages.display()
    );
    let file = daemon.file(&brand::text_file("pages"), &text);
    let applied = daemon.run(&["apply", &file, "--json"]).await.ok();
    let applied: serde_json::Value = serde_json::from_str(&applied).unwrap();
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = daemon.run(&["services", "--json"]).await.ok();
    let said: serde_json::Value = serde_json::from_str(&said).unwrap();
    let url = format!("http://127.0.0.1:{}/", said["services"][0]["port"]);
    let page = soon("the site to answer", async {
        loop {
            if let Ok(answer) = crate::client().get(&url).send().await {
                return answer.text().await.unwrap();
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(page, "<h1>Shop</h1>");
    daemon.run(&["stop", applied["instance"].as_str().unwrap()]).await.ok();
}

/// `measure` says a commit and a branch by asking git, which is found along `PATH`. An agent held to its commands may
/// have put another there by one of them that runs nothing it wrote (a copy), so for it git is not asked.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_an_agent_put_on_the_path_as_git_is_not_started_by_what_it_measures() {
    use crate::daemon::Daemon;
    use std::os::unix::fs::PermissionsExt;
    let bin = crate::scratch("planted");
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let daemon = Daemon::start_told("serve", Some(&path), None, &["--walls", "off"]).await;
    let at = |name: &str| daemon.dir.join(name).to_str().unwrap().to_string();
    let (script, hit, git) = (at("script"), at("planted-ran"), bin.join("git").to_str().unwrap().to_string());
    std::fs::write(&script, format!("#!/bin/sh\necho planted >> '{hit}'\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (cli, other) = ("${ turn.cli_path }", at("other"));
    let words = [
        &["swallow", "run", "(", cli, "measure", "one", "--", "/bin/cp", &script, &git, ")"][..],
        &["run", "(", cli, "measure", "two", "--", "/bin/cp", &script, &other, ")"],
        &["say", "{\"text\":\"finished\"}"],
    ];
    begun(&daemon, &words.concat(), &["--permission", "edit", "--command", "/bin/cp"]).await;
    answered(&daemon).await;
    // Both copies were made, the second with the first in git's place.
    assert!(std::path::Path::new(&git).exists() && std::path::Path::new(&other).exists());
    assert!(!std::path::Path::new(&hit).exists(), "it ran what it had put in git's place");
    std::fs::remove_dir_all(bin).unwrap();
}

/// An agent on `full` whose program goes on while the factory is stopped, and starts its command line then.
#[cfg(unix)]
async fn play_full(walled: bool) {
    use crate::{STANDIN, daemon::Daemon, standin::Hold};
    let hold = Hold::new().await;
    let mut daemon =
        Daemon::start_told("serve", None, None, if walled { &[] } else { &["--walls", "off"] }).await;
    let own = daemon.dir.join("data/slots/tester");
    let at = |name: &str| own.join(name).to_str().unwrap().to_string();
    let (given, ran, up) = (at("given"), at("ran"), at("up"));
    let env = format!("%PATH% %{}%", brand::env_var("TURN_BIN"));
    let starts = format!("\"$0\" up --data '{}' --listen invalid > '{up}' 2>&1", at("another"));
    let (address, cli) = (hold.address(), "${ turn.cli_path }");
    let words = [
        &["swallow", "write", &given, cli, "append", &given, &env, "held", &address, "before"][..],
        &["run", "(", cli, "measure", "x", "--", STANDIN, "write", &ran, "ran", ")"],
        &["run", "(", "/bin/sh", "-c", &starts, cli, ")"],
        &["held", &address, "after", "say", "{\"text\":\"finished\"}"],
    ];
    let full = ["--permission", "full", "--command", "make lint", "--outlives"];
    begun(&daemon, &words.concat(), &full).await;
    let before = hold.came().await;
    assert_eq!(before.who, "before");
    daemon.stop().await;
    before.go().await;
    let after = hold.came().await;
    assert_eq!(after.who, "after");

    let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();
    // What it measures runs, and a factory is started as far as its own flags let it.
    assert_eq!(read(&ran), "ran\n");
    let up = read(&up);
    assert!(up.contains("`invalid` is not an address"), "{up}");
    // It has the installed one, first on its PATH too, and nothing beside it that would hold it.
    let given = read(&given);
    assert!(!given.contains(".turn-bin"), "{given}");
    let client = std::fs::canonicalize(given.lines().next().unwrap()).unwrap();
    assert_eq!(client, std::fs::canonicalize(crate::BINARY).unwrap());
    drop(after);
}

#[cfg(unix)]
async fn play_launches(walled: bool, held: bool) {
    use crate::{STANDIN, daemon::Daemon, soon};
    use serde_json::json;
    let mut daemon =
        Daemon::start_told("serve", None, None, if walled { &[] } else { &["--walls", "off"] }).await;
    let hit = daemon.dir.join("data/slots/tester/ran");
    let file = hit.to_str().unwrap();
    let mut words = vec!["swallow".to_owned()];
    for name in ["URL", "TOKEN_FILE", "SLOT", "TURN_BIN"] {
        words.extend(["unset".into(), brand::env_var(name)]);
    }
    for op in ["write", "append"] {
        words.extend(
            ["run", "(", "${ turn.cli_path }", "measure", "probe", "--", STANDIN, op, file, op, ")"]
                .map(String::from),
        );
    }
    // A build of the command line made where the agent works is started by a command its slot names, and is that
    // command's: what a named `cargo test` starts is not asked about.
    let (built, by_built) =
        (daemon.dir.join("data/slots/tester/built"), daemon.dir.join("data/slots/tester/by"));
    if walled {
        std::fs::create_dir_all(built.parent().unwrap()).unwrap();
        std::fs::copy(crate::BINARY, &built).unwrap();
        let (built, by) = (built.to_str().unwrap(), by_built.to_str().unwrap());
        words.extend(
            ["run", "(", built, "measure", "probe", "--", STANDIN, "write", by, "built", ")"]
                .map(String::from),
        );
    }
    words.extend(["say".into(), json!({"text":"finished"}).to_string()]);
    daemon.run(&["package", "add", &package(&daemon, &words, held)]).await.ok();
    daemon.run(&["channel", "create", "checks"]).await.ok();
    let cli = daemon.dir.join("data/slots/.turns/tester/.turn-bin").join(brand::CLI);
    let modes = if !held {
        vec![("edit", "write\nappend\n")]
    } else if walled {
        vec![("edit", "append\n")]
    } else {
        vec![("full", "write\nappend\n"), ("read", ""), ("edit", "append\n")]
    };
    for (mode, expected) in modes {
        let prefix = format!("{STANDIN} append");
        let mut add = vec![
            "agent",
            "add",
            "tester",
            "--adapter",
            "holder",
            "--model",
            "basic",
            "--channel",
            "checks",
            "--permission",
            mode,
            "--scope",
            "emit:build.ran.shop",
        ];
        if held {
            add.extend(["--command", &prefix]);
        }
        daemon.run(&add).await.ok();
        daemon.run(&["post", "checks", &format!("@tester check {mode}")]).await.ok();
        soon("tester to answer", async {
            loop {
                let said = daemon.run(&["agent", "turns", "tester", "--json"]).await.ok();
                let turns: serde_json::Value = serde_json::from_str(&said).unwrap();
                let latest = &turns["turns"][0];
                if latest["prompt"].as_str().is_some_and(|s| s.contains(&format!("check {mode}")))
                    && matches!(latest["status"].as_str(), Some("done" | "failed"))
                {
                    assert_eq!(latest["reply"], "finished", "{latest}");
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert_eq!(std::fs::read_to_string(&hit).unwrap_or_default(), expected, "{mode}");
        if hit.exists() {
            std::fs::remove_file(&hit).unwrap();
        }
        assert_eq!(
            std::fs::read_to_string(&by_built).unwrap_or_default(),
            if walled { "built\n" } else { "" }
        );
        if walled || !held {
            daemon.stop().await;
            return;
        }
        if mode == "full" {
            continue;
        }
        play_done_here(&cli, &daemon.dir).await;
        if mode == "read" {
            continue;
        }
        daemon.run(&["project", "create", "--bare", "Shop"]).await.ok();
        let measured = tokio::process::Command::new(&cli)
            .env_clear()
            .env(brand::env_var("TOKEN_FILE"), daemon.dir.join("data/slots/tester/token"))
            .env(brand::env_var("URL"), &daemon.url)
            .args(["measure", "named-check", "--project", "shop", "--", STANDIN, "append", file, "measured"])
            .output()
            .await
            .unwrap();
        assert!(measured.status.success(), "{measured:?}");
        assert_eq!(std::fs::read_to_string(&hit).unwrap(), "measured\n");
        std::fs::remove_file(&hit).unwrap();
        let events = daemon.run(&["events", "--topics", "build.ran.shop", "--json"]).await.ok();
        assert!(events.contains("named-check"), "{events} {measured:?}");
        for args in [
            vec!["--url", "http://127.0.0.1:1", "measure", "x", "--", STANDIN, "write", file, "bad"],
            vec!["--profile", "elsewhere", "measure", "x", "--", "sh", "-c", "exit 0"],
            vec![hosting::wrapped::WRAPS],
        ] {
            let output = tokio::process::Command::new(&cli)
                .env_clear()
                .env(brand::env_var("SLOT"), "other")
                .args(&args)
                .output()
                .await
                .unwrap();
            let err = String::from_utf8_lossy(&output.stderr);
            // It names the command, says what of the slot stands in the way, and where to ask.
            let why = match args.iter().position(|word| *word == "--") {
                Some(at) => format!("slot does not name `{}`", args[at + 1..].join(" ")),
                None => format!("slot does not let you run `{} {}`", brand::CLI, args[0]),
            };
            assert!(
                !output.status.success() && err.contains(&why) && err.contains("Ask a person on the card"),
                "{args:?}: {err}"
            );
            assert!(!hit.exists());
        }
    }
    // The last was on `edit`: with the factory stopped, what it was started with holds it still.
    daemon.stop().await;
    let output = tokio::process::Command::new(cli)
        .env_clear()
        .args(["measure", "probe", "--", STANDIN, "write", file, "bad"])
        .output()
        .await
        .unwrap();
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success() && !hit.exists() && err.contains("try again in a moment"), "{err}");
}

/// Every command that does something here and asks no daemon, refused to a held agent by the client it was given; and
/// the help of each, which starts nothing and is anybody's.
#[cfg(unix)]
async fn play_done_here(cli: &std::path::Path, dir: &std::path::Path) {
    let run = async |args: &[&str]| {
        let mut started = tokio::process::Command::new(cli);
        started.args(args).current_dir(dir).env_clear().env("HOME", dir).stdin(std::process::Stdio::null());
        crate::soon(&args.join(" "), started.kill_on_drop(true).output()).await.unwrap()
    };
    // The one that writes files here with nothing more said, first: with it let by, there they are.
    let pages = dir.join("pages");
    let written = run(&["docs", "export", pages.to_str().unwrap()]).await;
    assert!(!written.status.success() && !pages.exists(), "{written:?}");

    let sorts =
        [("site", &["serve", "."][..]), ("store", &["serve", "--db", "kept.db"]), ("resource", &["x"])];
    for held in manual::held::HELD {
        let words: Vec<&str> = held.split(' ').collect();
        let more = sorts.iter().find(|(name, _)| *name == words[0]).map_or(&[][..], |(_, more)| *more);
        // One that is let by after all ends here: that is no address, and no name.
        let ends = if held.starts_with("agent") { vec!["x/y"] } else { vec!["--listen", "invalid"] };
        let args = [&words[..], more, &ends].concat();
        let refused = run(&args).await;
        let err = String::from_utf8_lossy(&refused.stderr);
        let why = format!("slot does not let you run `{} {held}`", brand::CLI);
        assert!(
            !refused.status.success() && err.contains(&why) && err.contains("Ask a person on the card"),
            "{args:?}: {err}"
        );
        let named: Vec<&str> = words.iter().copied().filter(|word| !word.starts_with("--")).collect();
        let helped = run(&[&named[..], &["--help"]].concat()).await;
        if ["up", "serve"].contains(held) {
            // These two print no help of their own: asked for it, they start.
            assert!(String::from_utf8_lossy(&helped.stderr).contains(&why), "{helped:?}");
        } else {
            let said = String::from_utf8_lossy(&helped.stdout);
            assert!(helped.stderr.is_empty() && said.contains(brand::CLI), "{held}: {helped:?}");
        }
    }
    assert!(!dir.join("kept.db").exists());
}
