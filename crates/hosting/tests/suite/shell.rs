use std::sync::Arc;

use runner::{RunStatus, StepStatus};
use serde_json::{Value, json};

use crate::plan::{Plan, plan, step as decided};
use crate::standin::{Hold, argv};
use crate::{Rig, alive, gone, line, pids, step};

/// What runs one command as the step `key`, with `with`.
fn shell(named: &str, key: &'static str, with: Value) -> Arc<Plan> {
    plan(named, &[], vec![decided(key, "shell", with)], json!({}))
}

/// A script of a user's own, which their system's shell reads: written
/// for each of the two shells where they read the same thing otherwise.
fn script(sh: &'static str, windows: &'static str) -> &'static str {
    if cfg!(windows) { windows } else { sh }
}

#[tokio::test]
async fn shell_runs_a_script_and_reports_what_it_printed() {
    let rig = Rig::new().await;
    // Three lines for a shell that reads as many, and where the shell is
    // started with one line (Windows) the same three things on it.
    let says = script("echo hello\necho oops >&2\necho done\n", "echo hello& echo oops>&2& echo done");
    let run = rig.run(shell("sh", "hello", json!({ "run": says })), json!({})).await;
    let output = &step(&run, "hello").output;
    assert_eq!(
        (output["code"].as_i64(), output["stdout"].as_str(), output["stderr"].as_str()),
        (Some(0), Some("hello\ndone"), Some("oops"))
    );

    let mut logged: Vec<(char, String)> =
        rig.engine.step_log(&run.id, "hello", 0, 10).into_iter().map(|l| (l.stream, l.text)).collect();
    logged.sort();
    assert_eq!(logged, [('e', "oops".into()), ('o', "done".into()), ('o', "hello".into())]);
}

#[tokio::test]
async fn what_a_program_says_while_it_goes_on_is_heard_as_it_says_it_and_not_when_it_ends() {
    let rig = Rig::new().await;
    let mut lines = rig.lines();
    // It says a line, waits to be told, and says another: twice, with its
    // output held open throughout, as a build that takes its time has it.
    let hold = Hold::new().await;
    let at = hold.address();
    let works =
        argv(&["say", "one", "held", &at, "first", "say", "two", "held", &at, "second", "say", "three"]);
    let applied = rig.apply(shell("slow", "work", json!({ "cmd": works })), json!({})).await;
    line(&mut lines, "one").await;
    hold.came().await.go().await;
    // The second is heard while the program is still at work: it is held
    // again, and is let go only once that line has been read.
    line(&mut lines, "two").await;
    hold.came().await.go().await;
    let run = rig.finished(&applied).await;
    assert_eq!(step(&run, "work").output["stdout"], "one\ntwo\nthree");
}

#[tokio::test]
async fn a_non_zero_exit_fails_the_step_with_the_code_and_the_last_thing_it_said() {
    let rig = Rig::new().await;
    let says = script("echo no such table >&2; exit 3", "echo no such table>&2& exit 3");
    let with = json!({ "run": says, "ok_codes": "${params.ok}" });
    let source = || plan("sh", &["ok"], vec![decided("bad", "shell", with.clone())], json!({}));
    let run = rig.run(source(), json!({})).await;
    assert_eq!(run.status, RunStatus::Failed);
    assert_eq!(step(&run, "bad").error.as_deref(), Some("exited with code 3: no such table"));
    assert_eq!(step(&run, "bad").output["code"], 3);

    let run = rig.run(source(), json!({ "ok": [0, 3] })).await;
    assert_eq!(step(&run, "bad").status, StepStatus::Ok, "3 was declared acceptable");
}

#[tokio::test]
async fn cmd_runs_a_program_without_a_shell_in_between() {
    let rig = Rig::new().await;
    // What either system's shell would read something into: a space, a
    // variable as each of them writes one, and quotation marks.
    let says = argv(&["args", "a b", "$HOME", "%PATH%", "it's \"here\""]);
    let run = rig.run(shell("argv", "p", json!({ "cmd": says })), json!({})).await;
    assert_eq!(
        step(&run, "p").output["stdout"],
        "a b|$HOME|%PATH%|it's \"here\"",
        "arguments are passed as they are, unexpanded"
    );
}

