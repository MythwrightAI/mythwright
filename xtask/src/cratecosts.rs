//! `cargo xtask crate-costs`: what each crate costs, measured, kept a row
//! per crate per run in `docs/crate-history.csv`, said to a factory where
//! asked, and held to `build-budget.toml` by the `budget` gate.
//!
//! The ceiling on a crate's lines is the owner's to raise (25,000 since
//! 2026-12-10, from 15,000), and they asked for measurements that tell the
//! story of what a raise did. `build-times` measures the whole workspace;
//! this measures each crate: its lines, how many crates rebuild when it
//! changes, what it takes of a build from nothing and whether the build
//! waited on it, what a change to it costs the program, the compiler's
//! peak memory for it, and its test program's build. What is read and how
//! is in `xtask::costs`; the reasons and how to read a raise's effect are
//! in `docs/build-times.md`, *What each crate costs*.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use xtask::costs::{self, HISTORY, Kind, Member, Peak, Row, Unit};

use crate::gates::{MAX_CRATE_LINES, held_source};
use crate::repo::{Repo, brand_value, line_count};

/// Where the wrapper writes down each compiler's peak, as it is told by
/// the run it measures for.
pub const PEAKS: &str = "XTASK_RUSTC_PEAKS";
const BUDGET: &str = "build-budget.toml";
const BUILD_HISTORY: &str = "docs/build-history.csv";
/// A target of its own, emptied before and after: a build from nothing
/// that throws nobody's build away, and that a wrapper may be set for.
const SCRATCH: &str = "target/crate-costs";
/// The crate of the program, and the program a change is timed by.
const PROGRAM: (&str, &str) = ("cli", "factory");
const DEFAULT_TOP: usize = 12;

const API_LIMIT: &str = "XTASK_API_TEST_PEAK_MB";

/// Measure the actual test compile on a lane, even between crate-costs runs.
/// RUSTC_WRAPPER leaves cargo's artifact hashes alone. Respect an existing wrapper.
pub fn watch_suite(repo: &Repo, cargo: &mut Command) -> Result<(), String> {
    if ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"]
        .iter()
        .any(|key| std::env::var_os(key).is_some_and(|v| !v.is_empty()))
    {
        eprintln!("An existing compiler wrapper is set. The API test compiler peak will not be checked.");
        return Ok(());
    }
    let budget = repo.read(BUDGET).unwrap_or_default();
    let limit = brand_value(&budget, "api_test_peak_mb")
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| format!("{BUDGET} needs api_test_peak_mb in MiB"))?;
    let me = std::env::current_exe().map_err(|err| format!("cannot find the compiler wrapper: {err}"))?;
    cargo.env("RUSTC_WRAPPER", me).env(API_LIMIT, limit.to_string());
    Ok(())
}

/// Whether this program was started by cargo as the compiler's wrapper.
pub fn wrapping(args: &[String]) -> bool {
    (std::env::var_os(PEAKS).is_some() || std::env::var_os(API_LIMIT).is_some())
        && args
            .first()
            .and_then(|first| Path::new(first).file_stem())
            .is_some_and(|stem| stem.to_string_lossy().starts_with("rustc"))
}

