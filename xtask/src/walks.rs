//! The client's checks, which of them are walked and how they are shared
//! out: what `cargo xtask walks` is asked, worked out from what it is given.
//!
//! A check is a script of `ui/scripts/` that drives the client in a
//! headless browser against a daemon of its own (`docs/working/client-checks.md`).
//! Some scripts there are no check but what the checks share: a script
//! another one imports is one of those, and walking it would be a pass for
//! nothing. Which are walked is every check, those named, or those a change
//! since a commit touched with the first-run walkthrough, which every walk
//! has; and they are walked in groups side by side, the longest first where
//! an earlier walk said how long each took. The resting-rate checks measure
//! a factory at rest, so they are walked alone after the groups: beside
//! them one read 179 wakes where alone it read 42 (2026-12-05).
//!
//! The running is `xtask/src/walking.rs`; this is asked with cases.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// How it is asked for, said where it is asked wrongly.
pub const USAGE: &str = "cargo xtask walks [--changed-since REV] [--only a,b,c] [--except a,b] [--groups N] \
     [--out DIR] [--rounds N] [--limit SECONDS]";

/// The check every walk has: the first-run story, which goes through
/// most of what a person sees first.
pub const FIRST: &str = "walkthrough";

/// The most groups walked at once where none is asked for. Each group
/// has a daemon and a browser of its own at a time, and three groups
/// beside other work took a machine of 40 GB past its memory once
/// (2026-11-30); more than that also crowd a check's own timings.
pub const MOST_GROUPS: usize = 3;

/// The processors and the memory a group is given where it is worked out
/// how many fit: a daemon, a headless browser and node, each busy at once.
/// A figure to be measured better; it holds the default under
/// `MOST_GROUPS` on a small machine.
pub const CPUS_A_GROUP: usize = 4;
pub const GB_A_GROUP: u64 = 4;

/// How long one check may take before it is ended, where none is asked:
/// the resting-rate checks take seven and a half minutes, once fifteen,
/// and the longest of the rest under two.
pub const LIMIT: Duration = Duration::from_secs(20 * 60);

/// What was asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// Only the checks a change since this commit touched, with `FIRST`.
    pub changed_since: Option<String>,
    /// Only these checks.
    pub only: Vec<String>,
    /// None of these.
    pub except: Vec<String>,
    /// How many groups walk at once; worked out from the machine where
    /// not said.
    pub groups: Option<usize>,
    /// Where what each check printed is kept.
    pub out: Option<PathBuf>,
    /// How many times every chosen check is walked.
    pub rounds: usize,
    /// How long one check may take.
    pub limit: Duration,
}

/// A list said as names with commas between.
fn names(said: &str) -> Vec<String> {
    said.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_string).collect()
}

/// What `args` ask for.
pub fn asked(args: &[String]) -> Result<Asked, String> {
    let mut asked = Asked {
        changed_since: None,
        only: Vec::new(),
        except: Vec::new(),
        groups: None,
        out: None,
        rounds: 1,
        limit: LIMIT,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let value =
            args.next().ok_or_else(|| format!("`{arg}` is followed by what it asks for\nusage: {USAGE}"))?;
        let count = || {
            value
                .parse::<usize>()
                .ok()
                .filter(|count| *count > 0)
                .ok_or_else(|| format!("`{arg}` takes a number, one or more\nusage: {USAGE}"))
        };
        match arg.as_str() {
            "--changed-since" => asked.changed_since = Some(value.clone()),
            "--only" => asked.only.extend(names(value)),
            "--except" => asked.except.extend(names(value)),
            "--groups" => asked.groups = Some(count()?),
            "--out" => asked.out = Some(PathBuf::from(value)),
            "--rounds" => asked.rounds = count()?,
            "--limit" => asked.limit = Duration::from_secs(count()? as u64),
            _ => return Err(format!("`{arg}` is not something walks are told\nusage: {USAGE}")),
        }
    }
    if asked.changed_since.is_some() && !asked.only.is_empty() {
        return Err(format!(
            "`--only` names the checks and `--changed-since` works them out: ask one\nusage: {USAGE}"
        ));
    }
    Ok(asked)
}

/// A script of `ui/scripts/` as it is read: its file's name, with its
/// ending, and what it says.
pub struct Script {
    pub file: String,
    pub text: String,
}

/// The files of the folder that `text` imports, by their names: `from
/// './gear.mjs'` and `import('./gear.mjs')`, in either quote. A script
/// another one only starts (`new URL('./widths.mjs', ..)`) is a check
/// that walks inside another, and is still one.
pub fn imports(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for lead in ["from '", "from \"", "import('", "import(\""] {
        let mut rest = text;
        while let Some(at) = rest.find(lead) {
            rest = &rest[at + lead.len()..];
            let Some(name) = rest.strip_prefix("./") else { continue };
            let end = name.find(['\'', '"']).unwrap_or(name.len());
            let name = &name[..end];
            if !name.contains('/') && !found.iter().any(|one| one == name) {
                found.push(name.to_string());
            }
        }
    }
    found
}

