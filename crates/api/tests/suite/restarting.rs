//! The factory started again by a step of its own (`factory.restart`), with
//! the test standing in for what keeps the daemon running: the node is
//! stopped and another started on its data when it asks, as `up` does when
//! the daemon ends saying it is to come back. The run that asked is not
//! lost by it: the next node takes it up, and the step answers that the
//! factory was started again, once, wherever a stop fell.

use std::sync::{Arc, Mutex};

use api::folder::{Keep, Keeping};
use kernel::Event;
use serde_json::{Value, json};

use crate::{Rig, soon};

/// A run that does something, has the factory started again, and does
/// something after.
const TAKEN_UP: &str = "\
blueprint: taken-up
permissions: [admin]
steps:
  before:
    do: log
    with: { message: before }
  restarted:
    needs: [before]
    do: factory.restart
  after:
    needs: [restarted]
    do: log
    with: { message: after }
";

/// The test, as what keeps the factory's daemon running.
fn keeper(rig: &Rig) -> Keeping {
    match api::folder::keep(&rig.config.data_dir).unwrap() {
        Keep::Kept(keeping) => keeping,
        _ => panic!("something else keeps this factory"),
    }
}

/// Applies `source` and answers its run, not waiting for it.
async fn applied(rig: &Rig, source: &str) -> String {
    let went = rig.send("/api/apply", json!({ "source": source })).await;
    went["run"].as_str().unwrap_or_else(|| panic!("{went}")).to_string()
}

/// Lets the run go on to its end, starting the daemon again each time a
/// step asks, as a keeper would: the run as it ended, and how often it was
/// asked.
async fn kept_until_over(rig: &mut Rig, run: &str) -> (runner::RunInfo, usize) {
    let mut asked = 0;
    loop {
        let engine = rig.node().app.engine.clone();
        let over = tokio::select! {
            over = engine.wait_run(run) => Some(over.unwrap()),
            () = rig.node().asked_again() => None,
        };
        match over {
            Some(over) => return (over, asked),
            None => {
                asked += 1;
                rig.restart().await;
            }
        }
    }
}

fn output<'a>(run: &'a runner::RunInfo, step: &str) -> &'a Value {
    &run.steps.iter().find(|one| one.step == step).unwrap_or_else(|| panic!("no step {step}: {run:?}")).output
}

#[tokio::test]
async fn a_step_has_the_factory_started_again_and_its_run_goes_on_in_the_one_that_comes_back() {
    let mut rig = Rig::new().await;
    let _keeping = keeper(&rig);
    let run = applied(&rig, TAKEN_UP).await;
    let (over, asked) = soon("the run to end", kept_until_over(&mut rig, &run)).await;
    assert_eq!(over.status, runner::RunStatus::Ok, "{over:?}");
    assert_eq!(asked, 1);
    let came = output(&over, "restarted");
    assert_eq!(came["came"], "restarted", "{came}");
    assert_eq!(came["version"], env!("CARGO_PKG_VERSION"), "{came}");
    // Said once, by the daemon that was asked, and the next one started.
    assert_eq!(rig.count_of("system.restarting").await, 1);
    assert!(rig.count_of("system.started").await >= 2);
}

#[tokio::test]
async fn a_factory_nothing_keeps_running_is_not_stopped_by_a_step() {
    let rig = Rig::new().await;
    let went = rig.send("/api/apply", json!({ "source": TAKEN_UP, "wait": true })).await;
    let step =
        went["finished"]["steps"].as_array().unwrap().iter().find(|one| one["step"] == "restarted").cloned();
    let step = step.unwrap_or_else(|| panic!("{went}"));
    assert_eq!(step["status"], "failed", "{went}");
    assert!(step["error"].as_str().unwrap().contains("nothing keeps this factory running"), "{step}");
    assert_eq!(rig.count_of("system.restarting").await, 0);
}

