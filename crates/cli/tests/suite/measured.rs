//! `measure`: a command run as it would run alone, its output passed through byte for byte, its own code kept, and
//! how it went said as one event of the project's own (`build.ran.shop`); a test run's counts read from what it
//! printed; and a factory that is not there said so once, the command run all the same.

use crate::{Rig, STANDIN, run_in, soon};

/// The next event of `topic` said in the rig's factory.
async fn said(
    rig: &Rig,
    topic: &str,
    work: impl std::future::Future<Output = crate::Ran>,
) -> (crate::Ran, kernel::Event) {
    let mut heard = rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), topic);
    let ran = work.await;
    let event = soon(&format!("{topic} said"), heard.next()).await.unwrap();
    (ran, (*event).clone())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_runs_as_it_would_alone_and_is_said_with_its_figures() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let prints = [STANDIN, "put", "Grüße, ", "say", "two lines", "err", "a warning", "say", "and the last"];
    let direct = tokio::process::Command::new(STANDIN).args(&prints[1..]).output().await.unwrap();
    let mut asked = vec!["measure", "client", "--project", "shop", "--"];
    asked.extend(prints);
    let (ran, event) = said(&rig, "build.ran.shop", rig.run(&asked)).await;
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(ran.out.as_bytes(), direct.stdout.as_slice(), "what it printed, passed through as it was");
    assert_eq!(
        ran.err.as_bytes(),
        direct.stderr.as_slice(),
        "what it complained, passed through, and nothing besides"
    );
    let data = &event.data;
    assert_eq!(
        (data["name"].as_str(), data["kind"].as_str(), data["project"].as_str()),
        (Some("client"), Some("build"), Some("shop"))
    );
    assert_eq!((data["result"].as_str(), data["code"].as_i64()), (Some("passed"), Some(0)), "{data}");
    assert!(data["seconds"].as_f64().is_some_and(|seconds| seconds >= 0.0), "{data}");
    assert!(data["cpus"].as_u64().is_some_and(|cpus| cpus >= 1), "{data}");
    // When it began, to the second, as a date field keeps a time (card 1093).
    let date = data["date"].as_str().unwrap_or_default();
    assert!(date.len() == 20 && &date[10..11] == "T" && date.ends_with('Z'), "{data}");
    assert!(data["command"].as_str().is_some_and(|command| command.ends_with("say and the last")), "{data}");
    assert!(data.get("passed").is_none(), "a build counts no tests: {data}");
    assert_eq!(event.source.from.as_deref(), Some(format!("{} measure", brand::CLI).as_str()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failing_build_exits_with_its_own_code_and_is_said_failed() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let asked = ["measure", "client", "--project", "shop", "--", STANDIN, "err", "it broke", "exit", "3"];
    let (ran, event) = said(&rig, "build.ran.shop", rig.run(&asked)).await;
    assert_eq!((ran.code, ran.err.as_str()), (3, "it broke\n"));
    assert_eq!(
        (event.data["result"].as_str(), event.data["code"].as_i64()),
        (Some("failed"), Some(3)),
        "{}",
        event.data
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_test_run_is_said_with_how_many_passed_and_failed_as_its_output_says() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let printed = "test result: FAILED. 4 passed; 1 failed; 0 ignored";
    let asked = [
        "measure",
        "suite",
        "--kind",
        "test",
        "--project",
        "shop",
        "--",
        STANDIN,
        "say",
        printed,
        "exit",
        "101",
    ];
    let (ran, event) = said(&rig, "test.ran.shop", rig.run(&asked)).await;
    assert_eq!((ran.code, ran.out.trim()), (101, printed));
    let data = &event.data;
    assert_eq!(
        (data["passed"].as_u64(), data["failed"].as_u64(), data["result"].as_str()),
        (Some(4), Some(1), Some("failed")),
        "{data}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn with_no_factory_answering_the_command_runs_all_the_same_and_that_is_said_once() {
    let rig = Rig::signed_in().await;
    let port = crate::ports::free();
    let nowhere = format!("http://127.0.0.1:{}", port.number());
    let asked = ["measure", "client", "--project", "shop", "--", STANDIN, "say", "built", "exit", "0"];
    let ran = run_in(&rig.dir, &nowhere, &[], &asked).await;
    assert_eq!((ran.code, ran.out.as_str()), (0, "built\n"));
    assert_eq!(ran.err.lines().count(), 1, "{}", ran.err);
    assert!(ran.err.contains("the factory did not answer, so client was not said"), "{}", ran.err);
    let failing = ["measure", "client", "--project", "shop", "--", STANDIN, "exit", "7"];
    assert_eq!(run_in(&rig.dir, &nowhere, &[], &failing).await.code, 7);
}
