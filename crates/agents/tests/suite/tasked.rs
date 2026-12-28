use std::time::Duration;

use runner::{InstanceStatus, RunStatus, StepStatus};
use serde_json::json;

use crate::plan::{plan, step as step_of, tolerated};
use crate::{Rig, ada, soon};

async fn shop(rig: &Rig) {
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.studio.channels.create("shop", Some("shop"), "", &ada()).await.unwrap();
}

fn step<'a>(run: &'a runner::RunInfo, id: &str) -> &'a runner::StepInfo {
    run.steps.iter().find(|step| step.step == id).unwrap()
}

#[tokio::test]
async fn what_a_behaviour_decides_brings_an_agent_in_and_takes_it_away_when_it_stops() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let hire =
        step_of("hire", "agent.ensure", json!({ "name": "builder", "channel": "shop", "adapter": "fake" }));
    let applied = rig.apply(plan("crew", &[], vec![hire], json!({})), json!({})).await;
    let run = soon("the run", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(step(&run, "hire").output, json!({ "name": "builder", "adapter": "fake", "project": "shop" }));

    let slot = rig.agents.slot("builder").await.unwrap();
    assert_eq!(
        slot.project.as_deref(),
        Some("shop"),
        "it works in the project what brought it was applied in"
    );
    let instance = rig.engine.process(&applied.instance).await.unwrap();
    assert_eq!(
        (instance.status, instance.holds.as_slice()),
        (InstanceStatus::Active, &["agent:builder".to_string()][..])
    );

    // It answers in its channel while the fleet is up...
    rig.say("hello").await;
    rig.turns_finished(1).await;
    // ...and stops when the fleet does.
    rig.engine.stop(&applied.instance).await.unwrap();
    assert!(!rig.agents.slot("builder").await.unwrap().active);
}

#[tokio::test]
async fn a_behaviour_gives_an_agent_work_and_uses_what_it_says() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    rig.fake.will_say("1. a carts table 2. an API");
    rig.fake.will_say("Built both.");
    let steps = vec![
        step_of("plan", "agent.task", json!({ "slot": "builder", "prompt": "Plan the cart." })),
        step_of("build", "agent.task", json!({ "prompt": "Now build: ${steps.plan.out.reply}" })),
    ];
    let run = rig.run(plan("work", &[], steps, json!({})), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok);
    assert_eq!(step(&run, "build").output["reply"], "Built both.");
    assert_eq!(
        step(&run, "build").output["slot"],
        "builder",
        "with no slot named, the project's agent is used"
    );

    let seen = rig.fake.seen.lock().unwrap().clone();
    assert_eq!(seen[1].prompt, "Now build: 1. a carts table 2. an API");
    assert_eq!(seen[1].session.as_deref(), Some("session-1"), "steps of one instance are one conversation");
    assert_eq!(
        rig.studio.channels.messages(&crate::own(), "shop", None, 10).await.unwrap().len(),
        0,
        "work for a blueprint is not chatter"
    );
}

#[tokio::test]
async fn an_agent_says_what_it_did_in_the_channel_its_task_names_and_in_its_own_name() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    rig.fake.will_say("Built the cart.");
    let build = json!({ "slot": "builder", "channel": "shop", "prompt": "Build the cart." });
    let run =
        rig.run(plan("work", &[], vec![step_of("build", "agent.task", build)], json!({})), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!(step(&run, "build").output["reply"], "Built the cart.", "and the blueprint still has it");
    let said = rig.studio.channels.messages(&crate::own(), "shop", None, 10).await.unwrap();
    let said: Vec<(&str, &str)> =
        said.iter().map(|message| (message.author.as_str(), message.body.as_str())).collect();
    assert_eq!(said, [("agent:builder", "Built the cart.")]);

    // A channel that is not there is said of the step, before the agent
    // is given anything to do.
    let build = json!({ "slot": "builder", "channel": "nowhere", "prompt": "Build the cart." });
    let run =
        rig.run(plan("lost", &[], vec![step_of("build", "agent.task", build)], json!({})), json!({})).await;
    assert_eq!(run.status, RunStatus::Failed);
    assert!(
        run.error.as_deref().unwrap_or_default().contains("there is no channel `nowhere`"),
        "{:?}",
        run.error
    );
    assert_eq!(rig.fake.seen.lock().unwrap().len(), 1, "the agent was not asked a second time");
}