/// Runs the compiler as cargo asked, and writes down the most memory it
/// held. Read from `/proc/<pid>/status` as it runs (`VmHWM`, which the
/// kernel keeps as the high-water mark): the standard library offers no
/// `wait4`. What the compiler held in its last hundredth of a second is
/// missed, which is when it lets memory go; the linker it starts is a
/// process of its own and not counted.
pub fn wrap(args: &[String]) -> ExitCode {
    let limit = std::env::var(API_LIMIT).ok().and_then(|s| s.parse::<u64>().ok());
    let package = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    let unit = Kind::of(&args[1..]);
    let api = package == "api" && matches!(unit, Some((_, Kind::Test)));
    let started = Instant::now();
    let group = (limit.is_some() && api).then(costs::MemoryGroup::current).flatten();
    let mut compiler = Command::new(&args[0]);
    // The pinned Linux compiler uses jemalloc. Return unused pages between
    // phases instead of retaining them into code generation and the link.
    if limit.is_some() && api && std::env::var_os("MALLOC_CONF").is_none() {
        compiler.env("MALLOC_CONF", "dirty_decay_ms:0,muzzy_decay_ms:0,narenas:1");
    }
    let mut child = match compiler.args(&args[1..]).spawn() {
        Ok(child) => child,
        Err(err) => {
            eprintln!("error: the wrapper could not start {}: {err}", args[0]);
            return ExitCode::FAILURE;
        }
    };
    let status_file = format!("/proc/{}/status", child.id());
    let mut most_kb = 0;
    let status = loop {
        let measure = limit.is_none() || api;
        if measure
            && let Some(kb) =
                std::fs::read_to_string(&status_file).ok().and_then(|text| costs::high_water_kb(&text))
        {
            most_kb = most_kb.max(kb);
        }
        match if measure { child.try_wait() } else { child.wait().map(Some) } {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(10)),
            Err(err) => {
                eprintln!("error: the wrapper lost the compiler: {err}");
                return ExitCode::FAILURE;
            }
        }
    };
    if let Some(limit) = limit.filter(|_| api) {
        let mb = most_kb.div_ceil(1024);
        if !status.success() {
            eprintln!(
                "error: building the API test program ended with {status}. The compiler peaked at {mb} MiB."
            );
            if let Some(why) = group.and_then(|group| group.failure()) {
                eprintln!("error: building the API test program: {why}");
            }
        } else if mb > limit {
            eprintln!(
                "error: compiling the API test program took {mb} MiB, over api_test_peak_mb ({limit} MiB) in {BUDGET}."
            );
            return ExitCode::FAILURE;
        }
    }
    if let (Some((krate, kind)), Some(to), false) =
        (unit, std::env::var_os(PEAKS), package.is_empty() || most_kb == 0)
    {
        let peak = Peak { package, krate, kind, kb: most_kb, millis: started.elapsed().as_millis() as u64 };
        use std::io::Write;
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(to)
            .and_then(|mut file| file.write_all(peak.line().as_bytes()));
    }
    ExitCode::from(status.code().map_or(1, |code| code.clamp(0, 255) as u8))
}

struct Asked {
    top: usize,
    emit: bool,
    last: bool,
    levels: bool,
}

fn asked(args: &[String]) -> Result<Asked, String> {
    let mut asked = Asked { top: DEFAULT_TOP, emit: false, last: false, levels: false };
    let mut at = 0;
    while at < args.len() {
        match args[at].as_str() {
            "--emit" => asked.emit = true,
            "--last" => asked.last = true,
            "--levels" => asked.levels = true,
            "--rebuild-top" => {
                at += 1;
                asked.top = args.get(at).and_then(|n| n.parse().ok()).ok_or(
                    "--rebuild-top takes how many of the largest crates the program is built again for, as 12",
                )?;
            }
            other => {
                return Err(format!(
                    "`crate-costs` takes --rebuild-top N, --emit, --last and --levels, not `{other}`"
                ));
            }
        }
        at += 1;
    }
    if asked.levels && (asked.last || asked.emit) {
        return Err("--levels only fills the history's levels where a row has none: give it alone".into());
    }
    Ok(asked)
}

pub fn run(repo: &Repo, args: &[String]) -> Result<(), String> {
    let asked = asked(args)?;
    if asked.levels {
        return fill_levels(repo);
    }
    if asked.last {
        let rows = costs::history(&repo.read(HISTORY).unwrap_or_default());
        let run = costs::last_run(&rows);
        if run.is_empty() {
            return Err(format!("{HISTORY} has no run to say; `cargo xtask crate-costs` measures one"));
        }
        show(run);
        return if asked.emit { emit(repo, run) } else { Ok(()) };
    }
    let rows = measure(repo, asked.top)?;
    let kept: String = repo
        .read(HISTORY)
        .unwrap_or_default()
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| format!("{line}\n"))
        .collect();
    let new: String = rows.iter().map(|row| format!("{}\n", row.csv())).collect();
    write_history(repo, &format!("{kept}{new}"))?;
    show(&rows);
    println!("\n{} rows were added to {HISTORY}.", rows.len());
    if asked.emit {
        emit(repo, &rows)?;
    }
    let (problems, _) = held(repo);
    if problems.is_empty() { Ok(()) } else { Err(problems.join("\n")) }
}

