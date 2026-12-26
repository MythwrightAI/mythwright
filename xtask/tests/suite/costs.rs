//! What each crate costs (card 1283): what `crate-costs` reads from cargo,
//! the system and its history, and the `budget` gate holding its last run.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use xtask::costs::{
    self, Kind, Levels, Member, Peak, Row, built_on, dependents, high_water_kb, last_run, levels,
    load_average, longest_path, members, moment, most_mb, peaks, quiet, tests_ms, units, worst,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

/// A unit as cargo 1.98's timings report writes it.
fn unit(
    i: usize,
    name: &str,
    target: &str,
    start: f64,
    duration: f64,
    unblocked: &[usize],
    rmeta: &[usize],
) -> String {
    format!(
        r#"  {{
    "i": {i},
    "name": "{name}",
    "version": "0.5.0",
    "mode": "todo",
    "target": "{target}",
    "features": [],
    "start": {start},
    "duration": {duration},
    "unblocked_units": {unblocked:?},
    "unblocked_rmeta_units": {rmeta:?},
    "sections": null
  }}"#
    )
}

fn report(units: &[String]) -> String {
    format!(
        "<html><script>\nDURATION = 9;\nconst UNIT_DATA = [\n{}\n];\nconst CONCURRENCY_DATA = [\n];\n</script>",
        units.join(",\n")
    )
}

#[test]
fn the_longest_path_goes_back_from_the_last_unit_through_what_each_waited_for() {
    // kernel lets runner begin on its metadata, and runner lets cli; serde was done early and waited for by
    // nothing at the end; the test of cli is a test. Cargo lists units in the order they began and names
    // those each lets begin by its own number (`i`), which is not the place in the list.
    let text = report(&[
        unit(40, "kernel", "", 0.0, 2.0, &[], &[7]),
        unit(7, "runner", "", 1.0, 5.0, &[12], &[]),
        unit(12, "cli", r#" factory \"bin\""#, 6.0, 3.0, &[], &[]),
        unit(3, "serde", "", 0.0, 1.0, &[], &[]),
        unit(0, "cli", r#" suite \"test\""#, 6.0, 1.0, &[], &[]),
    ]);
    let read = units(&text).unwrap();
    assert_eq!((read.len(), read[1].number), (5, 7));
    assert_eq!(
        (read[2].name.as_str(), read[2].target.as_str(), read[2].end()),
        ("cli", " factory \"bin\"", 9.0)
    );
    assert!(read[4].is_test() && !read[2].is_test());
    assert_eq!(longest_path(&read), vec![2, 1, 0]);
    assert_eq!(longest_path(&[]), Vec::<usize>::new());

    assert!(units("<html>no data</html>").unwrap_err().contains("UNIT_DATA"));
}

#[test]
fn a_crate_s_dependents_are_every_crate_built_on_it_near_or_far_and_not_those_only_its_tests_use() {
    let metadata = r#"{"workspace_root": "/w", "packages": [
        {"name": "kernel", "version": "0.5.0", "manifest_path": "/w/crates/kernel/Cargo.toml", "dependencies": [
            {"name": "serde", "kind": null}]},
        {"name": "runner", "version": "0.5.0", "manifest_path": "/w/crates/runner/Cargo.toml", "dependencies": [
            {"name": "kernel", "kind": null, "path": "/w/crates/kernel"},
            {"name": "probe", "kind": "dev", "path": "/w/crates/probe"}]},
        {"name": "cli", "version": "0.5.0", "manifest_path": "/w/crates/cli/Cargo.toml", "dependencies": [
            {"name": "runner", "kind": null, "path": "/w/crates/runner"},
            {"name": "kernel", "kind": "build", "path": "/w/crates/kernel"}]},
        {"name": "probe", "version": "0.5.0", "manifest_path": "/w/crates/probe/Cargo.toml", "dependencies": [
            {"name": "kernel", "kind": null, "path": "/w/crates/kernel"}]}
    ]}"#;
    let found = members(metadata).unwrap();
    assert_eq!(found[1].dir, "crates/runner");
    assert_eq!(found[1].uses, vec!["kernel"], "a crate only its tests use is not one it is built on");
    assert!(found[0].uses.is_empty(), "a crate from elsewhere is not the workspace's");
    let counted = dependents(&found);
    assert_eq!((counted["kernel"], counted["runner"], counted["cli"], counted["probe"]), (3, 1, 0, 0));
    let under: Vec<String> = built_on(&found, "cli").into_iter().collect();
    assert_eq!(under, vec!["kernel", "runner"]);
}

