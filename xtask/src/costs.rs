//! What each crate costs (card 1283): the arithmetic and the reading behind
//! `cargo xtask crate-costs`, which measures them and keeps a row per crate
//! per run in `docs/crate-history.csv`.
//!
//! The ceiling on a crate's lines was raised from 15,000 to 25,000 on
//! 2026-12-10, and may be raised again; the owner asked for measurements
//! that tell what a raise did to the codebase. A crate's lines are one
//! side of it; what it costs is the other: how many crates rebuild when it
//! changes, what it takes of a build from nothing and whether the build
//! waited on it, what a change to it costs the program, and how much
//! memory the compiler took for it. Here is what is read from cargo
//! (its timings report, `cargo metadata`), from the system (`/proc`), and
//! from the history, as plain functions a test can ask.

use std::collections::{BTreeMap, BTreeSet};

use crate::json::{Json, quoted};

/// The history, one row per crate per run, kept with the source.
pub const HISTORY: &str = "docs/crate-history.csv";

/// A machine is quiet, for these rows, when its load average as the run
/// began is at most this much per processor: an eighth, 4 on 32. A row
/// measured on a busier one is kept, and says so, so that it is not set
/// beside a quiet one as though they were alike.
pub const QUIET_LOAD_PER_CPU: f64 = 0.125;

/// The columns of the history, in order.
pub const COLUMNS: &str = "date,at,commit,ceiling,crate,src_lines,test_lines,files,largest_file,largest_lines,dependents,in_factory,clean_ms,longest_path,peak_mb,rebuild_ms,rebuild_top,test_build_ms,test_peak_mb,tests_ms,jobs,cpus,load,quiet,levels_above,levels_below";

/// One unit of a build, as cargo's timings report says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    /// Cargo's own number for it (`i`), which is not where it is in the
    /// list: the list is in the order the units began, and the units each
    /// let begin are named by this number.
    pub number: usize,
    pub name: String,
    pub version: String,
    /// What of the package it is: empty for its library, ` factory "bin"`,
    /// ` suite "test"`, ` build-script "custom-build"`, and so on.
    pub target: String,
    /// `todo` for a compile, `run-custom-build` for a build script run.
    pub mode: String,
    pub start: f64,
    pub duration: f64,
    /// The units that could begin once this one was done, and once its
    /// metadata was: cargo names each unit in the list of the one it was
    /// last waiting for.
    pub unblocked: Vec<usize>,
    pub unblocked_rmeta: Vec<usize>,
}

impl Unit {
    pub fn end(&self) -> f64 {
        self.start + self.duration
    }

    /// Whether this unit compiles a package's test program.
    pub fn is_test(&self) -> bool {
        self.target.contains("\"test\"") || self.target.contains("(test)")
    }
}

/// The units of a build, read from the report `cargo build --timings`
/// writes (`cargo-timing.html`). Cargo 1.98 writes it as a page only
/// (`--timings=json` is unstable), with the units as data in its script.
pub fn units(report: &str) -> Result<Vec<Unit>, String> {
    let begin = "const UNIT_DATA = ";
    let from = report.find(begin).ok_or("the timings report has no UNIT_DATA: cargo may have changed it")?
        + begin.len();
    let to = report[from..].find("\n];").ok_or("the timings report's UNIT_DATA has no end")? + from + 2;
    let data =
        Json::read(&report[from..to]).map_err(|err| format!("the timings report's UNIT_DATA: {err}"))?;
    let indices = |value: &Json| -> Vec<usize> {
        value.list().iter().filter_map(Json::number).map(|n| n as usize).collect()
    };
    data.list()
        .iter()
        .map(|unit| {
            let text = |key: &str| unit.get(key).text().unwrap_or_default().to_string();
            Ok(Unit {
                number: unit.get("i").number().ok_or("a unit with no number")? as usize,
                name: text("name"),
                version: text("version"),
                target: text("target"),
                mode: text("mode"),
                start: unit.get("start").number().ok_or("a unit with no start")?,
                duration: unit.get("duration").number().ok_or("a unit with no duration")?,
                unblocked: indices(unit.get("unblocked_units")),
                unblocked_rmeta: indices(unit.get("unblocked_rmeta_units")),
            })
        })
        .collect()
}