/// Writes the history: its columns, then `lines`, each with an empty cell
/// for each column added since it was written, so that every line has a
/// cell for each column.
fn write_history(repo: &Repo, lines: &str) -> Result<(), String> {
    let columns = costs::COLUMNS.split(',').count();
    let padded: String = lines
        .lines()
        .map(|line| format!("{line}{}\n", ",".repeat(columns.saturating_sub(line.split(',').count()))))
        .collect();
    std::fs::write(repo.root.join(HISTORY), format!("{}\n{padded}", costs::COLUMNS))
        .map_err(|err| format!("could not write {HISTORY}: {err}"))
}

/// Gives the history's rows that have no levels theirs, counted from the
/// crates as they were at the commit each row names (checked out apart,
/// for `cargo metadata`, and taken away after), measuring nothing. A
/// commit with `+` is counted as committed: what the tree had besides is
/// not known.
fn fill_levels(repo: &Repo) -> Result<(), String> {
    let text = repo.read(HISTORY).unwrap_or_default();
    let unread =
        text.lines().skip(1).filter(|line| !line.trim().is_empty() && Row::read(line).is_none()).count();
    if unread > 0 {
        return Err(format!("{HISTORY} has {unread} lines that do not read as rows; nothing was written"));
    }
    let mut rows = costs::history(&text);
    let commits: BTreeSet<String> = rows
        .iter()
        .filter(|row| row.levels_above.is_none())
        .map(|row| row.commit.trim_end_matches('+').to_string())
        .collect();
    let mut at_commit: BTreeMap<String, BTreeMap<String, costs::Levels>> = BTreeMap::new();
    for commit in commits {
        let place = repo.root.join(SCRATCH).join(format!("levels-{commit}"));
        let place_text = place.to_string_lossy().into_owned();
        let _ = output(repo, "git", &["worktree", "remove", "--force", &place_text], &[]);
        if let Err(err) =
            output(repo, "git", &["worktree", "add", "--detach", "--quiet", &place_text, &commit], &[])
        {
            println!(
                "{commit}: not counted, it could not be checked out ({})",
                err.lines().last().unwrap_or("")
            );
            continue;
        }
        let read = Command::new("cargo")
            .args(["metadata", "--offline", "--no-deps", "--format-version", "1"])
            .current_dir(&place)
            .stdin(Stdio::null())
            .output();
        let _ = output(repo, "git", &["worktree", "remove", "--force", &place_text], &[]);
        let members = match read {
            Ok(done) if done.status.success() => costs::members(&String::from_utf8_lossy(&done.stdout))?,
            Ok(done) => {
                println!(
                    "{commit}: not counted, cargo metadata failed: {}",
                    String::from_utf8_lossy(&done.stderr).trim()
                );
                continue;
            }
            Err(err) => return Err(format!("could not run cargo: {err}")),
        };
        at_commit.insert(commit, costs::levels(&members));
    }
    let mut given = 0;
    for row in rows.iter_mut().filter(|row| row.levels_above.is_none()) {
        let commit = row.commit.trim_end_matches('+');
        if let Some(levels) = at_commit.get(commit).and_then(|all| all.get(&row.krate)) {
            (row.levels_above, row.levels_below) = (Some(levels.above), Some(levels.below));
            given += 1;
        }
    }
    write_history(repo, &rows.iter().map(|row| format!("{}\n", row.csv())).collect::<String>())?;
    println!("{given} rows of {HISTORY} were given their levels");
    Ok(())
}