#[tokio::test]
async fn work_that_may_end_more_than_one_way_says_which_and_what_the_agent_said_is_kept_without_the_choice() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    rig.fake.will_say("shop-1: Which cart: the one in the header, or the page?\n**DECISION: ask**");
    rig.fake.will_say("Built the cart.");
    let steps = vec![
        step_of(
            "first",
            "agent.task",
            json!({ "slot": "builder", "channel": "shop", "options": ["done", "ask"], "prompt": "Build the cart." }),
        ),
        step_of(
            "again",
            "agent.task",
            json!({ "slot": "builder", "options": ["done", "ask"], "prompt": "The one in the header." }),
        ),
    ];
    let run = rig.run(plan("work", &[], steps, json!({})), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let asked = rig.fake.seen.lock().unwrap()[0].prompt.clone();
    assert!(
        asked.starts_with("Build the cart.") && asked.ends_with("DECISION: <done | ask>"),
        "the agent is told how to say which: {asked}"
    );

    // The choice is the behaviour's to read, and is not part of what was said.
    let first = &step(&run, "first").output;
    assert_eq!(first["decision"], "ask");
    assert_eq!(first["reply"], "shop-1: Which cart: the one in the header, or the page?");
    let said = rig.studio.channels.messages(&crate::own(), "shop", None, 10).await.unwrap();
    let said: Vec<(&str, &str)> =
        said.iter().map(|message| (message.author.as_str(), message.body.as_str())).collect();
    assert_eq!(said, [("agent:builder", "shop-1: Which cart: the one in the header, or the page?")]);

    // Work whose agent chose nothing is not failed for it, as a consult is:
    // there is no choice, and the behaviour takes that as it likes.
    let again = &step(&run, "again").output;
    assert_eq!((again["decision"].is_null(), again["reply"].as_str()), (true, Some("Built the cart.")));
}

#[tokio::test]
async fn a_task_given_a_directory_is_done_there_and_a_conversation_is_carried_on_only_where_it_was_held() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let shop = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(shop.join(".lanes/shop-1")).unwrap();
    for reply in ["Started.", "Carried on.", "Somewhere else."] {
        rig.fake.will_say(reply);
    }
    let lane = |prompt: &str| json!({ "slot": "builder", "thread": "lane:shop-1", "cwd": ".lanes/shop-1", "prompt": prompt });
    let steps = vec![
        step_of("first", "agent.task", lane("Take the card.")),
        step_of("again", "agent.task", lane("It was sent back.")),
        step_of(
            "beside",
            "agent.task",
            json!({ "slot": "builder", "thread": "lane:shop-1", "prompt": "And in the project itself?" }),
        ),
    ];
    let run = rig.run(plan("rounds", &[], steps, json!({})), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);

    let seen = rig.fake.seen.lock().unwrap().clone();
    // The folder as the product says a whole path: plainly, on every system.
    let lane = kernel::whole::whole(&shop.join(".lanes/shop-1")).unwrap();
    assert_eq!((&seen[0].workdir, &seen[1].workdir), (&lane, &lane), "the program is run in the directory");
    assert!(
        seen[0].system.contains("Your working directory is `.lanes/shop-1`, in the project `shop`."),
        "and the agent is told where it is: {}",
        seen[0].system
    );
    assert_eq!(seen[0].session, None);
    assert_eq!(seen[1].session.as_deref(), Some("session-1"), "the second round carries the first on");
    // The same thread, somewhere else: what was said in the lane's
    // directory is kept by the program under that directory.
    assert_eq!(seen[2].workdir, shop);
    assert_eq!(seen[2].session, None, "a conversation is not carried on where it was not held");
}