#[tokio::test]
async fn cli_runs_this_programs_own_command_line_without_a_shell_in_between() {
    let rig = Rig::new().await;
    // The program here is this test's own, which can be asked what tests
    // it has; the product's is asked for its store the same way.
    let name = "cli_runs_this_programs_own_command_line_without_a_shell_in_between";
    let run = rig.run(shell("own", "p", json!({ "cli": ["--list", name] })), json!({})).await;
    let listed = step(&run, "p").output["stdout"].as_str().unwrap_or_default().to_string();
    assert!(listed.contains(&format!("shell::{name}: test")), "{listed}");
}

#[tokio::test]
async fn a_step_says_what_to_run_one_way_and_is_refused_with_two_or_with_none() {
    let rig = Rig::new().await;
    for (with, why) in [
        (
            json!({ "cmd": ["printf", "hello"], "cli": ["help"] }),
            "give one of `run`, `cmd` and `cli`, not more",
        ),
        (json!({ "run": "echo hello", "cli": ["help"] }), "give one of `run`, `cmd` and `cli`, not more"),
        (json!({ "cwd": "." }), "needs `run: <script>`, `cmd: [program, args...]` or `cli: [args...]`"),
    ] {
        let run = rig.run(shell("which", "p", with.clone()), json!({})).await;
        assert_eq!(run.status, RunStatus::Failed, "{with}");
        assert_eq!(step(&run, "p").error.as_deref(), Some(why), "{with}");
    }
}

#[tokio::test]
async fn environment_and_directory_come_from_the_blueprint_the_step_and_the_action() {
    let rig = Rig::new().await;
    std::fs::create_dir_all(rig.path("sub")).unwrap();
    // A script of a user's own reads them as its shell does, and a
    // program started from a list of arguments has them as they are.
    let reads = script(
        r#"echo "$GREETING $WHO$PUNCT"; basename "$PWD""#,
        "echo %GREETING% %WHO%%PUNCT%& for %I in (.) do @echo %~nxI",
    );
    let says = argv(&["say", "%GREETING% %WHO%%PUNCT%", "say", "%:dir%"]);
    // What the behaviour hands every program it runs, and what one step
    // says over it, are its environment beside what the action is handed.
    let env = json!({ "GREETING": "hello", "WHO": "${params.who}" });
    let action = json!({ "PUNCT": "!" });
    let steps = vec![
        decided("say", "shell", json!({ "cwd": "sub", "env": action, "run": reads })).env(env.clone()),
        decided("told", "shell", json!({ "cwd": "sub", "env": action, "cmd": says })).env(env),
    ];
    let run = rig.run(plan("env", &["who"], steps, json!({})), json!({ "who": "factory" })).await;
    assert_eq!(step(&run, "say").output["stdout"], "hello factory!\nsub");
    assert_eq!(step(&run, "told").output["stdout"], "hello factory!\nsub");
}

#[tokio::test]
async fn a_missing_directory_is_reported_before_anything_runs() {
    let rig = Rig::new().await;
    let run = rig.run(shell("lost", "a", json!({ "run": "ls", "cwd": "nowhere" })), json!({})).await;
    let error = step(&run, "a").error.clone().unwrap();
    assert!(
        error.starts_with("the working directory ") && error.ends_with("nowhere does not exist"),
        "{error}"
    );
}

#[tokio::test]
async fn a_step_that_times_out_leaves_no_process_behind() {
    let rig = Rig::new().await;
    let since = rig.clock.sleep_count();
    let mut lines = rig.lines();
    // A program that starts another, which goes on by itself, and then
    // goes on too: the number of each, and then that both are there.
    let runs = argv(&[
        "write", "pids", "%:pid%", "also", "(", "idle", ")", "append", "pids", "%:child%", "say", "ready",
        "idle",
    ]);
    let steps = vec![decided("build", "shell", json!({ "cmd": runs })).timeout("1m")];
    let applied = rig.apply(plan("runaway", &[], steps, json!({})), json!({})).await;
    line(&mut lines, "ready").await;
    let started = pids(&rig.path("pids"));
    assert_eq!(started.len(), 2);
    assert!(started.iter().all(|pid| alive(*pid)));

    rig.clock.sleeps_started(since + 1).await;
    rig.clock.advance(std::time::Duration::from_secs(60));
    let run = rig.finished(&applied).await;
    assert_eq!(step(&run, "build").error.as_deref(), Some("timed out after 1m"));
    gone(&started).await;
}

