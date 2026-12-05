//! The actions a package declares: its program run by the application,
//! with no shell, and read with the package's own expressions.
//!
//! The package here is made up, for a product there is not, and its
//! program is a script written here. The real packages kept beside the
//! application are held to their own examples elsewhere.
//!
//! Unix's alone: the package's program is a file of a Unix shell that
//! takes commands of its own, made a program by its mode.
#![cfg(unix)]

use std::path::Path;
use std::time::Duration;

use agents::Extension;
use kernel::{Principal, PrincipalKind};
use runner::{Apply, RunInfo, RunStatus, StepInfo, StepStatus};
use serde_json::{Value, json};

use std::sync::Arc;

use crate::plan::{Plan, plan, planned_in, step as step_of, tolerated};
use crate::{Rig, ada, alive, soon};

/// A program for a product there is not: it writes down how it was called
/// and answers as such a program would, each way of being called showing
/// one thing a program can do.
fn program_in(dir: &Path) -> String {
    let here = dir.display();
    let (url, cli, environment) = (hosting::ADDRESS_ENV, hosting::PROGRAM_ENV, hosting::ENVIRONMENT_ENV);
    let script = format!(
        r#"#!/bin/sh
echo "$*" >> "{here}/calls"
case "$1" in
  status) printf '{{\n  "state": "%s",\n  "self": {{ "name": "box.example." }}\n}}\n' "$(cat "{here}/state" 2>/dev/null || echo up)" ;;
  told) printf '%s\n' "${url}" "${{{cli}:+its own program}}" "${{{environment}-unset}}" "$SAID_BY_THE_STEP" ;;
  words) echo "not json at all" ;;
  serve) echo "serving $3 on $2" ;;
  stop) echo "stopped" ;;
  break) echo "warming up" >&2; echo "it broke" >&2; exit 3 ;;
  locked) echo "run it with --operator first" >&2; exit 1 ;;
  hang) sleep 300 & echo $! > "{here}/child"; echo $$ >> "{here}/child"; wait ;;
  flood) echo $$ > "{here}/child"; while :; do echo 0123456789012345678901234567890123456789012345678901234567890123456789; done ;;
esac
"#
    );
    let program = dir.join("example-program");
    crate::program(&program, &script);
    program.display().to_string()
}

/// A package that declares an action for each of them.
fn package(program: &str) -> String {
    format!(
        r#"
extension: example
title: Example
description: Not a real product.
program: {program}
install: "It is to be had from nobody."
actions:
  status:
    description: Say whether it is up, and what this device is called.
    args: ["status", "--json"]
    answer: json
    fails:
      - when: ${{ answer.state != "up" }}
        says: "It is ${{ answer.state }}, not up. Start it and do this again."
    out:
      name: ${{ replace(answer.self.name, ".example.", "") }}
    repeatable: true
  serve:
    description: Serve something on a port.
    makes: {{ what: something served on the port, named: port }}
    with:
      port: {{ type: int, required: true, description: "The port." }}
      to: {{ type: string, default: "${{ daemon.url }}", description: "What is served; the daemon, unless said." }}
      loud: {{ type: bool, default: false, description: "Say so loudly." }}
    refuse:
      - when: ${{ with.port < 1024 }}
        says: "Port ${{ with.port }} is not one this may serve on; choose one from 1024 up."
      - when: ${{ !starts_with(with.to, "http://") }}
        says: "`to` must be a full address; it is ${{ with.to }}."
    args:
      - ["serve", "--port=${{ with.port }}", "${{ with.to }}"]
      - when: ${{ with.loud }}
        args: ["--loud"]
    out:
      to: ${{ with.to }}
      said: ${{ trim(answer) }}
  stop:
    description: Stop serving, but only on the device it was started on.
    with:
      on: {{ type: string, required: true, description: "What that device is called." }}
    first: status
    refuse:
      - when: ${{ first.name != with.on }}
        says: "This device is ${{ first.name }}, not ${{ with.on }}, so nothing was stopped."
    args: ["stop"]
  told:
    description: Say what the program is told about where it runs.
    args: ["told"]
    out:
      lines: ${{ split(trim(answer), "\n") }}
  words:
    description: Ask for JSON of a program that prints something else.
    args: ["words"]
    answer: json
    fails:
      - when: ${{ answer == null }}
        says: "It did not answer in a way this understands. It said: ${{ trim(stdout) }}"
  break:
    description: Run it in a way that breaks.
    args: ["break"]
  locked:
    description: Run it in a way it will not take from just anyone.
    args: ["locked"]
    fails:
      - when: ${{ code != 0 && contains(stderr, "--operator") }}
        says: "It takes this from its operator only. Become that, and do this again."
  hang:
    description: Run it in a way that never ends.
    args: ["hang"]
  flood:
    description: Run it in a way that never stops talking.
    args: ["flood"]
"#
    )
}

