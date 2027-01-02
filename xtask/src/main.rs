//! `cargo xtask <command>`: the project's own tooling.
//!
//! ```text
//! cargo xtask check            every gate
//! cargo xtask check --fast     the static gates only (under a second)
//! cargo xtask check --changed  compile and test only crates affected by local changes
//! cargo xtask check --changed-since REV
//!                              the same, for what changed since where this
//!                              checkout left REV, committed or not
//! cargo xtask check --only GATE one gate by its name, as `offline`
//! cargo xtask check --nightly  every gate, `size` and `budget` said but not failing, and a test that failed
//!                              run once more, named at the end where it then passed (decision 0020)
//! cargo xtask rename --display "New Name" [--id new-name] [--cli nn]
//! cargo xtask timings          how long each gate has been taking, and
//!                              which tests were the slowest in the last run
//! cargo xtask crowd <crate> <test> [--times N] [--at-once M] [--cpus K]
//!                              one test run many times, several at once on
//!                              a few processors; what each run that failed
//!                              printed is kept under target/xtask/crowd
//! cargo xtask left [--none]    what is running that a test or a check here
//!                              started and nobody waits for; it ends nothing,
//!                              and with --none fails where there is anything
//! cargo xtask ways [one] [own] [gathered] [ungathered]
//!                              every suite played another way than the
//!                              gates play it: with every project in the
//!                              factory's own journal, with the runner's
//!                              plays each a project's with a journal of
//!                              its own, with whatever waits for a
//!                              database kept by one commit; and the
//!                              journal's with every piece of work kept
//!                              by a commit of its own; all four where
//!                              none is named
//! cargo xtask changes [--since <ref-or-date>]
//!                              how many commits needed a rebuild, week by week
//! cargo xtask install [--fast] [--desktop] [--client DIR] [--to DIR] [--bin DIR]
//!                              build it as it ships (`release`: a link of
//!                              about 5 minutes after any change), put a
//!                              copy in a folder of its own and the command
//!                              on your PATH, with the client built beside
//!                              the repository (`<id>-client`, or the one
//!                              --client names) where there is one, since
//!                              the product ships none; with --desktop, the
//!                              window too, and on Linux its entry in the
//!                              desktop's menu; with --fast, the `fast`
//!                              profile, larger and slower to start, for a
//!                              machine that installs all day; --help says
//!                              each
//! cargo xtask reinstall [--at DIR] [--profile NAME] [--no-build] [--from PROGRAM]
//!                              a factory of its own installed again (over
//!                              an older PROGRAM, where one is named) and
//!                              started again while agents work behind
//!                              walls and a card's round is mid-way; fails
//!                              unless every turn is taken up and every
//!                              agent's client answers throughout (Linux)
//! cargo xtask install --link   link the command to where it is built
//!                              instead, so that it follows this checkout
//! cargo xtask package          build it as it is released and make the
//!                              folder someone downloads, under target/package:
//!                              this system's, or with --target another's,
//!                              for trying there; with --nightly YYYYMMDD,
//!                              a nightly of the commit checked out
//! cargo xtask rate [--steps 0.35x100,3x1000] [--span 10m] [--files N]
//!                  [--history N] [--profile NAME] [--most-gb N] [--out FILE] [--keep] [--laid N]
//!                              the built program carrying cards through
//!                              work, review, merge and a command after it
//!                              at a sustained rate with so many in flight,
//!                              stand-in agents, a factory of its own per
//!                              step; what it cost the daemon, per step,
//!                              kept as JSON (docs/build-times.md, *A day at
//!                              30,000 merges*)
//! cargo xtask crate-costs [--rebuild-top N] [--emit] [--last] [--levels]
//!                              what each crate costs (lines, dependents, the
//!                              levels of crates above and below it, its
//!                              part of a build from nothing, the program
//!                              built again after a change to it, the
//!                              compiler's peak memory, its tests' build),
//!                              a row each in docs/crate-history.csv; with
//!                              --emit, each also said as crate.measured;
//!                              --last, the last run shown again (and with
//!                              --emit said again); --levels, rows with no
//!                              levels given those of the commit each names
//! cargo xtask search-costs [--last]
//!                              the search's measuring set (twenty queries
//!                              on a seeded factory of 7,400 entries), each
//!                              asked once and then five times, cold and
//!                              warm: p50 and p95 a group and a query, a row
//!                              each in docs/search-history.csv; --last, the
//!                              last run shown again
//! cargo xtask notices [--check]
//!                              make THIRD-PARTY-NOTICES.md, the notices of
//!                              what a package bundles, after a dependency
//!                              changed; with --check, say whether the one
//!                              there is what would be made
//! ```
//!
//! The gates are the rules of the repository written as code. Most exist
//! because the previous codebase measured what it cost not to have them; the
//! reasons are in `docs/build-times.md` and beside each gate below.