#[tokio::test]
async fn a_command_past_its_stop_after_is_stopped_and_fails_saying_so_with_what_it_printed() {
    let rig = Rig::new().await;
    let since = rig.clock.sleep_count();
    let mut lines = rig.lines();
    let runs = argv(&["write", "pids", "%:pid%", "say", "ready", "say", "3 of 85 passed so far", "idle"]);
    let steps = vec![decided("tests", "shell", json!({ "cmd": runs, "stop_after": "20m" }))];
    let applied = rig.apply(plan("hung", &[], steps, json!({})), json!({})).await;
    line(&mut lines, "3 of 85 passed so far").await;
    let started = pids(&rig.path("pids"));

    rig.clock.sleeps_started(since + 1).await;
    rig.clock.advance(std::time::Duration::from_secs(20 * 60));
    let run = rig.finished(&applied).await;
    let tests = step(&run, "tests");
    assert_eq!(tests.error.as_deref(), Some("ran past 20m and was stopped"));
    assert_eq!((tests.output["stopped"].as_str(), tests.output["code"].is_null()), (Some("20m"), true));
    assert_eq!(
        tests.output["stdout"], "ready\n3 of 85 passed so far",
        "what it printed until it was stopped"
    );
    gone(&started).await;
}

#[tokio::test]
async fn stopping_an_instance_stops_the_command_it_was_running() {
    let rig = Rig::new().await;
    let mut lines = rig.lines();
    let runs = argv(&["write", "pids", "%:pid%", "say", "ready", "idle"]);
    let applied = rig.apply(shell("long", "work", json!({ "cmd": runs })), json!({})).await;
    line(&mut lines, "ready").await;
    let started = pids(&rig.path("pids"));
    rig.engine.stop(&applied.instance).await.unwrap();
    assert_eq!(step(&rig.finished(&applied).await, "work").status, StepStatus::Cancelled);
    gone(&started).await;
}

#[tokio::test]
async fn a_command_survives_a_restart_of_the_conductor_and_is_picked_up_again() {
    let mut rig = Rig::new().await;
    let mut lines = rig.lines();
    // A program that says it has started and then waits to be told to
    // finish, which the test tells it once the conductor is another.
    let hold = Hold::new().await;
    let builds = argv(&[
        "write",
        "pids",
        "%:pid%",
        "say",
        "started",
        "held",
        &hold.address(),
        "build",
        "say",
        "finished",
        "exit",
        "0",
    ]);
    let steps = vec![
        decided("build", "shell", json!({ "cmd": builds })),
        decided("after", "shell", json!({ "run": "echo ${steps.build.out.code}" })),
    ];
    let applied = rig.apply(plan("survivor", &[], steps, json!({})), json!({})).await;
    line(&mut lines, "started").await;
    let started = pids(&rig.path("pids"));
    let held = hold.came().await;

    rig.restart().await;
    assert!(alive(started[0]), "the command must not die with the conductor");
    let mut lines = rig.lines();
    held.go().await;
    line(&mut lines, "finished").await;

    let run = rig.finished(&applied).await;
    assert_eq!(run.status, RunStatus::Ok);
    assert_eq!(step(&run, "build").attempt, 1, "picked up, not run again");
    assert_eq!(step(&run, "build").output["code"], 0);
    assert_eq!(step(&run, "after").output["stdout"], "0");
    let log: Vec<String> = rig.engine.step_log(&run.id, "build", 0, 20).into_iter().map(|l| l.text).collect();
    assert!(
        log.iter().any(|text| text == &format!("picked up process {} after a restart", started[0])),
        "{log:?}"
    );
    assert_eq!(log.iter().filter(|text| *text == "started").count(), 1, "output is not replayed");
}

