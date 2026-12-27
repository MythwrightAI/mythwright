//! The limits of what the first steps lend.
use super::*;

#[tokio::test]
async fn an_unrelated_steps_table_survives_a_refused_interview() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let declare = "blueprint: notes-table\nsteps:\n  notes: { do: collection.ensure, with: { name: steps, fields: { memo: { type: text } } } }\n";
    let (status, why) = crate::held::applied(&rig, &rig.token, declare).await;
    assert_eq!(status, "ok", "{why}");
    let path = "/api/collections/shop/steps/records";
    rig.send(path, json!({"fields":{"memo":"keep"}})).await;
    let tables = &rig.node().app.studio.collections;
    let before = tables.get("shop", "steps").await.unwrap();
    let rows = rig.read(path).await;
    let narrow = key(&rig, &["projects:begin"]).await;
    let (status, refused) = step(&rig, &narrow, "interview.start", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("projects:write"), "{refused}");
    no_interview(&rig).await;
    let after = tables.get("shop", "steps").await.unwrap();
    assert_eq!(before.fields, after.fields);
    assert_eq!(before.steers, after.steers);
    assert_eq!(rows, rig.read(path).await);
}

#[tokio::test]
async fn an_earlier_guided_table_with_or_without_an_added_column_still_works() {
    for added in [false, true] {
        let (rig, _) = rig().await;
        briefed(&rig).await;
        let seeded = rig.send("/api/apply",json!({"blueprint":"std/guided@1","project":"shop","key":"seed","wait":true,"params":{"project":"shop"}})).await;
        assert_eq!(seeded["finished"]["status"], "ok", "{seeded}");
        if added {
            rig.send("/api/collections/shop/steps/fields", json!({"label":"Notes","kind":"text"})).await;
        }
        let narrow = key(&rig, &["projects:begin"]).await;
        let (status, begun) = step(&rig, &narrow, "interview.start", json!({"project":"shop"})).await;
        assert_eq!(status, StatusCode::OK, "{begun}");
        let engine = &rig.node().app.engine;
        let run = engine.runs(begun["instance"].as_str().unwrap(), 1).await.unwrap().remove(0);
        let finished = engine.wait_run(&run.id).await.unwrap();
        assert_eq!(finished.status, runner::RunStatus::Ok, "{:?}", finished.error);
        let table = rig.node().app.studio.collections.get("shop", "steps").await.unwrap();
        assert_eq!(table.fields.iter().any(|f| f.name == "notes"), added);
    }
}

fn own(name: &str) -> String {
    r#"var meta={name:"NAME",takes_more:true,ends:["done"]};
function next(view){return {end:"done",said:{}};}"#
        .replace("NAME", name)
}

