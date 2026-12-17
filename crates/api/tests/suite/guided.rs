//! A guided process (`std/guided`, card 1419): steps that are rows of a
//! table of the project, each worked by `std/guided-step` with its agent,
//! checked, and gated as the project's mode says. Under autopilot a step
//! whose checks pass goes on with no press, but one that publishes waits for
//! a person; under guided a person presses each gate in the process's
//! channel. Rows reordered or taken away while a step is worked leave that
//! step where it was; going back withdraws every approval after the step
//! gone back to; an optional step may be skipped; a step whose rounds run out
//! asks a person; and no run comes near the 256 decisions one may make.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// The channel a process speaks in, in every test here.
pub(crate) const TALK: &str = "shop-talk";

/// A factory whose agent's program writes `spec.md` where it works and says it did.
pub(crate) async fn writing(label: &str) -> Rig {
    let rig = Rig::with(label, |config, _| {
        let does = ["swallow", "write", "spec.md", "# Spec", "say", "Done: the spec is written."];
        config.adapters.push(("writer".into(), crate::standin::argv(&does)));
    })
    .await;
    Rig::owned(rig).await
}

/// A project `shop` with a channel to speak in, an agent `scribe` on the writer, and an empty table of steps.
pub(crate) async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": TALK, "project": "shop" })).await;
    rig.send("/api/agents", json!({ "name": "scribe", "adapter": "writer", "project": "shop" })).await;
    let empty = json!({ "blueprint": "std/guided", "project": "shop", "key": "empty", "params": params("autopilot"), "wait": true });
    let came = rig.send("/api/apply", empty).await;
    assert_eq!(came["finished"]["status"], "ok", "a process with no steps is done at once: {came}");
}

/// What a process is started with.
pub(crate) fn params(mode: &str) -> Value {
    json!({ "project": "shop", "title": "Brief", "channel": TALK, "agent": "scribe", "mode": mode })
}

/// A step's row added, by its id.
pub(crate) async fn step(rig: &Rig, fields: Value) -> String {
    let made = rig.send("/api/collections/shop/steps/records", json!({ "fields": fields })).await;
    made["id"].as_str().unwrap_or_else(|| panic!("no step was made: {made}")).to_string()
}

/// Three steps: what it is for, its spec (which checks its file) and its plan, the last optional.
pub(crate) async fn three(rig: &Rig) -> [String; 3] {
    let purpose =
        step(rig, json!({ "title": "Purpose", "order": 1, "learn": "Say what the shop is for." })).await;
    let spec = step(
        rig,
        json!({ "title": "Spec", "order": 2, "learn": "Write the spec.", "checks": ["file"], "file": "spec.md" }),
    )
    .await;
    let plan =
        step(rig, json!({ "title": "Plan", "order": 3, "learn": "Write the plan.", "optional": true })).await;
    [purpose, spec, plan]
}

/// The process started under `key`, not waited for: its run.
pub(crate) async fn started(rig: &Rig, key: &str, mode: &str) -> String {
    let body = json!({ "blueprint": "std/guided", "project": "shop", "key": key, "params": params(mode) });
    let (status, came) = rig.post("/api/apply", body).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    came["run"].as_str().unwrap_or_else(|| panic!("no run: {came}")).to_string()
}

/// A gate said in the channel: its message, its block and what it says.
pub(crate) type Gate = (String, String, String);

/// The gates said in the channel so far, in the order they were said.
pub(crate) async fn gates(rig: &Rig) -> Vec<Gate> {
    let said = rig
        .said(journal::EventQuery { topics: "channel.message".into(), limit: 1000, ..Default::default() })
        .await;
    let mut gates: Vec<(u64, String, String, String)> = said
        .iter()
        .filter_map(|event| {
            let body = event.data["body"].as_str()?;
            let block = body.split_once("```decide")?.1.split("name: ").nth(1)?.split_whitespace().next()?;
            Some((event.seq, event.data["id"].as_str()?.to_string(), block.to_string(), body.to_string()))
        })
        .collect();
    gates.sort();
    gates.into_iter().map(|(_, message, block, body)| (message, block, body)).collect()
}