#[tokio::test]
async fn system_check_reports_resources_and_judges_requirements() {
    let rig = Rig::new().await;
    let with = json!({
        "min_free_mem_mb": "${ params.mem ?? 1 }", "min_free_disk_mb": 1, "fail": "${ params.fail ?? false }",
    });
    let source =
        || plan("room", &["mem", "fail"], vec![decided("check", "system.check", with.clone())], json!({}));
    let run = rig.run(source(), json!({})).await;
    let found = &step(&run, "check").output;
    assert_eq!(found["ok"], true);
    assert!(found["cpus"].as_u64().unwrap() >= 1 && found["total_mem_mb"].as_u64().unwrap() > 0);
    assert!(found["free_disk_mb"].as_u64().unwrap() > 0, "{found}");

    // Not enough is said, and what is to be done about it is whoever asked's.
    let run = rig.run(source(), json!({ "mem": 999_999_999 })).await;
    let found = &step(&run, "check").output;
    assert_eq!(found["ok"], false);
    assert!(found["reasons"][0].as_str().unwrap().ends_with("999999999 MB is needed"), "{found}");
    assert_eq!(run.status, RunStatus::Ok);

    let run = rig.run(source(), json!({ "mem": 999_999_999, "fail": true })).await;
    assert_eq!(run.status, RunStatus::Failed);
}

#[tokio::test]
async fn what_a_blueprint_runs_is_told_where_the_products_own_program_is() {
    let rig = Rig::new().await;
    let variable = hosting::PROGRAM_ENV;
    let says = argv(&["say", &format!("%{variable}%")]);
    // A script of a user's own, as each system's shell reads a variable.
    let reads = if cfg!(windows) { format!("echo %{variable}%") } else { format!("echo \"${variable}\"") };
    let steps = vec![
        decided("told", "shell", json!({ "cmd": says })),
        decided("bare", "shell", json!({ "cmd": says, "clear_env": true })),
        decided("own", "shell", json!({ "cmd": says, "env": { variable: "/somewhere/else" } })),
        decided("read", "shell", json!({ "run": reads, "clear_env": true })),
    ];
    let run = rig.run(plan("itself", &[], steps, json!({})), json!({})).await;
    // Here that is this test program; in a daemon it is the daemon, which
    // is also the command line.
    let here = std::env::current_exe().unwrap().to_string_lossy().into_owned();
    assert_eq!(step(&run, "told").output["stdout"], here);
    assert_eq!(step(&run, "bare").output["stdout"], here, "with an environment that is otherwise empty too");
    assert_eq!(
        step(&run, "read").output["stdout"],
        here,
        "and a script reads it there as its shell reads any"
    );
    assert_eq!(step(&run, "own").output["stdout"], "/somewhere/else", "unless the blueprint says otherwise");
}

#[tokio::test]
async fn what_a_blueprint_runs_is_told_where_the_daemon_answers() {
    let rig = Rig::new().await;
    let variable = hosting::ADDRESS_ENV;
    let says = argv(&["say", &format!("[%{variable}%]")]);
    let source = || {
        let steps = vec![
            decided("told", "shell", json!({ "cmd": says })),
            decided("bare", "shell", json!({ "cmd": says, "clear_env": true })),
            decided("own", "shell", json!({ "cmd": says, "env": { variable: "http://elsewhere:1" } })),
        ];
        plan("whereabouts", &["again"], steps, json!({}))
    };
    // Hosting listens for nobody. Until whoever does has said where, there
    // is nothing to tell.
    let run = rig.run(source(), json!({})).await;
    assert_eq!(step(&run, "told").output["stdout"], "[]");

    rig.hosting.answers_at("http://127.0.0.1:7700");
    let run = rig.run(source(), json!({ "again": true })).await;
    // The address and nothing with it: whatever goes there signs in.
    assert_eq!(step(&run, "told").output["stdout"], "[http://127.0.0.1:7700]");
    assert_eq!(step(&run, "bare").output["stdout"], "[http://127.0.0.1:7700]", "in an empty environment too");
    assert_eq!(
        step(&run, "own").output["stdout"],
        "[http://elsewhere:1]",
        "unless the blueprint says otherwise"
    );
}

