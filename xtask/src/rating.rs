//! `cargo xtask rate`: the built program carrying cards at a sustained
//! rate, many at once, and what that cost the daemon.
//!
//! Each step is a factory of its own under `target/rate/`, with a home,
//! data and a project of its own, on an address of its own: the program
//! built here (`--profile`, `release` by default), started as a daemon
//! with stand-in agents (`cli-standin`, the suites' stand-in, no model and
//! no agent's program), its project a git repository of a size a team's
//! would be (`--files`, with `--history` commits behind it). Cards are
//! added ready at the step's rate for its span, and each goes the whole
//! way: a worker changes a file on the card's branch, a reviewer approves
//! it, its branch is merged into the project's, and a command laid in
//! after the merge (a row of `segments`) says so. Workers are held for as
//! long as keeps the step's number of cards in flight, and let go by this
//! program; what each card took beyond its agents' time is the factory's
//! own share. What is counted is in `xtask::rate`.
//!
//! With `--laid N`, N cards are laid ready before the step's workers are
//! there, and the workers then given: the working stage looks at a column
//! of N cards as its role comes to have somebody, and each is to be said
//! due, worked (let go at once), reviewed and merged. They are counted
//! apart, and the step's clock and its cards begin once they are laid.
//!
//! The daemon is sampled each second from `/proc`: processor, memory,
//! threads, and what its own threads wrote (`/proc/<pid>/task/*/io`;
//! `/proc/<pid>/io` also holds what the programs it started wrote once
//! they ended, git among them, and is kept beside it). A step stops early
//! where the disk would fill: when the disk is past `DISK_FULLEST` or
//! the step's own folder holds more than `--most-gb` (its data, its
//! repository, and a checkout for each card's place under `.lanes`, which
//! are counted and not walked: a thousand of them are a million files).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime};

use xtask::json::{Json, quoted};
use xtask::rate::{self, Card, Sample, Step, Summary, Threads};

use crate::repo::Repo;

const PATH: &str = "/usr/local/bin:/usr/bin:/bin";
/// How full the disk may be before a step is stopped, in hundredths.
const DISK_FULLEST: u64 = 92;
/// How many cards may be waiting for their adding to answer at once
/// before the pace waits for them: past it the factory is not taking
/// cards at the rate, which the step says.
const ADDING_AT_ONCE: usize = 64;

struct Options {
    steps: Vec<Step>,
    span_s: f64,
    files: usize,
    history: usize,
    profile: String,
    out: Option<PathBuf>,
    most_gb: f64,
    keep: bool,
    laid: usize,
}

fn options(args: &[String]) -> Result<Options, String> {
    let value = |name: &str| args.iter().position(|arg| arg == name).and_then(|at| args.get(at + 1)).cloned();
    let number = |name: &str, default: f64| -> Result<f64, String> {
        value(name)
            .map_or(Ok(default), |said| said.parse().map_err(|_| format!("`{name} {said}` is not a number")))
    };
    Ok(Options {
        steps: rate::steps(&value("--steps").unwrap_or_else(|| rate::BASELINE.to_string()))?,
        span_s: rate::seconds(&value("--span").unwrap_or_else(|| "10m".to_string()))?,
        files: number("--files", 1000.0)? as usize,
        history: number("--history", 300.0)? as usize,
        profile: value("--profile").unwrap_or_else(|| "release".to_string()),
        out: value("--out").map(PathBuf::from),
        most_gb: number("--most-gb", 8.0)?,
        keep: args.iter().any(|arg| arg == "--keep"),
        laid: number("--laid", 0.0)? as usize,
    })
}

