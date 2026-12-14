//! `cargo xtask search-costs`: what a search costs, measured on the
//! measuring set (card 1299), kept a row a group and a query a run in
//! `docs/search-history.csv`, and held to `build-budget.toml` by the
//! `budget` gate. How the rows are made and held is `xtask::searched`; what
//! is measured, on what, and how to read it is in `docs/build-times.md`,
//! *What a search costs*.
//!
//! The set is a test of the engine's suite (`sifted`'s `timed`), which
//! times its queries where it is told where to write them, and does
//! nothing in a gate: so the corpus, the queries and what each is to find
//! are one, written once, and the gate checks what each finds every time
//! with no times taken. It is built in the profile an installed copy is
//! (`fast`, its own folder of `target/`), so that a debug build's times (two to
//! ten times as long for the engine's own Rust) are never set beside an
//! installed program's.

use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::costs;
use xtask::searched::{self, GROUP, HISTORY, Row, Sample};

use crate::repo::Repo;

const BUDGET: &str = "build-budget.toml";
/// The profile an installed copy is built in (`cargo xtask install`).
const PROFILE: &str = "fast";
/// Where the times are written, and the database the cold queries are asked of.
const SCRATCH: &str = "target/search-costs";
const TEST: &str = "timed::the_measuring_set_is_timed_cold_and_warm_where_asked";

pub fn run(repo: &Repo, args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None => {}
        Some("--last") => {
            let rows = searched::history(&repo.read(HISTORY).unwrap_or_default());
            let run = searched::last_run(&rows);
            if run.is_empty() {
                return Err(format!("{HISTORY} has no run to show; `cargo xtask search-costs` measures one"));
            }
            show(run, None);
            return Ok(());
        }
        Some(other) => return Err(format!("`search-costs` takes --last or nothing, not `{other}`")),
    }
    let scratch = repo.root.join(SCRATCH);
    std::fs::create_dir_all(&scratch).map_err(|err| format!("could not make {SCRATCH}: {err}"))?;
    let to = scratch.join("samples.tsv");
    let _ = std::fs::remove_file(&to);
    let test = ["test", "--offline", "--profile", PROFILE, "-p", "sifted", "--test", "suite"];
    println!("building the engine's suite as an installed copy is built ({PROFILE})");
    cargo(repo, &[&test[..], &["--no-run"]].concat(), &[])?;

    let cpus = std::fs::read_to_string("/sys/devices/system/cpu/online")
        .ok()
        .and_then(|text| costs::online_cpus(&text))
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    let load = || std::fs::read_to_string("/proc/loadavg").ok().and_then(|text| costs::load_average(&text));
    let began = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let before = load();
    println!(
        "load average {} on {cpus} processors as it begins; asking the set once to warm and five times timed, warm and cold",
        before.map_or("not said".to_string(), |load| format!("{load:.2}"))
    );
    let to_text = to.to_string_lossy().into_owned();
    cargo(
        repo,
        &[&test[..], &["--", TEST, "--exact", "--nocapture"]].concat(),
        &[("SEARCH_COSTS_TO", &to_text)],
    )?;
    let after = load();
    let (said, samples) = searched::samples(
        &std::fs::read_to_string(&to).map_err(|err| format!("the run wrote no times to {to_text}: {err}"))?,
    )?;
    let quiet = [before, after].iter().all(|load| load.is_some_and(|load| costs::quiet(load, cpus)));
    let (date, at) = costs::moment(began);
    let like = Row {
        date,
        at,
        commit: commit(repo),
        entries: said.get("entries").and_then(|n| n.parse().ok()).unwrap_or_default(),
        profile: PROFILE.to_string(),
        cpus,
        // The higher of the two: a run is as quiet as its busiest end.
        load: match (before, after) {
            (Some(one), Some(other)) => Some(one.max(other)),
            (one, other) => one.or(other),
        },
        quiet,
        ..Row::default()
    };
    let rows = searched::rows(&samples, &like);
    let kept = repo.read(HISTORY).unwrap_or_default();
    let kept: String =
        kept.lines().skip(1).filter(|line| !line.trim().is_empty()).map(|line| format!("{line}\n")).collect();
    let new: String = rows.iter().map(|row| format!("{}\n", row.csv())).collect();
    std::fs::write(repo.root.join(HISTORY), format!("{}\n{kept}{new}", searched::COLUMNS))
        .map_err(|err| format!("could not write {HISTORY}: {err}"))?;
    show(&rows, Some((&said, &samples)));
    println!("\n{} rows were added to {HISTORY}.", rows.len());
    let (problems, _) = held(repo);
    if problems.is_empty() { Ok(()) } else { Err(problems.join("\n")) }
}