/// A crate built on `uses`, as `members` reads one.
fn member(name: &str, uses: &[&str]) -> Member {
    Member {
        name: name.into(),
        version: "0.5.0".into(),
        dir: format!("crates/{name}"),
        uses: uses.iter().map(|one| one.to_string()).collect(),
    }
}

#[test]
fn a_crate_s_levels_are_the_longest_chains_of_crates_above_and_below_it_not_how_many_there_are() {
    // A diamond: left and right are both built on base, and top on both. Above top, a chain: app on top, cli on
    // app. Beside them all, lone, on no crate and with none on it; and stray, built on base with nothing on it.
    let crates = [
        member("base", &[]),
        member("left", &["base"]),
        member("right", &["base"]),
        member("top", &["left", "right"]),
        member("app", &["top"]),
        member("cli", &["app", "base"]),
        member("stray", &["base"]),
        member("lone", &[]),
    ];
    let counted = levels(&crates);
    let of = |name: &str| counted[name];
    assert_eq!(
        of("base"),
        Levels { above: 4, below: 0 },
        "the two sides of the diamond are one level, not two"
    );
    assert_eq!(of("left"), Levels { above: 3, below: 1 });
    assert_eq!(of("top"), Levels { above: 2, below: 2 });
    assert_eq!(
        of("cli"),
        Levels { above: 0, below: 4 },
        "a crate it is built on straight and far is counted by its longest way"
    );
    assert_eq!(of("stray"), Levels { above: 0, below: 1 }, "a crate nothing is built on has nothing above");
    assert_eq!(of("lone"), Levels::default());
    assert_eq!(dependents(&crates)["base"], 6, "base has six crates above it in four levels");

    // Cargo allows no cycle; were one there, it ends where it meets itself and never goes round.
    let odd = levels(&[member("one", &["two"]), member("two", &["one"])]);
    assert!(odd["one"].above <= 2 && odd["two"].below <= 2, "a cycle ends where it meets itself: {odd:?}");
}

#[test]
fn the_wrapper_names_what_a_compiler_s_run_is_and_its_lines_read_back() {
    let args = |text: &str| text.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    assert_eq!(
        Kind::of(&args("--crate-name runner --edition 2024 --crate-type lib")),
        Some(("runner".into(), Kind::Library))
    );
    assert_eq!(
        Kind::of(&args("--crate-name factory --crate-type bin")),
        Some(("factory".into(), Kind::Program))
    );
    assert_eq!(Kind::of(&args("--crate-name suite --test")), Some(("suite".into(), Kind::Test)));
    assert_eq!(
        Kind::of(&args("--crate-name build_script_build --crate-type bin")),
        Some(("build_script_build".into(), Kind::BuildScript))
    );
    assert_eq!(Kind::of(&args("-vV")), None, "cargo asking the compiler what it is compiles nothing");

    let lib = Peak {
        package: "api".into(),
        krate: "api".into(),
        kind: Kind::Library,
        kb: 2_097_152,
        millis: 61_000,
    };
    let test = Peak {
        package: "api".into(),
        krate: "suite".into(),
        kind: Kind::Test,
        kb: 3_000_000,
        millis: 90_000,
    };
    let text = format!("{}{}not\ta line\n{}", lib.line(), test.line(), Peak { kb: 10, ..lib.clone() }.line());
    let read = peaks(&text);
    assert_eq!(read.len(), 3);
    assert_eq!(read[0], lib);
    assert_eq!(most_mb(&read, "api", &[Kind::Library, Kind::Program]), Some(2048));
    assert_eq!(most_mb(&read, "api", &[Kind::Test]), Some(2930), "a part of a MB is counted as one");
    assert_eq!(most_mb(&read, "kernel", &[Kind::Library]), None);
}

