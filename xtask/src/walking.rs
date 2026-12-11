//! `cargo xtask walks`: the client's checks, walked from the repository.
//!
//! What the checks need is built first, once: the daemon, the stand-ins a
//! check starts (`cli-standin`, `kv-cache`) and the client. Then each check
//! chosen (`xtask::walks`) is walked as `client-checks.md` says one is,
//! from `ui/` with `DAEMON` set, in groups side by side, the resting-rate
//! checks alone after them; what each printed is kept in a file of its
//! own, a line is written of each as it ends, and one verdict comes last.
//!
//! Each check is told who it is in `TESTS_OF` (`xtask::left::FROM`), which
//! whatever it starts carries: a check still going at its limit is ended
//! with everything that says it is that check's, and what any check left
//! running is said at the end, and ended where it says whose it is. A
//! check also fails itself for what it leaves (`ui/scripts/ends.mjs`).

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use xtask::left::{self, FROM};
use xtask::walks::{self, Asked, Came, Script};

use crate::crowding::standing;
use crate::repo::Repo;

/// How often a check is looked at while it runs, for whether it has
/// ended or come to its limit.
const LOOKED_EVERY: Duration = Duration::from_millis(200);

/// What a check is told it is, and what everything it starts carries.
fn tag(root: &Path, check: &str) -> String {
    left::from(root, &format!("walk:{check}"))
}

/// Every script of `ui/scripts/` that a check may be or import.
fn scripts(folder: &Path) -> Result<Vec<Script>, String> {
    let listed = fs::read_dir(folder).map_err(|err| format!("could not read {}: {err}", folder.display()))?;
    let mut scripts = Vec::new();
    for entry in listed.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if !(file.ends_with(".mjs") || file.ends_with(".ts")) {
            continue;
        }
        let text = fs::read_to_string(entry.path()).unwrap_or_default();
        scripts.push(Script { file, text });
    }
    Ok(scripts)
}

/// The files changed since `rev`, as they are now: committed since, changed
/// and not committed, and new and not yet added.
fn changed_since(root: &Path, rev: &str) -> Result<Vec<String>, String> {
    let git = |args: &[&str]| -> Result<String, String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|err| format!("could not run git: {err}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    };
    // A commit that is not there leaves no diff, and with none only the
    // walkthrough would be walked and said to pass for the change.
    git(&["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")]).map_err(|_| {
        format!("`{rev}` is no commit here, so what changed since it is not known: fetch it, or name another")
    })?;
    let mut changed: Vec<String> =
        git(&["diff", "--name-only", rev, "--", "ui/scripts"])?.lines().map(str::to_string).collect();
    changed.extend(
        git(&["ls-files", "--others", "--exclude-standard", "--", "ui/scripts"])?.lines().map(str::to_string),
    );
    Ok(changed)
}

/// Runs `program` with `args` in `dir`, what it prints kept in `kept`.
fn built(program: &str, args: &[&str], dir: &Path, kept: &Path) -> Result<(), String> {
    let out = File::options()
        .create(true)
        .append(true)
        .open(kept)
        .map_err(|err| format!("could not write {}: {err}", kept.display()))?;
    let aside = out.try_clone().map_err(|err| format!("could not write {}: {err}", kept.display()))?;
    println!("  {program} {}", args.join(" "));
    let status = Command::new(xtask::tools::here(program))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(aside)
        .status()
        .map_err(|err| format!("could not run `{program}`: {err}"))?;
    if status.success() {
        return Ok(());
    }
    let printed = fs::read_to_string(kept).unwrap_or_default();
    let tail: Vec<&str> = printed.lines().rev().take(30).collect();
    let tail: Vec<&str> = tail.into_iter().rev().collect();
    Err(format!(
        "`{program} {}` failed, so no check was walked; the end of what it printed ({}):\n{}",
        args.join(" "),
        kept.display(),
        tail.join("\n")
    ))
}

/// Builds what the checks need: the daemon and the stand-ins a check
/// starts, and the client, as a check reads it from `ui/dist`.
fn build(repo: &Repo, out: &Path) -> Result<(), String> {
    let kept = out.join("build.out");
    let _ = fs::remove_file(&kept);
    let ui = repo.root.join("ui");
    if !ui.join("node_modules").is_dir() {
        return Err("the client's packages are not here, and the checks drive the client with them: \
                    run `npm install` in ui/ first, then this again"
            .into());
    }
    println!("building what the checks need");
    built(
        "cargo",
        &["build", "--bin", "factory", "--bin", "cli-standin", "--bin", "kv-cache"],
        &repo.root,
        &kept,
    )?;
    built("npm", &["run", "--silent", "build"], &ui, &kept)
}