#[tokio::test]
async fn consulting_when_there_is_no_agent_fails_unless_that_is_allowed() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let ask =
        json!({ "prompt": "Anyone there?", "options": ["yes", "no"], "if_available": "${params.optional}" });
    let lonely =
        || plan("lonely", &["optional"], vec![tolerated("ask", "agent.consult", ask.clone())], json!({}));
    let run = rig.run(lonely(), json!({ "optional": false })).await;
    assert_eq!(
        step(&run, "ask").error.as_deref(),
        Some("no agent is available; bring one in with `agent.ensure`, or pass `if_available: true`")
    );

    let run = rig.run(lonely(), json!({ "optional": true })).await;
    assert_eq!(step(&run, "ask").output, json!({ "available": false, "reply": "", "decision": null }));
    assert_eq!(
        (step(&run, "ask").status, run.status),
        (StepStatus::Ok, RunStatus::Ok),
        "what asked carries on and can tell nobody was there"
    );
}

#[tokio::test]
async fn a_step_that_gives_up_on_an_agent_stops_its_turn() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let since = rig.clock.sleep_count();
    let ask = tolerated("ask", "agent.task", json!({ "prompt": "think [gate:never]" })).within("1m");
    let applied = rig.apply(plan("impatient", &[], vec![ask], json!({})), json!({})).await;
    rig.fake.saw(1).await;
    soon("the timeout to be set", rig.clock.sleeps_started(since + 1)).await;
    rig.clock.advance(Duration::from_secs(60));

    let run = soon("the run", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(step(&run, "ask").error.as_deref(), Some("timed out after 1m"));
    let finished = rig.turns_finished(1).await;
    assert_eq!(finished[0].data["error"], "the turn was cancelled", "the agent was not left thinking");
}

#[tokio::test]
async fn the_builtin_assistant_refuses_work_it_cannot_do_rather_than_pretending() {
    let rig = Rig::new().await;
    rig.agent("helper", "builtin").await;
    rig.studio.board.add("shop", "Add a cart", "Customers need one.", None, vec![], &ada()).await.unwrap();
    // A work prompt that happens to contain the words of a request it knows.
    let work = step_of("work", "agent.task", json!({ "prompt": "Please take card shop-1: Add a cart" }));
    let run = rig.run(plan("handoff", &[], vec![work], json!({})), json!({})).await;
    assert_eq!(run.status, RunStatus::Failed);
    let error = step(&run, "work").error.clone().unwrap();
    assert!(
        error.starts_with("helper could not do it: the built-in assistant cannot do this work"),
        "{error}"
    );
    // Nothing that is running brought it up, so it is said again by hand.
    assert!(error.ends_with(&format!("`{} agent add helper --adapter <package>`", brand::CLI)), "{error}");
    assert_eq!(
        rig.studio.board.list("shop").await.unwrap().len(),
        1,
        "it did not add a card called `Add a cart`"
    );
}

