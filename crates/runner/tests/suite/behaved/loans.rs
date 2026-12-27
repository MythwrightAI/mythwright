use super::*;

pub(super) struct WithLocal(pub Shipped);
impl Behaviours for WithLocal {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        self.0.find(name, version)
    }
    fn loaded(&self, name: &str, _: &str) -> bool {
        matches!(name, "test/local" | "test/custom")
    }
}

pub(super) fn add(say: &mut impl FnMut(Meta, fn(&View) -> Value)) {
    say(meta("test/local", &["test.echo"], &["done"]), instant);
    let mut listener = meta("test/loan", &["test.durable"], &["done"]);
    listener.hears = vec![Hears { on: "loan.said".into(), ..Default::default() }];
    say(listener.clone(), listen);
    listener.version = "2".into();
    listener.in_place = true;
    let mut custom = listener.clone();
    custom.name = "test/custom".into();
    say(custom, listen);
    say(listener, listen);
    say(meta("test/measured", &[], &["done"]), |view| {
        if over(view, "count") {
            json!({"end":"done"})
        } else {
            json!({"do":[{"key":"count","do":"measure","with":{"name":"test.count","value":1}}]})
        }
    });
}

fn listen(view: &View) -> Value {
    if view.heard.is_null() || over(view, "local") {
        return json!({"end":"done"});
    }
    if let Some(gate) = view.heard["data"]["gate"].as_str()
        && !over(view, "held")
    {
        return json!({"do":[{"key":"held","do":"test.durable","with":{"name":gate}}]});
    }
    json!({"do":[{"key":"local","do":"call","with":{"blueprint":"test/local","as":"local"}}]})
}

async fn limited(rig: &Rig) -> String {
    let mut request = rig.request(&source("test/loan"), json!({}));
    request.principal.id = "borrower".into();
    request.labels.insert("_shipped_only".into(), "loan".into());
    let applied = rig.engine.apply(request).await.unwrap();
    assert_eq!(rig.finished(&applied).await.status, RunStatus::Ok);
    applied.instance
}

#[tokio::test]
async fn unfinished_handler_keeps_its_version_limit_after_handover() {
    let mut rig = Rig::new().await;
    let id = limited(&rig).await;
    rig.event("instance.active", |e| e.source.instance.as_ref() == Some(&id)).await;
    rig.journal.emit("loan.said", kernel::Source::default(), json!({"gate":"loan"})).await.unwrap();
    let run = rig.reached("loan").await.source.run.clone().unwrap();
    let next = rig.apply("behaviour:test/loan@2", json!({})).await;
    assert_eq!(next.instance, id);
    assert_eq!(rig.instance(&id).await.principal, crate::user());
    rig.engine.halt();
    rig.engine.halted().await;
    // Leave the owner on version two unrestricted, with the earlier handler
    // still in flight. A forced rerun would cancel that handler.
    rig.journal
        .db()
        .call(move |db| {
            db.execute("UPDATE instances SET labels='{}' WHERE id=?1", [id])?;
            Ok(())
        })
        .await
        .unwrap();
    rig.restart().await;
    rig.open("loan");
    let old = rig.soon("the original handler", rig.engine.wait_run(&run)).await.unwrap();
    assert!(
        old.steps.iter().any(|s| s
            .error
            .as_deref()
            .is_some_and(|why| why.contains("test/local") && why.contains("borrowed rights"))),
        "{old:?}"
    );
    rig.journal.emit("loan.said", kernel::Source::default(), json!({})).await.unwrap();
    rig.event("instance.started", |e| e.data.to_string().contains("test/local")).await;
}

#[tokio::test]
async fn refusal_names_the_live_root_that_can_release_the_tree() {
    let rig = Rig::new().await;
    let id = limited(&rig).await;
    rig.event("instance.active", |e| e.source.instance.as_ref() == Some(&id)).await;
    let mut request = rig.request(&source("test/loan"), json!({}));
    request.parent = Some(id.clone());
    request.key = Some("child".into());
    request.labels.insert("_shipped_only".into(), "loan".into());
    let child = rig.engine.apply(request).await.unwrap();
    assert_eq!(rig.finished(&child).await.status, RunStatus::Ok);
    let mut own = rig.request(&source("test/local"), json!({}));
    own.parent = Some(child.instance);
    own.labels.insert("_shipped_only".into(), "loan".into());
    let why = rig.engine.apply(own).await.unwrap_err().message;
    assert!(why.contains("test/local") && why.contains(&format!("apply --process {id} --force")), "{why}");
    let forced = rig
        .engine
        .apply_again_by_caller(&id, crate::user(), (true, false), Default::default())
        .await
        .unwrap();
    assert_eq!(rig.finished(&forced).await.status, RunStatus::Ok);
    assert!(!rig.instance(&id).await.labels.contains_key("_shipped_only"));
}