/// The folder of shared libraries a browser unpacked under this checkout's
/// `target/tools` needs, where there is one and nothing else was said.
fn browser_libs(root: &Path) -> Option<String> {
    let libs = root.join("target/tools/browser-libs/extracted/usr/lib/x86_64-linux-gnu");
    libs.is_dir().then(|| format!("{}:{}", libs.display(), libs.join("nss").display()))
}

/// Ends everything that says it is `check`'s: what a check left as it was
/// ended, which never came to its own ending. Says how many it ended.
fn end_all_of(root: &Path, check: &str) -> usize {
    let told = tag(root, check);
    let Ok(looked) = crate::leftover::look() else { return 0 };
    let pids: Vec<String> = looked
        .seen
        .iter()
        .filter(|seen| seen.from.as_deref() == Some(told.as_str()) && seen.pid != looked.me)
        .map(|seen| seen.pid.to_string())
        .collect();
    end(&pids);
    pids.len()
}

/// Ends the processes `pids` at once, as nothing can refuse.
fn end(pids: &[String]) {
    if pids.is_empty() || cfg!(not(unix)) {
        return;
    }
    let _ = Command::new("kill")
        .arg("-KILL")
        .args(pids)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// What a walk is given to walk each check with.
struct Walk<'a> {
    root: &'a Path,
    ui: PathBuf,
    daemon: String,
    shots: PathBuf,
    libs: Option<String>,
    limit: Duration,
}

/// Walks one check, what it prints kept in `kept`; how it came out.
fn once(walk: &Walk, check: &str, kept: &Path) -> Came {
    let Ok(out) = File::create(kept) else {
        return Came::Unstarted(format!("could not write {}", kept.display()));
    };
    let Ok(aside) = out.try_clone() else {
        return Came::Unstarted(format!("could not write {}", kept.display()));
    };
    let mut command = Command::new("node");
    command
        .arg(format!("scripts/{check}.mjs"))
        .arg(&walk.shots)
        .current_dir(&walk.ui)
        .env("DAEMON", &walk.daemon)
        .env(FROM, tag(walk.root, check))
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(aside);
    if let Some(libs) = &walk.libs {
        command.env("BROWSER_LIBS", libs);
    }
    // A group of its own, so that what is ended at the limit is the check
    // and what it started, and nothing of the walk.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => return Came::Unstarted(format!("could not start node: {err}")),
    };
    let began = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code().map_or(Came::Killed, Came::Exit),
            Ok(None) if began.elapsed() >= walk.limit => {
                let _ = child.kill();
                let _ = child.wait();
                let ended = end_all_of(walk.root, check);
                if let Ok(mut out) = OpenOptions::new().append(true).open(kept) {
                    let _ = writeln!(
                        out,
                        "\n[walks] still going after {} s, its limit: ended, with {} it had started",
                        walk.limit.as_secs(),
                        if ended == 1 { "one process".to_string() } else { format!("{ended} processes") }
                    );
                }
                return Came::Limit;
            }
            Ok(None) => std::thread::sleep(LOOKED_EVERY),
            Err(err) => return Came::Unstarted(format!("could not wait for it: {err}")),
        }
    }
}

/// What the walk came to so far: each check's line, and those that failed
/// with where what they printed is.
#[derive(Default)]
struct Walked {
    lines: Vec<String>,
    failed: Vec<(String, PathBuf)>,
}

/// Walks `checks` one after another, writing each one's line as it ends.
fn walk_group(
    walk: &Walk,
    checks: &[String],
    out: &Path,
    round: usize,
    rounds: usize,
    walked: &Mutex<Walked>,
) {
    for check in checks {
        let kept = walks::printed(out, check, round, rounds);
        if let Some(folder) = kept.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let began = Instant::now();
        let came = once(walk, check, &kept);
        let line = walks::line(check, &came, began.elapsed().as_secs());
        println!("  {line}");
        let mut walked = walked.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(out.join("walks.txt")) {
            let _ = writeln!(file, "{line}");
        }
        walked.lines.push(line);
        if !came.passed() {
            walked.failed.push((check.clone(), kept));
        }
    }
}

/// How many processors this process may run on: those it is held to,
/// where the system says.
fn processors() -> usize {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| xtask::crowd::allowed(&status))
        .map(|allowed| allowed.len())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
}