/// What the run measures, as rows, a crate each.
fn measure(repo: &Repo, top: usize) -> Result<Vec<Row>, String> {
    let began = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let (date, at) = costs::moment(began);
    let load = std::fs::read_to_string("/proc/loadavg").ok().and_then(|text| costs::load_average(&text));
    let cpus = std::fs::read_to_string("/sys/devices/system/cpu/online")
        .ok()
        .and_then(|text| costs::online_cpus(&text))
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    let quiet = load.is_some_and(|load| costs::quiet(load, cpus));
    let jobs = std::env::var("CARGO_BUILD_JOBS").unwrap_or_else(|_| "all".into());
    println!(
        "load average {} on {cpus} processors as it begins: {}",
        load.map_or("not said".to_string(), |load| format!("{load:.2}")),
        if quiet { "quiet" } else { "busy; the rows say so" }
    );

    let members = costs::members(&output(
        repo,
        "cargo",
        &["metadata", "--offline", "--no-deps", "--format-version", "1"],
        &[],
    )?)?;
    let dependents = costs::dependents(&members);
    let levels = costs::levels(&members);
    let mut factory = costs::built_on(&members, PROGRAM.0);
    factory.insert(PROGRAM.0.to_string());
    let tests_by_crate = repo
        .read(BUILD_HISTORY)
        .and_then(|text| {
            text.lines().last().map(|line| line.split(',').nth(10).unwrap_or_default().to_string())
        })
        .unwrap_or_default();

    let mut rows: Vec<Row> = members
        .iter()
        .map(|member| {
            let mut row = lines(repo, member, &members);
            row.date = date.clone();
            row.at = at.clone();
            row.commit = commit(repo);
            row.ceiling = MAX_CRATE_LINES;
            row.krate = member.name.clone();
            row.dependents = dependents.get(&member.name).copied().unwrap_or(0);
            let levels = levels.get(&member.name).copied().unwrap_or_default();
            (row.levels_above, row.levels_below) = (Some(levels.above), Some(levels.below));
            row.in_factory = factory.contains(&member.name);
            row.rebuild_top = top;
            row.tests_ms = costs::tests_ms(&tests_by_crate, &member.name);
            row.jobs = jobs.clone();
            row.cpus = cpus;
            row.load = load;
            row.quiet = quiet;
            row
        })
        .collect();

    let scratch = repo.root.join(SCRATCH);
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).map_err(|err| format!("could not make {SCRATCH}: {err}"))?;
    let measured = builds(repo, &scratch, &members, &mut rows, top);
    let _ = std::fs::remove_dir_all(&scratch);
    measured?;
    rows.sort_by_key(|row| std::cmp::Reverse(row.src_lines));
    Ok(rows)
}

/// A crate's lines: under `src/` as the ceiling counts them, its files and
/// the largest, and its Rust under `tests/`. A file is a crate's whose
/// folder holds it most nearly.
fn lines(repo: &Repo, member: &Member, members: &[Member]) -> Row {
    let mut row = Row::default();
    for file in repo.files() {
        let owner = members
            .iter()
            .filter(|m| !m.dir.is_empty() && file.starts_with(&format!("{}/", m.dir)))
            .max_by_key(|m| m.dir.len());
        if owner.map(|m| &m.name) != Some(&member.name) {
            continue;
        }
        if file.starts_with(&format!("{}/src/", member.dir)) && held_source(&file) {
            let count = line_count(&repo.root.join(&file));
            row.src_lines += count;
            row.files += 1;
            if count > row.largest_lines {
                row.largest_lines = count;
                row.largest_file = file.trim_start_matches(&format!("{}/", member.dir)).to_string();
            }
        } else if file.starts_with(&format!("{}/tests/", member.dir)) && file.ends_with(".rs") {
            row.test_lines += line_count(&repo.root.join(&file));
        }
    }
    row
}