#[tokio::test]
async fn a_limited_process_is_not_there_for_whoever_does_not_open_its_project() {
    let rig = Rig::new().await;
    // One that ships, and one somebody loaded, which only the limit refuses.
    for (name, text) in [("test/loan", "behaviour:test/loan@1"), ("test/custom", "behaviour:test/custom@2")] {
        let mut request = rig.request(text, json!({}));
        request.project = Some("a".into());
        request.principal.id = "borrower".into();
        let applied = rig.engine.apply(request).await.unwrap();
        assert_eq!(rig.finished(&applied).await.status, RunStatus::Ok);
        let id = applied.instance;
        rig.event("instance.active", |e| e.source.instance.as_ref() == Some(&id)).await;
        let target = id.clone();
        rig.journal
            .db()
            .call(move |db| {
                db.execute("UPDATE instances SET labels='{\"_shipped_only\":\"loan\"}' WHERE id=?1", [target])
            })
            .await
            .unwrap();
        let before = rig.instance(&id).await;
        let forced = async |by: &kernel::Principal, id: &str| {
            let asked = rig.engine.apply_again_by_caller(id, by.clone(), (true, false), Default::default());
            asked.await.map(|_| ()).unwrap_err()
        };
        let run = format!("run:{name}");
        for scopes in [vec!["*".to_string()], vec![run.clone()]] {
            let mut outside = crate::user();
            outside.id = "nell".into();
            outside.scopes = scopes;
            outside.opens = kernel::Opens::project("b");
            let mut missing = forced(&outside, "ins_never").await;
            missing.message = missing.message.replace("ins_never", &id);
            assert_eq!(forced(&outside, &id).await, missing, "{name}");
            let now = rig.instance(&id).await;
            assert_eq!((now.principal, now.labels), (before.principal.clone(), before.labels.clone()));
            assert_eq!((now.source, now.updated), (before.source.clone(), before.updated), "{name}");
        }
        // Whoever opens it, and may not lift it, is told of the limit.
        if name == "test/custom" {
            let mut inside = crate::user();
            inside.scopes = vec![run];
            let why = forced(&inside, &id).await.message;
            assert!(why.contains("borrowed rights") && why.contains(&id), "{why}");
        }
    }
}

#[tokio::test]
async fn private_labels_stay_out_of_step_run_poll_and_explicit_measurements() {
    let rig = Rig::new().await;
    let since = rig.clock.sleep_count();
    for name in ["test/timed-by", "test/measured"] {
        let mut request = rig.request(&source(name), json!({}));
        request.labels.insert("_shipped_only".into(), "private-value".into());
        request.labels.insert("group".into(), "ordinary".into());
        let applied = rig.engine.apply(request).await.unwrap();
        assert_eq!(rig.finished(&applied).await.status, RunStatus::Ok);
    }
    rig.soon("poll armed", rig.clock.sleeps_started(since + 3)).await;
    for name in ["test.count", "step", "run", "poll"] {
        let query = journal::MetricQuery {
            name: name.into(),
            group_by: vec!["group".into(), "_shipped_only".into()],
            ..Default::default()
        };
        let seen = format!("{:?}", rig.journal.query_metrics(query).await.unwrap());
        assert!(seen.contains("ordinary") && !seen.contains("private-value"), "{name} {seen}");
    }
}

#[tokio::test]
async fn a_loaded_process_already_under_a_loan_stops_before_resuming() {
    let mut rig = Rig::new().await;
    let applied = rig.apply("behaviour:test/custom@2", json!({})).await;
    assert_eq!(rig.finished(&applied).await.status, RunStatus::Ok);
    rig.engine.halt();
    rig.engine.halted().await;
    let id = applied.instance.clone();
    rig.journal
        .db()
        .call(move |db| {
            db.execute("UPDATE instances SET labels=json_object('_shipped_only','true') WHERE id=?1", [id])?;
            Ok(())
        })
        .await
        .unwrap();
    rig.restart().await;
    let stopped = rig.instance(&applied.instance).await;
    assert!(!stopped.status.is_live());
    let why = stopped.error.unwrap();
    assert!(why.contains("test/custom") && why.contains("anew") && !why.contains("--force"), "{why}");
}