/// A rig with the package installed, and where its program keeps its notes.
async fn installed() -> Rig {
    let rig = Rig::new().await;
    rig.agents.add_extension(&package(&program_in(&rig.dir)), &ada()).await.unwrap();
    rig
}

/// How the program was called, a line a time.
fn calls(rig: &Rig) -> Vec<String> {
    std::fs::read_to_string(rig.dir.join("calls")).unwrap_or_default().lines().map(str::to_string).collect()
}

/// A behaviour that does one action of the package and gives out what it gave.
fn doing(name: &str, action: &'static str, with: Value) -> Arc<Plan> {
    plan(name, &[], vec![step_of("it", action, with)], json!({ "gave": "${ steps.it.out }" }))
}

async fn applied_by(rig: &Rig, who: Principal, plan: Arc<Plan>) -> Result<RunInfo, String> {
    let name = plan.named();
    rig.planned.add(plan);
    let applied = rig.engine.apply(Apply::new(name, who)).await.map_err(|err| err.message)?;
    Ok(soon("the run to finish", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap())
}

async fn run(rig: &Rig, plan: Arc<Plan>) -> RunInfo {
    applied_by(rig, ada(), plan).await.unwrap_or_else(|err| panic!("apply failed: {err}"))
}

fn step<'a>(run: &'a RunInfo, id: &str) -> &'a StepInfo {
    run.steps.iter().find(|step| step.step == id).unwrap()
}

/// The sentence a run of one action failed with.
fn failure(run: &RunInfo) -> String {
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.outputs);
    step(run, "it").error.clone().unwrap()
}