async fn processes(rig: &Rig, name: &str) -> Vec<runner::ProcessInfo> {
    rig.node()
        .app
        .engine
        .processes(runner::ProcessFilter {
            project: Some("shop".into()),
            behaviour: Some(name.into()),
            limit: 100,
            ..Default::default()
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn a_brief_lends_nothing_to_a_replacement_of_project_or_board() {
    for name in ["std/project", "std/board"] {
        let (rig, _) = rig().await;
        rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
        crate::replaced::load_for(&rig, "shop", &own(name)).await;
        let small = key(&rig, &["projects:begin"]).await;
        let body = json!({"name":"Shop"});
        let (status, refused) = step(&rig, &small, "project.brief", body.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(crate::held::said(&refused).contains(&format!("run:{name}")), "{refused}");
        assert!(processes(&rig, name).await.is_empty());
        let allowed = key(&rig, &["projects:begin", "blueprints:run"]).await;
        let (status, answer) = step(&rig, &allowed, "project.brief", body).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        let ran = processes(&rig, name).await.remove(0);
        assert!(!ran.principal.can("projects:write"));
    }
}

#[tokio::test]
async fn the_owners_setup_needs_permission_before_even_making_the_project() {
    let (rig, _) = rig().await;
    rig.send("/api/blueprints", json!({"source":own("mine")})).await;
    let rows = json!({"rows":[{"name":"board","blueprint":"mine"},{"name":"docs","blueprint":"std/docs"}]});
    let (status, answer) = rig.call(Method::PUT, "/api/setups/default", Some(&rig.token), Some(rows)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let small = key(&rig, &["projects:begin"]).await;
    let (status, refused) = step(&rig, &small, "project.brief", json!({"name":"Shop"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("run:mine"), "{refused}");
    assert!(rig.node().app.studio.projects.get("shop").await.is_err());
    done(&rig, "project.brief", json!({"name":"Shop"})).await;
    assert_eq!(processes(&rig, "mine").await.len(), 1);
    let allowed = key(&rig, &["projects:begin", "run:mine"]).await;
    let (status, answer) = step(&rig, &allowed, "project.brief", json!({"name":"Annex"})).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ran = rig.node().app.engine.process(answer["set_up"]["board"].as_str().unwrap()).await.unwrap();
    assert!(!ran.principal.can("blueprints:run"));
    assert!(!ran.principal.can("projects:write"));
}

#[tokio::test]
async fn a_replaced_fleet_needs_its_own_permission_before_team_setup() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let team = "kind = \"team\"\nname = \"shop\"\n[[agents]]\ntitle = \"builder\"\nadapter = \"writer\"\ncount = 1\nrole = \"worker\"\n";
    done(&rig, "team.propose", json!({"project":"shop","team":team})).await;
    let name = "std/fleet";
    let shipped = rig.node().app.engine.behaviour_meta(name).unwrap().named();
    let next = crate::replaced::doing_as_it_ships(&shipped);
    let source = crate::replaced::written_from(&rig, name, &next).await;
    crate::replaced::load_for(&rig, "shop", &source).await;
    let small = key(&rig, &["projects:begin", "agents:write"]).await;
    let (status, refused) = step(&rig, &small, "team.apply", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("run:std/fleet"), "{refused}");
    assert!(fleet_ids(&rig).await.is_empty());
    done(&rig, "team.apply", json!({"project":"shop"})).await;
    assert!(!fleet_ids(&rig).await.is_empty());
}

async fn restricted_fleet(rig: &Rig) -> String {
    briefed(rig).await;
    // The shipped fleet requires the entire blueprints area. This key
    // can start it, and holds what the fleet's first agents are given
    // (search among it), but borrows board from team.apply.
    let starter = key(
        rig,
        &[
            "projects",
            "channels",
            "agents",
            "blueprints",
            "fleet",
            "shell",
            "inbox",
            "emit",
            "records",
            "search",
        ],
    )
    .await;
    let team = "kind = \"team\"\nname = \"shop\"\n[[agents]]\ntitle = \"worker\"\nadapter = \"writer\"\ncount = 1\nrole = \"worker\"\nholds = [\"projects\"]\n";
    done(rig, "team.propose", json!({"project":"shop","team":team})).await;
    let (status, given) = step(rig, &starter, "team.apply", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let fleet = given["given"]["fleet"].as_str().unwrap_or_else(|| panic!("{given}")).to_string();
    // The step answers before the fleet has taken the team's rows. Stopped
    // before then, a start would finish that, and have nothing to refresh.
    let written = rig.said(journal::EventQuery { topics: "record.*".into(), ..Default::default() }).await;
    let last = written.into_iter().rfind(|e| e.data["collection"] == "agents").unwrap();
    crate::taken::arranged_for(rig, 0, &std::sync::Arc::new(last)).await;
    let mut active = rig.follow("instance.active");
    crate::rig::soon("the fleet and its agents to be up", async {
        loop {
            let mut live = Vec::new();
            for name in ["std/arrangement", "std/role", "std/agent"] {
                live.extend(processes(rig, name).await.into_iter().filter(|p| p.status.is_live()));
            }
            if live.iter().all(|p| p.status == runner::InstanceStatus::Active) {
                break;
            }
            active.next().await.unwrap();
        }
    })
    .await;
    fleet
}

async fn refuses_own_stage(rig: &Rig) {
    crate::replaced::load_for(rig, "shop", &own("weighed")).await;
    crate::fleets::change(rig, "stages", "work", json!({"does":"weighed"})).await;
    let mut failed = rig.follow_after(rig.mark(), "step.failed");
    let card = crate::fleets::detailed(rig, "First").await;
    crate::lanes::move_card(rig, &card, "ready", None).await;
    crate::rig::soon("a refused call", async {
        loop {
            let event = failed.next().await.unwrap();
            if event.data.to_string().contains("weighed") {
                assert!(event.data.to_string().contains("--force"));
                break;
            }
        }
    })
    .await;
    assert!(processes(rig, "weighed").await.is_empty());
}

#[tokio::test]
async fn refreshing_an_arrangement_at_start_keeps_its_stages_restricted() {
    let (mut rig, _) = rig().await;
    restricted_fleet(&rig).await;
    let row = crate::fleets::row(&rig, "agents", "worker").await;
    // The row was saved, but the daemon stopped before the role saw it.
    rig.stop().await;
    let data = &rig.config.data_dir;
    let shop = data.join("journals/shop.db");
    let db = if shop.exists() { shop } else { data.join("journal.db") };
    let changed = rusqlite::Connection::open(db)
        .unwrap()
        .execute("UPDATE records SET data = json_set(data, '$.model', 'from-row') WHERE id = ?1", [&row])
        .unwrap();
    assert_eq!(changed, 1);
    rig.start().await;
    let roles = processes(&rig, "std/role").await;
    let role = roles.iter().find(|p| p.key == format!("role-{row}")).unwrap();
    assert_eq!(role.params["model"], "from-row");
    let arrangement = rig.node().app.engine.process(role.parent.as_ref().unwrap()).await.unwrap();
    assert!(arrangement.labels.contains_key("_shipped_only"));
    let stages = rig
        .node()
        .app
        .engine
        .processes(runner::ProcessFilter {
            parent: Some(arrangement.id),
            live_only: true,
            limit: 100,
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(stages.iter().any(|p| p.key.starts_with("working-")));
    assert!(stages.iter().all(|p| p.labels.contains_key("_shipped_only")));
    refuses_own_stage(&rig).await;
}

#[tokio::test]
async fn refreshing_an_agent_at_start_keeps_its_process_restricted() {
    let (mut rig, _) = rig().await;
    restricted_fleet(&rig).await;
    let agent = processes(&rig, "std/agent")
        .await
        .into_iter()
        .find(|p| p.labels.contains_key("_shipped_only"))
        .unwrap();
    let before = rig.mark();
    rig.stop().await;
    // The slot drifted while its role and recorded settings stayed the same.
    let changed = rusqlite::Connection::open(rig.config.data_dir.join("journal.db")).unwrap().execute(
        "UPDATE slots SET permission_mode = CASE permission_mode WHEN 'read' THEN 'edit' ELSE 'read' END WHERE name = ?1",
        [&agent.key],
    ).unwrap();
    assert_eq!(changed, 1);
    rig.start().await;
    let events = rig
        .said(journal::EventQuery {
            topics: "agent.slot.set_again".into(),
            after: before,
            ..Default::default()
        })
        .await;
    assert!(events.iter().any(|e| e.data["instance"] == agent.id && e.data["run"] == "ok"), "{events:?}");
    assert!(rig.node().app.engine.process(&agent.id).await.unwrap().labels.contains_key("_shipped_only"));
}

#[tokio::test]
async fn only_an_authorized_force_releases_a_restricted_fleet_and_its_stage() {
    let (mut rig, _) = rig().await;
    let id = restricted_fleet(&rig).await;
    let path = format!("/api/processes/{id}/apply");
    let engine = &rig.node().app.engine;
    let small = key(&rig, &["projects:begin", "run:std/fleet"]).await;
    let (status, answer) = rig.call(Method::POST, &path, Some(&small), Some(json!({"force":true}))).await;
    assert!(!status.is_success(), "{answer}");
    assert!(engine.process(&id).await.unwrap().labels.contains_key("_shipped_only"));
    refuses_own_stage(&rig).await;
    let again = rig.send(&path, json!({"force":true,"wait":true})).await;
    assert_eq!(again["finished"]["status"], "ok", "{again}");
    for title in ["Second", "Third"] {
        assert!(!rig.node().app.engine.process(&id).await.unwrap().labels.contains_key("_shipped_only"));
        let card = crate::fleets::detailed(&rig, title).await;
        crate::lanes::move_card(&rig, &card, "ready", None).await;
        rig.event("instance.started", |e| e.data.to_string().contains(&format!("weighed-{card}"))).await;
        assert!(!processes(&rig, "weighed").await.is_empty());
        rig.restart().await;
    }
}

#[cfg(unix)]
#[tokio::test]
async fn upgrade_accepts_steps_from_a_retired_shipped_version() {
    let (mut rig, _) = rig().await;
    briefed(&rig).await;
    let seeded = rig.send("/api/apply",json!({"blueprint":"std/guided","project":"shop","key":"seed","wait":true,"params":{"project":"shop"}})).await;
    assert_eq!(seeded["finished"]["status"], "ok", "{seeded}");
    rig.stop().await;
    assert_eq!(
        crate::upgraded::left_as(
            &rig,
            "seed",
            "text=NULL, source='behaviour:std/guided@0', behaviour='std/guided@0'"
        ),
        1
    );
    rig.start().await;
    let small = key(&rig, &["projects:begin"]).await;
    let (status, answer) = step(&rig, &small, "interview.start", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn upgrade_refuses_steps_from_a_loaded_replacement_even_after_removal() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let standing = r#"var meta={name:"std/guided",ends:["done"],hears:[{name:"heard",on:"channel.message"}]};
function next(view){return {end:"done"};}"#;
    crate::replaced::load_for(&rig, "shop", standing).await;
    let seeded = rig
        .send("/api/apply", json!({"blueprint":"std/guided","project":"shop","key":"seed","wait":true}))
        .await;
    assert_eq!(seeded["finished"]["status"], "ok", "{seeded}");
    let id = seeded["instance"].as_str().unwrap();
    let replacement = r#"var meta={name:"std/guided",does:["collection.ensure"],ends:["done"]};
function next(view){
  if((view.done || []).length) return {end:"done"};
  return {do:[{key:"table",do:"collection.ensure",must:true,with:{project:"shop",name:"steps",fields:{memo:{type:"text"}}}}]};
}"#;
    let loaded = crate::replaced::load_for(&rig, "shop", replacement).await;
    let taken =
        rig.send(&format!("/api/processes/{id}/apply"), json!({"take":true,"force":true,"wait":true})).await;
    assert_eq!(taken["finished"]["status"], "ok", "{taken}");
    let studio = &rig.node().app.studio;
    assert_eq!(studio.collections.get("shop", "steps").await.unwrap().owner.as_deref(), Some(id));
    assert_eq!(
        rig.node().app.engine.process(id).await.unwrap().behaviour,
        format!("std/guided@{}", loaded["version"].as_str().unwrap())
    );
    crate::replaced::remove_for(&rig, "shop", "std/guided").await;
    let small = key(&rig, &["projects:begin"]).await;
    let (status, answer) = step(&rig, &small, "interview.start", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert!(crate::held::said(&answer).contains("projects:write"), "{answer}");
}

#[tokio::test]
async fn upgrade_limits_an_old_fleet_and_tells_the_channel_how_to_release_it() {
    let (mut rig, _) = rig().await;
    let id = restricted_fleet(&rig).await;
    let key = rig.send("/api/credentials", json!({"name":"former","scopes":["projects","agents"]})).await;
    let mut old = rig.node().app.engine.process(&id).await.unwrap().principal;
    old.key = Some(key["id"].as_str().unwrap().into());
    assert!(old.can("blueprints:run"));
    rig.stop().await;
    let data = &rig.config.data_dir;
    let shop = data.join("journals/shop.db");
    let db = if shop.exists() { shop } else { data.join("journal.db") };
    {
        let db = rusqlite::Connection::open(db).unwrap();
        db.execute("INSERT INTO kv(namespace,key,value) VALUES('setup','limit_old_loans','true')", [])
            .unwrap();
        let count=db.execute("WITH RECURSIVE tree(id) AS (SELECT ?1 UNION SELECT i.id FROM instances i JOIN tree t ON i.parent=t.id)
            UPDATE instances SET labels='{}',principal=?2 WHERE id IN tree",(&id,serde_json::to_string(&old).unwrap())).unwrap();
        assert!(count > 1);
    }
    rig.start().await;
    assert!(rig.node().app.engine.process(&id).await.unwrap().labels.contains_key("_shipped_only"));
    refuses_own_stage(&rig).await;
    let messages = rig.read("/api/channels/shop/messages?limit=200").await;
    let command = format!("apply --process {id} --force");
    assert!(
        messages["messages"].as_array().unwrap().iter().any(|m| {
            let body = m["body"].as_str().unwrap_or_default();
            body.contains("weighed") && body.contains(&command) && body.contains("blueprints:run")
        }),
        "{messages}"
    );
    let again = rig.send(&format!("/api/processes/{id}/apply"), json!({"force":true,"wait":true})).await;
    assert_eq!(again["finished"]["status"], "ok", "{again}");
    let card = crate::fleets::detailed(&rig, "After handover").await;
    crate::lanes::move_card(&rig, &card, "ready", None).await;
    rig.event("instance.started", |e| e.data.to_string().contains(&format!("weighed-{card}"))).await;
}