/// What the `budget` gate holds of the last run.
pub fn held(repo: &Repo) -> (Vec<String>, Option<String>) {
    searched::held(&repo.read(BUDGET).unwrap_or_default(), &repo.read(HISTORY).unwrap_or_default())
}

fn show(rows: &[Row], run: Option<(&std::collections::BTreeMap<String, String>, &[Sample])>) {
    let Some(first) = rows.first() else { return };
    println!(
        "\n{} at {}, {} entries, the {} profile, {} processors, load {} ({})",
        first.at,
        first.commit,
        first.entries,
        first.profile,
        first.cpus,
        first.load.map_or("not said".into(), |load| format!("{load:.2}")),
        if first.quiet { "quiet: its times are held" } else { "busy: its times are not held" }
    );
    if let Some((said, _)) = run {
        let get = |name: &str| said.get(name).map_or("?", String::as_str);
        println!(
            "{} bytes said, a database of {} bytes, seeded in {} ms",
            get("bytes"),
            get("file_bytes"),
            get("seeding_ms")
        );
    }
    println!(
        "{:<12} {:<6} {:>8} {:>10} {:>10} {:>10} {:>10}",
        "group", "query", "samples", "cold p50", "cold p95", "warm p50", "warm p95"
    );
    let of = |mode: &str, row: &Row| {
        rows.iter()
            .find(|other| other.mode == mode && other.group == row.group && other.what == row.what)
            .cloned()
    };
    let ms = |row: Option<Row>, p95: bool| {
        row.map_or("-".to_string(), |row| format!("{:.2}", if p95 { row.p95_ms } else { row.p50_ms }))
    };
    let mut said: Vec<(&str, &str)> = Vec::new();
    for row in rows {
        if said.contains(&(row.group.as_str(), row.what.as_str())) {
            continue;
        }
        said.push((&row.group, &row.what));
        let (cold, warm) = (of("cold", row), of("warm", row));
        let what = if row.what == GROUP { "" } else { row.what.as_str() };
        let group = if row.what == GROUP { row.group.as_str() } else { "" };
        println!(
            "{group:<12} {what:<6} {:>8} {:>10} {:>10} {:>10} {:>10}",
            row.samples,
            ms(cold.clone(), false),
            ms(cold, true),
            ms(warm.clone(), false),
            ms(warm, true)
        );
    }
}

fn cargo(repo: &Repo, args: &[&str], env: &[(&str, &str)]) -> Result<(), String> {
    let done = Command::new("cargo")
        .args(args)
        .envs(env.iter().copied())
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .status()
        .map_err(|err| format!("could not run cargo: {err}"))?;
    if done.success() { Ok(()) } else { Err(format!("`cargo {}` failed", args.join(" "))) }
}

/// The commit checked out, and `+` where the tree differs from it.
fn commit(repo: &Repo) -> String {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(&repo.root)
            .output()
            .map(|done| String::from_utf8_lossy(&done.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let id = git(&["rev-parse", "--short", "HEAD"]);
    let changed = git(&["status", "--porcelain", "-uno"]);
    format!("{id}{}", if changed.is_empty() { "" } else { "+" })
}