#[test]
fn the_system_s_words_are_read_and_a_machine_is_quiet_at_an_eighth_of_a_load_a_processor() {
    let status = "Name:\trustc\nVmPeak:\t 3000000 kB\nVmHWM:\t  2097152 kB\nVmRSS:\t 1000 kB\n";
    assert_eq!(high_water_kb(status), Some(2_097_152));
    assert_eq!(high_water_kb("Name:\tzombie\nState:\tZ\n"), None, "a process that is over says nothing");
    assert_eq!(load_average("13.56 16.23 20.39 3/1234 999\n"), Some(13.56));
    assert_eq!(load_average(""), None);
    assert_eq!(
        (
            costs::online_cpus("0-31\n"),
            costs::online_cpus("0-3,8-11"),
            costs::online_cpus("0"),
            costs::online_cpus("x")
        ),
        (Some(32), Some(8), Some(1), None)
    );
    assert!(quiet(4.0, 32) && !quiet(4.1, 32) && quiet(0.5, 4) && !quiet(0.6, 4));
}

#[test]
fn a_moment_is_said_as_its_utc_day_and_time() {
    assert_eq!(moment(0), ("1970-01-01".into(), "1970-01-01T00:00:00+00:00".into()));
    assert_eq!(moment(1_796_931_767), ("2026-12-10".into(), "2026-12-10T19:42:47+00:00".into()));
    assert_eq!(moment(951_868_799).1, "2000-02-29T23:59:59+00:00");
}

fn row(krate: &str, at: &str, src: usize, rebuild: Option<u64>, peak: Option<u64>, in_factory: bool) -> Row {
    Row {
        date: at[..10].to_string(),
        at: at.to_string(),
        commit: "b258a351a".into(),
        ceiling: 25_000,
        krate: krate.into(),
        src_lines: src,
        test_lines: 10,
        files: 3,
        largest_file: "src/lib.rs".into(),
        largest_lines: 900,
        dependents: 2,
        in_factory,
        clean_ms: Some(1234),
        longest_path: true,
        peak_mb: peak,
        rebuild_ms: rebuild,
        rebuild_top: 12,
        test_build_ms: None,
        test_peak_mb: None,
        tests_ms: Some(52_798),
        jobs: "8".into(),
        cpus: 32,
        load: Some(13.5),
        quiet: false,
        levels_above: Some(7),
        levels_below: Some(3),
    }
}

