//! What the factory spends of the machine, as plain values (`kernel::spent`): what the system's words come to, whose
//! each program is, and the rows two samples come to.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::spent::{
    Counted, Owner, Part, Process, Sample, State, Thread, attribute, io, kind, rows, stat, status, thread_of,
    uptime,
};

/// What a stat is read as: its number, name, parent, group, ticks, threads and when it began.
type Read = (u32, &'static str, u32, u32, u64, u32, u64);

#[test]
fn a_processes_stat_is_read_whatever_its_name_holds_and_nothing_where_it_is_not_whole() {
    let cases: &[(&str, Option<Read>)] = &[
        (
            "4242 (factory) S 1 4242 4242 0 -1 4194560 100 0 0 0 250 50 7 3 20 0 12 0 9000 0 0",
            Some((4242, "factory", 1, 4242, 300, 12, 9000)),
        ),
        // A name with spaces and brackets of its own: it ends at the last bracket.
        (
            "77 (a (b) c) R 70 70 70 0 -1 0 0 0 0 0 5 5 0 0 20 0 1 0 123",
            Some((77, "a (b) c", 70, 70, 10, 1, 123)),
        ),
        // Cut short before when it began.
        ("77 (cut) R 70 70 70 0 -1 0 0 0 0 0 5 5 0 0 20 0 1 0", None),
        ("", None),
        ("77 cut) R", None),
    ];
    for (text, read) in cases {
        let got = stat(text)
            .map(|one| (one.pid, one.name, one.parent, one.group, one.ticks, one.threads, one.began));
        let want = read.map(|(pid, name, parent, group, ticks, threads, began)| {
            (pid, name.to_string(), parent, group, ticks, threads, began)
        });
        assert_eq!(got, want, "{text}");
    }
}

#[test]
fn a_status_says_memory_and_wakes_and_nothing_of_memory_where_it_has_none() {
    let process = "Name:\tnode\nVmHWM:\t  204800 kB\nVmRSS:\t  102400 kB\nThreads:\t11\nvoluntary_ctxt_switches:\t4321\nnonvoluntary_ctxt_switches:\t9\n";
    let read = status(process);
    assert_eq!((read.memory_kb, read.peak_kb, read.wakes), (Some(102400), Some(204800), 4321));
    // A thread of the system's own says nothing of memory.
    let thread = "Name:\tkworker/0:1\nvoluntary_ctxt_switches:\t12\n";
    let read = status(thread);
    assert_eq!((read.memory_kb, read.peak_kb, read.wakes), (None, None, 12));
    assert_eq!(status("").wakes, 0);
}

#[test]
fn what_was_read_and_written_is_what_reached_the_disk() {
    let text = "rchar: 999\nwchar: 888\nsyscr: 1\nsyscw: 2\nread_bytes: 4096\nwrite_bytes: 8192\ncancelled_write_bytes: 0\n";
    assert_eq!(io(text), (Some(4096), Some(8192)));
    assert_eq!(io("rchar: 1\n"), (None, None));
}

#[test]
fn the_time_since_the_machine_started_is_the_first_number_of_uptime() {
    assert_eq!(uptime("12345.67 99999.00\n"), Some(12345.67));
    assert_eq!(uptime(""), None);
    assert_eq!(uptime("soon"), None);
}

#[test]
fn a_thread_knows_itself_by_the_last_part_of_what_thread_self_links_to() {
    let cases: &[(&str, Option<u32>)] = &[
        ("4242/task/4250", Some(4250)),
        ("4242/task/4242", Some(4242)),
        ("4242", None),
        ("4242/fd/3", None),
        ("4242/task/x", None),
        ("4242/task/4250/more", None),
    ];
    for (link, thread) in cases {
        assert_eq!(thread_of(Path::new(link)), *thread, "{link}");
    }
}

fn process(pid: u32, parent: u32, group: u32, name: &str) -> Process {
    Process { pid, parent, group, name: name.to_string(), ..Process::default() }
}

#[test]
fn a_program_is_its_nearest_owners_else_its_groups_else_another_program_of_the_daemons() {
    const DAEMON: u32 = 100;
    let turn = Owner::new(Part::Turn, "builder-shop", None);
    let step = Owner::new(Part::Step, "build", Some("shop"));
    let service = Owner::new(Part::Service, "shop-web", Some("shop"));
    let owners: BTreeMap<u32, Owner> =
        [(200, turn.clone()), (210, step.clone()), (600, service.clone())].into();
    let processes = [
        process(DAEMON, 1, DAEMON, "factory"),
        // The turn's program, what it started, and what that started.
        process(200, DAEMON, 200, "agent"),
        process(201, 200, 200, "node"),
        process(202, 201, 200, "mw"),
        // Left by its parent, in the turn's group still.
        process(300, 1, 200, "orphan"),
        // A step the turn's program started: the nearest owner is the step's.
        process(210, 201, 210, "cargo"),
        process(211, 210, 210, "rustc"),
        // The daemon started it and said whose it is nowhere: another program, by the name of what it started.
        process(400, DAEMON, 400, "git"),
        process(401, 400, 400, "git-remote"),
        process(800, DAEMON, DAEMON, "sh"),
        // A service an earlier daemon started, taken up now: nobody's child here, and its own.
        process(600, 1, 600, "server"),
        process(601, 600, 600, "worker"),
        // None of the factory's.
        process(500, 1, 500, "editor"),
        process(900, 1, DAEMON, "left-in-our-group"),
        process(700, 701, 700, "loop"),
        process(701, 700, 701, "loop"),
    ];
    let found = attribute(&processes, &owners, DAEMON);
    let program = |name: &str| Some(Owner::new(Part::Program, name, None));
    let cases: &[(u32, Option<Owner>)] = &[
        (DAEMON, None),
        (200, Some(turn.clone())),
        (201, Some(turn.clone())),
        (202, Some(turn.clone())),
        (300, Some(turn.clone())),
        (210, Some(step.clone())),
        (211, Some(step.clone())),
        (400, program("git")),
        (401, program("git")),
        (800, program("sh")),
        (600, Some(service.clone())),
        (601, Some(service.clone())),
        (500, None),
        (900, None),
        (700, None),
        (701, None),
    ];
    for (pid, owner) in cases {
        assert_eq!(found.get(pid), owner.as_ref(), "process {pid}");
    }
    assert_eq!(found.len(), cases.iter().filter(|(_, owner)| owner.is_some()).count());
}

#[test]
fn a_daemons_thread_is_called_by_what_it_does() {
    let cases: &[(&str, &str)] = &[
        ("tokio-runtime-w", "Async workers"),
        ("tokio-rt-worker", "Async workers"),
        ("journal-db", "Databases"),
        ("journal-log", "Database logs"),
        ("notify-rs inoti", "File notifications"),
        ("behaviours' tim", "Blueprints held to their time"),
        ("worker-12", "worker"),
        ("pool 3", "pool"),
        ("1234", "1234"),
        ("factory", "factory"),
    ];
    for (name, said) in cases {
        assert_eq!(kind(name), *said, "{name}");
    }
}

fn counted(ticks: u64, wakes: u64, written: u64) -> Counted {
    Counted { ticks, wakes, read: Some(0), written: Some(written) }
}

fn thread(tid: u32, name: &str, ticks: u64) -> Thread {
    Thread { tid, name: name.to_string(), began: 100, counted: counted(ticks, ticks, 0) }
}

/// A daemon (pid 100) with a project's database (tid 110), the factory's (111) and two workers, and a turn of two
/// programs, at `at_ms`, with what each had spent then.
fn sample(at_ms: i64, spent: u64) -> Sample {
    let turn = Owner::new(Part::Turn, "builder-shop", Some("shop"));
    let program = |pid: u32, parent: u32, began: u64| Process {
        pid,
        parent,
        group: 200,
        name: "agent".to_string(),
        began,
        threads: 4,
        memory_kb: Some(10 * 1024),
        peak_kb: Some(20 * 1024),
        counted: counted(spent, spent, spent * 1024 * 1024),
    };
    Sample {
        at_ms,
        uptime: 1000.0 + at_ms as f64 / 1000.0,
        daemon: Process {
            pid: 100,
            parent: 1,
            group: 100,
            name: "factory".into(),
            began: 100,
            threads: 5,
            memory_kb: Some(200 * 1024),
            peak_kb: Some(300 * 1024),
            counted: counted(spent * 4, spent * 4, 0),
        },
        threads: vec![
            thread(100, "factory", spent),
            thread(110, "journal-db", spent),
            thread(111, "journal-db", 0),
            thread(120, "tokio-runtime-w", spent),
            thread(121, "tokio-runtime-w", spent),
        ],
        processes: vec![(program(200, 100, 100), turn.clone()), (program(201, 200, 100), turn)],
        databases: [(110, "shop".to_string()), (111, String::new())].into(),
        disk: [
            ("shop".to_string(), 3 * 1024 * 1024),
            ("lab".to_string(), 1024 * 1024),
            (String::new(), 2 * 1024 * 1024),
        ]
        .into(),
    }
}

/// A row as it is held to: its part, project, what it is, state, programs, threads, processor, wakes, memory and disk.
type Said<'a> =
    (Part, Option<&'a str>, &'a str, State, u32, u32, Option<f64>, Option<f64>, Option<f64>, Option<f64>);

#[test]
fn two_samples_come_to_what_each_part_spent_a_minute_between_them() {
    // A minute apart, each having spent ten ticks (100 ms) and woken ten times more.
    let table = rows(&sample(60_000, 20), Some(&sample(0, 10)));
    assert_eq!(table.over_ms, Some(60_000));
    assert_eq!(
        (table.daemon.memory_mb, table.daemon.peak_mb, table.daemon.threads),
        (Some(200.0), Some(300.0), 5)
    );
    assert_eq!((table.daemon.cpu_ms, table.daemon.wakes), (Some(400.0), Some(40.0)));
    let said: Vec<Said<'_>> = table
        .rows
        .iter()
        .map(|row| {
            (
                row.part,
                row.project.as_deref(),
                row.what.as_str(),
                row.state,
                row.processes,
                row.threads,
                row.cpu_ms,
                row.wakes,
                row.memory_mb,
                row.disk_mb,
            )
        })
        .collect();
    assert_eq!(
        said,
        vec![
            (Part::Daemon, None, "Async workers", State::Flight, 0, 2, Some(200.0), Some(20.0), None, None),
            (Part::Daemon, None, "Main thread", State::Flight, 0, 1, Some(100.0), Some(10.0), None, None),
            // Nothing spent: at rest, holding its file.
            (
                Part::Daemon,
                None,
                "The factory's database",
                State::Rest,
                0,
                1,
                Some(0.0),
                Some(0.0),
                None,
                Some(2.0)
            ),
            // A project whose database's thread was not found: its file alone.
            (Part::Project, Some("lab"), "Database", State::Rest, 0, 0, None, None, None, Some(1.0)),
            (
                Part::Project,
                Some("shop"),
                "Database",
                State::Flight,
                0,
                1,
                Some(100.0),
                Some(10.0),
                None,
                Some(3.0)
            ),
            // Its two programs added up: a turn is in flight while it is there.
            (
                Part::Turn,
                Some("shop"),
                "builder-shop",
                State::Flight,
                2,
                8,
                Some(200.0),
                Some(20.0),
                Some(20.0),
                None
            ),
        ]
    );
    let turn = table.rows.last().unwrap();
    assert_eq!((turn.peak_mb, turn.written_mb, turn.read_mb), (Some(40.0), Some(20.0), Some(0.0)));
    assert!(table.rows.iter().filter(|row| row.part != Part::Turn).all(|row| row.said.is_some()));
}

#[test]
fn with_no_sample_before_each_figure_is_over_the_time_since_what_it_is_of_began() {
    // Began at tick 100 (a second after the machine started), and the sample is at 61 seconds: a minute old.
    let mut now = sample(60_000, 50);
    now.uptime = 61.0;
    let table = rows(&now, None);
    assert_eq!(table.over_ms, None);
    let worker = table.rows.iter().find(|row| row.what == "Main thread").unwrap();
    assert_eq!(worker.cpu_ms, Some(500.0));
    // A program not in the sample before is new since: over its own time.
    let mut before = sample(0, 10);
    before.processes.pop();
    let mut then = sample(60_000, 20);
    then.processes[1].0.began = 1000 * 100 + 30 * 100;
    then.uptime = 1060.0;
    let table = rows(&then, Some(&before));
    let turn = table.rows.iter().find(|row| row.part == Part::Turn).unwrap();
    // 100 ms in the minute for the one seen before, and 200 ms over its half a minute (400 a minute) for the new one.
    assert_eq!(turn.cpu_ms, Some(500.0));
}