// Keep a real chain of calls on disk at the point before the slot is written.
// A fleet stays up when its arrangement fails, as does a standing interview.
async fn resumed_hire(interview: bool) {
    let mut rig = Rig::new().await;
    rig.agent("worker", "fake").await;
    let item = rig
        .studio
        .board
        .add("shop", "Add a cart", "Customers need one.", None, vec![], &ada())
        .await
        .unwrap();
    let identity = &rig.studio.identity;
    let token = identity
        .issue(studio::CredentialKind::Key, "ada", "planner", Some(vec!["projects".into()]))
        .await
        .unwrap();
    let mut old = identity.authenticate(&token).await.unwrap();
    assert!(!old.can("agents:write"));
    old.scopes.extend(
        ["agents", "channels", "blueprints", "board", "records", "fleet", "search", "emit"]
            .into_iter()
            .map(str::to_owned),
    );
    let wait = step_of("pause", "wait", json!({"event":"test.go","say":{"topic":"test.ready"}}));
    let name = if interview { "interviewer" } else { "worker" };
    let hire = json!({"name":name,"adapter":"fake","instructions":"new instructions"});
    let (root, mut steps) = if interview {
        ("interview", vec![wait, tolerated("hire", "agent.ensure", hire)])
    } else {
        rig.planned.add(plan("agent", &[], vec![wait, step_of("hire", "agent.ensure", hire)], json!({})));
        for (parent, child) in [("role", "agent"), ("arrangement", "role")] {
            rig.planned.add(plan(
                parent,
                &[],
                vec![step_of("child", "call", json!({"blueprint":format!("test/{child}")}))],
                json!({}),
            ));
        }
        ("fleet", vec![tolerated("hire", "call", json!({"blueprint":"test/arrangement"}))])
    };
    rig.planned.add(crate::plan::hearing("listener", &[], ("listen", "test.listen"), vec![]));
    steps.insert(0, step_of("listen", "start", json!({"blueprint":"test/listener"})));
    let plan = plan(root, &[], steps, json!({}));
    let mut request = runner::Apply::new(plan.named(), old.clone());
    request.project = Some("shop".into());
    request.key = Some(root.into());
    rig.planned.add(plan);
    let applied = rig.engine.apply(request).await.unwrap();
    rig.event("test.ready", |_| true).await;
    let work = crate::plan::plan(
        "round",
        &[],
        vec![
            step_of("begin", "board.move", json!({"id":item.id,"to":"doing"})),
            step_of("pause", "wait", json!({"event":"test.go","say":{"topic":"test.working"}})),
            step_of("work", "agent.task", json!({"slot":"worker","prompt":"Finish shop-1."})),
            step_of("finish", "board.move", json!({"id":item.id,"to":"done"})),
        ],
        json!({}),
    );
    let mut request = runner::Apply::new(work.named(), old);
    request.project = Some("shop".into());
    rig.planned.add(work);
    let card = rig.engine.apply(request).await.unwrap();
    rig.event("test.working", |_| true).await;
    rig.stop();
    rig.engine.halted().await;
    rig.start().await;
    rig.journal.emit("test.go", kernel::Source::actor("system"), json!({})).await.unwrap();
    let run = soon("the hire", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    let card = soon("the round", rig.engine.wait_run(card.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(card.status, RunStatus::Ok, "{card:?}");
    assert_eq!(step(&card, "finish").output["status"], "done");
    let why = step(&run, "hire").error.as_deref().unwrap_or_default();
    let command = format!("{} apply --process {} --force", brand::CLI, applied.instance);
    assert!(why.contains("agents:write") && why.contains(&command), "{run:?}");
    assert!(why.contains("read its blueprint") && why.contains("in their name"), "{run:?}");
    assert!(rig.agents.find("interviewer").await.unwrap().is_none());
    assert_ne!(rig.agents.slot("worker").await.unwrap().instructions, "new instructions");
    let mut waiting = rig.from_now("test.ready");
    let again = rig.engine.apply_again(&applied.instance, ada(), true, false).await.unwrap();
    soon("owner's hire", waiting.next()).await.unwrap();
    rig.journal.emit("test.go", kernel::Source::actor("system"), json!({})).await.unwrap();
    let run = soon("the new hire", rig.engine.wait_run(again.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(step(&run, "hire").status, StepStatus::Ok, "{run:?}");
    assert_eq!(rig.agents.slot(name).await.unwrap().instructions, "new instructions");
}

#[tokio::test]
async fn a_resumed_fleet_cannot_change_a_slot_with_borrowed_rights() {
    resumed_hire(false).await;
}

#[tokio::test]
async fn a_resumed_interview_cannot_make_a_slot_with_borrowed_rights() {
    resumed_hire(true).await;
}

#[tokio::test]
async fn private_labels_stay_out_of_turn_measurements() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    rig.fake.will_say("Built.");
    let task = step_of("build", "agent.task", json!({"slot":"builder","prompt":"Build."}));
    let work = plan("work", &[], vec![task], json!({}));
    let mut request = runner::Apply::new(work.named(), crate::ada());
    rig.planned.add(work);
    request.project = Some("shop".into());
    request.labels.insert("_shipped_only".into(), "private-value".into());
    request.labels.insert("group".into(), "ordinary".into());
    let applied = rig.engine.apply(request).await.unwrap();
    let run = rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok);
    let query = journal::MetricQuery {
        name: "agent.turn".into(),
        group_by: vec!["group".into(), "_shipped_only".into()],
        ..Default::default()
    };
    let seen = format!("{:?}", rig.journal.query_metrics(query).await.unwrap());
    assert!(seen.contains("ordinary") && !seen.contains("private-value"), "{seen}");
}

async fn worker(rig: &Rig, args: serde_json::Value) {
    let source = format!(
        r#"extension: standin
agent:
  program: {}
  models:
    list:
      - {{ id: quick, default: true }}
  args:
    - {args}
  input: ${{ turn.prompt }}
  output:
    - when: ${{ event.text != null }}
      answer: ${{ event.text }}
    - when: ${{ event.error != null }}
      failed: true
      error: ${{ event.error }}
"#,
        json!(crate::STANDIN)
    );
    rig.agents.add_extension(&source, &ada()).await.unwrap();
    rig.agent("builder", "standin").await;
}

#[tokio::test]
async fn a_second_answer_keeps_the_hand_back_and_its_choice() {
    let rig = Rig::new().await;
    let first = json!({"text":"Hand-back\nDECISION: blocked"}).to_string();
    let last = json!({"text":"Nothing left to do."}).to_string();
    worker(&rig, json!(["swallow", "say", first, "say", last])).await;
    let id = rig
        .agents
        .enqueue(agents::TurnRequest {
            slot: "builder".into(),
            kind: "task".into(),
            thread: "work".into(),
            channel: Some("shop".into()),
            prompt: "Build the cart.".into(),
            options: vec!["done".into(), "blocked".into()],
            ..Default::default()
        })
        .await
        .unwrap();
    let turn = rig.agents.wait(&id).await.unwrap();
    assert_eq!(turn.status, "done", "{turn:?}");
    assert_eq!(turn.reply, "Hand-back\n\nNothing left to do.");
    assert_eq!(turn.decision.as_deref(), Some("blocked"));
    let said = rig.studio.channels.messages(&crate::own(), "shop", None, 10).await.unwrap();
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].body, turn.reply);
}

async fn worker_turn(answer: bool, exit: bool) {
    let rig = Rig::new().await;
    let mut args = vec!["swallow".to_string()];
    if answer {
        args.extend(["say".into(), json!({"text":"Hand-back\nDECISION: blocked"}).to_string()]);
    }
    if exit {
        args.extend(["exit".into(), "7".into()]);
    } else {
        args.extend(["say".into(), json!({"error":"Connection broke"}).to_string()]);
    }
    worker(&rig, json!(args)).await;
    rig.studio.board.add("shop", "Add a cart", "", None, vec![], &ada()).await.unwrap();
    let build = json!({"slot":"builder", "prompt":"Build the cart.", "thread":"lane:shop-1",
                       "options":["done","blocked"]});
    let run =
        rig.run(plan("work", &[], vec![step_of("build", "agent.task", build)], json!({})), json!({})).await;
    let turn = rig.agents.turns("builder", 1).await.unwrap().remove(0);
    if exit {
        assert_eq!(turn.status, "done", "{turn:?}");
        assert_eq!(turn.error, None);
        assert_eq!(turn.reply, "Hand-back");
        assert_eq!(turn.decision.as_deref(), Some("blocked"));
        assert_eq!(run.status, RunStatus::Ok);
        assert!(rig.events("record.commented").await.is_empty());
        return;
    }
    assert_eq!(turn.status, "failed", "{turn:?}");
    let error = turn.error.unwrap();
    assert!(error.contains("Connection broke"), "{error}");
    assert_eq!(turn.decision, None);
    assert_eq!(turn.reply, if answer { "Hand-back\nDECISION: blocked" } else { "" });
    assert_eq!(run.status, RunStatus::Failed);
    assert_eq!(step(&run, "build").output["reply"], turn.reply);
    assert!(step(&run, "build").output["decision"].is_null());
    let comments = rig.events("record.commented").await;
    assert_eq!(comments.len(), usize::from(answer));
    if answer {
        assert_eq!(
            comments[0].data["body"],
            "Answered before its turn failed:\n\nHand-back\n\nIt had chosen: blocked."
        );
        assert_eq!(comments[0].data["by"], "agent:builder");
        assert_eq!(comments[0].data["through"], "test/work");
    }
}

#[tokio::test]
async fn a_failed_worker_keeps_its_answer_without_acting_on_it() {
    worker_turn(true, false).await;
}

#[tokio::test]
async fn a_finished_worker_keeps_its_choice_after_exit_code_seven() {
    worker_turn(true, true).await;
}

#[tokio::test]
async fn a_failed_worker_without_an_answer_keeps_only_the_error() {
    worker_turn(false, false).await;
}