#[test]
fn a_row_reads_back_as_written_and_what_was_not_measured_stays_empty_and_is_never_said() {
    let one = row("runner", "2026-12-10T19:42:47+00:00", 20_000, None, Some(1800), true);
    let line = one.csv();
    assert_eq!(line.split(',').count(), costs::COLUMNS.split(',').count());
    assert!(line.contains(",1800,,12,,,52798,8,32,13.50,no,7,3"), "{line}");
    assert_eq!(Row::read(&line), Some(one.clone()));
    assert_eq!(Row::read("2026-12-10,x,y,not a number"), None);

    let said = xtask::json::Json::read(&one.json()).unwrap();
    assert_eq!(said.get("measure").text(), Some("2026-12-10T19:42:47+00:00 runner"));
    assert_eq!(said.get("src_lines").number(), Some(20_000.0));
    assert_eq!(said.get("quiet").text(), Some("no"));
    assert_eq!(said.get("rebuild_ms"), &xtask::json::Json::Null, "a figure not measured is not said");
    assert_eq!(said.get("peak_mb").number(), Some(1800.0));
    assert_eq!(
        (said.get("levels_above").number(), said.get("levels_below").number()),
        (Some(7.0), Some(3.0))
    );
    let unsaid = Row { load: None, levels_above: None, levels_below: None, ..one.clone() };
    assert!(unsaid.csv().ends_with(",32,,no,,"));
    assert_eq!(
        xtask::json::Json::read(&unsaid.json()).unwrap().get("levels_above"),
        &xtask::json::Json::Null
    );
    // A line written before the levels were counted reads, with no levels.
    let older: Vec<&str> = line.split(',').take(24).collect();
    assert_eq!(
        Row::read(&older.join(",")),
        Some(Row { levels_above: None, levels_below: None, ..one.clone() })
    );
    assert_eq!(xtask::json::Json::read(&unsaid.json()).unwrap().get("load"), &xtask::json::Json::Null);

    assert_eq!(tests_ms("api:389991 runner:52798 others:2645", "runner"), Some(52_798));
    assert_eq!(
        tests_ms("api:389991 others:2645", "kernel"),
        None,
        "a crate under a second is with the others"
    );
}

#[test]
fn the_last_run_is_its_rows_and_the_worst_and_the_largest_are_read_from_them() {
    let (earlier, later) = ("2026-12-09T10:00:00+00:00", "2026-12-10T19:42:47+00:00");
    let rows = vec![
        row("api", earlier, 24_000, Some(90_000), Some(5000), true),
        row("api", later, 24_500, Some(30_000), Some(2100), true),
        row("runner", later, 20_000, Some(31_000), Some(1700), true),
        row("xtask", later, 12_000, None, Some(400), false),
        row("kernel", later, 3_000, None, None, true),
    ];
    let run = last_run(&rows);
    assert_eq!(run.len(), 4);
    assert_eq!(worst(run, |row| row.rebuild_ms), Some(("runner", 31_000)));
    assert_eq!(worst(run, |row| row.peak_mb), Some(("api", 2100)));
    assert_eq!(
        costs::largest(run, 2),
        vec!["api", "runner"],
        "a crate the program is not built from is passed over"
    );
    assert!(last_run(&[]).is_empty());
}

/// The ceiling in force, read from the gate's source, so that this test copies no figure.
fn ceiling() -> usize {
    let source = include_str!("../../src/gates.rs");
    let line = source.lines().find(|line| line.contains("const MAX_CRATE_LINES: usize")).unwrap();
    line.rsplit('=').next().unwrap().trim().trim_end_matches(';').replace('_', "").parse().unwrap()
}