/// The processes the program wrote down, once it has written `count` of them.
async fn started(rig: &Rig, count: usize) -> Vec<String> {
    let file = rig.dir.join("child");
    soon("the program to start", async {
        loop {
            let pids: Vec<String> =
                std::fs::read_to_string(&file).unwrap_or_default().lines().map(str::to_string).collect();
            if pids.len() >= count {
                return pids;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

async fn all_dead(pids: &[String]) {
    soon("its processes to die", async {
        while pids.iter().any(|pid| alive(pid)) {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn a_behaviour_does_a_packages_action_and_the_program_is_run_as_the_package_says() {
    let rig = installed().await;
    let steps = vec![
        step_of("up", "example.status", json!({})),
        step_of("serve", "example.serve", json!({ "port": 8443, "loud": true })),
        step_of("elsewhere", "example.serve", json!({ "port": 9000, "to": "http://127.0.0.1:3000" })),
    ];
    let outputs = json!({
        "name": "${ steps.up.out.name }", "first": "${ steps.serve.out }", "second": "${ steps.elsewhere.out.to }",
    });
    let run = run(&rig, plan("reach", &[], steps, outputs)).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!(
        run.outputs,
        json!({
            "name": "box",
            "first": { "to": "http://127.0.0.1:7700", "said": "serving http://127.0.0.1:7700 on --port=8443" },
            "second": "http://127.0.0.1:3000",
        }),
        "what was left out is the daemon's own address, and what it printed is read"
    );
    assert_eq!(
        calls(&rig),
        [
            "status --json",
            "serve --port=8443 http://127.0.0.1:7700 --loud",
            "serve --port=9000 http://127.0.0.1:3000"
        ],
        "each argument as the package wrote it, and those with a condition only when it holds"
    );

    // It is a step like any other: what it did is under the action's name.
    let begun = rig.events("step.started").await;
    let targets: Vec<&str> = begun.iter().filter_map(|event| event.data["target"].as_str()).collect();
    assert_eq!(targets, ["example.status", "example.serve", "example.serve"]);
    let spec = rig.engine.registry().get("example.status").unwrap().spec().clone();
    assert!(spec.idempotent, "one the package calls `repeatable` may be run again after an interruption");
    let serve = rig.engine.registry().get("example.serve").unwrap().spec().clone();
    assert!(!serve.idempotent);
    // What a package says its action makes is on the action, for whoever
    // says in words what a behaviour that decides it does; one that says
    // nothing makes nothing that outlasts it.
    let made = serve.makes.expect("it says what it makes");
    assert_eq!((made.what.as_str(), made.named.as_str()), ("something served on the port", "port"));
    assert_eq!(spec.makes, None);
}

#[tokio::test]
async fn what_a_step_gives_is_refused_in_the_packages_words_before_the_program_is_run() {
    let rig = installed().await;
    let low = run(&rig, doing("low", "example.serve", json!({ "port": 80 }))).await;
    assert_eq!(failure(&low), "Port 80 is not one this may serve on; choose one from 1024 up.");
    let bare =
        run(&rig, doing("bare", "example.serve", json!({ "port": 8443, "to": "127.0.0.1:3000" }))).await;
    assert_eq!(failure(&bare), "`to` must be a full address; it is 127.0.0.1:3000.");
    assert_eq!(calls(&rig), Vec::<String>::new(), "the program was never started");

    // Its arguments are checked as any action's are, as the step is done.
    let wrong = run(&rig, doing("wrong", "example.serve", json!({ "port": "many" }))).await;
    assert!(failure(&wrong).contains("`example.serve`: `port` must be int"), "{}", failure(&wrong));
    let missing = run(&rig, doing("missing", "example.serve", json!({ "to": "http://x" }))).await;
    assert!(failure(&missing).contains("`example.serve` needs `port` (The port.)"), "{}", failure(&missing));
}

#[tokio::test]
async fn what_the_program_did_is_a_failure_in_the_packages_words_or_else_in_the_programs_own() {
    let rig = installed().await;
    // The package says what this means.
    std::fs::write(rig.dir.join("state"), "down").unwrap();
    let down = run(&rig, doing("down", "example.status", json!({}))).await;
    assert_eq!(failure(&down), "It is down, not up. Start it and do this again.");
    let locked = run(&rig, doing("locked", "example.locked", json!({}))).await;
    assert_eq!(failure(&locked), "It takes this from its operator only. Become that, and do this again.");
    assert_eq!(step(&locked, "it").output["code"], 1, "what the program did is kept with the failure");
    assert_eq!(step(&locked, "it").output["stderr"], "run it with --operator first");

    // The package has nothing to say: the program's last words are it.
    let broke = run(&rig, doing("broke", "example.break", json!({}))).await;
    let program = rig.dir.join("example-program");
    assert_eq!(failure(&broke), format!("`{}` exited with code 3: it broke", program.display()));

    // Asked for JSON, what came was not: the answer is nothing, and the
    // package says what that means.
    let words = run(&rig, doing("words", "example.words", json!({}))).await;
    assert_eq!(failure(&words), "It did not answer in a way this understands. It said: not json at all");
}

#[tokio::test]
async fn an_action_can_be_done_after_another_and_decide_by_what_that_gave_out() {
    let rig = installed().await;
    let here = run(&rig, doing("here", "example.stop", json!({ "on": "box" }))).await;
    assert_eq!(here.status, RunStatus::Ok, "{:?}", here.error);
    assert_eq!(calls(&rig), ["status --json", "stop"]);

    let elsewhere = run(&rig, doing("elsewhere", "example.stop", json!({ "on": "shed" }))).await;
    assert_eq!(failure(&elsewhere), "This device is box, not shed, so nothing was stopped.");
    assert_eq!(calls(&rig).len(), 3, "it was asked again, and not stopped");

    // The one done first failing is this one failing, in its words.
    std::fs::write(rig.dir.join("state"), "down").unwrap();
    let down = run(&rig, doing("down", "example.stop", json!({ "on": "box" }))).await;
    assert_eq!(failure(&down), "It is down, not up. Start it and do this again.");
}

#[tokio::test]
async fn the_program_is_told_what_a_command_a_behaviour_runs_is_told() {
    let rig = installed().await;
    let env = json!({ "SAID_BY_THE_STEP": "port 8443" });
    let steps = vec![step_of("it", "example.told", json!({}))];
    let run =
        run(&rig, planned_in("told", &[], env, steps, json!({ "lines": "${ steps.it.out.lines }" }))).await;
    assert_eq!(
        run.outputs["lines"],
        json!(["http://127.0.0.1:7700", "its own program", "unset", "port 8443"]),
        "where the daemon is, where the product's own program is, and what the blueprint's `env` says"
    );
}

/// Whether any file under `dir` holds `text`.
fn held_in(dir: &Path, text: &str) -> bool {
    std::fs::read_dir(dir).into_iter().flatten().flatten().any(|entry| match entry.path() {
        path if path.is_dir() => held_in(&path, text),
        path => std::fs::read(path)
            .is_ok_and(|bytes| bytes.windows(text.len()).any(|part| part == text.as_bytes())),
    })
}

#[tokio::test]
async fn a_packages_program_that_prints_the_secret_it_was_handed_gives_its_name_and_never_its_value() {
    let rig = installed().await;
    let value = "tok-4f7a91c2d8e6b3";
    rig.hosting.secrets().unwrap().set("example-token", value).unwrap();
    let env = json!({ "SAID_BY_THE_STEP": { "secret": "example-token" } });
    let steps = vec![step_of("it", "example.told", json!({}))];
    let run =
        run(&rig, planned_in("told", &[], env, steps, json!({ "lines": "${ steps.it.out.lines }" }))).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    // What it printed is read by the daemon itself, a line at a time, and
    // is without the value before anything is made of it.
    assert_eq!(run.outputs["lines"][3], "[the secret `example-token`]");
    let said = serde_json::to_string(&rig.events("**").await).unwrap();
    assert!(!said.contains(value), "{said}");
    assert!(!held_in(&rig.dir, value), "a file under {} holds the value", rig.dir.display());
}

#[tokio::test]
async fn a_program_that_is_not_on_the_device_is_said_so_with_what_to_do() {
    let rig = Rig::new().await;
    rig.agents.add_extension(&package("no-such-program-anywhere"), &ada()).await.unwrap();
    let run = run(&rig, doing("absent", "example.status", json!({}))).await;
    assert_eq!(
        failure(&run),
        "The program `no-such-program-anywhere` is not installed on this device, or not where the daemon \
         looks for programs. Install it and do this again: it is what the package `example` \
         runs. It is to be had from nobody."
    );
}

#[tokio::test]
async fn doing_a_packages_action_takes_leave_to_use_that_package_and_not_a_shell() {
    let rig = installed().await;
    let with = |scopes: &[&str]| Principal {
        kind: PrincipalKind::Agent,
        id: "builder".into(),
        name: "builder".into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    };
    let source = || doing("asked", "example.status", json!({}));

    // Leave to run any command is not leave to use a package.
    let shell = applied_by(&rig, with(&["blueprints", "shell"]), source()).await.unwrap();
    assert_eq!(failure(&shell), "builder may not use `extensions:example`");
    assert_eq!(calls(&rig), Vec::<String>::new());

    // Leave for this package is enough, with no shell; so is leave for all
    // of them; leave for another package is not.
    let one = applied_by(&rig, with(&["blueprints", "extensions:example"]), source()).await.unwrap();
    assert_eq!(one.status, RunStatus::Ok, "{:?}", one.error);
    let all = applied_by(&rig, with(&["blueprints", "extensions"]), source()).await.unwrap();
    assert_eq!(all.status, RunStatus::Ok, "{:?}", all.error);
    let other = applied_by(&rig, with(&["blueprints", "extensions:another"]), source()).await.unwrap();
    assert_eq!(failure(&other), "builder may not use `extensions:example`");
    assert!(kernel::principal::MEMBER_SCOPES.contains(&"extensions"), "a person may use them by default");
    assert!(
        !kernel::principal::AGENT_SCOPES.iter().any(|scope| scope.starts_with("extensions")),
        "an agent may not, unless it is given leave"
    );
}

#[tokio::test]
async fn a_packages_actions_are_there_once_it_is_installed_and_gone_when_it_is_removed() {
    let rig = Rig::new().await;
    let listed =
        |rig: &Rig| rig.engine.registry().all_specs().iter().any(|spec| spec.name == "example.status");
    let source = || doing("watch", "example.status", json!({}));
    assert!(!listed(&rig));
    let unknown = applied_by(&rig, ada(), source()).await.unwrap_err();
    assert!(unknown.contains("`example.status`, which is no action here"), "{unknown}");

    // Installed while the conductor runs, it is there at once: listed,
    // checked against, and done.
    let manifest = package(&program_in(&rig.dir));
    rig.agents.add_extension(&manifest, &ada()).await.unwrap();
    assert!(listed(&rig));
    let described = rig.engine.registry().all_specs().into_iter().find(|spec| spec.name == "example.serve");
    let described = serde_json::to_value(described.unwrap()).unwrap();
    assert_eq!(
        (&described["summary"], &described["capability"], &described["args"][1], &described["outputs"]),
        (
            &json!("Serve something on a port."),
            &json!("extensions:example"),
            &json!({ "name": "port", "type": "int", "required": true, "help": "The port." }),
            &json!([["said", ""], ["to", ""]]),
        ),
        "described as every action is"
    );
    let first = run(&rig, source()).await;
    assert_eq!(first.status, RunStatus::Ok, "{:?}", first.error);

    // Removed, it is gone: not listed, and nothing may decide it.
    rig.agents.remove_extension("example", &ada()).await.unwrap();
    assert!(!listed(&rig));
    let gone = applied_by(&rig, ada(), doing("gone", "example.status", json!({}))).await.unwrap_err();
    assert!(gone.contains("which is no action here"), "{gone}");
}

#[tokio::test]
async fn a_step_that_is_cancelled_or_runs_out_of_time_takes_the_program_and_what_it_started_with_it() {
    let rig = installed().await;
    let source = |name: &str| {
        let hang = tolerated("it", "example.hang", json!({})).within("30s");
        let made = plan(name, &[], vec![hang], json!({}));
        let named = made.named();
        rig.planned.add(made);
        Apply::new(named, ada())
    };

    // Stopped by hand.
    let applied = rig.engine.apply(source("stopped")).await.unwrap();
    let pids = started(&rig, 2).await;
    assert!(pids.iter().all(|pid| alive(pid)));
    rig.engine.stop(&applied.instance).await.unwrap();
    all_dead(&pids).await;

    // Out of time, by the step's own `timeout`.
    std::fs::remove_file(rig.dir.join("child")).unwrap();
    let applied = rig.engine.apply(source("late")).await.unwrap();
    let pids = started(&rig, 2).await;
    rig.clock.advance(Duration::from_secs(31));
    let run = soon("the run to finish", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(
        (step(&run, "it").status, step(&run, "it").error.as_deref()),
        (StepStatus::Failed, Some("timed out after 30s"))
    );
    all_dead(&pids).await;
}

#[tokio::test]
async fn a_program_that_prints_more_than_is_read_is_stopped_and_nothing_is_taken_from_it() {
    let rig = installed().await;
    let run = run(&rig, doing("flood", "example.flood", json!({}))).await;
    let said = failure(&run);
    assert!(
        said.ends_with(
            "printed more than 4 MB, which is more than is read of an answer, and was stopped. Nothing was \
             taken from what it printed."
        ),
        "{said}"
    );
    all_dead(&started(&rig, 1).await).await;
}

#[test]
fn a_manifest_whose_actions_are_wrong_is_refused_with_each_mistake_and_where_it_is() {
    let wrong = r#"
extension: example
program: example-program
actions:
  Serve It:
    description: Badly named.
  status:
    args: ["status"]
    answr: json
    out:
      name: ${ answer.name }
  serve:
    description: Serve something.
    with:
      Port: { type: int }
      port: { type: whole, required: true, default: 80 }
      to: { type: string, default: "${ with.port }" }
      loud: { type: bool, default: "yes", described: "Loudly." }
    refuse:
      - when: ${ with.prot < 1024 }
        says: "Too low."
      - when: ${ answer == null }
        says: "Too soon."
      - says: "No condition."
    args: ["serve", "${ params.port }", "${ with.port + }"]
    answer: xml
    fails: nope
    out: [name]
    repeatable: sometimes
    makes: { what: a thing, named: prot, when: now }
  stop:
    description: Stop.
    first: status
    refuse:
      - when: ${ first.state == "up" }
        says: "It is ${ daemon.host }."
    args: ["stop"]
  again:
    description: Stop again.
    first: stop
    makes: { what: a thing, named: port }
    args: ["stop"]
  alone:
    description: After nothing.
    first: nothing
    refuse:
      - when: ${ first.name == null }
        says: "Nothing."
  after:
    description: After one that needs what this does not take.
    first: needy
  needy:
    description: Needs something.
    with:
      what: { type: string, required: true }
"#;
    let Err(problems) = Extension::load(wrong) else { panic!("this must not load") };
    let all = problems.join("\n");
    for expected in [
        "`actions.Serve It` must be named in lowercase letters, digits and dashes",
        "`actions.status.answr` is not a known field; it can have: description, makes, with, first, refuse, args, answer, fails, out, repeatable",
        "`actions.status.description` is needed",
        "`actions.serve.with.Port` must be named in lowercase letters, digits and `_`, starting with a letter",
        "`actions.serve.with.port.type` must be one of: string, int, number, bool, list, object, duration, any",
        "`actions.serve.with.port` is `required` and has a `default`, which it would never be given; say one",
        "`actions.serve.with.to.default` reads `with`; a default can read `daemon` and nothing else",
        "`actions.serve.with.loud.described` is not a known field; it can have: type, required, default, description",
        "`actions.serve.with.loud.default` must be bool, as its `type` says",
        "`actions.serve.refuse[0].when` reads `with.prot`, and `with` has: loud, port, to",
        "`actions.serve.refuse[1].when` reads `answer`, which is not there to read; here there are: with, daemon; `answer` is there once the program has run",
        "`actions.serve.refuse[2]` needs `when`, a condition, and `says`, the sentence it fails with",
        "`actions.serve.args[1]` reads `params`, which is not there to read; here there are: with, daemon",
        "`actions.serve.args[2]` has `${ with.port + }`, which does not read as an expression",
        "`actions.serve.answer` must be `json`, for a program that prints one JSON value, or `text`",
        "`actions.serve.fails` must be a list, each with `when` and `says`",
        "`actions.serve.out` must be a mapping from a name to the expression that is given out under it",
        "`actions.serve.repeatable` must be `true` or `false`",
        "`actions.serve.makes.when` is not a known field; it can have: what, named",
        "`actions.again.makes.named` must be one of the arguments under `with`: the one that says what the thing made is called",
        "`actions.stop.refuse[0].when` reads `first.state`, and `first` has: name",
        "`actions.stop.refuse[0].says` reads `daemon.host`, and `daemon` has: url, user",
        "`actions.again.first` names `stop`, which has a `first` of its own; only one action is done before another",
        "`actions.alone.first` names `nothing`, which is not an action of this package; it has: after, again, alone, needy, serve, status, stop",
        "`actions.after.first` names `needy`, which needs `what`: `needy` is given the arguments of this action that it takes too, so this one has to take `what`",
    ] {
        assert!(all.contains(expected), "missing: {expected}\n{all}");
    }

    // A package may bring actions and nothing else, and then says which
    // program they run.
    let only = "extension: example\nactions:\n  status:\n    description: Ask.\n    args: [\"status\"]\n";
    let Err(problems) = Extension::load(only) else { panic!("actions with no program must not load") };
    assert_eq!(problems, ["`program` is needed: it is what the package's actions run"]);
    let only = Extension::load(&format!("program: example-program\n{only}")).unwrap();
    assert_eq!(only.actions.keys().collect::<Vec<_>>(), ["status"]);
    assert!(!only.agent && only.behaviours.is_empty());
    let Err(problems) = Extension::load("extension: example\nactions: {}\n") else { panic!("must not load") };
    assert!(problems.join("\n").contains("`actions` is empty: leave it out if the package brings none"));
}

#[tokio::test]
async fn a_package_that_brings_actions_cannot_be_called_what_the_devices_own_actions_are_under() {
    let rig = Rig::new().await;
    let manifest = package("example-program").replace("extension: example", "extension: board");
    let refused = rig.agents.add_extension(&manifest, &ada()).await.err().unwrap();
    assert_eq!(
        refused.message,
        "`board` is already what actions of this device's own are called under (`board.<name>`), so a \
         package that brings actions cannot have that name; call the package something else"
    );
    assert!(rig.agents.extension("board").is_none());
    // One that brings none says nothing an action's name could be taken for.
    let none = "extension: board\nagent:\n  program: board-agent\n  output:\n    - reply: ${ event.text }\n";
    rig.agents.add_extension(none, &ada()).await.unwrap();
}

#[test]
fn the_action_written_out_in_the_documentation_is_one_that_checks() {
    let page = include_str!("../../../../docs/extensions.md");
    let section = page.split("## Actions a package brings").nth(1).expect("the page has the section");
    let written = section.split("```yaml\n").nth(1).and_then(|rest| rest.split("```").next()).unwrap();
    let extension = Extension::load(&format!("extension: example\n{written}"))
        .unwrap_or_else(|problems| panic!("the documented example does not check: {problems:#?}"));
    let serve = &extension.actions["serve"].spec;
    assert_eq!(
        (serve.name.as_str(), serve.capability.as_deref()),
        ("example.serve", Some("extensions:example"))
    );
    assert!(serve.idempotent && serve.args.iter().any(|arg| arg.name == "port" && arg.required));
    // Every field the page lists is one the reader knows, and the other way about.
    assert_eq!(serve.makes.as_ref().map(|made| made.named.as_str()), Some("port"));
    for field in
        ["description", "makes", "with", "first", "refuse", "args", "answer", "fails", "out", "repeatable"]
    {
        assert!(section.contains(&format!("| `{field}` |")), "the page does not say what `{field}` is");
    }
}