/// The name a check is asked by: its file's, without `.mjs`.
fn stem(file: &str) -> Option<&str> {
    file.strip_suffix(".mjs")
}

/// The checks among `scripts`, by name and in order: every `.mjs` file
/// no other script imports.
pub fn checks(scripts: &[Script]) -> Vec<String> {
    let imported: Vec<String> = scripts.iter().flat_map(|script| imports(&script.text)).collect();
    let mut checks: Vec<String> = scripts
        .iter()
        .filter(|script| !imported.contains(&script.file))
        .filter_map(|script| stem(&script.file).map(str::to_string))
        .collect();
    checks.sort();
    checks
}

/// The checks a change to the files `changed` (said from the top of the
/// repository) touched: each whose own file changed, and each that
/// imports one that changed, however far down.
pub fn touched(changed: &[String], scripts: &[Script]) -> Vec<String> {
    let mut reached: Vec<String> = changed
        .iter()
        .filter_map(|path| path.strip_prefix("ui/scripts/"))
        .filter(|file| !file.contains('/'))
        .map(str::to_string)
        .collect();
    // What imports something reached is reached, until nothing more is.
    loop {
        let more: Vec<String> = scripts
            .iter()
            .filter(|script| !reached.contains(&script.file))
            .filter(|script| imports(&script.text).iter().any(|name| reached.contains(name)))
            .map(|script| script.file.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        reached.extend(more);
    }
    let checks = checks(scripts);
    checks.into_iter().filter(|check| reached.contains(&format!("{check}.mjs"))).collect()
}

/// Refuses a name that is no check, saying the checks with it in their
/// names: taken for nothing, a walk would pass having walked less than
/// was asked.
fn known(checks: &[String], name: &str, flag: &str) -> Result<(), String> {
    if checks.iter().any(|check| check == name) {
        return Ok(());
    }
    let near: Vec<&str> =
        checks.iter().filter(|check| check.contains(name)).map(String::as_str).take(8).collect();
    Err(match near.as_slice() {
        [] => format!(
            "`{name}` (in `{flag}`) is no check of ui/scripts/: a check is named as its file is, without `.mjs`"
        ),
        near => format!(
            "`{name}` (in `{flag}`) is no check of ui/scripts/; those with it in their names: {}",
            near.join(", ")
        ),
    })
}

/// The checks to walk, in order: those named by `--only`, or those
/// `touched` (a change since a commit) with `FIRST`, or every one; less
/// those `--except` names.
pub fn chosen(checks: &[String], asked: &Asked, touched: Option<&[String]>) -> Result<Vec<String>, String> {
    for name in &asked.only {
        known(checks, name, "--only")?;
    }
    for name in &asked.except {
        known(checks, name, "--except")?;
    }
    let mut chosen: Vec<String> = if !asked.only.is_empty() {
        let mut only = Vec::new();
        for name in &asked.only {
            if !only.contains(name) {
                only.push(name.clone());
            }
        }
        only
    } else if let Some(touched) = touched {
        checks.iter().filter(|check| *check == FIRST || touched.contains(check)).cloned().collect()
    } else {
        checks.to_vec()
    };
    chosen.retain(|check| !asked.except.contains(check));
    Ok(chosen)
}

/// Whether `check` measures a factory at rest, or how long the client takes to load (`firstload`, card 1296) or to
/// reload (`reload`, card 1318), and is walked alone: the time each takes is the machine's as much as its own beside
/// other checks.
pub fn resting(check: &str) -> bool {
    check == "restrate" || check.starts_with("restrate-") || check == "firstload" || check == "reload"
}

/// `chosen` told apart: those walked in groups, and those walked alone
/// after them.
pub fn apart(chosen: &[String]) -> (Vec<String>, Vec<String>) {
    chosen.iter().cloned().partition(|check| !resting(check))
}

/// How many groups walk at once where none is asked: as many as the
/// processors and the memory there is (`None` where the system does not
/// say) give room for, one at least and `MOST_GROUPS` at most.
pub fn groups_for(cpus: usize, available_gb: Option<u64>) -> usize {
    let by_cpus = cpus / CPUS_A_GROUP;
    let by_memory = available_gb.map_or(MOST_GROUPS, |gb| (gb / GB_A_GROUP) as usize);
    by_cpus.min(by_memory).clamp(1, MOST_GROUPS)
}

/// The memory the system says it has to give, in whole GB, from what
/// Linux writes in `/proc/meminfo` (`MemAvailable: 21474836 kB`).
pub fn available_gb(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kb: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kb / (1024 * 1024))
}