/// The build's longest path: from the unit that finished last, back
/// through the unit each was last waiting for, to one that waited for
/// none. Indices into `units`, the last to finish first. Where a unit
/// began later than what it waited for let it (every job taken), the path
/// still goes through what it waited for: it is the chain of waits.
pub fn longest_path(units: &[Unit]) -> Vec<usize> {
    let at: BTreeMap<usize, usize> = units.iter().enumerate().map(|(at, unit)| (unit.number, at)).collect();
    let mut waited_on: BTreeMap<usize, usize> = BTreeMap::new();
    for (here, unit) in units.iter().enumerate() {
        for next in unit.unblocked.iter().chain(&unit.unblocked_rmeta) {
            if let Some(&next) = at.get(next) {
                waited_on.insert(next, here);
            }
        }
    }
    let Some(last) = (0..units.len()).max_by(|a, b| units[*a].end().total_cmp(&units[*b].end())) else {
        return Vec::new();
    };
    let mut path = vec![last];
    let mut seen = BTreeSet::from([last]);
    while let Some(&before) = waited_on.get(path.last().expect("the path has its first unit")) {
        if !seen.insert(before) {
            break;
        }
        path.push(before);
    }
    path
}

/// A crate of the workspace, as `cargo metadata --no-deps` says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub name: String,
    pub version: String,
    /// Its folder, from the top of the workspace (`crates/kernel`).
    pub dir: String,
    /// The crates of the workspace it is built on: normal and build
    /// dependencies, not those only its tests use.
    pub uses: Vec<String>,
}

/// The workspace's crates, from `cargo metadata --no-deps --format-version 1`.
pub fn members(metadata: &str) -> Result<Vec<Member>, String> {
    let data = Json::read(metadata).map_err(|err| format!("cargo metadata: {err}"))?;
    let root = data.get("workspace_root").text().ok_or("cargo metadata said no workspace_root")?;
    let root = format!("{}/", root.trim_end_matches(['/', '\\']));
    let packages = data.get("packages").list();
    let names: BTreeSet<&str> = packages.iter().filter_map(|p| p.get("name").text()).collect();
    let mut found = Vec::new();
    for package in packages {
        let name = package.get("name").text().unwrap_or_default().to_string();
        let manifest = package.get("manifest_path").text().unwrap_or_default().replace('\\', "/");
        let dir =
            manifest.trim_end_matches("/Cargo.toml").strip_prefix(&root.replace('\\', "/")).unwrap_or("");
        let mut uses: Vec<String> = package
            .get("dependencies")
            .list()
            .iter()
            .filter(|dep| dep.get("kind").text() != Some("dev") && dep.get("path").text().is_some())
            .filter_map(|dep| dep.get("name").text())
            .filter(|dep| names.contains(dep))
            .map(str::to_string)
            .collect();
        uses.sort();
        uses.dedup();
        found.push(Member {
            name,
            version: package.get("version").text().unwrap_or_default().to_string(),
            dir: dir.to_string(),
            uses,
        });
    }
    Ok(found)
}

/// How many crates of the workspace are built on each, near or far: what
/// rebuilds when it changes.
pub fn dependents(members: &[Member]) -> BTreeMap<String, usize> {
    members
        .iter()
        .map(|one| {
            let count =
                members.iter().filter(|other| built_on(members, &other.name).contains(&one.name)).count();
            (one.name.clone(), count)
        })
        .collect()
}

/// Every crate of the workspace `name` is built on, near or far, not
/// counting itself.
pub fn built_on(members: &[Member], name: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut next = vec![name.to_string()];
    while let Some(one) = next.pop() {
        let Some(member) = members.iter().find(|member| member.name == one) else { continue };
        for used in &member.uses {
            if found.insert(used.clone()) {
                next.push(used.clone());
            }
        }
    }
    found.remove(name);
    found
}

