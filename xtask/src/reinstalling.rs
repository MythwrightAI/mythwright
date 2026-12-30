//! `cargo xtask reinstall`: the program installed again and the daemon
//! started again while agents work behind walls and a card's round is
//! mid-way, and every agent's client working throughout.
//!
//! Everything is a factory of its own under `target/xtask/reinstall/`
//! (or `--at DIR`): a home, the program installed in it where an install
//! puts it in anybody's (`.local/lib/<id>`, `.local/bin`), data, on an
//! address of its own, every command given `--url`. Nothing is put in
//! anybody's real home, and no agent's program is run: the agents are a
//! stand-in, a script that asks the factory who it is with the client its
//! wall shows it (`mw whoami`), waits to be let go at a pipe in its own
//! home, asks again, and answers as a worker, a reviewer or anybody.
//!
//! The play, as the coordinator of a factory in use would do it:
//!
//! 1. the program installed (`cargo xtask install --to --bin`), and its
//!    daemon started from that copy with walls held (`mw up`);
//! 2. an agent in a channel asked something and let go, as one at work
//!    has been: its wall left in its home the empty file it showed the
//!    program over; then a card made ready, whose round is mid-way with
//!    its worker's turn in hand, and another agent asked something: both
//!    waiting, behind walls, programs that outlive the daemon;
//! 3. the program installed again, over the one the daemon runs: the
//!    daemon's program is then a file that is not there (`(deleted)`);
//! 4. the first agent asked again now, before any restart: what once
//!    found that empty file where its client was (2026-11-26);
//! 5. the daemon stopped and started again from the new copy;
//! 6. everybody let go: each turn is taken up, the card's round goes on
//!    through review to done, and every client asked answered.
//!
//! Its factory is of the size of one in use (card 862): beside the shop,
//! nine projects with their boards, fleets and eight pipelines that fill
//! tables each, and agents enough to be 33 in all. The start of step 5 is
//! held to `[start]` of `build-budget.toml`: how long until it answered,
//! until it had taken up everything, and the most memory the daemon held
//! by then, each phase of it said as the daemon says it.
//!
//! With `--from PROGRAM` it is an upgrade: step 1 begins with that program
//! (`factory`, in the folder of an installed copy), and step 3 installs what
//! is built here over it.
//!
//! Linux only: walls are held by bubblewrap, and the stand-ins wait at
//! named pipes.

use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use xtask::json::Json;

use crate::repo::Repo;

const PATH: &str = "/usr/local/bin:/usr/bin:/bin";
/// What opening a pipe without waiting for its reader is asked with
/// (`O_NONBLOCK`, the same on every Linux this runs on).
const WITHOUT_WAITING: i32 = 0o4000;

/// The factory the play runs, and how to speak to it.
struct Play {
    at: PathBuf,
    cli: String,
    url: String,
    daemon: Option<Child>,
}

impl Drop for Play {
    /// However the play ends: whoever waits is let go, and the daemon is
    /// asked to stop, and ended by its own number if it does not.
    fn drop(&mut self) {
        let _ = self.let_go();
        self.down();
    }
}

