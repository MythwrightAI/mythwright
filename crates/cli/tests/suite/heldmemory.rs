//! What a factory starts held to a limit on memory by the system (`hosting::memory`, card 1519), with the real program
//! as the daemon: one agent's program that takes memory without end, shared memory too, is ended at its limit, and the
//! daemon and another agent's program go on; a limit changed holds at once for what runs already; what was ended and
//! why is said to the agent's asker, in the owner's inbox and by `memory`; and what was said is kept over a restart,
//! which finds what outlived the daemon where it was held.
//!
//! Linux's alone, where limits are held. Where the service manager of whoever runs the tests hands no memory over, the
//! factory says so before and after one ordinary turn. Only a verified group is asked to exhaust its memory.
#![cfg(target_os = "linux")]

use std::io::Write;
use std::path::Path;

use crate::daemon::{Daemon, HOLDS_MEMORY, alive};
use crate::{STANDIN, run_in, soon};

/// A file in a folder kept in memory, taken away however the test ends.
struct Shared(std::path::PathBuf);

impl Drop for Shared {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn script(dir: &Path, name: &str, does: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let file = dir.join(format!("{name}.sh"));
    std::fs::write(&file, format!("#!/bin/sh\ncat >/dev/null\n{does}\n")).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{name}={}", file.display())
}

async fn until(what: &str, daemon: &Daemon, asked: &[&str], found: impl Fn(&str) -> bool) -> String {
    soon(what, async {
        loop {
            let said = run_in(&daemon.dir, &daemon.url, &[], asked).await.ok();
            if found(&said) {
                return said;
            }
        }
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_program_past_its_limit_is_ended_alone_and_a_limit_changed_holds_at_once_and_over_a_restart() {
    let scripts = crate::scratch("heldmemory");
    let at = scripts.display().to_string();
    let shared: Vec<Shared> = ["greedy", "middling", "build"]
        .iter()
        .map(|name| Shared(Path::new("/dev/shm").join(format!("heldmemory-{}-{name}", std::process::id()))))
        .collect();
    let hoard = |nth: usize, mb: u32| format!("{STANDIN} hoards {} {mb}", shared[nth].0.display());
    let commands = [
        // Far more than its limit, and an end to it where none is held.
        script(&scripts, "greedy", &format!("exec {} say \"took it all\"", hoard(0, 1200))),
        script(&scripts, "middling", &format!("exec {} append \"{at}/middling\" %:pid% idle", hoard(1, 400))),
        script(
            &scripts,
            "steady",
            &format!("echo $$ > \"{at}/steady\"\nread go < \"{at}/go\"\necho steady is done"),
        ),
    ];
    assert!(std::process::Command::new("mkfifo").arg(scripts.join("go")).status().unwrap().success());
    let mut go = std::fs::OpenOptions::new().read(true).write(true).open(scripts.join("go")).unwrap();
    let mut told = vec![HOLDS_MEMORY, "--walls", "off"];
    for command in &commands {
        told.extend(["--command", command]);
    }
    let mut daemon = Daemon::start_told("serve", None, None, &told).await;
    let dir = daemon.dir.clone();
    let url = daemon.url.clone();
    let run = async |args: &[&str]| run_in(&dir, &url, &[], args).await.ok();

    let said = run(&["memory"]).await;
    assert!(said.contains("refuse new work"), "{said}");
    assert!(run(&["memory", "on-failure", "warn"]).await.contains("warn and run"));
    assert!(run(&["memory", "on-failure", "refuse"]).await.contains("refuse new work"));
    let supported = !said.contains("No limit on memory is held");
    if supported {
        assert!(said.contains("the usual on this machine"), "{said}");
        run(&["memory", "each", "256MB"]).await;
        let said = run(&["memory", "all", "1", "GB"]).await;
        assert!(said.contains("Everything the factory starts: 1 GB."), "{said}");
        assert!(said.contains("256 MB"), "{said}");
    } else {
        assert!(said.contains("may use all of the machine's memory"), "{said}");
    }

    run(&["project", "create", "--bare", "Shop"]).await;
    for agent in ["greedy", "middling", "steady"] {
        run(&["channel", "create", agent, "--project", "shop"]).await;
        run(&[
            "agent",
            "add",
            agent,
            "--adapter",
            agent,
            "--project",
            "shop",
            "--channel",
            agent,
            "--no-wall",
            "--outlives",
        ])
        .await;
    }
    let number = async |name: &str| -> u32 {
        let file = scripts.join(name);
        soon("an agent's program to be at work", async {
            loop {
                if let Some(pid) =
                    std::fs::read_to_string(&file).ok().and_then(|said| said.trim().parse().ok())
                {
                    return pid;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
    };
    eprintln!("memory before the turn\n{}", run(&["memory"]).await);
    run(&["post", "steady", "steady: begin"]).await;
    let steady = number("steady").await;
    let started = run(&["events", "--topics", "agent.turn.started", "--limit", "1"]).await;
    eprintln!("turn started\n{started}");
    assert!(started.contains("steady"), "{started}");
    let after = run(&["memory"]).await;
    eprintln!("memory after the turn started\n{after}");
    if !supported {
        assert!(after.contains("No limit on memory is held"), "{after}");
        go.write_all(b"go\n").unwrap();
        until("the steady one's answer", &daemon, &["read", "steady"], |said| {
            said.contains("steady is done")
        })
        .await;
        daemon.stop().await;
        eprintln!("skipped enforcement checks because this host has no delegated memory controller");
        return;
    }
    assert!(after.contains("In use now") && after.contains("256 MB"), "{after}");
    let membership = std::fs::read_to_string(format!("/proc/{steady}/cgroup")).unwrap();
    let group = membership.lines().find_map(|line| line.strip_prefix("0::/")).unwrap();
    let file = Path::new("/sys/fs/cgroup").join(group).join("memory.max");
    let ceiling = std::fs::read_to_string(&file).unwrap();
    eprintln!("{} = {}", file.display(), ceiling.trim());
    assert_eq!(ceiling.trim(), "268435456");

    // One that takes memory without end is ended at what each thing may use, and it says why where it was asked.
    run(&["post", "greedy", "greedy: take it all"]).await;
    let said =
        until("the greedy one's end", &daemon, &["memory"], |said| said.contains("greedy's turn")).await;
    assert!(said.contains("what each thing the factory starts may use (256 MB)"), "{said}");
    let said = until("why, where it was asked", &daemon, &["agent", "turns", "greedy", "--json"], |said| {
        said.contains("for lack of memory")
    })
    .await;
    assert!(!said.contains("took it all"), "{said}");
    let inbox =
        until("the owner told", &daemon, &["inbox"], |said| said.contains("for lack of memory")).await;
    assert!(inbox.contains("greedy's turn"), "{inbox}");
    assert!(alive(steady), "another agent's program goes on");
    // What it shared outlives it, in memory and counted in what everything the factory starts uses, until the file
    // is taken away (card 1571): left, it and the middling one's held that group a few kilobytes under its limit, and
    // the steady one's last lines were let run only as fast as the system could find it room.
    let _ = std::fs::remove_file(&shared[0].0);

    // A compiler killed under a still-running gate. Its parent exits with an ordinary
    // failure after printing passing tests. Both the log and the card must say why.
    run(&["apply", "std/board", "--project", "shop"]).await;
    run(&["board", "add", "shop", "Build"]).await;
    let command = format!("command={} ; echo '85 passed' ; exit 1", hoard(2, 600));
    let applied = run(&[
        "apply",
        "std/tests",
        "--project",
        "shop",
        "--param",
        "project=shop",
        "--param",
        "item=shop-1",
        "--param",
        "in=project",
        "--param",
        "at_once=0",
        "--param",
        &command,
        "--json",
    ])
    .await;
    let gate: serde_json::Value = serde_json::from_str(&applied).unwrap();
    let logs = run(&["logs", gate["run"].as_str().unwrap()]).await;
    let card = gate["finished"]["outputs"]["says"].as_str().unwrap_or_else(|| panic!("{applied}"));
    for said in [logs.as_str(), card] {
        for words in ["85 passed", "step std/tests", "for lack of memory", "256 MB", "peak"] {
            assert!(said.contains(words), "{words} missing in {said}");
        }
    }
    let _ = std::fs::remove_file(&shared[2].0);

    // One that holds less than it may is let be, and ended as what everything may use is made less than that.
    run(&["memory", "each", "none"]).await;
    run(&["post", "middling", "middling: hold some"]).await;
    let middling = number("middling").await;
    assert!(alive(middling), "under what everything may use, it is let be");
    // Both outlive a daemon that stops, and the next finds them where they were held.
    daemon.again().await;
    assert!(alive(middling) && alive(steady), "both went on without the daemon");
    let said = until("the daemon again", &daemon, &["memory"], |said| said.contains("In use now")).await;
    assert!(said.contains("Everything the factory starts: 1 GB."), "what was said is kept: {said}");
    let said = run(&["memory", "all", "300MB"]).await;
    assert!(
        said.contains("Each thing it starts (a turn, a step, a service, a block of code): no limit."),
        "{said}"
    );
    let said =
        until("the middling one's end", &daemon, &["memory"], |said| said.contains("middling's turn")).await;
    assert!(said.contains("may use together (300 MB), and this used the most"), "{said}");
    assert!(!alive(middling));
    let _ = std::fs::remove_file(&shared[1].0);
    assert!(alive(steady), "and the other is still there");
    go.write_all(b"go\n").unwrap();
    until("the steady one's answer", &daemon, &["read", "steady"], |said| said.contains("steady is done"))
        .await;

    daemon.stop().await;
}