pub fn run(repo: &Repo, args: &[String]) -> Result<(), String> {
    let options = options(args)?;
    for step in &options.steps {
        if step.least_span() > options.span_s {
            return Err(format!(
                "{} holds its agents {:.0} s, so a span of {:.0} s leaves no steady time to read: give it at least \
                 `--span {:.0}`, or fewer cards in flight",
                step.name(),
                step.agent_s(),
                options.span_s,
                step.least_span().ceil()
            ));
        }
    }
    let programs = built(repo, &options.profile)?;
    let commit = git_out(&repo.root, &["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    let dirty = git_out(&repo.root, &["status", "--porcelain", "-uno"]).is_some_and(|said| !said.is_empty());
    let commit = if dirty { format!("{commit}+") } else { commit };
    let out =
        options.out.clone().unwrap_or_else(|| repo.root.join(format!("target/rate/rate-{commit}.json")));
    let place = repo.root.join("target/rate");
    let mut done: Vec<(Step, Summary, String)> = Vec::new();
    for (index, step) in options.steps.iter().enumerate() {
        let at = place.join(format!("step-{index}"));
        let _ = std::fs::remove_dir_all(&at);
        println!(
            "rate: {} for {:.0} s: agents held {:.0} s, {} workers, {} reviewers",
            step.name(),
            options.span_s,
            step.agent_s(),
            step.workers(),
            step.reviewers()
        );
        let taken = Taken::stepped(repo, &programs, &options, step, &at);
        let (summary, said) = match taken {
            Ok(taken) => taken,
            Err(why) => {
                println!("rate: {} failed: {why}", step.name());
                (
                    Summary { why_not: format!("failed: {why}"), ..Summary::default() },
                    format!("{{\"failed\": {}}}", quoted(&why)),
                )
            }
        };
        if !options.keep {
            let _ = std::fs::remove_dir_all(&at);
        }
        println!("rate: {}: {}", step.name(), summary.json());
        done.push((*step, summary, said));
        write_out(&out, &commit, &options, &done)?;
    }
    let rows: Vec<(Step, Summary)> = done.iter().map(|(step, summary, _)| (*step, summary.clone())).collect();
    println!("\n{}", rate::table(&rows));
    println!("rate: kept in {}", out.display());
    Ok(())
}

fn write_out(
    out: &Path,
    commit: &str,
    options: &Options,
    done: &[(Step, Summary, String)],
) -> Result<(), String> {
    let mut text = String::from("{\n");
    let when = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let _ = writeln!(text, "  \"commit\": {},", quoted(commit));
    let _ = writeln!(text, "  \"when_unix\": {when},");
    let _ = writeln!(text, "  \"profile\": {},", quoted(&options.profile));
    let _ = writeln!(text, "  \"span_s\": {:.0},", options.span_s);
    let _ = writeln!(
        text,
        "  \"repository\": {{\"files\": {}, \"commits\": {}}},",
        options.files,
        options.history + 1
    );
    let _ =
        writeln!(text, "  \"processors\": {},", std::thread::available_parallelism().map_or(0, usize::from));
    text.push_str("  \"steps\": [\n");
    for (index, (step, summary, said)) in done.iter().enumerate() {
        let _ = write!(
            text,
            "    {{\"rate\": {}, \"in_flight\": {}, \"agent_s\": {:.1}, \"workers\": {}, \"reviewers\": {},\n     \"summary\": {},\n     \"run\": {}}}{}\n",
            step.rate,
            step.in_flight,
            step.agent_s(),
            step.workers(),
            step.reviewers(),
            summary.json(),
            said,
            if index + 1 < done.len() { "," } else { "" }
        );
    }
    text.push_str("  ]\n}\n");
    if let Some(folder) = out.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|err| format!("could not make {}: {err}", folder.display()))?;
    }
    std::fs::write(out, text).map_err(|err| format!("could not write {}: {err}", out.display()))
}

/// The programs a step runs, built now: the daemon and the stand-in.
struct Programs {
    factory: PathBuf,
    standin: PathBuf,
}

fn built(repo: &Repo, profile: &str) -> Result<Programs, String> {
    println!("rate: building the daemon and the stand-in (--profile {profile})");
    let status = Command::new("cargo")
        .args(["build", "--profile", profile, "-p", "cli", "--bin", "factory", "--bin", "cli-standin"])
        .current_dir(&repo.root)
        .status()
        .map_err(|err| format!("could not run cargo: {err}"))?;
    if !status.success() {
        return Err(format!("cargo could not build the programs ({status})"));
    }
    let folder = repo.root.join("target").join(if profile == "dev" { "debug" } else { profile });
    Ok(Programs { factory: folder.join("factory"), standin: folder.join("cli-standin") })
}

fn git_out(at: &Path, args: &[&str]) -> Option<String> {
    let done = Command::new("git").args(args).current_dir(at).output().ok()?;
    done.status.success().then(|| String::from_utf8_lossy(&done.stdout).trim().to_string())
}

/// What is counted as a step runs, shared by the threads that count it.
struct Counted {
    began: Instant,
    /// Where the step's clock begins, in milliseconds after `began`: once
    /// the cards laid before it are laid and their workers are there.
    from_ms: AtomicUsize,
    /// The cards laid before the step, each with when it was merged.
    laid: Mutex<HashMap<String, Option<f64>>>,
    cards: Mutex<HashMap<String, Card>>,
    /// Set as the step ends: every agent held is let go.
    ending: Mutex<bool>,
    woken: Condvar,
    work_s: f64,
}

impl Counted {
    fn now(&self) -> f64 {
        self.began.elapsed().as_secs_f64() - self.from_ms.load(Ordering::Relaxed) as f64 / 1000.0
    }