/// The builds, in a target of their own: everything from nothing, the
/// test programs on top of it, and the program again after a change to
/// each of the largest crates it is built from.
fn builds(
    repo: &Repo,
    scratch: &Path,
    members: &[Member],
    rows: &mut [Row],
    top: usize,
) -> Result<(), String> {
    let target = scratch.join("target");
    let target_dir = target.to_string_lossy().into_owned();
    let mut env: Vec<(String, String)> = Vec::new();
    let clean_peaks = scratch.join("peaks-build.tsv");
    let test_peaks = scratch.join("peaks-tests.tsv");
    let other_peaks = scratch.join("peaks-rebuilds.tsv");
    if cfg!(target_os = "linux") {
        // A copy of this program, so that nothing rebuilt meanwhile is the wrapper.
        let wrapper = scratch.join("wrapper").join("xtask");
        let me = std::env::current_exe().map_err(|err| format!("could not find this program: {err}"))?;
        std::fs::create_dir_all(wrapper.parent().expect("the wrapper is in a folder")).ok();
        std::fs::copy(&me, &wrapper).map_err(|err| format!("could not copy the wrapper: {err}"))?;
        env.push(("RUSTC_WORKSPACE_WRAPPER".into(), wrapper.to_string_lossy().into_owned()));
    } else {
        println!("the compiler's peak memory is read on Linux only: here it is not measured");
    }
    let with = |peaks: &PathBuf| {
        let mut env = env.clone();
        env.push((PEAKS.into(), peaks.to_string_lossy().into_owned()));
        env
    };

    println!("building everything from nothing in {SCRATCH}; this is the slow one");
    let took =
        timed(repo, &["build", "--offline", "--timings", "--target-dir", &target_dir], &with(&clean_peaks))?;
    println!("  {:.0} s", took as f64 / 1000.0);
    let units = report(&target)?;
    let path = costs::longest_path(&units);
    let peaks = costs::peaks(&std::fs::read_to_string(&clean_peaks).unwrap_or_default());
    for row in rows.iter_mut() {
        let Some(member) = members.iter().find(|m| m.name == row.krate) else { continue };
        let own = |unit: &Unit| unit.name == member.name && unit.version == member.version;
        let seconds: f64 = units.iter().filter(|unit| own(unit)).map(|unit| unit.duration).sum();
        row.clean_ms = units.iter().any(own).then(|| (seconds * 1000.0).round() as u64);
        row.longest_path = path.iter().any(|&at| own(&units[at]));
        row.peak_mb =
            costs::most_mb(&peaks, &member.name, &[Kind::Library, Kind::Program, Kind::BuildScript]);
    }

    println!("building every test program on top of it");
    timed(
        repo,
        &["test", "--offline", "--no-run", "--timings", "--target-dir", &target_dir],
        &with(&test_peaks),
    )?;
    let units = report(&target)?;
    let peaks = costs::peaks(&std::fs::read_to_string(&test_peaks).unwrap_or_default());
    for row in rows.iter_mut() {
        let Some(member) = members.iter().find(|m| m.name == row.krate) else { continue };
        let tests: Vec<&Unit> = units
            .iter()
            .filter(|u| u.name == member.name && u.version == member.version && u.is_test())
            .collect();
        row.test_build_ms = (!tests.is_empty())
            .then(|| (tests.iter().map(|u| u.duration).sum::<f64>() * 1000.0).round() as u64);
        row.test_peak_mb = costs::most_mb(&peaks, &member.name, &[Kind::Test]);
    }

    let (krate, program) = PROGRAM;
    let build = ["build", "--offline", "-p", krate, "--bin", program, "--target-dir", &target_dir];
    // Asked for alone, the program's dependencies may be built with other
    // features than the whole has: built so once before anything is timed.
    timed(repo, &build, &with(&other_peaks))?;
    let largest = costs::largest(rows, top);
    println!(
        "building the program again after a change to each of the {} largest crates it is built from, twice",
        largest.len()
    );
    // Twice, the second time in the other order, and the lower kept: on a
    // shared machine one build in a dozen is slowed by what else runs, and
    // the first after the warming build was slower than the rest whichever
    // crate it was (28.9 s for `deciding`, which fourteen crates are built on,
    // where `kernel`, which fifty-five are, took 17.8 s).
    let mut took: BTreeMap<String, Vec<u128>> = BTreeMap::new();
    let mut order = largest.clone();
    for _ in 0..2 {
        for name in &order {
            let Some(member) = members.iter().find(|m| &m.name == name) else { continue };
            let file = ["src/lib.rs", "src/main.rs"]
                .iter()
                .map(|file| repo.root.join(&member.dir).join(file))
                .find(|file| file.is_file());
            let Some(file) = file else { continue };
            took.entry(name.clone())
                .or_default()
                .push(changed(&file, || timed(repo, &build, &with(&other_peaks)))?);
        }
        order.reverse();
    }
    for name in largest {
        let Some(times) = took.get(&name) else { continue };
        let said: Vec<String> = times.iter().map(|ms| format!("{:.1} s", *ms as f64 / 1000.0)).collect();
        println!("  {name:<12} {}", said.join(", "));
        if let Some(row) = rows.iter_mut().find(|row| row.krate == name) {
            row.rebuild_ms = times.iter().min().map(|ms| *ms as u64);
        }
    }
    Ok(())
}

/// Does `build` with `file` looking changed, as an edit makes it look to
/// cargo (its time of change is what cargo goes by), and gives the file
/// its time back after, so that the tree is left as it was found.
fn changed(file: &Path, build: impl FnOnce() -> Result<u128, String>) -> Result<u128, String> {
    let open = || std::fs::File::options().append(true).open(file);
    let was =
        open().and_then(|f| f.metadata()?.modified()).map_err(|err| format!("{}: {err}", file.display()))?;
    open()
        .and_then(|f| f.set_modified(SystemTime::now()))
        .map_err(|err| format!("{}: {err}", file.display()))?;
    let took = build();
    let _ = open().and_then(|f| f.set_modified(was));
    took
}