mod buildtimes;
mod cratecosts;
mod crowding;
mod decisions;
mod gates;
mod general;
mod glossary;
mod install;
mod leftover;
mod offline;
mod packing;
// What `rate` does starts the daemon in a process group of its own and reads
// a folder's blocks, which only a Unix has: elsewhere it says so.
#[cfg(unix)]
mod rating;
#[cfg(unix)]
mod rating_repo;
#[cfg(target_os = "linux")]
mod reinstalling;
mod release_keys;
mod rename;
mod repo;
mod searchcosts;
mod suites;
mod tls;
mod unsafety;
mod waying;

use std::process::ExitCode;
use std::time::Instant;

use repo::Repo;
use xtask::changes;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Asked by a look, of this program itself and nobody else: to leave
    // something behind, and to be what is left (`xtask::left::adopter`).
    match args.first().map(String::as_str) {
        Some(xtask::left::LEAVES) => {
            return xtask::left::leaves().map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS);
        }
        Some(xtask::left::WAITS) => {
            xtask::left::waits();
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    // Started by cargo as the compiler's wrapper, for `crate-costs`.
    if cratecosts::wrapping(&args) {
        return cratecosts::wrap(&args);
    }
    let repo = match Repo::find() {
        Ok(repo) => repo,
        Err(message) => return fail(&message),
    };
    match args.first().map(String::as_str) {
        Some("check") => check(&repo, &args[1..]),
        Some("rename") => match rename::run(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        Some("timings") => timings(&repo),
        Some("crowd") => match crowding::run(&repo, &args[1..]) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(message) => fail(&message),
        },
        Some("left") => match leftover::list(&repo, &args[1..]) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(message) => fail(&message),
        },
        Some("ways") => match waying::run(&repo, &args[1..]) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(message) => fail(&message),
        },
        // Asked for by the `offline` gate, of itself, where there is no network.
        Some("run-tests") => suites::inside(&repo, &args[1..]),
        Some("build-times") => match buildtimes::run(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        Some("crate-costs") => match cratecosts::run(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        Some("search-costs") => match searchcosts::run(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        Some("install") => match install::run_install(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        Some("package") => match packing::run_package(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        Some("changes") => match changes::run(&repo.root, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        #[cfg(unix)]
        Some("rate") => match rating::run(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        #[cfg(target_os = "linux")]
        Some("reinstall") => match reinstalling::run(&repo, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        #[cfg(not(target_os = "linux"))]
        Some("reinstall") => fail(
            "`cargo xtask reinstall` runs on Linux only: its agents are held behind walls, which bubblewrap holds",
        ),
        #[cfg(not(unix))]
        Some("rate") => fail(
            "`cargo xtask rate` runs on Linux only: it starts the daemon in a process group of its own and counts a folder by the blocks its files hold",
        ),
        Some("notices") => match xtask::notices::run(&repo.root, &args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => fail(&message),
        },
        _ => {
            eprintln!(
                "usage: cargo xtask <check [--fast] [--changed | --changed-since REV] [--only GATE] [--nightly] | build-times [--clean] | crate-costs [--rebuild-top N] [--emit] [--last] [--levels] | search-costs [--last] | rename --display NAME [--id ID] [--cli CLI] | timings | crowd CRATE TEST [--times N] [--at-once M] [--cpus K] [--limit SECONDS] | left [--none] | ways [one] [own] [gathered] [ungathered] | changes [--since <ref-or-date>] | install [--fast | --profile NAME] [--desktop] [--client DIR] [--to DIR] [--bin DIR] [--link] [--no-build] [--help] | package [--client DIR] [--no-build] [--profile NAME] [--out DIR] [--target TRIPLE] [--cargo-build WORD] [--no-window] [--nightly YYYYMMDD] | notices [--check] | reinstall [--at DIR] [--profile NAME] [--no-build] [--from PROGRAM] | rate [--steps RATExIN_FLIGHT,...] [--span 10m] [--files N] [--history N] [--profile NAME] [--most-gb N] [--out FILE] [--keep] [--laid N]>"
            );
            ExitCode::from(2)
        }
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::FAILURE
}

fn check(repo: &Repo, args: &[String]) -> ExitCode {
    // The gates check the files git lists here. Where it lists none, every
    // one of them would pass having looked at nothing: a copy of the source
    // that is no repository, or a folder git ignores inside another one.
    if repo.files().is_empty() {
        return fail(
            "git lists no files here, and the gates check the files it lists: nothing would be checked. \
             This folder is not a repository of its own (`git init` makes it one), or everything in it is ignored",
        );
    }
    let fast = args.iter().any(|arg| arg == "--fast");
    // What changed is measured from a base: the last commit with `--changed`, so what is not committed yet, or the
    // commit this checkout has in common with the one `--changed-since` names, so a committed candidate is measured
    // from what it was made on. Nothing changed is an answer; a base that cannot be found is an error.
    let since = match args.iter().position(|arg| arg == "--changed-since") {
        None => None,
        Some(at) => match args.get(at + 1).filter(|base| !base.starts_with("--")) {
            Some(base) => Some(base.as_str()),
            None => {
                return fail(
                    "`--changed-since` names the base a change is measured from, as `--changed-since release`",
                );
            }
        },
    };
    let changed = match (since, args.iter().any(|arg| arg == "--changed")) {
        (None, false) => None,
        (base, _) => match repo.changed_files(base) {
            Ok(changed) => Some(changed),
            Err(problem) => return fail(&problem),
        },
    };
    // A nightly release's check: the gates held for a version are said, and do not fail it, and a test that failed
    // is run once more (decision 0020).
    let nightly = args.iter().any(|arg| arg == "--nightly");
    if nightly {
        suites::try_again();
    }
    // One gate by its name, as `--only offline`: for running a slow gate alone, never in place of the whole check.
    let only =
        args.iter().position(|arg| arg == "--only").and_then(|at| args.get(at + 1)).map(String::as_str);
    if let Some(name) = only
        && !gates::ALL.iter().any(|gate| gate.name == name)
    {
        return fail(&format!("there is no gate called `{name}`: `cargo xtask check` lists them as it runs"));
    }
    let (scope, because) = match &changed {
        Some(changed) => gates::Scope::changed(repo, changed),
        None => (gates::Scope::Everything, None),
    };
    if let Some(changed) = &changed {
        println!("measured from: {} ({})", changed.base, changed.from.get(..9).unwrap_or(&changed.from));
    }
    match (&scope, because) {
        (gates::Scope::Crates(_), _)
            if let Some(changed) = changed.as_ref().filter(|c| c.files.is_empty()) =>
        {
            println!("scope: nothing changed since {}", changed.base)
        }
        (gates::Scope::Crates(crates), _) => println!(
            "scope: {}",
            if crates.is_empty() { "no Rust crates affected".to_string() } else { crates.join(", ") }
        ),
        (gates::Scope::Everything, Some(file)) => {
            println!(
                "scope: everything, since {file} changed and is in no crate: any crate's tests may read it"
            )
        }
        (gates::Scope::Everything, None) => {}
    }

    let mut failed = Vec::new();
    let mut held = Vec::new();
    for gate in gates::ALL {
        if (fast && gate.slow) || only.is_some_and(|name| name != gate.name) {
            continue;
        }
        let started = Instant::now();
        let result = (gate.run)(repo, &scope);
        let millis = started.elapsed().as_millis();
        repo.record_timing(gate.name, millis, result.is_ok());
        match result {
            Ok(note) => println!("  ok   {:<10} {millis:>7} ms  {note}", gate.name),
            Err(problems) => {
                let warned = nightly && gates::HELD_FOR_VERSION.contains(&gate.name);
                println!("  {} {:<10} {millis:>7} ms", if warned { "HELD" } else { "FAIL" }, gate.name);
                for problem in problems.iter().take(40) {
                    println!("         {problem}");
                }
                if problems.len() > 40 {
                    println!("         ... and {} more", problems.len() - 40);
                }
                println!("       why: {}", gate.why);
                if warned {
                    held.push(gate.name);
                } else {
                    failed.push(gate.name);
                }
            }
        }
    }
    if !held.is_empty() {
        println!(
            "held for the version: {}; a nightly may go out with them, a version may not (decision 0020)",
            held.join(", ")
        );
    }
    // Whether or not the check passes: a test that failed is never passed over without a word.
    let again = suites::passed_again();
    if !again.tests.is_empty() {
        println!("what was said by the tests that failed and then passed:");
        for line in again.said.iter().take(SAID_FIRST) {
            println!("         {line}");
        }
        if again.said.len() > SAID_FIRST {
            println!("         ... and {} more", again.said.len() - SAID_FIRST);
        }
        for test in &again.tests {
            println!("{}{test}", xtask::again::SAID);
        }
    }
    if failed.is_empty() {
        println!(
            "{}",
            if held.is_empty() && again.tests.is_empty() {
                "all gates passed"
            } else {
                "every gate a nightly needs passed"
            }
        );
        ExitCode::SUCCESS
    } else {
        println!("failed: {}", failed.join(", "));
        ExitCode::FAILURE
    }
}

/// How many lines are printed of what tests said that failed and then passed.
const SAID_FIRST: usize = 200;

/// How many of the slowest tests `timings` names.
const SLOWEST: usize = 15;

/// Median and latest duration of each gate, from the local ledger, and
/// what the tests took the last time a gate ran them.
fn timings(repo: &Repo) -> ExitCode {
    let rows = repo.timings();
    if rows.is_empty() {
        println!("no gate has been timed here yet; `cargo xtask check` times each");
    } else {
        println!("{:<10} {:>6} {:>10} {:>10} {:>10}", "gate", "runs", "median ms", "latest ms", "worst ms");
    }
    for gate in gates::ALL {
        let mut millis: Vec<u128> =
            rows.iter().filter(|row| row.gate == gate.name).map(|row| row.millis).collect();
        let Some(latest) = millis.last().copied() else { continue };
        millis.sort_unstable();
        println!(
            "{:<10} {:>6} {:>10} {:>10} {:>10}",
            gate.name,
            millis.len(),
            millis[millis.len() / 2],
            latest,
            millis[millis.len() - 1]
        );
    }
    let whole = repo.tests(repo::Ran::Whole);
    if let Some(millis) = whole.whole {
        println!(
            "\nevery test, as `cargo xtask build-times` last ran them: one program after another, each on"
        );
        println!("every thread, which is what the budget holds. {millis} ms from end to end.");
        suites(&whole);
    }
    let kept = repo.tests(repo::Ran::Gate);
    if kept.suites.is_empty() {
        return ExitCode::SUCCESS;
    }
    println!("\nthe tests, as a gate last ran each crate's:");
    suites(&kept);
    let mut tests = kept.tests;
    tests.sort_by_key(|(_, took)| std::cmp::Reverse(took.millis));
    println!("\nthe slowest, each timed with the others running beside it (alone it takes less):");
    for (krate, took) in tests.iter().take(SLOWEST) {
        let played = kept.played.iter().find(|one| &one.krate == krate && one.test == took.test);
        let played =
            played.map_or(String::new(), |one| format!("  ({} places, {} plays)", one.places, one.plays));
        println!("{:>8} ms  {:<10} {}{played}", took.millis, krate, took.test);
    }
    ExitCode::SUCCESS
}

/// Each crate's tests of a run that was kept, the longest first: how many,
/// how long the program ran, which of its tests took longest (a program is
/// never over before that one is), and what its tests that play played.
fn suites(kept: &repo::Kept) {
    let mut suites: Vec<&repo::Suite> = kept.suites.iter().collect();
    suites.sort_by_key(|suite| std::cmp::Reverse(suite.millis));
    println!(
        "{:<12} {:>6} {:>10} {:>8} {:>8} {:>11}  its longest test",
        "crate", "tests", "ran ms", "places", "plays", "longest ms"
    );
    let count = |count: u64| if count == 0 { "-".to_string() } else { count.to_string() };
    for suite in suites {
        let (places, plays) = xtask::played::of(&kept.played, &suite.krate);
        let longest =
            kept.tests.iter().filter(|(krate, _)| krate == &suite.krate).max_by_key(|(_, took)| took.millis);
        let (millis, test) = longest.map_or((0, ""), |(_, took)| (took.millis, took.test.as_str()));
        println!(
            "{:<12} {:>6} {:>10} {:>8} {:>8} {:>11}  {test}",
            suite.krate,
            suite.tests,
            suite.millis,
            count(places),
            count(plays),
            millis
        );
    }
}