#[tokio::test]
async fn what_a_blueprint_runs_is_told_what_the_factorys_profile_is_called() {
    let rig = Rig::new().await;
    let variable = hosting::PROFILE_ENV;
    // What it holds, or `nothing` where it is not there at all.
    let says = argv(&["say", &format!("[%{variable}?nothing%]")]);
    let source = || {
        let steps = vec![
            decided("told", "shell", json!({ "cmd": says })),
            decided("bare", "shell", json!({ "cmd": says, "clear_env": true })),
            decided("own", "shell", json!({ "cmd": says, "env": { variable: "elsewhere" } })),
        ];
        plan("whereabouts", &["again"], steps, json!({}))
    };
    // Hosting does not know what the factory is. Until whoever started it
    // has said, the variable is not there at all.
    let run = rig.run(source(), json!({})).await;
    assert_eq!(step(&run, "told").output["stdout"], "[nothing]");

    rig.hosting.in_profile("dev1");
    let run = rig.run(source(), json!({ "again": true })).await;
    assert_eq!(step(&run, "told").output["stdout"], "[dev1]");
    assert_eq!(step(&run, "bare").output["stdout"], "[dev1]", "in an empty environment too");
    assert_eq!(step(&run, "own").output["stdout"], "[elsewhere]", "unless the blueprint says otherwise");

    // A service is a process hosting starts itself, and starts again: it is told too.
    let mut lines = rig.journal.follow(rig.journal.last_seq(), "log.line");
    let serves = argv(&["say", &format!("in %{variable}%"), "idle"]);
    let steps = vec![decided("start", "service.start", json!({ "name": "kept", "cmd": serves }))];
    rig.apply(plan("kept", &[], steps, json!({})), json!({})).await;
    crate::soon("the service to say where it is", async {
        loop {
            let line = lines.next().await.unwrap();
            if line.data["text"].as_str().is_some_and(|text| text.contains("in dev1")) {
                return;
            }
        }
    })
    .await;
}

#[tokio::test]
async fn a_factory_with_no_profile_tells_what_it_runs_the_empty_text() {
    let rig = Rig::new().await;
    rig.hosting.in_profile("");
    let says = argv(&["say", &format!("[%{}?nothing%]", hosting::PROFILE_ENV)]);
    // There, and empty: a program that is strict about what is not set can still ask.
    let run = rig.run(shell("unnamed", "told", json!({ "cmd": says })), json!({})).await;
    assert_eq!(step(&run, "told").output["stdout"], "[]");
}

// Regression for card 1640. The stand-in writes the whole file in one burst and exits.
#[tokio::test]
async fn a_final_burst_reaches_the_last_line_in_the_output_and_log() {
    let rig = Rig::new().await;
    let mut burst = format!("{}\n", "x".repeat(4092)).repeat(2048);
    burst.push_str("last diagnostic");
    std::fs::write(rig.path("burst"), burst).unwrap();
    let cmd = argv(&["says", "burst"]);
    let run = rig.run(shell("burst", "work", json!({"cmd": cmd})), json!({})).await;
    let output = &step(&run, "work").output;
    assert!(output["stdout"].as_str().unwrap().ends_with("\nlast diagnostic"));
    assert_ne!(output["incomplete"], true);
    let log = rig.engine.step_log(&run.id, "work", 0, 3000);
    assert_eq!(log.last().unwrap().text, "last diagnostic");
}

#[tokio::test]
async fn a_restart_in_the_middle_of_a_line_keeps_both_halves_and_logs_each_line_once() {
    let mut rig = Rig::new().await;
    let mut lines = rig.lines();
    let hold = Hold::new().await;
    let cmd = argv(&["put", "first\nleft", "held", &hold.address(), "writing", "say", "right"]);
    let applied = rig.apply(shell("split", "work", json!({"cmd": cmd})), json!({})).await;
    let held = hold.came().await;
    line(&mut lines, "first").await;
    rig.restart().await;
    held.go().await;
    let run = rig.finished(&applied).await;
    assert_eq!(step(&run, "work").output["stdout"], "first\nleftright");
    let log = rig.engine.step_log(&run.id, "work", 0, 20);
    let out: Vec<_> = log.iter().filter(|l| l.stream == 'o').map(|l| l.text.as_str()).collect();
    assert_eq!(out, ["first", "leftright"]);
}