fn report(target: &Path) -> Result<Vec<Unit>, String> {
    let file = target.join("cargo-timings").join("cargo-timing.html");
    let text =
        std::fs::read_to_string(&file).map_err(|err| format!("could not read {}: {err}", file.display()))?;
    costs::units(&text)
}

fn output(repo: &Repo, program: &str, args: &[&str], env: &[(String, String)]) -> Result<String, String> {
    let done = Command::new(program)
        .args(args)
        .envs(env.iter().map(|(key, value)| (key, value)))
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("could not run {program}: {err}"))?;
    if !done.status.success() {
        let said = String::from_utf8_lossy(&done.stderr);
        return Err(format!("`{program} {}` failed:\n{}", args.join(" "), said.trim_end()));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}

fn timed(repo: &Repo, args: &[&str], env: &[(String, String)]) -> Result<u128, String> {
    let started = Instant::now();
    output(repo, "cargo", args, env)?;
    Ok(started.elapsed().as_millis())
}

/// The commit checked out, and `+` where the tree differs from it.
fn commit(repo: &Repo) -> String {
    let id = output(repo, "git", &["rev-parse", "--short", "HEAD"], &[]).unwrap_or_default();
    let changed = output(repo, "git", &["status", "--porcelain", "-uno"], &[]).unwrap_or_default();
    format!("{}{}", id.trim(), if changed.trim().is_empty() { "" } else { "+" })
}

/// Says each row to a factory with the command line, as `crate.measured`.
/// Where it goes is the environment's (`MW_URL`, its key, and `MW_PROJECT`,
/// the project whose table it fills): this never chooses an address.
fn emit(repo: &Repo, rows: &[Row]) -> Result<(), String> {
    let cli = repo.brand("cli").ok_or("brand.toml has no `cli`")?;
    let prefix = repo.brand("env_prefix").ok_or("brand.toml has no `env_prefix`")?;
    // Of which project it is: one that names none is heard only by what somebody who opens everything set up.
    let of = std::env::var(format!("{prefix}_PROJECT")).ok().filter(|project| !project.is_empty());
    let mut failed = Vec::new();
    for row in rows {
        let done = Command::new(&cli)
            .args(["emit", "crate.measured"])
            .args(of.iter().map(|project| format!("project={project}")))
            .args(["--data", &row.json(), "--from", "crate-costs"])
            .stdin(Stdio::null())
            .output();
        match done {
            Ok(done) if done.status.success() => {}
            Ok(done) => {
                failed.push(format!("{}: {}", row.krate, String::from_utf8_lossy(&done.stderr).trim()))
            }
            Err(err) => failed.push(format!("{}: could not run `{cli}`: {err}", row.krate)),
        }
    }
    println!("{} of {} rows said as crate.measured", rows.len() - failed.len(), rows.len());
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "some rows were not said (they are kept in {HISTORY}; `--emit --last` says them again):\n{}",
            failed.join("\n")
        ))
    }
}