pub fn run(repo: &Repo, args: &[String]) -> Result<(), String> {
    let value = |flag: &str| args.iter().position(|arg| arg == flag).and_then(|at| args.get(at + 1));
    let profile = value("--profile").map_or("dev", String::as_str);
    let at = value("--at").map_or_else(|| repo.root.join("target/xtask/reinstall"), PathBuf::from);
    if !Path::new("/usr/bin/bwrap").is_file() {
        return Err(
            "the play holds walls, which bubblewrap holds (`/usr/bin/bwrap`), and it is not here".into()
        );
    }
    if !args.iter().any(|arg| arg == "--no-build") {
        crate::install::run("cargo", &["build", "--profile", profile, "-p", "cli"], &repo.root)?;
    }
    let cli = repo.brand("cli").ok_or("brand.toml has no `cli`")?;
    let id = repo.brand("id").unwrap_or_else(|| cli.clone());
    let prefix = repo.brand("env_prefix").ok_or("brand.toml has no `env_prefix`")?;
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join("home")).map_err(|err| format!("could not make the home: {err}"))?;
    let at = crate::install::whole(&at).map_err(|err| err.to_string())?;
    std::fs::write(
        at.join("home/.gitconfig"),
        "[user]\n\tname = Play\n\temail = play@example.invalid\n[init]\n\tdefaultBranch = main\n",
    )
    .map_err(|err| format!("could not write the home's git settings: {err}"))?;
    let standin = at.join("standin.sh");
    std::fs::write(&standin, standin_script(&cli, &prefix)).map_err(|err| err.to_string())?;
    std::fs::set_permissions(&standin, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .map_err(|err| err.to_string())?;

    // Where an install puts it in a home, the scratch one: a wall shows an
    // agent a home of its own in its place, and the program over it.
    let (lib, bin) = (at.join("home/.local/lib").join(&id), at.join("home/.local/bin"));
    let install = || {
        let (lib, bin) = (lib.display().to_string(), bin.display().to_string());
        let args: Vec<String> =
            ["--no-build", "--profile", profile, "--to", &lib, "--bin", &bin].map(String::from).to_vec();
        crate::install::run_install(repo, &args)
    };
    say("1. installed, and the daemon started from the copy, holding walls");
    install()?;
    if let Some(older) = value("--from") {
        crate::install::copy_to(Path::new(older), &lib.join("factory"))
            .map_err(|err| format!("could not begin with {older}: {err}"))?;
        println!("   begun with {older}, and not with what is built here");
    }
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|probe| probe.local_addr())
        .map_err(|err| format!("could not find a free port: {err}"))?
        .port();
    let mut play = Play {
        at: at.clone(),
        cli: bin.join(&cli).display().to_string(),
        url: format!("http://127.0.0.1:{port}"),
        daemon: None,
    };
    play.up(&standin)?;

    say("2. a card's round and an agent in a channel mid-way, behind walls");
    play.cli(&["project", "create", "Shop"])?;
    play.cli(&["apply", "std/board", "--project", "shop"])?;
    play.cli(&["fleet", "init", "shop"])?;
    play.cli(&["apply", "fleet", "--project", "shop"])?;
    let rows = play.cli(&["record", "list", "shop", "agents"])?;
    for role in ["worker", "reviewer"] {
        let row = rows
            .get("records")
            .list()
            .iter()
            .find(|row| row.get("data").get("role").text() == Some(role))
            .and_then(|row| row.get("id").text().map(str::to_string))
            .ok_or_else(|| format!("the fleet has no row for its {role}s"))?;
        play.cli(&["record", "set", &row, "adapter=standin", "outlives=on", "count=1"])?;
    }
    play.cli(&["channel", "create", "lab"])?;
    for agent in ["helper", "late"] {
        play.cli(&["agent", "add", agent, "--adapter", "standin", "--channel", "lab", "--outlives"])?;
    }
    grown(&play)?;
    play.until("the fleet's worker and reviewer to be there", 120, || {
        play.cli(&["agent", "list"]).is_ok_and(|said| {
            let names: Vec<String> = said
                .get("agents")
                .list()
                .iter()
                .filter_map(|a| a.get("name").text().map(String::from))
                .collect();
            ["shop-worker-", "shop-reviewer-"]
                .iter()
                .all(|role| names.iter().any(|name| name.starts_with(role)))
        })
    })?;
    // One agent has had a turn before, as an agent at work has: its wall
    // left in its home the file it showed the program over.
    play.cli(&["post", "lab", "@late are you there?"])?;
    play.waiting(&["late"])?;
    play.let_go()?;
    play.until("its first turn to end", 60, || !play.marks("after.late").is_empty())?;
    let card =
        play.cli(&["board", "add", "shop", "Play card", "--body", "Add a line.", "--status", "ready"])?;
    let card = card.get("id").text().ok_or("the card was added with no id")?.to_string();
    play.cli(&["post", "lab", "@helper what do you see?"])?;
    play.waiting(&["shop-worker-", "helper"])?;

    say("3. installed again over the program the daemon runs");
    install()?;
    let pid = play.daemon.as_ref().map(Child::id).unwrap_or_default();
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).map_err(|err| err.to_string())?;
    println!("   the running `{cli} up` is now, as the system names it: {}", exe.display());

    say("4. the agent that worked before asked again, before the daemon is started again");
    play.cli(&["post", "lab", "@late and you?"])?;
    play.waiting(&["late"])?;

    say("5. the daemon stopped and started again from the new copy");
    play.down();
    play.up(&standin)?;
    let start = play.started()?;

    say("6. everybody let go");
    let began = Instant::now();
    loop {
        play.let_go()?;
        let board = play.cli(&["board", "shop"])?;
        let status = board
            .get("items")
            .list()
            .iter()
            .find(|item| item.get("id").text() == Some(card.as_str()))
            .and_then(|item| item.get("status").text().map(str::to_string))
            .unwrap_or_default();
        let answered = play.marks("after.").len();
        if status == "done" && answered >= 5 {
            println!("   {card} is done, after {:.0} s", began.elapsed().as_secs_f64());
            break;
        }
        if began.elapsed() > Duration::from_secs(300) {
            return Err(format!(
                "{card} is `{status}` and {answered} turns answered, five minutes after the restart"
            ));
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    play.until("every turn to have ended", 60, || play.marks("go.").is_empty())?;

    let mut failed = Vec::new();
    for (name, said) in play.marks("before.").into_iter().chain(play.marks("after.")) {
        println!("   {name}: {}", said.trim());
        if said.trim() != "ok" {
            failed.push(name);
        }
    }
    // An event a line.
    let started = play.said(&["events", "--topics", "agent.turn.started", "--limit", "100"])?;
    let taken_up = started
        .lines()
        .filter_map(|line| Json::read(line).ok())
        .filter(|event| event.get("data").get("taken_up") == &Json::Bool(true))
        .count();
    println!("   turns taken up by the daemon started again: {taken_up}");
    if !failed.is_empty() {
        return Err(format!("an agent's client did not answer: {}", failed.join(", ")));
    }
    if taken_up < 3 {
        return Err(format!("three turns were in hand at the restart and {taken_up} were taken up"));
    }
    held_to_budget(repo, &start)?;
    println!(
        "\nthe play passed: installed and started again mid-turn, every client answered; it is in {}",
        at.display()
    );
    Ok(())
}

/// Projects beside the shop, each with its board, fleet and pipelines.
const PROJECTS: usize = 9;
/// Pipelines that fill a table, in each of them.
const PIPELINES: usize = 8;
/// Agents in all, as a factory in use has them.
const AGENTS: usize = 33;

/// The factory grown to the size of one in use (card 862).
fn grown(play: &Play) -> Result<(), String> {
    say("2b. grown to the size of a factory in use");
    for n in 1..=PROJECTS {
        let project = format!("p{n}");
        play.cli(&["project", "create", &project])?;
        play.cli(&["apply", "std/board", "--project", &project])?;
        play.cli(&["fleet", "init", &project])?;
        play.cli(&["apply", "fleet", "--project", &project])?;
        for k in 1..=PIPELINES {
            let contract = play.at.join("fill.toml");
            let text = format!(
                "name = \"Fill {k}\"\nfills = \"fill-{k}\"\n\n[source]\nkind = \"event\"\ntopic = \"{project}.thing{k}\"\n\n\
                 [[fields]]\nfrom = \"title\"\nto = \"title\"\nkind = \"text\"\n"
            );
            std::fs::write(&contract, text).map_err(|err| err.to_string())?;
            play.cli(&["pipeline", "set", &project, &contract.display().to_string()])?;
        }
    }
    let had = play.cli(&["agent", "list"])?.get("agents").list().len();
    for n in had..AGENTS {
        play.cli(&["agent", "add", &format!("a{n}"), "--adapter", "standin", "--channel", "lab"])?;
    }
    let instances = play.cli(&["processes", "--limit", "5000"])?.get("instances").list().len();
    println!("   {} projects, {AGENTS} agents, {instances} live instances", PROJECTS + 1);
    Ok(())
}

/// What a start came to: to its first answer and to everything taken up,
/// in ms, the most memory the daemon held by then, in MB, and what it said.
struct Start {
    answered_ms: f64,
    taken_up_ms: f64,
    peak_mb: f64,
    says: String,
}

/// Holds a start to `[start]` of `build-budget.toml`.
fn held_to_budget(repo: &Repo, start: &Start) -> Result<(), String> {
    let budget = repo.read("build-budget.toml").ok_or("build-budget.toml is missing")?;
    let most = |key: &str| -> Result<f64, String> {
        crate::repo::brand_value(&budget, key).and_then(|value| value.parse().ok()).ok_or_else(|| {
            format!("build-budget.toml says nothing of `{key}` under [start]: say what it may be, and why")
        })
    };
    let over: Vec<String> = [
        ("start_answered_ms", start.answered_ms),
        ("start_taken_up_ms", start.taken_up_ms),
        ("start_peak_mb", start.peak_mb),
    ]
    .into_iter()
    .map(|(key, was)| most(key).map(|most| (key, was, most)))
    .collect::<Result<Vec<_>, String>>()?
    .into_iter()
    .filter(|(_, was, most)| was > most)
    .map(|(key, was, most)| format!("{key} {was:.0}, at most {most:.0}"))
    .collect();
    if !over.is_empty() {
        return Err(format!(
            "the start after the install took more than a start may (build-budget.toml, [start]): {}. {}",
            over.join("; "),
            start.says
        ));
    }
    Ok(())
}

fn say(step: &str) {
    println!("\nreinstall: {step}");
}

/// The stand-in agent, as a script of the system's shell.
fn standin_script(cli: &str, prefix: &str) -> String {
    format!(
        r#"#!/bin/sh
# A stand-in agent for `cargo xtask reinstall`: no model, no agent's program.
cat > /dev/null
# Behind a wall every program is the first of its own: the time tells turns apart.
d="$HOME/play"; n="${{{prefix}_SLOT}}.$(date +%s%N)"
mkdir -p "$d"
asked() {{ if {cli} whoami > /dev/null 2>> "$d/said.$n"; then echo ok; else echo failed; fi; }}
mkfifo "$d/go.$n"
asked > "$d/.before.$n" && mv "$d/.before.$n" "$d/before.$n"
read word < "$d/go.$n"
asked > "$d/.after.$n" && mv "$d/.after.$n" "$d/after.$n"
rm -f "$d/go.$n"
case "${{{prefix}_SLOT}}" in
  *reviewer*) echo "It does what the card asks."; echo "DECISION: approve" ;;
  *worker*) echo played >> played.txt; echo "I wrote played.txt."; echo "DECISION: done" ;;
  *) echo "My client answered." ;;