/// The `nth` gate said in the channel (from 1, in the order they were said), once it is.
pub(crate) async fn gate(rig: &Rig, nth: usize) -> Gate {
    loop {
        let mark = rig.mark();
        if let Some(one) = gates(rig).await.into_iter().nth(nth - 1) {
            return one;
        }
        rig.event("channel.message", |event| event.seq > mark).await;
    }
}

/// A person presses `choice` on a gate, with words of their own where given.
pub(crate) async fn press(rig: &Rig, (message, block, _): &Gate, choice: &str, comment: Option<&str>) {
    let mut body = json!({ "block": block, "choice": choice });
    if let Some(comment) = comment {
        body["comment"] = json!(comment);
    }
    let path = format!("/api/messages/{message}/decide");
    let (status, came) = rig.call(Method::POST, &path, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{came}");
}

/// What the process came to, once its run has ended: the run, with its status and what it said.
pub(crate) async fn ended(rig: &Rig, run: &str) -> Value {
    rig.event("run.finished", |event| event.source.run.as_deref() == Some(run)).await;
    rig.read(&format!("/api/runs/{run}")).await
}

#[tokio::test]
async fn under_autopilot_three_steps_are_worked_and_checked_to_the_end_with_no_press() {
    let rig = writing("api-guided-auto").await;
    shop(&rig).await;
    let ids = three(&rig).await;
    let body = json!({ "blueprint": "std/guided", "project": "shop", "key": "brief", "params": params("autopilot"), "wait": true });
    let came = rig.send("/api/apply", body).await;
    assert_eq!(came["finished"]["status"], "ok", "{came}");
    let said = &came["finished"]["outputs"];
    assert_eq!(said["approved"], json!(ids), "{came}");
    assert_eq!(said["steps"], json!(3));
    assert_eq!(rig.count_of("agent.turn.queued").await, 3, "one round a step");
    assert!(gates(&rig).await.is_empty(), "nobody was asked to press anything");
}

#[tokio::test]
async fn under_autopilot_a_step_that_publishes_still_waits_for_a_person() {
    let rig = writing("api-guided-publish").await;
    shop(&rig).await;
    let first = step(&rig, json!({ "title": "Spec", "order": 1, "learn": "Write the spec." })).await;
    let out = step(
        &rig,
        json!({ "title": "Publish", "order": 2, "learn": "Publish the page.", "asks": "publish" }),
    )
    .await;
    let run = started(&rig, "brief", "autopilot").await;
    let gate = gate(&rig, 1).await;
    assert_eq!(gates(&rig).await.len(), 1, "the spec went on with no press, and only the publishing waits");
    assert!(
        gate.2.contains("**Publish**") && gate.2.contains("It publishes, so it waits for a person"),
        "{}",
        gate.2
    );
    press(&rig, &gate, "Approve", None).await;
    let run = ended(&rig, &run).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!(run["outputs"]["approved"], json!([first, out]), "{run}");
}

#[tokio::test]
async fn under_guided_each_gate_waits_for_a_persons_press_and_changes_asked_go_back_to_the_agent_in_their_words()
 {
    let rig = writing("api-guided-pressed").await;
    shop(&rig).await;
    let ids = three(&rig).await;
    let run = started(&rig, "brief", "guided").await;
    press(&rig, &gate(&rig, 1).await, "Approve", None).await;
    // The spec's gate: changes asked, in the person's words, are the next round's.
    press(&rig, &gate(&rig, 2).await, "Changes asked", Some("Say who buys mugs.")).await;
    let again = gate(&rig, 3).await;
    let turns = rig.read("/api/agents/scribe/turns").await;
    let prompts = turns.to_string();
    assert!(prompts.contains("Say who buys mugs.") && prompts.contains("asked for changes"), "{turns}");
    assert!(again.2.contains("**Spec** passed its checks in round 2"), "{}", again.2);
    press(&rig, &again, "Approve", None).await;
    press(&rig, &gate(&rig, 4).await, "Approve", None).await;
    let run = ended(&rig, &run).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!(run["outputs"]["approved"], json!(ids), "{run}");
}

#[tokio::test]
async fn an_agent_never_presses_a_gate() {
    let rig = writing("api-guided-agent").await;
    shop(&rig).await;
    step(&rig, json!({ "title": "Spec", "order": 1, "learn": "Write the spec." })).await;
    started(&rig, "brief", "guided").await;
    let (message, block, _) = gate(&rig, 1).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/scribe/token")).unwrap();
    let token = token.trim();
    let body = json!({ "block": block, "choice": "Approve" });
    let (status, refused) =
        rig.call(Method::POST, &format!("/api/messages/{message}/decide"), Some(token), Some(body)).await;
    assert_ne!(status, StatusCode::OK, "{refused}");
}

#[tokio::test]
async fn rows_reordered_or_taken_away_while_a_step_waits_leave_it_where_it_was() {
    let rig = writing("api-guided-edited").await;
    shop(&rig).await;
    let [purpose, spec, plan] = three(&rig).await;
    let run = started(&rig, "brief", "guided").await;
    press(&rig, &gate(&rig, 1).await, "Approve", None).await;
    let at_spec = gate(&rig, 2).await;
    // While the spec waits: the plan put first, and what it is for taken away.
    let path = format!("/api/records/{plan}");
    let (status, came) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": { "order": 0 } }))).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    let (status, came) =
        rig.call(Method::DELETE, &format!("/api/records/{purpose}"), Some(&rig.token), None).await;
    assert!(status.is_success(), "{came}");
    let added = step(&rig, json!({ "title": "Prototype", "order": 5, "learn": "Make a prototype." })).await;
    press(&rig, &at_spec, "Approve", None).await;
    // The next is the one after the spec as the rows stand: the prototype, not the plan put first.
    let next = gate(&rig, 3).await;
    assert!(next.2.contains("step 3 of 3: **Prototype**"), "{}", next.2);
    press(&rig, &next, "Approve", None).await;
    let run = ended(&rig, &run).await;
    assert_eq!(run["outputs"]["approved"], json!([purpose, spec, added]), "{run}");
}

#[tokio::test]
async fn going_back_withdraws_the_approvals_after_it_and_an_optional_step_is_skipped() {
    let rig = writing("api-guided-back").await;
    shop(&rig).await;
    let [purpose, spec, plan] = three(&rig).await;
    let run = started(&rig, "brief", "guided").await;
    press(&rig, &gate(&rig, 1).await, "Approve", None).await;
    press(&rig, &gate(&rig, 2).await, "Approve", None).await;
    press(&rig, &gate(&rig, 3).await, "Back to Purpose", None).await;
    press(&rig, &gate(&rig, 4).await, "Approve", None).await;
    press(&rig, &gate(&rig, 5).await, "Approve", None).await;
    press(&rig, &gate(&rig, 6).await, "Skip", None).await;
    let run = ended(&rig, &run).await;
    assert_eq!(run["outputs"]["approved"], json!([purpose, spec]), "{run}");
    assert_eq!(run["outputs"]["skipped"], json!([plan]), "{run}");
}

#[tokio::test]
async fn a_step_whose_rounds_run_out_asks_a_person_and_never_fails_the_process() {
    let rig = writing("api-guided-out").await;
    shop(&rig).await;
    step(
        &rig,
        json!({ "title": "Prototype", "order": 1, "learn": "Make it.", "checks": ["file"], "file": "prototype/index.html", "rounds": 2 }),
    )
    .await;
    let run = started(&rig, "brief", "autopilot").await;
    let out = gate(&rig, 1).await;
    assert_eq!(rig.count_of("agent.turn.queued").await, 2, "two rounds, as its row says");
    assert!(out.2.contains("`prototype/index.html` is not there"), "the check's sentence is said: {}", out.2);
    press(&rig, &out, "Stop", None).await;
    let run = ended(&rig, &run).await;
    assert_eq!(run["status"], "ok", "a stop ends the process well: {run}");
    assert_eq!(run["outputs"]["approved"], json!([]), "{run}");
}

#[tokio::test]
async fn twenty_steps_come_nowhere_near_the_decisions_a_run_may_make() {
    let rig = writing("api-guided-twenty").await;
    shop(&rig).await;
    for nth in 1..=20 {
        step(&rig, json!({ "title": format!("Step {nth}"), "order": nth, "learn": "Do it." })).await;
    }
    let body = json!({ "blueprint": "std/guided", "project": "shop", "key": "long", "params": params("autopilot"), "wait": true });
    let came = rig.send("/api/apply", body).await;
    assert_eq!(came["finished"]["status"], "ok", "{came}");
    assert_eq!(came["finished"]["outputs"]["approved"].as_array().map(Vec::len), Some(20));
    let run = rig.read(&format!("/api/runs/{}", came["run"].as_str().unwrap())).await;
    let decided = run["steps"].as_array().map(Vec::len).unwrap_or_default();
    assert!(decided <= 2 * 20 + 2, "the process's own run decided {decided}: {run}");
    assert!(decided < behaviour::MOST_DECIDED / 4, "{decided}");
}

#[tokio::test]
async fn what_a_person_writes_while_a_step_is_worked_holds_its_gate_until_the_agent_has_judged_it() {
    let mut gate = std::path::PathBuf::new();
    let rig = Rig::with("api-guided-heard", |config, dir| {
        gate = dir.join("gate-scribe");
        crate::hold(&gate);
        // Each turn waits at the gate, writes the spec, and answers with what `reply.md` says where it is there.
        let does = [
            "swallow",
            "held",
            &gate.to_string_lossy(),
            "scribe",
            "write",
            "spec.md",
            "# Spec",
            "says",
            "reply.md",
            "say",
            "Done.",
        ];
        config.adapters.push(("writer".into(), crate::standin::argv(&does)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    shop(&rig).await;
    step(&rig, json!({ "title": "Spec", "order": 1, "learn": "Write the spec.", "checks": ["file"], "file": "spec.md" })).await;
    let folder = rig.read("/api/projects/shop").await["path"].as_str().unwrap().to_string();
    std::fs::write(std::path::Path::new(&folder).join("reply.md"), "AGAIN\nI will make it azure.\n").unwrap();
    let run = started(&rig, "brief", "autopilot").await;

    // Said while its agent works the step, after its question: its checks pass, and its gate waits all the same.
    let mark = rig.mark();
    rig.event("agent.turn.started", |event| event.seq > mark).await;
    rig.send(&format!("/api/channels/{TALK}/messages"), json!({ "body": "make it azure" })).await;
    crate::let_go("the step's agent to be working it", &gate).await;
    // Handed to its agent to judge, which acts on it and works the step again in the person's words.
    let asked = |what: &'static str| {
        move |event: &kernel::Event| {
            event.seq > mark && event.data["asking"].as_str().is_some_and(|asking| asking.ends_with(what))
        }
    };
    rig.event("agent.turn.queued", asked("-judged-1")).await;
    assert!(!ended_already(&rig, &run).await, "the gate waits for the agent's judging");
    crate::let_go("the step's agent to judge what was said", &gate).await;
    rig.event("agent.turn.queued", asked("-2")).await;
    assert!(!ended_already(&rig, &run).await, "the gate waits for the round its words asked for");
    std::fs::remove_file(std::path::Path::new(&folder).join("reply.md")).unwrap();
    crate::let_go("the step's agent to work it again", &gate).await;
    let ended = ended(&rig, &run).await;
    assert_eq!(ended["status"], "ok", "{ended}");
    assert_eq!(ended["outputs"]["approved"].as_array().map(Vec::len), Some(1), "{ended}");
    let said = rig.read(&format!("/api/channels/{TALK}/messages")).await.to_string();
    assert!(said.contains("I will make it azure."), "the agent's answer is said in the channel: {said}");
    let turns = rig.read("/api/agents/scribe/turns").await;
    let prompts: Vec<String> = turns["turns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["prompt"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(prompts.len(), 3, "worked, judged, worked again: {prompts:?}");
    assert_eq!(prompts.iter().filter(|prompt| prompt.contains("make it azure")).count(), 2, "{prompts:?}");
}

/// Whether the run `run` has ended already.
async fn ended_already(rig: &Rig, run: &str) -> bool {
    rig.read(&format!("/api/runs/{run}")).await["status"] != "running"
}