fn show(rows: &[Row]) {
    let Some(first) = rows.first() else { return };
    println!(
        "\n{} at {}, the ceiling {} lines, {} jobs on {} processors, load {} ({})",
        first.at,
        first.commit,
        first.ceiling,
        first.jobs,
        first.cpus,
        first.load.map_or("not said".into(), |load| format!("{load:.2}")),
        if first.quiet { "quiet" } else { "busy" }
    );
    println!(
        "{:<12} {:>7} {:>7} {:>5} {:>8} {:>5} {:>5} {:>5} {:>8} {:>4} {:>8} {:>9} {:>9} {:>9} {:>9}",
        "crate",
        "lines",
        "tests",
        "files",
        "largest",
        "deps",
        "above",
        "below",
        "clean",
        "path",
        "peak",
        "rebuild",
        "test bld",
        "test pk",
        "tests ran"
    );
    let seconds =
        |millis: Option<u64>| millis.map_or("-".to_string(), |ms| format!("{:.1} s", ms as f64 / 1000.0));
    let mb = |most: Option<u64>| most.map_or("-".to_string(), |mb| format!("{mb} MB"));
    let level = |levels: Option<usize>| levels.map_or("-".to_string(), |n| n.to_string());
    for row in rows {
        println!(
            "{:<12} {:>7} {:>7} {:>5} {:>8} {:>5} {:>5} {:>5} {:>8} {:>4} {:>8} {:>9} {:>9} {:>9} {:>9}",
            row.krate,
            row.src_lines,
            row.test_lines,
            row.files,
            row.largest_lines,
            row.dependents,
            level(row.levels_above),
            level(row.levels_below),
            seconds(row.clean_ms),
            if row.longest_path { "yes" } else { "" },
            mb(row.peak_mb),
            seconds(row.rebuild_ms),
            seconds(row.test_build_ms),
            mb(row.test_peak_mb),
            seconds(row.tests_ms)
        );
    }
    println!(
        "\nabove, below: the longest chain of crates built on it, and under it; rebuild: the program built again after a change to the crate, for the {} largest it is built from; peak: the compiler's most memory for the crate (not the linker); tests ran: from the last line of {BUILD_HISTORY}, empty under a second",
        first.rebuild_top
    );
}

/// What the `budget` gate holds of the last run of the history: the worst
/// rebuild after a change to one crate and the compiler's worst peak, each
/// to its figure in the budget where the budget names one, and the run to
/// the ceiling in force. Problems, each a sentence, and what to say where
/// there are none.
pub fn held(repo: &Repo) -> (Vec<String>, Option<String>) {
    let budget = repo.read(BUDGET).unwrap_or_default();
    let figure = |key: &str| brand_value(&budget, key).and_then(|value| value.parse::<f64>().ok());
    let (rebuild_s, peak_mb) = (figure("crate_rebuild_s"), figure("crate_peak_mb"));
    if rebuild_s.is_none() && peak_mb.is_none() {
        return (Vec::new(), None);
    }
    let rows = costs::history(&repo.read(HISTORY).unwrap_or_default());
    let run = costs::last_run(&rows);
    let Some(first) = run.first() else {
        return (
            vec![format!(
                "no crate has been measured yet; run `cargo xtask crate-costs`, which starts {HISTORY}"
            )],
            None,
        );
    };
    let mut problems = Vec::new();
    let worst_rebuild = costs::worst(run, |row| row.rebuild_ms);
    let worst_peak = costs::worst(run, |row| row.peak_mb);
    let busy = if first.quiet { "" } else { ", on a busy machine" };
    if let (Some(may), Some((krate, millis))) = (rebuild_s, worst_rebuild)
        && millis as f64 / 1000.0 > may
    {
        problems.push(format!(
            "the program took {:.1} s to build again after a change to `{krate}` on {}{busy}, and may take {may:.0} s. Find what made it slow (`cargo build --timings`, and the crate's dependents in {HISTORY}) before raising `crate_rebuild_s` in {BUDGET}",
            millis as f64 / 1000.0,
            first.date
        ));
    }
    if let (Some(may), Some((krate, mb))) = (peak_mb, worst_peak)
        && mb as f64 > may
    {
        problems.push(format!(
            "the compiler held {mb} MB for `{krate}` on {}{busy}, and may hold {may:.0} MB. A crate that large in memory is one to split; raise `crate_peak_mb` in {BUDGET} only for something worth having",
            first.date
        ));
    }
    if first.ceiling != MAX_CRATE_LINES {
        problems.push(format!(
            "the ceiling on a crate's lines is {MAX_CRATE_LINES} and the crates were last measured under {} ({}). Run `cargo xtask crate-costs` so that {HISTORY} says what the change did",
            first.ceiling, first.date
        ));
    }
    let said = |worst: Option<(&str, u64)>, unit: &dyn Fn(u64) -> String| {
        worst.map_or("not measured".to_string(), |(krate, value)| format!("{} (`{krate}`)", unit(value)))
    };
    let note = format!(
        "a crate's worst rebuild {}, the compiler's worst peak {}, measured {} under the {} ceiling{busy}",
        said(worst_rebuild, &|ms| format!("{:.1} s", ms as f64 / 1000.0)),
        said(worst_peak, &|mb| format!("{mb} MB")),
        first.date,
        first.ceiling
    );
    (problems, Some(note))
}