esac
"#
    )
}

impl Play {
    /// `mw up` from the installed copy, holding walls, with the stand-in
    /// as a command agents run on; once it answers.
    fn up(&mut self, standin: &Path) -> Result<(), String> {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.at.join("daemon.log"))
            .map_err(|err| format!("could not open the daemon's log: {err}"))?;
        let listen = self.url.trim_start_matches("http://").to_string();
        let child = Command::new(&self.cli)
            .args(["up", "--data"])
            .arg(self.at.join("data"))
            .args(["--listen", &listen, "--command"])
            .arg(format!("standin={}", standin.display()))
            .current_dir(&self.at)
            .env_clear()
            .env("PATH", PATH)
            .env("HOME", self.at.join("home"))
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(|err| err.to_string())?)
            .stderr(log)
            .spawn()
            .map_err(|err| format!("could not start {}: {err}", self.cli))?;
        self.daemon = Some(child);
        // Once it answers whoever it signed in as it started.
        self.until("the daemon to answer", 60, || self.cli(&["whoami"]).is_ok())
    }

    /// What the start that has just answered came to, once it has taken up
    /// everything: as `/api/meta` says it (`started`), and the most memory
    /// the daemon (`up`'s `serve`) held, from the system.
    fn started(&self) -> Result<Start, String> {
        self.until("the daemon to have taken up what it was doing", 300, || {
            self.meta().is_ok_and(|meta| meta.get("started").get("taken_up_ms").number().is_some())
        })?;
        let meta = self.meta()?;
        let started = meta.get("started");
        let number =
            |key: &str| started.get(key).number().ok_or(format!("the start said no `{key}`: {started}"));
        let up = self.daemon.as_ref().map(Child::id).unwrap_or_default();
        let serve = std::fs::read_to_string(format!("/proc/{up}/task/{up}/children")).unwrap_or_default();
        let serve = serve.split_whitespace().next().unwrap_or_default().to_string();
        let status = std::fs::read_to_string(format!("/proc/{serve}/status")).unwrap_or_default();
        let peak_kb = status
            .lines()
            .find_map(|line| line.strip_prefix("VmHWM:"))
            .and_then(|kb| kb.trim().trim_end_matches("kB").trim().parse::<f64>().ok())
            .ok_or("the daemon's peak memory could not be read from the system")?;
        let start = Start {
            answered_ms: number("answered_ms")?,
            taken_up_ms: number("taken_up_ms")?,
            peak_mb: peak_kb / 1024.0,
            says: started.get("says").text().unwrap_or_default().to_string(),
        };
        println!("   {} The daemon held {:.0} MB at most.", start.says, start.peak_mb);
        Ok(start)
    }

    /// What `/api/meta` says, which asks nobody to be signed in.
    fn meta(&self) -> Result<Json, String> {
        use std::io::{Read, Write};
        let at = self.url.trim_start_matches("http://");
        let asked = |err: std::io::Error| format!("could not ask {at} for /api/meta: {err}");
        let mut stream = std::net::TcpStream::connect(at).map_err(asked)?;
        stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(asked)?;
        write!(stream, "GET /api/meta HTTP/1.0\r\nHost: {at}\r\n\r\n").map_err(asked)?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer).map_err(asked)?;
        let body = answer.split_once("\r\n\r\n").map(|(_, body)| body).unwrap_or_default();
        Json::read(body.trim())
    }

    /// Asked to stop, and waited for; ended by its own number after a minute.
    fn down(&mut self) {
        let Some(mut daemon) = self.daemon.take() else { return };
        let _ = self.cli(&["down"]);
        let until = Instant::now() + Duration::from_secs(60);
        while Instant::now() < until {
            if let Ok(Some(_)) = daemon.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        println!("reinstall: the daemon did not stop within a minute of `down`, and was ended");
        let _ = daemon.kill();
        let _ = daemon.wait();
    }

    fn cli(&self, args: &[&str]) -> Result<Json, String> {
        let out = self.said(args)?;
        Ok(Json::read(out.trim()).unwrap_or(Json::Null))
    }

    /// What the command line answered, as text.
    fn said(&self, args: &[&str]) -> Result<String, String> {
        let done = Command::new(&self.cli)
            .args(args)
            .args(["--url", &self.url, "--json"])
            .current_dir(&self.at)
            .env_clear()
            .env("PATH", PATH)
            .env("HOME", self.at.join("home"))
            .stdin(Stdio::null())
            .output()
            .map_err(|err| format!("could not run {}: {err}", self.cli))?;
        let out = String::from_utf8_lossy(&done.stdout);
        if !done.status.success() {
            let err = String::from_utf8_lossy(&done.stderr);
            return Err(format!("`{}` failed: {}{}", args.join(" "), out.trim(), err.trim()));
        }
        Ok(out.into_owned())
    }

    fn until(&self, what: &str, within_s: u64, mut so: impl FnMut() -> bool) -> Result<(), String> {
        let until = Instant::now() + Duration::from_secs(within_s);
        while !so() {
            if Instant::now() > until {
                return Err(format!("waited {within_s} s for {what}"));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    /// What the stand-ins left in their homes whose names begin `kind`,
    /// each by its name and with what it says.
    fn marks(&self, kind: &str) -> Vec<(String, String)> {
        let mut found = Vec::new();
        let slots = std::fs::read_dir(self.at.join("data/slots")).into_iter().flatten().flatten();
        for slot in slots {
            let marks = std::fs::read_dir(slot.path().join("home/play")).into_iter().flatten().flatten();
            for mark in marks {
                let name = mark.file_name().to_string_lossy().into_owned();
                if name.starts_with(kind) {
                    found.push((name, std::fs::read_to_string(mark.path()).unwrap_or_default()));
                }
            }
        }
        found.sort();
        found
    }

    /// Waits until an agent whose name begins with each of `names` has
    /// asked its client and waits to be let go; says what its client said.
    fn waiting(&self, names: &[&str]) -> Result<(), String> {
        let answered: Vec<String> = self.marks("after.").into_iter().map(|(mark, _)| mark).collect();
        let waits = |name: &str| -> Vec<(String, String)> {
            let marks = self.marks(&format!("before.{name}"));
            marks
                .into_iter()
                .filter(|(mark, _)| !answered.contains(&mark.replacen("before.", "after.", 1)))
                .collect()
        };
        self.until(&format!("{} to be waiting", names.join(" and ")), 120, || {
            names.iter().all(|name| !waits(name).is_empty())
        })?;
        for name in names {
            for (mark, said) in waits(name) {
                println!("   {mark}: its client answered: {}", said.trim());
            }
        }
        Ok(())
    }

    /// Lets go every stand-in waiting at its pipe; one whose pipe has
    /// nobody reading it yet is let go next time.
    fn let_go(&self) -> Result<(), String> {
        let slots = std::fs::read_dir(self.at.join("data/slots")).into_iter().flatten().flatten();
        for slot in slots {
            let pipes = std::fs::read_dir(slot.path().join("home/play")).into_iter().flatten().flatten();
            for pipe in pipes.filter(|pipe| pipe.file_name().to_string_lossy().starts_with("go.")) {
                let opened =
                    std::fs::OpenOptions::new().write(true).custom_flags(WITHOUT_WAITING).open(pipe.path());
                if let Ok(mut opened) = opened {
                    let _ = std::io::Write::write_all(&mut opened, b"go\n");
                }
            }
        }
        Ok(())
    }
}