/// A repository whose budget names a crate's worst rebuild and peak, with `rows` its crate history.
fn tree(name: &str, rows: &[Row]) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let unique = format!("xtask-{name}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst));
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(unique);
    let put = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    put("brand.toml", "display = \"Sample\"\nid = \"sample\"\ncli = \"sm\"\n");
    put("Cargo.toml", "[workspace]\n");
    put("crates/low/Cargo.toml", "[package]\nname = \"low\"\n");
    put("crates/low/src/lib.rs", "pub fn low() {}\n");
    put(
        "build-budget.toml",
        "rebuild_bottom_s = 30\nrebuild_top_s = 10\nclean_dev_s = 300\ntest_run_s = 600\npackages = 10\nremeasure_after_growth_percent = 10\ncrate_rebuild_s = 40\ncrate_peak_mb = 3000\n",
    );
    let columns = "date,rust_lines,test_lines,packages,rebuild_bottom_ms,rebuild_top_ms,test_binaries_ms,clean_dev_s,jobs,tests_ms,tests_by_crate_ms,rebuild_runner_ms,warmth";
    put("docs/build-history.csv", &format!("{columns}\n2026-12-09,1,0,0,1000,500,900,,all,1000,,700,warm\n"));
    let lines: String = rows.iter().map(|row| format!("{}\n", row.csv())).collect();
    put(costs::HISTORY, &format!("{}\n{lines}", costs::COLUMNS));
    for args in [&["init", "--quiet"][..], &["add", "."], &["commit", "--quiet", "-m", "as it began"]] {
        git(&root, args);
    }
    root
}

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@example.invalid"])
        .args(["-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

fn budget(root: &Path) -> String {
    let done = Command::new(XTASK).args(["check", "--only", "budget"]).current_dir(root).output().unwrap();
    format!("{}{}", String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr))
}

#[test]
fn the_budget_gate_holds_the_last_run_of_crates_to_its_figures_and_to_the_ceiling_in_force() {
    let at = "2026-12-10T19:42:47+00:00";
    let now = |mut one: Row| {
        one.ceiling = ceiling();
        one
    };
    // Within: said with the worst of each and the crate it was of; an earlier run over budget is not held.
    let root = tree(
        "crates-within",
        &[
            now(row("api", "2026-12-09T10:00:00+00:00", 1, Some(90_000), Some(9000), true)),
            now(row("api", at, 1, Some(30_000), Some(2100), true)),
            now(row("runner", at, 1, Some(31_000), Some(1700), true)),
        ],
    );
    let said = budget(&root);
    assert!(!said.contains("FAIL"), "{said}");
    assert!(
        said.contains(&format!(
            "a crate's worst rebuild 31.0 s (`runner`), the compiler's worst peak 2100 MB (`api`), measured 2026-12-10 under the {} ceiling, on a busy machine",
            ceiling()
        )),
        "{said}"
    );

    // Over each figure, each said with the crate and the figure to raise.
    let root = tree("crates-over", &[now(row("api", at, 1, Some(45_500), Some(3200), true))]);
    let said = budget(&root);
    assert!(said.contains("FAIL"), "{said}");
    assert!(said.contains("took 45.5 s to build again after a change to `api` on 2026-12-10, on a busy machine, and may take 40 s"), "{said}");
    assert!(said.contains("the compiler held 3200 MB for `api`"), "{said}");

    // Measured under another ceiling: the change of ceiling is to be measured.
    let before = Row { ceiling: ceiling() - 10_000, ..row("api", at, 1, Some(1000), Some(100), true) };
    let said = budget(&tree("crates-ceiling", &[before]));
    assert!(said.contains("FAIL"), "{said}");
    assert!(
        said.contains(&format!(
            "the ceiling on a crate's lines is {} and the crates were last measured under {} (2026-12-10)",
            ceiling(),
            ceiling() - 10_000
        )),
        "{said}"
    );

    // Named in the budget and never measured: said so.
    let root = tree("crates-none", &[]);
    assert!(budget(&root).contains("no crate has been measured yet; run `cargo xtask crate-costs`"));
}

#[test]
fn rows_written_before_the_levels_are_given_those_of_the_commit_each_names_and_nothing_is_measured() {
    let root = tree("crates-levels", &[]);
    let put = |path: &str, text: &str| {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), text).unwrap();
    };
    let package = |name: &str, uses: &str| {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.5.0\"\nedition = \"2024\"\n\n[dependencies]\n{uses}"
        )
    };
    put("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n");
    put("crates/low/Cargo.toml", &package("low", ""));
    put("crates/high/Cargo.toml", &package("high", "low = { path = \"../low\" }\n"));
    put("crates/high/src/lib.rs", "pub use low::low;\n");
    git(&root, &["add", "."]);
    git(&root, &["commit", "--quiet", "-m", "two crates"]);
    let head =
        Command::new("git").args(["rev-parse", "--short", "HEAD"]).current_dir(&root).output().unwrap();
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();

    // As the history was before the levels: a line of 24 cells, at the commit with a change besides (`+`); a row
    // of a commit this repository never had; and one already counted, which is left as it is.
    let at = "2026-12-10T19:42:47+00:00";
    let unlevelled = |krate: &str, commit: &str| {
        let one = Row { commit: commit.into(), ..row(krate, at, 1, None, None, true) };
        one.csv().split(',').take(24).collect::<Vec<_>>().join(",")
    };
    let counted =
        Row { levels_above: Some(9), levels_below: Some(9), ..row("high", at, 1, None, None, true) };
    let lines = [
        unlevelled("low", &format!("{head}+")),
        unlevelled("high", &format!("{head}+")),
        unlevelled("low", "0000000"),
        counted.csv(),
    ];
    put(costs::HISTORY, &format!("{}\n{}\n", costs::COLUMNS, lines.join("\n")));

    let done = Command::new(XTASK).args(["crate-costs", "--levels"]).current_dir(&root).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr));
    assert!(done.status.success(), "{said}");
    assert!(said.contains("2 rows of docs/crate-history.csv were given their levels"), "{said}");
    assert!(said.contains("0000000: not counted"), "{said}");
    let text = fs::read_to_string(root.join(costs::HISTORY)).unwrap();
    let columns = costs::COLUMNS.split(',').count();
    assert!(
        text.lines().all(|line| line.split(',').count() == columns),
        "every line has every cell:\n{text}"
    );
    let rows = costs::history(&text);
    let levels: Vec<(Option<usize>, Option<usize>)> =
        rows.iter().map(|row| (row.levels_above, row.levels_below)).collect();
    assert_eq!(levels, vec![(Some(1), Some(0)), (Some(0), Some(1)), (None, None), (Some(9), Some(9))]);
    assert!(!root.join("target/crate-costs").read_dir().is_ok_and(|mut in_it| in_it.next().is_some()));
    let worktrees = Command::new("git").args(["worktree", "list"]).current_dir(&root).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&worktrees.stdout).lines().count(),
        1,
        "the commit checked out is taken away"
    );

    let done =
        Command::new(XTASK).args(["crate-costs", "--levels", "--emit"]).current_dir(&root).output().unwrap();
    assert!(String::from_utf8_lossy(&done.stderr).contains("give it alone"));
}