#[tokio::test]
async fn at_rest_it_waits_until_nothing_else_is_under_way() {
    let mut rig = Rig::new().await;
    let _keeping = keeper(&rig);
    // Something else under way, waiting to be told to go on.
    let waiting = "\
blueprint: still-going
steps:
  told:
    do: wait
    with: { event: errand.go }
";
    let other = applied(&rig, waiting).await;
    rig.event("step.waiting", |event| event.source.step.as_deref() == Some("told")).await;
    let run = applied(&rig, TAKEN_UP).await;
    // It says what it waits for, and asks nothing yet.
    let (logs, id) = (rig.node().app.engine.logs().clone(), format!("{run}.restarted"));
    soon("the step to say what it waits for", async {
        while !logs.read("runs", &id, 0, 1000).iter().any(|line| line.text.contains("a run of still-going")) {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(rig.count_of("system.restarting").await, 0);
    let go = "blueprint: go-on\npermissions: [emit:errand.go]\nsteps:\n  go:\n    do: emit\n    with: { topic: errand.go }\n";
    rig.send("/api/apply", json!({ "source": go, "wait": true })).await;
    let (over, asked) = soon("the run to end", kept_until_over(&mut rig, &run)).await;
    assert_eq!((over.status, asked), (runner::RunStatus::Ok, 1), "{over:?}");
    let other = rig.node().app.engine.run(&other).await.unwrap();
    assert_eq!(other.status, runner::RunStatus::Ok, "{other:?}");
}

/// What the journal said of a play of [`TAKEN_UP`] as far as it went: the
/// instance it was started as, and the run of its steps once that began.
/// The apply's answer may never come: a daemon that goes before it has
/// answered answers nobody, as one that went at that instant would not.
#[derive(Default)]
struct Seen {
    instance: Option<String>,
    run: Option<String>,
}

impl Seen {
    /// Looks at each event as the journal keeps it, in its order.
    fn look(&mut self, event: &Event) {
        if is_taken_up(event) {
            self.instance.clone_from(&event.source.instance);
        }
        if self.run.is_none() && self.instance.is_some() && event.source.instance == self.instance {
            self.run.clone_from(&event.source.run);
        }
    }
}

fn is_taken_up(event: &Event) -> bool {
    event.topic == "instance.started"
        && event.data["blueprint"].as_str().is_some_and(|name| name.starts_with("taken-up"))
}

/// The run of `instance`'s steps, waited for where the daemon went before
/// it was begun: the next begins it as it starts.
async fn run_of(rig: &Rig, instance: &str) -> String {
    let mut begun = rig.follow("run.started,run.resumed");
    soon("its run to be begun", async {
        loop {
            if let Some(run) = rig.node().app.engine.runs(instance, 1).await.unwrap().first() {
                return run.id.clone();
            }
            begun.next().await.unwrap();
        }
    })
    .await
}

/// Where a play of [`TAKEN_UP`] may be stopped (as it is written down,
/// each step beginning and ending, and the asking), and how often the
/// step asks to be started again after: once where it had not begun, and
/// never where it had, since the start that follows the stop is one after
/// it began. As the step before it ends, whether the next had begun is the
/// machine's to say: the next is written as begun in the moment after,
/// which a stop may or may not keep.
fn places() -> Vec<(&'static str, Option<&'static str>, &'static [usize])> {
    vec![
        // Before the apply is answered, whatever the machine: the instance
        // is written down before its run is begun (card 1139).
        ("instance.started", None, &[1]),
        ("step.started", Some("before"), &[1]),
        ("step.finished", Some("before"), &[0, 1]),
        ("step.started", Some("restarted"), &[0]),
        ("system.restarting", None, &[0]),
    ]
}

#[tokio::test]
async fn stopped_anywhere_from_before_the_step_to_its_asking_it_comes_to_one_start_after_it_and_its_run_goes_on()
 {
    for (topic, step, again) in places() {
        let mut rig = Rig::new().await;
        let _keeping = keeper(&rig);
        let journal = rig.node().app.journal.clone();
        let seen = Arc::new(Mutex::new(Seen::default()));
        let looked = seen.clone();
        let at = move |event: &Event| {
            looked.lock().unwrap().look(event);
            let one = step.is_none_or(|step| event.source.step.as_deref() == Some(step));
            event.topic == topic && one && (topic != "instance.started" || is_taken_up(event))
        };
        journal.shut_after(at);
        // The daemon goes at the place, whatever else came of it: before
        // the apply is answered, as often as not on a busy machine, and
        // the apply is then never answered (card 1139).
        let answered = async {
            applied(&rig, TAKEN_UP).await;
            std::future::pending::<()>().await;
        };
        soon("the daemon to go at its place", async {
            tokio::select! {
                () = answered => {}
                () = journal.shut() => {}
                () = rig.node().asked_again() => {}
            }
        })
        .await;
        assert!(
            journal.is_shut() || topic == "system.restarting",
            "{topic}: the play never came to its place"
        );
        rig.restart().await;
        let (instance, run) = {
            let seen = seen.lock().unwrap();
            (
                seen.instance.clone().unwrap_or_else(|| panic!("{topic}: no instance was started")),
                seen.run.clone(),
            )
        };
        let run = match run {
            Some(run) => run,
            None => run_of(&rig, &instance).await,
        };
        let (over, asked) = soon("the run to end", kept_until_over(&mut rig, &run)).await;
        let place = format!("{topic} {}", step.unwrap_or_default());
        assert!(again.contains(&asked), "{place}: asked {asked} times");
        assert_eq!(over.status, runner::RunStatus::Ok, "{place}: {over:?}");
        assert_eq!(output(&over, "restarted")["came"], "restarted", "{place}");
        // The step that followed was done once.
        let after = rig.node().app.engine.logs().read("runs", &format!("{run}.after"), 0, 1000);
        assert_eq!(after.iter().filter(|line| line.text.contains("after")).count(), 1, "{place}: {after:?}");
        // Asked at most once, however the stop fell.
        assert!(rig.count_of("system.restarting").await <= 1, "{place}");
    }
}