/// How many levels of the workspace are built on each crate and under it:
/// the longest chain of crates, each built on the one before, from it up
/// to a crate nothing is built on (`above`), and from it down to one built
/// on no crate of the workspace (`below`), counted in crates, not counting
/// itself. A change to a crate is checked again a level at a time up its
/// chain above, whatever the processors: what `dependents` cannot say, as
/// forty crates side by side cost one level and forty in a line forty.
pub fn levels(members: &[Member]) -> BTreeMap<String, Levels> {
    let uses: BTreeMap<&str, Vec<&str>> = members
        .iter()
        .map(|member| (member.name.as_str(), member.uses.iter().map(String::as_str).collect()))
        .collect();
    let mut used_by: BTreeMap<&str, Vec<&str>> = uses.keys().map(|name| (*name, Vec::new())).collect();
    for (name, under) in &uses {
        for one in under {
            used_by.entry(one).or_default().push(name);
        }
    }
    let (mut above, mut below) = (BTreeMap::new(), BTreeMap::new());
    members
        .iter()
        .map(|member| {
            let name = member.name.as_str();
            let levels = Levels {
                above: longest(name, &used_by, &mut above, &mut BTreeSet::new()),
                below: longest(name, &uses, &mut below, &mut BTreeSet::new()),
            };
            (member.name.clone(), levels)
        })
        .collect()
}

/// A crate's levels above and below it, as `levels` counts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    pub above: usize,
    pub below: usize,
}

/// The longest chain from `name` along `next`, in steps, each crate's kept
/// in `known`. Cargo allows no cycle; were one there, the crate met again
/// on the way ends that chain rather than going round for ever.
fn longest<'a>(
    name: &'a str,
    next: &BTreeMap<&'a str, Vec<&'a str>>,
    known: &mut BTreeMap<&'a str, usize>,
    on_the_way: &mut BTreeSet<&'a str>,
) -> usize {
    if let Some(&steps) = known.get(name) {
        return steps;
    }
    if !on_the_way.insert(name) {
        return 0;
    }
    let mut most = 0;
    for &one in next.get(name).map(Vec::as_slice).unwrap_or_default() {
        most = most.max(longest(one, next, known, on_the_way) + 1);
    }
    on_the_way.remove(name);
    known.insert(name, most);
    most
}

/// What a compiler's run is of its package, as the wrapper writes it down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Library,
    Program,
    Test,
    BuildScript,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Library => "lib",
            Kind::Program => "bin",
            Kind::Test => "test",
            Kind::BuildScript => "build-script",
        }
    }

    fn read(word: &str) -> Option<Kind> {
        [Kind::Library, Kind::Program, Kind::Test, Kind::BuildScript]
            .into_iter()
            .find(|kind| kind.word() == word)
    }

    /// What a compiler's run is, from its arguments: nothing where it
    /// compiles no crate (cargo asking it what it is).
    pub fn of(args: &[String]) -> Option<(String, Kind)> {
        let after = |flag: &str| args.iter().position(|arg| arg == flag).and_then(|at| args.get(at + 1));
        let name = after("--crate-name")?;
        let kind = if args.iter().any(|arg| arg == "--test") {
            Kind::Test
        } else if name.starts_with("build_script_") {
            Kind::BuildScript
        } else if after("--crate-type").is_some_and(|kind| kind == "bin") {
            Kind::Program
        } else {
            Kind::Library
        };
        Some((name.clone(), kind))
    }
}

/// The most memory one compiler's run held, as written down.
#[derive(Clone, Debug, PartialEq)]
pub struct Peak {
    pub package: String,
    pub krate: String,
    pub kind: Kind,
    pub kb: u64,
    pub millis: u64,
}

impl Peak {
    /// One line, written whole at once by the wrapper so that many
    /// compilers at once never mix their lines.
    pub fn line(&self) -> String {
        format!("{}\t{}\t{}\t{}\t{}\n", self.package, self.krate, self.kind.word(), self.kb, self.millis)
    }
}

/// The lines the wrapper wrote; a line that does not read is passed over.
pub fn peaks(text: &str) -> Vec<Peak> {
    text.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let [package, krate, kind, kb, millis] = cells.as_slice() else { return None };
            Some(Peak {
                package: package.to_string(),
                krate: krate.to_string(),
                kind: Kind::read(kind)?,
                kb: kb.parse().ok()?,
                millis: millis.parse().ok()?,
            })
        })
        .collect()
}