/// How long each check took, by what a walk wrote of it (`line`): the
/// seconds of each line that says them, the last where one is said twice.
pub fn took(walked: &str) -> Vec<(String, u64)> {
    let mut took: Vec<(String, u64)> = Vec::new();
    for line in walked.lines() {
        let Some((name, rest)) = line.split_once(": ") else { continue };
        let Some(seconds) = rest.rsplit_once(", ").and_then(|(_, last)| last.strip_suffix(" s")) else {
            continue;
        };
        let Ok(seconds) = seconds.parse::<u64>() else { continue };
        took.retain(|(one, _)| one != name);
        took.push((name.to_string(), seconds));
    }
    took
}

/// `checks` shared among `groups` groups, each in the order it is walked.
/// Where `took` says how long a check took before, the longest is given
/// first to the group with the least to walk, so that the groups end
/// near together; one it says nothing of counts as the middle of those
/// it does. Where it says nothing of any, they are dealt in turn, and no
/// group has more than one more than another.
pub fn grouped(checks: &[String], groups: usize, took: &[(String, u64)]) -> Vec<Vec<String>> {
    let groups = groups.clamp(1, checks.len().max(1));
    let mut known: Vec<u64> = took.iter().map(|(_, seconds)| *seconds).collect();
    known.sort_unstable();
    let middle = known.get(known.len() / 2).copied().unwrap_or(1).max(1);
    let seconds = |check: &str| {
        took.iter().find(|(one, _)| one == check).map_or(middle, |(_, seconds)| (*seconds).max(1))
    };
    let mut order: Vec<&String> = checks.iter().collect();
    // Longest first; the same length keeps the order it was given in.
    order.sort_by_key(|check| std::cmp::Reverse(seconds(check)));
    let mut shared: Vec<(u64, Vec<String>)> = vec![(0, Vec::new()); groups];
    for check in order {
        let least =
            (0..groups).min_by_key(|at| (shared[*at].0, shared[*at].1.len(), *at)).expect("there is a group");
        shared[least].0 += seconds(check);
        shared[least].1.push(check.clone());
    }
    shared.into_iter().map(|(_, group)| group).filter(|group| !group.is_empty()).collect()
}

/// How a check came out.
#[derive(Clone, Debug, PartialEq)]
pub enum Came {
    /// It ended by itself, with this code.
    Exit(i32),
    /// It ended with no code: a signal ended it.
    Killed,
    /// It was still going at the limit, and was ended.
    Limit,
    /// It could not be started; why.
    Unstarted(String),
}

impl Came {
    pub fn passed(&self) -> bool {
        *self == Came::Exit(0)
    }
}

/// The line a walk writes of a check, as the group scripts before it did:
/// `name: exit N, S s`.
pub fn line(check: &str, came: &Came, seconds: u64) -> String {
    let how = match came {
        Came::Exit(code) => format!("exit {code}"),
        Came::Killed => "exit killed".to_string(),
        Came::Limit => "exit ended at the limit".to_string(),
        Came::Unstarted(why) => format!("exit unstarted ({why})"),
    };
    format!("{check}: {how}, {seconds} s")
}

/// Where what `check` printed is kept in round `round` of `rounds`: in
/// the folder itself for a walk of one round, as the group scripts kept
/// it, and in a folder for each round otherwise.
pub fn printed(out: &Path, check: &str, round: usize, rounds: usize) -> PathBuf {
    let folder = if rounds > 1 { out.join(format!("round-{round}")) } else { out.to_path_buf() };
    folder.join(format!("{check}.out"))
}

/// The verdict, the last line a walk prints: every check passed, or which
/// did not and where what they printed is; and what was left running.
pub fn verdict(walked: usize, failed: &[(String, PathBuf)], left: usize) -> String {
    let left_said = match left {
        0 => String::new(),
        1 => "; one process was left running (said above)".to_string(),
        many => format!("; {many} processes were left running (said above)"),
    };
    let every =
        if walked == 1 { "the one check".to_string() } else { format!("every one of {walked} checks") };
    if failed.is_empty() && left == 0 {
        return format!("walks passed: {every}");
    }
    if failed.is_empty() {
        return format!("walks FAILED: {every} passed{left_said}");
    }
    let named: Vec<String> = failed.iter().map(|(check, at)| format!("{check} ({})", at.display())).collect();
    format!("walks FAILED: {} of {walked}: {}{left_said}", failed.len(), named.join(", "))
}