    /// The step's clock begins now.
    fn begin(&self) {
        self.from_ms.store(self.began.elapsed().as_millis() as usize, Ordering::Relaxed);
    }

    fn is_laid(&self, card: &str) -> bool {
        self.laid.lock().is_ok_and(|laid| laid.contains_key(card))
    }

    fn card(&self, id: &str, change: impl FnOnce(&mut Card)) {
        if let Ok(mut cards) = self.cards.lock() {
            change(cards.entry(id.to_string()).or_default());
        }
    }

    /// Holds a stand-in until `for_s` has passed or the step ends, then
    /// lets it go.
    fn hold(&self, for_s: f64) {
        let until = Instant::now() + Duration::from_secs_f64(for_s);
        let Ok(mut ending) = self.ending.lock() else { return };
        while !*ending {
            let Some(left) = until.checked_duration_since(Instant::now()) else { break };
            match self.woken.wait_timeout(ending, left) {
                Ok((now, _)) => ending = now,
                Err(_) => return,
            }
        }
    }

    /// One stand-in's connection: a worker or reviewer says who it is and
    /// waits to be let go; the command after a merge says the card and
    /// waits for nothing.
    fn heard(&self, stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
        let mut line = String::new();
        let Ok(mut reader) = stream.try_clone().map(BufReader::new) else { return };
        if reader.read_line(&mut line).is_err() {
            return;
        }
        let said = line.trim();
        let now = self.now();
        let (kind, card) = said.split_once('-').unwrap_or((said, ""));
        match kind {
            // A card laid before the step is let go at once, and only its
            // merge is counted.
            "work" | "look" if self.is_laid(card) => {
                let mut stream = stream;
                let _ = stream.write_all(b"go\n");
                let _ = stream.shutdown(Shutdown::Both);
            }
            "merged" if self.is_laid(card) => {
                if let Ok(mut laid) = self.laid.lock() {
                    laid.insert(card.to_string(), Some(now));
                }
            }
            "work" | "look" => {
                let looking = kind == "look";
                self.card(card, |c| {
                    if looking { c.looked = Some((now, None)) } else { c.worked = Some((now, None)) }
                });
                if !looking {
                    self.hold(self.work_s);
                }
                let mut stream = stream;
                let _ = stream.write_all(b"go\n");
                let _ = stream.shutdown(Shutdown::Both);
                let then = self.now();
                self.card(card, |c| {
                    let at = if looking { &mut c.looked } else { &mut c.worked };
                    if let Some((from, _)) = *at {
                        *at = Some((from, Some(then)));
                    }
                });
            }
            "merged" => self.card(card, |c| c.merged = Some(now)),
            _ => {}
        }
    }
}

/// A step's factory: its daemon, where it is and how it is spoken to.
struct Taken {
    at: PathBuf,
    factory: PathBuf,
    url: String,
    home: PathBuf,
    daemon: Option<Child>,
}

impl Drop for Taken {
    fn drop(&mut self) {
        self.down();
    }
}