/// The most of a package's peaks that are of the kinds asked, in MB.
pub fn most_mb(peaks: &[Peak], package: &str, kinds: &[Kind]) -> Option<u64> {
    peaks
        .iter()
        .filter(|peak| peak.package == package && kinds.contains(&peak.kind))
        .map(|peak| peak.kb.div_ceil(1024))
        .max()
}

/// The most memory a process has held so far, in kB, from its
/// `/proc/<pid>/status` (`VmHWM`, which the kernel keeps).
pub fn high_water_kb(status: &str) -> Option<u64> {
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    line.trim_start_matches("VmHWM:").trim().trim_end_matches("kB").trim().parse().ok()
}

/// The load average over the last minute, from `/proc/loadavg`.
pub fn load_average(loadavg: &str) -> Option<f64> {
    loadavg.split_whitespace().next()?.parse().ok()
}

/// How many processors the machine has, from `/sys/devices/system/cpu/online`
/// (`0-31`, or `0-3,8-11`): the machine's, where the run itself may be
/// held to fewer (a lane's eight), since the load average is the machine's.
pub fn online_cpus(online: &str) -> Option<usize> {
    let mut count = 0;
    for part in online.trim().split(',') {
        count += match part.split_once('-') {
            Some((from, to)) => to.trim().parse::<usize>().ok()?.checked_sub(from.trim().parse().ok()?)? + 1,
            None => {
                part.trim().parse::<usize>().ok()?;
                1
            }
        };
    }
    (count > 0).then_some(count)
}

/// Whether a machine of `cpus` processors at `load` is quiet enough that
/// a row measured on it may be set beside another quiet one.
pub fn quiet(load: f64, cpus: usize) -> bool {
    load <= cpus as f64 * QUIET_LOAD_PER_CPU
}

/// What a crate's tests took in a line of `docs/build-history.csv`
/// (`api:389991 runner:52798 others:2645`): nothing for one under the
/// second the line names crates from, which it puts with the others.
pub fn tests_ms(by_crate: &str, krate: &str) -> Option<u64> {
    by_crate
        .split_whitespace()
        .filter_map(|one| one.split_once(':'))
        .find(|(name, _)| *name == krate)
        .and_then(|(_, millis)| millis.parse().ok())
}

/// The day and the moment, in UTC, of so many seconds since 1970:
/// `2026-12-10` and `2026-12-10T19:42:07+00:00`.
pub fn moment(seconds: u64) -> (String, String) {
    let days = (seconds / 86_400) as i64;
    let in_day = seconds % 86_400;
    // Days to a civil date, by the usual arithmetic on 400-year cycles.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let date = format!("{year:04}-{month:02}-{day:02}");
    let at = format!("{date}T{:02}:{:02}:{:02}+00:00", in_day / 3600, in_day / 60 % 60, in_day % 60);
    (date, at)
}

/// A crate's row of a run. A figure that was not measured is nothing,
/// written as an empty cell, never as nought.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub date: String,
    /// When the run began: every row of one run says the same.
    pub at: String,
    pub commit: String,
    /// The ceiling on a crate's lines in force (`MAX_CRATE_LINES`).
    pub ceiling: usize,
    pub krate: String,
    /// Its lines under `src/`, as the ceiling counts them.
    pub src_lines: usize,
    /// Its lines of Rust under `tests/`.
    pub test_lines: usize,
    pub files: usize,
    pub largest_file: String,
    pub largest_lines: usize,
    pub dependents: usize,
    /// Whether the program (`factory`) is built from it.
    pub in_factory: bool,
    /// What its units took of a build from nothing, compiling and running its build script.
    pub clean_ms: Option<u64>,
    pub longest_path: bool,
    /// The most memory the compiler held for its library, program or build script.
    pub peak_mb: Option<u64>,
    /// The program built again after a change to a file of it.
    pub rebuild_ms: Option<u64>,
    /// How many of the largest crates the program was built again for, this run.
    pub rebuild_top: usize,
    pub test_build_ms: Option<u64>,
    pub test_peak_mb: Option<u64>,
    /// What its tests took to run in the last line of `docs/build-history.csv`.
    pub tests_ms: Option<u64>,
    pub jobs: String,
    pub cpus: usize,
    /// The load average as the run began; nothing where the system does not say.
    pub load: Option<f64>,
    pub quiet: bool,
    /// The longest chain of crates built on it, up to one nothing is built
    /// on (`levels`); nothing in a row written before it was counted.
    pub levels_above: Option<usize>,
    /// The longest chain of crates under it, down to one built on none.
    pub levels_below: Option<usize>,
}