/// Takes away what an earlier walk wrote to `out`, and nothing else
/// there, keeping how long each check took for the grouping.
fn cleared(out: &Path) -> Result<Vec<(String, u64)>, String> {
    let took = walks::took(&fs::read_to_string(out.join("walks.txt")).unwrap_or_default());
    fs::create_dir_all(out).map_err(|err| format!("could not make {}: {err}", out.display()))?;
    for entry in
        fs::read_dir(out).map_err(|err| format!("could not read {}: {err}", out.display()))?.flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if name.ends_with(".out") || name == "walks.txt" {
            let _ = fs::remove_file(&path);
        } else if name == "shots" || name.starts_with("round-") {
            let _ = fs::remove_dir_all(&path);
        }
    }
    Ok(took)
}

/// `count` of `what`, as a sentence says it.
fn counted(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

pub fn run(repo: &Repo, args: &[String]) -> Result<bool, String> {
    let asked: Asked = walks::asked(args)?;
    let root = repo.root.as_path();
    let folder = root.join("ui").join("scripts");
    let scripts = scripts(&folder)?;
    let checks = walks::checks(&scripts);
    let touched = match &asked.changed_since {
        Some(rev) => Some(walks::touched(&changed_since(root, rev)?, &scripts)),
        None => None,
    };
    let chosen = walks::chosen(&checks, &asked, touched.as_deref())?;
    if chosen.is_empty() {
        return Err("every check named was left out by `--except`: nothing would be walked".into());
    }
    let (busy, resting) = walks::apart(&chosen);
    let out = match &asked.out {
        Some(out) if out.is_absolute() => out.clone(),
        Some(out) => {
            std::env::current_dir().map_err(|err| format!("could not say where this is: {err}"))?.join(out)
        }
        None => root.join("target").join("xtask").join("walks"),
    };
    let took = cleared(&out)?;
    build(repo, &out)?;

    let groups = asked.groups.unwrap_or_else(|| {
        let available = fs::read_to_string("/proc/meminfo").ok().and_then(|text| walks::available_gb(&text));
        walks::groups_for(processors(), available)
    });
    let shared = walks::grouped(&busy, groups, &took);
    let walk = Walk {
        root,
        ui: root.join("ui"),
        daemon: format!("../target/debug/factory{}", std::env::consts::EXE_SUFFIX),
        shots: out.join("shots"),
        libs: std::env::var_os("BROWSER_LIBS").is_none().then(|| browser_libs(root)).flatten(),
        limit: asked.limit,
    };
    let _ = fs::create_dir_all(&walk.shots);
    println!(
        "{}: {} in {} at once{}, {}; what each printed is kept in {}",
        standing(root),
        counted(chosen.len(), "check"),
        counted(shared.len(), "group"),
        if resting.is_empty() { String::new() } else { format!(", then {} alone", resting.join(", ")) },
        counted(asked.rounds, "round"),
        out.display()
    );
    let before = crate::leftover::look().ok();
    let walked = Mutex::new(Walked::default());
    for round in 1..=asked.rounds {
        std::thread::scope(|scope| {
            for group in &shared {
                let (walk, out, walked) = (&walk, &out, &walked);
                scope.spawn(move || walk_group(walk, group, out, round, asked.rounds, walked));
            }
        });
        // At rest: nothing else of the walk is running beside it.
        walk_group(&walk, &resting, &out, round, asked.rounds, &walked);
    }
    let walked = walked.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());

    // What the checks left running, said, and ended where it says whose it
    // is: a walk leaves nothing behind for whoever works here next.
    let mut left_running = 0;
    if let (Some(before), Ok(after)) = (before, crate::leftover::look()) {
        let found = crate::leftover::settled(left::new(&before, &after, root));
        if !found.is_empty() {
            left_running = found.len();
            println!("left running by the checks, with nobody waiting for it:");
            let mut ours = Vec::new();
            for one in &found {
                println!("  {}", left::said(one, after.at, root));
                if one.of.as_deref().is_some_and(|of| of.starts_with("walk:")) {
                    ours.push(one.seen.pid.to_string());
                }
            }
            end(&ours);
            println!("  {} of them, each a check's, were ended; {}", ours.len(), left::MUST);
        }
    }
    let passed = walked.lines.len() - walked.failed.len();
    println!("walks: {passed} of {} passed, {}", walked.lines.len(), standing(root));
    for line in walked.lines.iter().filter(|line| !line.contains(": exit 0,")) {
        println!("  {line}");
    }
    println!("{}", walks::verdict(walked.lines.len(), &walked.failed, left_running));
    Ok(walked.failed.is_empty() && left_running == 0)
}