async fn damaged_output(remove: bool) {
    let rig = Rig::new().await;
    let mut lines = rig.lines();
    let hold = Hold::new().await;
    let cmd = argv(&["err", "seen before damage", "held", &hold.address(), "writing", "exit", "3"]);
    let applied = rig.apply(shell("damage", "work", json!({"cmd": cmd})), json!({})).await;
    let held = hold.came().await;
    line(&mut lines, "seen before damage").await;
    let path = rig.path(&format!(".run/{}.work.1.err", applied.run.as_ref().unwrap()));
    if remove {
        std::fs::remove_file(path).unwrap();
    } else {
        std::fs::write(path, "cut\n").unwrap();
    }
    held.go().await;
    let run = rig.finished(&applied).await;
    let output = &step(&run, "work").output;
    assert_eq!(output["code"], 3);
    assert_eq!(output["incomplete"], true);
    let log = rig.engine.step_log(&run.id, "work", 0, 20);
    assert!(log.iter().any(|l| l.stream == 's' && l.text.contains("incomplete")));
}

#[tokio::test]
async fn a_cut_file_makes_the_output_incomplete() {
    damaged_output(false).await;
}

#[tokio::test]
async fn a_missing_file_makes_the_output_incomplete() {
    damaged_output(true).await;
}

#[tokio::test]
async fn a_command_keeps_printing_past_both_file_limits_and_reports_the_omission() {
    let mut rig = Rig::new().await;
    let mut lines = rig.lines();
    let hold = Hold::new().await;
    let burst = "old line\n".repeat(160);

    let cmd = argv(&[
        "put",
        &format!("{burst}latest output\n"),
        "err",
        &format!("{}latest error", "old error\n".repeat(80)),
        "held",
        &hold.address(),
        "writing",
        "put",
        "final diagnostic",
    ]);
    let applied = rig.apply(shell("bounded", "work", json!({"cmd":cmd,"output_bytes":128})), json!({})).await;
    let held = hold.came().await;
    let mut seen = [false; 2];
    while !seen.iter().all(|v| *v) {
        let event = line(&mut lines, "latest").await;
        seen[0] |= event.data["text"] == "latest output";
        seen[1] |= event.data["text"] == "latest error";
    }
    for (ext, last) in [("out", "latest output"), ("err", "latest error")] {
        let path = rig.path(&format!(".run/{}.work.1.{ext}", applied.run.as_ref().unwrap()));
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.len() <= 128);
        assert!(text.ends_with(&format!("{last}\n")));
        println!("{ext} retained {} of 128 bytes, ending with {last}", text.len());
    }
    rig.restart().await;
    held.go().await;
    let run = rig.finished(&applied).await;
    let output = &step(&run, "work").output;
    assert_eq!(output["code"], 0);
    assert_eq!(output["incomplete"], true);
    assert!(output["stdout"].as_str().unwrap().ends_with("latest output\nfinal diagnostic"));
    assert!(output["stderr"].as_str().unwrap().ends_with("latest error"));
    let log = rig.engine.step_log(&run.id, "work", 0, 5000);
    assert_eq!(log.iter().filter(|l| l.text == "latest output").count(), 1);
    let notice = log.iter().find(|l| l.stream == 's' && l.text.contains("left out")).unwrap();
    println!("{}", notice.text);
    println!("After restart the step returned {output}");
}

#[tokio::test]
async fn repeated_cuts_keep_the_final_diagnostic_after_an_oversized_line() {
    let rig = Rig::new().await;
    let burst = format!("{}\npenultimate\nfinal diagnostic", "x".repeat(2 * 1024 * 1024));
    std::fs::write(rig.path("burst"), burst).unwrap();
    let cmd = argv(&["says", "burst"]);
    let run = rig.run(shell("cuts", "work", json!({"cmd": cmd, "output_bytes": 4096})), json!({})).await;
    let output = &step(&run, "work").output;
    assert_eq!(output["code"], 0);
    assert_eq!(output["incomplete"], true);
    assert!(output["stdout"].as_str().unwrap().ends_with("penultimate\nfinal diagnostic"));
    let log = rig.engine.step_log(&run.id, "work", 0, 20);
    assert_eq!(log.iter().filter(|l| l.text == "final diagnostic").count(), 1);
}