/// A tiny test crate with a budget even it cannot meet. Other compilers
/// wrapped by the very same cargo invocation keep their own exit status.
#[cfg(target_os = "linux")]
#[test]
fn only_the_api_test_compiler_is_held_to_its_peak() {
    for (package, mode, passes) in
        [("api", "--test", false), ("cli", "--test", true), ("api", "--crate-type=lib", true)]
    {
        let built = Command::new(XTASK)
            .env("XTASK_API_TEST_PEAK_MB", "1")
            .env("CARGO_PKG_NAME", package)
            .args(["rustc", "--crate-name", "suite", mode, "--emit=metadata=-", "-"])
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        assert_eq!(built.status.success(), passes, "{said}");
        assert_eq!(said.contains("over api_test_peak_mb (1 MiB)"), !passes, "{said}");
    }
}

#[test]
fn a_build_reports_a_new_memory_kill_and_the_group_that_hit_its_limit() {
    let root = tree("memory", &[]);
    let step = root.join("step");
    fs::create_dir(&step).unwrap();
    let counts = |at: &Path, oom, killed| {
        fs::write(at.join("memory.events.local"), format!("oom {oom}\noom_kill {killed}\n")).unwrap();
    };
    counts(&root, 2, 0);
    counts(&step, 0, 2);
    let before = costs::MemoryGroup::read(&root, "step").unwrap();
    assert_eq!(before.failure(), None);
    counts(&root, 3, 0);
    counts(&step, 0, 3);
    fs::write(root.join("memory.max"), "8589934592\n").unwrap();
    fs::write(root.join("memory.peak"), "8589934591\n").unwrap();
    let why = before.failure().unwrap();
    assert!(
        why.contains("lack of memory")
            && why.contains("shared group peaked at 8192 MiB with a limit of 8192 MiB"),
        "{why}"
    );
    fs::remove_dir_all(root).unwrap();
}