fn cell<T: ToString>(value: Option<T>) -> String {
    value.map_or(String::new(), |value| value.to_string())
}

fn yes(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

impl Row {
    /// The row as a line of the history, under `COLUMNS`.
    pub fn csv(&self) -> String {
        [
            self.date.clone(),
            self.at.clone(),
            self.commit.clone(),
            self.ceiling.to_string(),
            self.krate.clone(),
            self.src_lines.to_string(),
            self.test_lines.to_string(),
            self.files.to_string(),
            self.largest_file.clone(),
            self.largest_lines.to_string(),
            self.dependents.to_string(),
            yes(self.in_factory).to_string(),
            cell(self.clean_ms),
            yes(self.longest_path).to_string(),
            cell(self.peak_mb),
            cell(self.rebuild_ms),
            self.rebuild_top.to_string(),
            cell(self.test_build_ms),
            cell(self.test_peak_mb),
            cell(self.tests_ms),
            self.jobs.clone(),
            self.cpus.to_string(),
            self.load.map_or(String::new(), |load| format!("{load:.2}")),
            yes(self.quiet).to_string(),
            cell(self.levels_above),
            cell(self.levels_below),
        ]
        .join(",")
    }

    /// A line of the history read back; nothing for one that does not read.
    pub fn read(line: &str) -> Option<Row> {
        let cells: Vec<&str> = line.split(',').collect();
        let at = |n: usize| cells.get(n).map(|cell| cell.trim()).unwrap_or_default();
        let number = |n: usize| at(n).parse::<usize>().ok();
        let maybe = |n: usize| at(n).parse::<u64>().ok();
        Some(Row {
            date: at(0).to_string(),
            at: at(1).to_string(),
            commit: at(2).to_string(),
            ceiling: number(3)?,
            krate: Some(at(4)).filter(|name| !name.is_empty())?.to_string(),
            src_lines: number(5)?,
            test_lines: number(6)?,
            files: number(7)?,
            largest_file: at(8).to_string(),
            largest_lines: number(9)?,
            dependents: number(10)?,
            in_factory: at(11) == "yes",
            clean_ms: maybe(12),
            longest_path: at(13) == "yes",
            peak_mb: maybe(14),
            rebuild_ms: maybe(15),
            rebuild_top: number(16)?,
            test_build_ms: maybe(17),
            test_peak_mb: maybe(18),
            tests_ms: maybe(19),
            jobs: at(20).to_string(),
            cpus: number(21)?,
            load: at(22).parse().ok(),
            quiet: at(23) == "yes",
            levels_above: number(24),
            levels_below: number(25),
        })
    }

    /// What `crate.measured` says of the row, as JSON: numbers as numbers,
    /// each yes or no a word, and what was not measured left out, so that
    /// the row's cell stays empty and is never nought. `measure` is the
    /// row's key: said again, the same row is changed.
    pub fn json(&self) -> String {
        let mut fields: Vec<(&str, String)> = vec![
            ("measure", quoted(&format!("{} {}", self.at, self.krate))),
            ("title", quoted(&format!("{} · {}", self.krate, self.date))),
            ("date", quoted(&self.date)),
            ("at", quoted(&self.at)),
            ("commit", quoted(&self.commit)),
            ("ceiling", self.ceiling.to_string()),
            ("crate", quoted(&self.krate)),
            ("src_lines", self.src_lines.to_string()),
            ("test_lines", self.test_lines.to_string()),
            ("files", self.files.to_string()),
            ("largest_file", quoted(&self.largest_file)),
            ("largest_lines", self.largest_lines.to_string()),
            ("dependents", self.dependents.to_string()),
            ("in_factory", quoted(yes(self.in_factory))),
            ("longest_path", quoted(yes(self.longest_path))),
            ("rebuild_top", self.rebuild_top.to_string()),
            ("jobs", quoted(&self.jobs)),
            ("cpus", self.cpus.to_string()),
            ("quiet", quoted(yes(self.quiet))),
        ];
        let optional = [
            ("clean_ms", self.clean_ms),
            ("peak_mb", self.peak_mb),
            ("rebuild_ms", self.rebuild_ms),
            ("test_build_ms", self.test_build_ms),
            ("test_peak_mb", self.test_peak_mb),
            ("tests_ms", self.tests_ms),
            ("levels_above", self.levels_above.map(|n| n as u64)),
            ("levels_below", self.levels_below.map(|n| n as u64)),
        ];
        fields.extend(optional.into_iter().filter_map(|(key, value)| Some((key, value?.to_string()))));
        if let Some(load) = self.load {
            fields.push(("load", format!("{load:.2}")));
        }
        let inside: Vec<String> =
            fields.iter().map(|(key, value)| format!("{}:{value}", quoted(key))).collect();
        format!("{{{}}}", inside.join(","))
    }
}

/// The rows of the history, in the order they were written.
pub fn history(text: &str) -> Vec<Row> {
    text.lines().skip(1).filter_map(Row::read).collect()
}

/// The rows of the last run in the history.
pub fn last_run(rows: &[Row]) -> &[Row] {
    let Some(last) = rows.last() else { return &[] };
    let from = rows.iter().rposition(|row| row.at != last.at).map_or(0, |at| at + 1);
    &rows[from..]
}

/// The worst of a run's rows by one figure, with the crate it was of.
pub fn worst(rows: &[Row], figure: impl Fn(&Row) -> Option<u64>) -> Option<(&str, u64)> {
    rows.iter().filter_map(|row| Some((row.krate.as_str(), figure(row)?))).max_by_key(|(_, value)| *value)
}

/// The crates the program is built again for: the `top` largest of those
/// it is built from, by their lines.
pub fn largest(rows: &[Row], top: usize) -> Vec<String> {
    let mut built: Vec<&Row> = rows.iter().filter(|row| row.in_factory).collect();
    built.sort_by_key(|row| std::cmp::Reverse(row.src_lines));
    built.into_iter().take(top).map(|row| row.krate.clone()).collect()
}

/// A build can run under both a step limit and a shared factory limit.
/// Compare counters across this compile so an earlier kill cannot explain it.
pub struct MemoryGroup {
    directory: std::path::PathBuf,
    killed: u64,
    limits: Vec<(std::path::PathBuf, u64)>,
}

fn counter(at: &std::path::Path, key: &str) -> Option<u64> {
    let events = std::fs::read_to_string(at.join("memory.events.local")).ok()?;
    events.lines().find_map(|line| {
        let (name, value) = line.split_once(' ')?;
        (name == key).then(|| value.parse().ok()).flatten()
    })
}

impl MemoryGroup {
    pub fn current() -> Option<Self> {
        let groups = std::fs::read_to_string("/proc/self/cgroup").ok()?;
        let name = groups.lines().find_map(|line| line.strip_prefix("0::/"))?;
        Self::read(std::path::Path::new("/sys/fs/cgroup"), name)
    }

    pub fn read(root: &std::path::Path, name: &str) -> Option<Self> {
        let directory = root.join(name);
        let killed = counter(&directory, "oom_kill")?;
        let limits = directory
            .ancestors()
            .take_while(|at| at.starts_with(root))
            .filter_map(|at| Some((at.to_owned(), counter(at, "oom")?)))
            .collect();
        Some(Self { directory, killed, limits })
    }

    /// The system counts the victim where it ran, and the shortage where the limit held.
    pub fn failure(&self) -> Option<String> {
        if counter(&self.directory, "oom_kill")? <= self.killed {
            return None;
        }
        let mut why = "The system killed a process in the build group for lack of memory.".to_string();
        if let Some((at, _)) =
            self.limits.iter().find(|(at, before)| counter(at, "oom").is_some_and(|n| n > *before))
        {
            let mib = |file| {
                std::fs::read_to_string(at.join(file))
                    .ok()?
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .map(|n| n.div_ceil(1 << 20))
            };
            if let (Some(peak), Some(limit)) = (mib("memory.peak"), mib("memory.max")) {
                let group = if at == &self.directory { "build" } else { "shared" };
                why.push_str(&format!(
                    " The {group} group peaked at {peak} MiB with a limit of {limit} MiB."
                ));
            }
        }
        Some(why)
    }
}