impl Taken {
    /// Runs one step whole and says what it came to, and what of the run
    /// is kept beside the summary (as JSON).
    fn stepped(
        repo: &Repo,
        programs: &Programs,
        options: &Options,
        step: &Step,
        at: &Path,
    ) -> Result<(Summary, String), String> {
        let home = at.join("home");
        let project = at.join("shop");
        for folder in [&home, &project] {
            std::fs::create_dir_all(folder)
                .map_err(|err| format!("could not make {}: {err}", folder.display()))?;
        }
        std::fs::write(
            home.join(".gitconfig"),
            "[user]\n\tname = Rate\n\temail = rate@example.invalid\n[init]\n\tdefaultBranch = main\n",
        )
        .map_err(|err| format!("could not write the home's git settings: {err}"))?;
        let began_laying = Instant::now();
        crate::rating_repo::lay_out(&project, &home, options.files, options.history)?;
        let laid_s = began_laying.elapsed().as_secs_f64();
        let checkout = on_disk(&project).saturating_sub(on_disk(&project.join(".git")));

        // Where the stand-ins say who they are and wait to be let go.
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|err| format!("could not listen: {err}"))?;
        let heard_at = listener.local_addr().map_err(|err| err.to_string())?;
        let standin = programs.standin.display().to_string();
        let script = |name: &str, words: &str| -> Result<PathBuf, String> {
            let file = at.join(format!("{name}.sh"));
            std::fs::write(&file, format!("#!/bin/sh\nexec {standin} swallow {words}\n"))
                .map_err(|err| format!("could not write {}: {err}", file.display()))?;
            std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .map_err(|err| format!("could not make {} a program: {err}", file.display()))?;
            Ok(file)
        };
        let worker = script(
            "worker",
            &format!(
                "held {heard_at} work-%:dir% append work-%:dir%.txt round say 'I wrote work-%:dir%.txt.' say 'DECISION: done'"
            ),
        )?;
        let reviewer = script(
            "reviewer",
            &format!("held {heard_at} look-%:dir% say 'It does what the card asks.' say 'DECISION: approve'"),
        )?;

        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|probe| probe.local_addr())
            .map_err(|err| format!("could not find a free port: {err}"))?
            .port();
        let mut taken = Taken {
            at: at.to_path_buf(),
            factory: programs.factory.clone(),
            url: format!("http://127.0.0.1:{port}"),
            home: home.clone(),
            daemon: None,
        };
        let log = std::fs::File::create(at.join("daemon.log"))
            .map_err(|err| format!("could not make the log: {err}"))?;
        let child = Command::new(&programs.factory)
            .args(["serve", "--data"])
            .arg(at.join("data"))
            .args(["--listen", &format!("127.0.0.1:{port}"), "--adapter", "builtin", "--walls", "off"])
            .arg("--command")
            .arg(format!("worker={}", worker.display()))
            .arg("--command")
            .arg(format!("reviewer={}", reviewer.display()))
            .current_dir(&repo.root)
            .env_clear()
            .env("PATH", PATH)
            .env("HOME", &home)
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(|err| err.to_string())?)
            .stderr(log)
            .process_group(0)
            .spawn()
            .map_err(|err| format!("could not start {}: {err}", programs.factory.display()))?;
        let pid = child.id();
        taken.daemon = Some(child);
        taken.until("the daemon to answer", 30.0, || taken.cli(&["status"]).is_ok())?;

        let began_setting = Instant::now();
        taken.set_up(step, &project, &standin, heard_at.to_string(), options.laid > 0)?;
        let set_up_s = began_setting.elapsed().as_secs_f64();
        println!(
            "rate: set up in {set_up_s:.1} s (repository laid out in {laid_s:.1} s, {:.1} MB a checkout)",
            checkout as f64 / 1e6
        );

        let counted = Arc::new(Counted {
            began: Instant::now(),
            from_ms: AtomicUsize::new(0),
            laid: Mutex::new(HashMap::new()),
            cards: Mutex::new(HashMap::new()),
            ending: Mutex::new(false),
            woken: Condvar::new(),
            work_s: step.agent_s(),
        });
        let listening = {
            let counted = Arc::clone(&counted);
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    if counted.ending.lock().map_or(true, |ending| *ending) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let counted = Arc::clone(&counted);
                    let _ = std::thread::Builder::new()
                        .stack_size(64 * 1024)
                        .spawn(move || counted.heard(stream));
                }
            })
        };
        let stop = Arc::new(AtomicBool::new(false));
        let stopped_why = Arc::new(Mutex::new(String::new()));
        let samples = Arc::new(Mutex::new(Vec::<(Sample, Threads)>::new()));
        let sampling = {
            let (counted, stop, stopped_why, samples) =
                (Arc::clone(&counted), Arc::clone(&stop), Arc::clone(&stopped_why), Arc::clone(&samples));
            let (data, place, most) = (at.join("data"), at.to_path_buf(), options.most_gb);
            let (git, lanes) = (project.join(".git"), project.join(".lanes"));
            std::thread::spawn(move || {
                let mut threads = HashMap::new();
                let mut n = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    if let Some(sample) = sampled(pid, counted.now(), &data, &mut threads)
                        && let Ok(mut samples) = samples.lock()
                    {
                        samples.push((sample, threads_of(pid)));
                    }
                    if n.is_multiple_of(10)
                        && let Some(used) = disk_used(&place)
                    {
                        let places = std::fs::read_dir(&lanes).map_or(0, Iterator::count) as u64;
                        let taken = on_disk(&data) + on_disk(&git) + places * checkout;
                        let taken_gb = taken as f64 / 1e9;
                        if used >= DISK_FULLEST || taken_gb > most {
                            if let Ok(mut why) = stopped_why.lock() {
                                *why = format!(
                                    "stopped early: the disk was {used}% full and the step's folder held {taken_gb:.1} GB"
                                );
                            }
                            stop.store(true, Ordering::Relaxed);
                        }
                    }
                    n += 1;
                    std::thread::sleep(Duration::from_secs(1));
                }
            })
        };

        if options.laid > 0 {
            taken.lay(step, options.laid, &counted)?;
        }

        // Cards added ready at the rate, each by a command of its own, as
        // whoever adds them would.
        let adding = Arc::new(AtomicUsize::new(0));
        let mut seq_from = None;
        let mut late_s: f64 = 0.0;
        let mut n = 0usize;
        loop {
            let due = n as f64 / step.rate;
            if due >= options.span_s || stop.load(Ordering::Relaxed) {
                break;
            }
            if seq_from.is_none() && counted.now() >= step.steady_from() {
                seq_from = taken.seq();
            }
            let wait = due - counted.now();
            if wait > 0.0 {
                std::thread::sleep(Duration::from_secs_f64(wait.min(0.5)));
                continue;
            }
            if adding.load(Ordering::Relaxed) >= ADDING_AT_ONCE {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            late_s = late_s.max(-wait);
            adding.fetch_add(1, Ordering::Relaxed);
            let (counted, adding, cli) = (Arc::clone(&counted), Arc::clone(&adding), taken.speaker());
            std::thread::spawn(move || {
                let asked = counted.now();
                let title = format!("Card {n}");
                let said = cli.say(&[
                    "board",
                    "add",
                    "shop",
                    &title,
                    "--body",
                    "Add one thing.",
                    "--status",
                    "ready",
                ]);
                let answered = counted.now();
                if let Ok(card) = said
                    && let Some(id) = card.get("id").text()
                {
                    counted.card(id, |c| {
                        c.asked = asked;
                        c.answered = Some(answered);
                    });
                }
                adding.fetch_sub(1, Ordering::Relaxed);
            });
            n += 1;
        }
        let ended_s = counted.now();
        let seq_to = taken.seq();
        // What the daemon measured of itself over the steady window's whole
        // minutes: its databases' work by kind and by who asked, and its
        // steps by action, and its runs by behaviour and handler.
        let minutes = (((ended_s - step.steady_from()) / 60.0).floor() as u64).max(1);
        let since = format!("{minutes}m");
        let measured = [
            ("db_work_by_kind", "db.work", "kind"),
            ("db_work_by_caller", "db.work", "caller"),
            ("steps_by_action", "step", "action"),
            ("runs_by_behaviour", "run", "blueprint,flow"),
        ]
        .map(|(key, name, by)| {
            let said = taken.cli(&["metrics", name, "--since", &since, "--by", by]);
            (key, said.unwrap_or_else(|why| Json::Text(format!("failed: {why}"))))
        });
        let labels = taken
            .cli(&["metrics", "--labels", "--since", &since])
            .map(|said| said.to_string())
            .unwrap_or_default();
        stop.store(true, Ordering::Relaxed);
        let _ = sampling.join();
        let (mut samples, mut threads): (Vec<Sample>, Vec<Threads>) =
            samples.lock().map(|samples| samples.iter().cloned().unzip()).unwrap_or_default();
        if let Some(last) = sampled(pid, counted.now(), &at.join("data"), &mut HashMap::new()) {
            // The last sample's own-thread count starts again from nothing:
            // keep the running count, and the rest as read now.
            let kept = samples.last().copied().unwrap_or_default();
            samples.push(Sample { written: kept.written, write_calls: kept.write_calls, ..last });
            threads.push(threads_of(pid));
        }

        // Every agent let go, and the daemon stopped.
        if let Ok(mut ending) = counted.ending.lock() {
            *ending = true;
        }
        counted.woken.notify_all();
        let _ = TcpStream::connect(heard_at);
        let _ = listening.join();
        taken.down();

        let cards: Vec<Card> = counted
            .cards
            .lock()
            .map(|cards| cards.values().filter(|card| card.answered.is_some()).cloned().collect())
            .unwrap_or_default();
        let events = match (seq_from, seq_to) {
            (Some(from), Some(to)) => to.saturating_sub(from),
            _ => 0,
        };
        let mut summary = rate::summarise(step, ended_s, &cards, &samples, &threads, events);
        let found =
            |key: &str| measured.iter().find(|(k, _)| *k == key).map_or(&Json::Null, |(_, said)| said);
        summary.measured(
            minutes,
            found("db_work_by_kind"),
            found("steps_by_action"),
            found("runs_by_behaviour"),
        );
        let why = stopped_why.lock().map(|why| why.clone()).unwrap_or_default();
        let (disk_s, most_s, most_at) = rate::disk_waited(&samples, step.steady_from(), ended_s);
        println!(
            "rate: the machine waited on its disk {disk_s:.1} s of the steady window, every program at once; \
             {most_s:.1} s of the ten from {most_at:.0} s"
        );
        let mut timeline = String::from("[");
        for sample in samples.iter().filter(|sample| (sample.at as u64).is_multiple_of(10)) {
            let in_flight = cards
                .iter()
                .filter(|card| card.asked <= sample.at && card.merged.is_none_or(|m| m > sample.at))
                .count();
            let waiting = cards
                .iter()
                .filter(|card| card.asked <= sample.at && card.worked.is_none_or(|(w, _)| w > sample.at))
                .count();
            let merged = cards.iter().filter(|card| card.merged.is_some_and(|m| m <= sample.at)).count();
            if timeline.len() > 1 {
                timeline.push_str(", ");
            }
            let _ = write!(
                timeline,
                "[{:.0}, {in_flight}, {waiting}, {merged}, {:.2}, {:.1}, {:.1}, {}]",
                sample.at,
                sample.cpu_s,
                sample.rss_kb as f64 / 1024.0,
                sample.data_bytes as f64 / 1e6,
                sample.io_full_ms
            );
        }
        timeline.push(']');
        let mut measured_json = format!(
            "{{\"minutes\": {minutes}, \"labels\": {}",
            if labels.is_empty() { "null".to_string() } else { labels }
        );
        for (key, said) in &measured {
            let _ = write!(measured_json, ", {}: {said}", quoted(key));
        }
        measured_json.push('}');
        let laid: Vec<Option<f64>> =
            counted.laid.lock().map(|laid| laid.values().copied().collect()).unwrap_or_default();
        let laid_merged: Vec<f64> = laid.iter().flatten().copied().collect();
        let laid_last = laid_merged.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if !laid.is_empty() {
            println!(
                "rate: of {} cards laid in a column before the step, {} were merged, the last {:.0} s into the step",
                laid.len(),
                laid_merged.len(),
                laid_last
            );
        }
        let said = format!(
            "{{\"measured\": {measured_json}, \"checkout_mb\": {:.1}, \"laid_out_s\": {laid_s:.1}, \"set_up_s\": {set_up_s:.1}, \"cards_asked\": {n}, \"most_late_s\": {late_s:.2}, \"stopped\": {}, \"laid\": {}, \"laid_merged\": {}, \"laid_last_merged_s\": {:.1}, \"timeline_at_in_flight_waiting_merged_cpu_s_rss_mb_data_mb_io_full_ms\": {timeline}}}",
            checkout as f64 / 1e6,
            quoted(&why),
            laid.len(),
            laid_merged.len(),
            if laid_merged.is_empty() { 0.0 } else { laid_last }
        );
        Ok((summary, said))
    }

    /// The project, its board and its fleet, with as many workers and
    /// reviewers as the step needs, each on its stand-in, and a command
    /// laid in after each card's merge that tells this program so.
    fn set_up(
        &self,
        step: &Step,
        project: &Path,
        standin: &str,
        heard_at: String,
        laying: bool,
    ) -> Result<(), String> {
        self.cli(&[
            "register",
            "--email",
            "rate@example.invalid",
            "--name",
            "Rate",
            "--password",
            "correct horse battery",
        ])?;
        self.cli(&["project", "create", "Shop", "--path", &project.display().to_string()])?;
        self.cli(&["apply", "std/board", "--project", "shop"])?;
        self.cli(&["fleet", "init", "shop"])?;
        self.cli(&["apply", "fleet", "--project", "shop"])?;
        let rows = self.cli(&["record", "list", "shop", "agents"])?;
        let id_of = |role: &str| {
            rows.get("records")
                .list()
                .iter()
                .find(|row| row.get("data").get("role").text() == Some(role))
                .and_then(|row| row.get("id").text().map(str::to_string))
                .ok_or_else(|| format!("the fleet has no row for its {role}s"))
        };
        let (worker, reviewer) = (id_of("worker")?, id_of("reviewer")?);
        self.cli(&["record", "set", &reviewer, "adapter=reviewer", &format!("count={}", step.reviewers())])?;
        // Where cards are laid first, the role has nobody until they are.
        let workers = if laying { 0 } else { step.workers() };
        self.cli(&["record", "set", &worker, "adapter=worker", &format!("count={workers}")])?;
        let command = format!("{standin} tell {heard_at} merged-%CARD%");
        self.cli(&[
            "record",
            "add",
            "shop",
            "segments",
            "title=After the merge",
            "stage=review",
            "order=25",
            "does=std/run",
            "with=in=project",
            &format!("command={command}"),
        ])?;
        let wanted = (workers + step.reviewers()) as usize;
        let within = 120.0 + wanted as f64 * 0.5;
        self.until(&format!("{wanted} workers and reviewers to be up"), within, || {
            self.cli(&["agent", "list"]).is_ok_and(|agents| {
                agents
                    .get("agents")
                    .list()
                    .iter()
                    .filter(|agent| {
                        agent.get("name").text().is_some_and(|name| {
                            name.starts_with("shop-worker-") || name.starts_with("shop-reviewer-")
                        })
                    })
                    .count()
                    >= wanted
            })
        })
    }

    /// Lays `laid` cards ready in a column nobody works, gives the role its
    /// workers so that the stage looks at the column whole, and begins the
    /// step's clock once they are there.
    fn lay(&self, step: &Step, laid: usize, counted: &Arc<Counted>) -> Result<(), String> {
        let began = Instant::now();
        let next = Arc::new(AtomicUsize::new(0));
        let adding: Vec<_> = (0..ADDING_AT_ONCE.min(laid))
            .map(|_| {
                let (next, counted, cli) = (Arc::clone(&next), Arc::clone(counted), self.speaker());
                std::thread::spawn(move || -> Result<(), String> {
                    loop {
                        let n = next.fetch_add(1, Ordering::Relaxed);
                        if n >= laid {
                            return Ok(());
                        }
                        let title = format!("Laid {n}");
                        let card = cli.say(&[
                            "board",
                            "add",
                            "shop",
                            &title,
                            "--body",
                            "Add one thing.",
                            "--status",
                            "ready",
                        ])?;
                        let id = card.get("id").text().ok_or("a card was added with no id")?.to_string();
                        if let Ok(mut laid) = counted.laid.lock() {
                            laid.insert(id, None);
                        }
                    }
                })
            })
            .collect();
        for one in adding {
            one.join().map_err(|_| "a thread laying cards ended".to_string())??;
        }
        let laid_s = began.elapsed().as_secs_f64();
        let rows = self.cli(&["record", "list", "shop", "agents"])?;
        let worker = rows
            .get("records")
            .list()
            .iter()
            .find(|row| row.get("data").get("role").text() == Some("worker"))
            .and_then(|row| row.get("id").text().map(str::to_string))
            .ok_or("the fleet has no row for its workers")?;
        self.cli(&["record", "set", &worker, &format!("count={}", step.workers())])?;
        let wanted = step.workers() as usize;
        self.until(&format!("{wanted} workers to be up"), 120.0 + wanted as f64 * 0.5, || {
            self.cli(&["agent", "list"]).is_ok_and(|agents| {
                agents
                    .get("agents")
                    .list()
                    .iter()
                    .filter(|agent| {
                        agent.get("name").text().is_some_and(|name| name.starts_with("shop-worker-"))
                    })
                    .count()
                    >= wanted
            })
        })?;
        println!(
            "rate: laid {laid} cards ready in {laid_s:.1} s; the role given {wanted} workers, up {:.1} s later",
            began.elapsed().as_secs_f64() - laid_s
        );
        counted.begin();
        Ok(())
    }

    /// The number of the last event the factory said.
    fn seq(&self) -> Option<u64> {
        let said = self.cli(&["events", "--limit", "1"]).ok()?;
        said.get("seq").number().map(|seq| seq as u64)
    }

    fn speaker(&self) -> Speaker {
        Speaker {
            factory: self.factory.clone(),
            url: self.url.clone(),
            home: self.home.clone(),
            at: self.at.clone(),
        }
    }

    fn cli(&self, args: &[&str]) -> Result<Json, String> {
        self.speaker().say(args)
    }

    fn until(&self, what: &str, within_s: f64, mut so: impl FnMut() -> bool) -> Result<(), String> {
        let until = Instant::now() + Duration::from_secs_f64(within_s);
        while !so() {
            if Instant::now() > until {
                return Err(format!("waited {within_s:.0} s for {what}"));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    /// The daemon asked to stop, and ended by its own number where it
    /// does not within a minute.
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
        println!("rate: the daemon did not stop within a minute of `down`, and was ended");
        let _ = daemon.kill();
        let _ = daemon.wait();
    }
}

/// What speaks to a step's daemon through its command line.
#[derive(Clone)]
struct Speaker {
    factory: PathBuf,
    url: String,
    home: PathBuf,
    at: PathBuf,
}

impl Speaker {
    fn say(&self, args: &[&str]) -> Result<Json, String> {
        let done = Command::new(&self.factory)
            .args(args)
            .args(["--url", &self.url, "--json"])
            .current_dir(&self.at)
            .env_clear()
            .env("PATH", PATH)
            .env("HOME", &self.home)
            .stdin(Stdio::null())
            .output()
            .map_err(|err| format!("could not run the command line: {err}"))?;
        let out = String::from_utf8_lossy(&done.stdout);
        if !done.status.success() {
            return Err(format!(
                "`{}` failed: {}{}",
                args.join(" "),
                out.trim(),
                String::from_utf8_lossy(&done.stderr).trim()
            ));
        }
        let first = out.lines().find(|line| !line.trim().is_empty()).unwrap_or("null");
        Json::read(out.trim()).or_else(|_| Json::read(first))
    }
}

/// How full, in hundredths, the disk `at` is on is.
fn disk_used(at: &Path) -> Option<u64> {
    let done = Command::new("df").arg("-Pk").arg(at).output().ok()?;
    let said = String::from_utf8_lossy(&done.stdout);
    let line = said.lines().nth(1)?;
    let words: Vec<&str> = line.split_whitespace().collect();
    words.get(4)?.trim_end_matches('%').parse().ok()
}

fn fields(text: &str) -> HashMap<String, u64> {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .filter_map(|(key, value)| {
            Some((key.trim().to_string(), value.split_whitespace().next()?.parse().ok()?))
        })
        .collect()
}

/// The daemon as `/proc` has it now. `threads` keeps each thread's last
/// count of what it wrote, so that one that has ended is still counted.
fn sampled(pid: u32, at: f64, data: &Path, threads: &mut HashMap<String, (u64, u64)>) -> Option<Sample> {
    let proc = PathBuf::from(format!("/proc/{pid}"));
    let stat = std::fs::read_to_string(proc.join("stat")).ok()?;
    let after = stat.rsplit_once(')')?.1;
    let words: Vec<f64> = after.split_whitespace().map(|word| word.parse().unwrap_or(0.0)).collect();
    // utime, stime, cutime, cstime are the 14th to 17th of the line, so the
    // 12th to 15th after the name; a tick is a hundredth on Linux.
    let ticks = 100.0;
    let cpu_s = (words.get(11)? + words.get(12)?) / ticks;
    let children_cpu_s = (words.get(13)? + words.get(14)?) / ticks;
    let status = fields(&std::fs::read_to_string(proc.join("status")).ok()?);
    let io = fields(&std::fs::read_to_string(proc.join("io")).ok()?);
    if let Ok(tasks) = std::fs::read_dir(proc.join("task")) {
        for task in tasks.flatten() {
            if let Ok(text) = std::fs::read_to_string(task.path().join("io")) {
                let own = fields(&text);
                let written = own.get("write_bytes").copied().unwrap_or(0)
                    - own
                        .get("cancelled_write_bytes")
                        .copied()
                        .unwrap_or(0)
                        .min(own.get("write_bytes").copied().unwrap_or(0));
                threads.insert(
                    task.file_name().to_string_lossy().to_string(),
                    (written, own.get("syscw").copied().unwrap_or(0)),
                );
            }
        }
    }
    let written_with_children = io
        .get("write_bytes")
        .copied()
        .unwrap_or(0)
        .saturating_sub(io.get("cancelled_write_bytes").copied().unwrap_or(0));
    Some(Sample {
        at,
        cpu_s,
        children_cpu_s,
        written: threads.values().map(|(written, _)| written).sum(),
        written_with_children,
        write_calls: threads.values().map(|(_, calls)| calls).sum(),
        rss_kb: status.get("VmRSS").copied().unwrap_or(0),
        peak_kb: status.get("VmHWM").copied().unwrap_or(0),
        threads: status.get("Threads").copied().unwrap_or(0),
        data_bytes: folder_bytes(data),
        // Nothing where the system keeps no such count.
        io_full_ms: std::fs::read_to_string("/proc/pressure/io")
            .ok()
            .and_then(|said| {
                let full = said.lines().find(|line| line.starts_with("full"))?;
                Some(full.split("total=").nth(1)?.trim().parse::<u64>().ok()? / 1000)
            })
            .unwrap_or(0),
    })
}

/// Each of the daemon's threads: its number, its name and its processor
/// time so far.
fn threads_of(pid: u32) -> Threads {
    let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else { return Threads::new() };
    tasks
        .flatten()
        .filter_map(|task| {
            let tid = task.file_name().to_string_lossy().parse().ok()?;
            let stat = std::fs::read_to_string(task.path().join("stat")).ok()?;
            let (head, after) = stat.rsplit_once(')')?;
            let name = head.split_once('(')?.1.to_string();
            let words: Vec<f64> = after.split_whitespace().map(|word| word.parse().unwrap_or(0.0)).collect();
            Some((tid, name, (words.get(11)? + words.get(12)?) / 100.0))
        })
        .collect()
}

/// What a folder takes of the disk, by the blocks its files hold.
fn on_disk(folder: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let Ok(entries) = std::fs::read_dir(folder) else { return 0 };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => on_disk(&entry.path()) + 4096,
            Ok(_) => entry.metadata().map_or(0, |meta| meta.blocks() * 512),
            Err(_) => 0,
        })
        .sum()
}

fn folder_bytes(folder: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(folder) else { return 0 };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => folder_bytes(&entry.path()),
            Ok(_) => entry.metadata().map_or(0, |meta| meta.len()),
            Err(_) => 0,
        })
        .sum()
}
