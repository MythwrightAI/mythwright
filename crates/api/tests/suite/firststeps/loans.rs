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

/// A new project's brief for the name of one that is there, by a member who
/// does not open it: the same answer whether or not that one has its own.
#[tokio::test]
async fn a_brief_does_not_tell_whether_a_hidden_project_has_its_own_blueprints() {
    let (rig, _) = rig().await;
    let grace = crate::following::grace(&rig).await;
    for name in ["Yard", "Shop", "Store"] {
        rig.send("/api/projects", json!({"name":name,"set_up":false})).await;
    }
    crate::following::membership(&rig, &grace, "yard", Method::PUT).await;
    let small = crate::kept::key(&rig, &grace.token, &["projects:begin"]).await;
    let ask = async |name: &str| step(&rig, &small, "project.brief", json!({"name":name,"anew":true})).await;
    let replaced = ["std/project", "std/board", "std/docs"];
    for blueprint in replaced {
        crate::replaced::load_for(&rig, "shop", &own(blueprint)).await;
        let (status, refused) = ask("Shop").await;
        let (never, plain) = ask("Store").await;
        assert!(!status.is_success(), "{refused}");
        assert_eq!(status, never, "{blueprint}: {refused} {plain}");
        let renamed = refused.to_string().replace("Shop", "Store").replace("shop", "store");
        assert_eq!(renamed, plain.to_string(), "{blueprint}");
        for said in [&refused, &plain] {
            assert!(crate::held::said(said).contains("is taken"), "{said}");
            assert!(!said.to_string().contains("run:"), "{said}");
        }
        crate::replaced::remove_for(&rig, "shop", blueprint).await;
    }
    for project in ["shop", "store"] {
        for (_, begun) in crate::replaced::running(&rig, project).await {
            assert!(!replaced.contains(&kernel::text::unversioned(&begun)), "{project}: {begun}");
        }
    }
}

#[tokio::test]
async fn a_brief_tells_whoever_opens_the_project_what_its_own_blueprint_needs() {
    let (rig, _) = rig().await;
    let grace = crate::following::grace(&rig).await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    crate::following::membership(&rig, &grace, "shop", Method::PUT).await;
    crate::replaced::load_for(&rig, "shop", &own("std/board")).await;
    let small = crate::kept::key(&rig, &grace.token, &["projects:begin"]).await;
    let (status, refused) = step(&rig, &small, "project.brief", json!({"name":"Shop","anew":true})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("run:std/board"), "{refused}");
    assert!(processes(&rig, "std/board").await.is_empty());
}

#[tokio::test]
async fn a_brief_lends_nothing_to_what_the_factory_has_replaced_for_a_name_nobody_has() {
    let (rig, _) = rig().await;
    let grace = crate::following::grace(&rig).await;
    rig.send("/api/blueprints", json!({"source":own("std/board")})).await;
    let small = crate::kept::key(&rig, &grace.token, &["projects:begin"]).await;
    let (status, refused) = step(&rig, &small, "project.brief", json!({"name":"Kiosk","anew":true})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("run:std/board"), "{refused}");
    assert!(rig.node().app.studio.projects.get("kiosk").await.is_err());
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

/// The shipped fleet requires the entire blueprints area. A key of these
/// can start it, and holds what the fleet's first agents are given
/// (search among it), but borrows board from team.apply.
const STARTER: [&str; 10] =
    ["projects", "channels", "agents", "blueprints", "fleet", "shell", "inbox", "emit", "records", "search"];

async fn restricted_fleet(rig: &Rig) -> String {
    briefed(rig).await;
    let starter = key(rig, &STARTER).await;
    fleet_on_a_loan(rig, &starter).await
}

/// A team of one worker, whose row says `more` too.
fn team(more: &str) -> String {
    format!(
        "kind = \"team\"\nname = \"shop\"\n[[agents]]\ntitle = \"worker\"\nadapter = \"writer\"\ncount = 1\nrole = \"worker\"\nholds = [\"projects\"]\n{more}"
    )
}

/// Gives the briefed shop its fleet by `team.apply` as `starter`, who
/// borrows for it: the fleet, once it and its agents are up.
async fn fleet_on_a_loan(rig: &Rig, starter: &str) -> String {
    done(rig, "team.propose", json!({"project":"shop","team":team("")})).await;
    let (status, given) = step(rig, starter, "team.apply", json!({"project":"shop"})).await;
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
    all_limited(&rig, &id).await;
    // Limited once, at the upgrade: a start after it finds the limit and leaves it.
    rig.restart().await;
    all_limited(&rig, &id).await;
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
    none_limited(&rig, &id).await;
    let card = crate::fleets::detailed(&rig, "After handover").await;
    crate::lanes::move_card(&rig, &card, "ready", None).await;
    rig.event("instance.started", |e| e.data.to_string().contains(&format!("weighed-{card}"))).await;
}

/// Somebody applying the fleet `id` again by its name and with force, which
/// is another door than applying the process again.
async fn by_name(rig: &Rig, token: &str, id: &str, project: &str) -> (StatusCode, Value) {
    let fleet = rig.node().app.engine.process(id).await.unwrap();
    let mut params = json!(fleet.params);
    params["project"] = json!(project);
    let asked = json!({
        "blueprint": "std/fleet", "project": project, "key": fleet.key, "params": params,
        "force": true, "wait": true,
    });
    rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await
}

/// The fleet as it stands, and every version it ran.
async fn standing(rig: &Rig, id: &str) -> (runner::ProcessInfo, Value) {
    let versions = rig.read(&format!("/api/processes/{id}/versions")).await;
    (rig.node().app.engine.process(id).await.unwrap(), versions)
}

/// The fleet and everything alive under it.
async fn tree(rig: &Rig, id: &str) -> Vec<runner::ProcessInfo> {
    let filter = runner::ProcessFilter {
        project: Some("shop".into()),
        live_only: true,
        limit: 1000,
        ..Default::default()
    };
    let live = rig.node().app.engine.processes(filter).await.unwrap();
    let mut tree = vec![live.iter().find(|p| p.id == id).unwrap().clone()];
    let mut at = 0;
    while at < tree.len() {
        let under = live.iter().filter(|p| p.parent.as_ref() == Some(&tree[at].id)).cloned();
        let under: Vec<_> = under.collect();
        tree.extend(under);
        at += 1;
    }
    assert!(tree.len() > 2, "the fleet, its arrangement and a stage: {tree:?}");
    tree
}

/// The fleet and everything alive under it runs what ships alone.
async fn all_limited(rig: &Rig, id: &str) {
    for one in tree(rig, id).await {
        assert!(one.labels.contains_key("_shipped_only"), "{} {}", one.behaviour, one.key);
    }
}

/// Nothing alive under the fleet is limited, nor the fleet, once what the
/// takeover applies again is. Left out is the role of a row that was taken
/// away, with the agent that left: its arrangement names it no more, and it
/// brings up nobody.
async fn none_limited(rig: &Rig, id: &str) {
    let mut said = rig.follow("instance.*");
    crate::rig::soon("the limit to be off the fleet and all under it", async {
        loop {
            let (mut gone, mut limited) = (Vec::new(), Vec::new());
            // A parent comes before what is under it.
            for one in tree(rig, id).await {
                let under = one.parent.as_ref().is_some_and(|parent| gone.contains(parent));
                if under || one.params.get("role") == Some(&json!("gone")) {
                    let ran = kernel::text::unversioned(&one.behaviour);
                    assert!(
                        ["std/role", "std/agent", "std/agent-reactions"].contains(&ran),
                        "{ran} {} under a row that was taken away",
                        one.key
                    );
                    gone.push(one.id);
                } else if one.labels.contains_key("_shipped_only") {
                    limited.push(format!("{} {}", one.behaviour, one.key));
                }
            }
            if limited.is_empty() {
                break;
            }
            eprintln!("still limited: {limited:?}");
            said.next().await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn a_team_on_a_loan_never_activates_ones_own_blueprint_and_the_channel_says_how_the_fleet_is_taken_over()
 {
    let (mut rig, _) = rig().await;
    briefed(&rig).await;
    crate::replaced::load_for(&rig, "shop", &own("mine")).await;
    // Called as nobody of the usual team is, which is up before the approved rows are laid over it.
    let helper = team("activates = [\"mine\"]\n").replace("title = \"worker\"", "title = \"helper\"");
    done(&rig, "team.propose", json!({"project":"shop","team":helper})).await;
    let starter = key(&rig, &STARTER).await;
    let (status, given) = step(&rig, &starter, "team.apply", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let id = given["given"]["fleet"].as_str().unwrap_or_else(|| panic!("{given}")).to_string();
    let command = format!("apply --process {id} --force");
    rig.event("channel.message", |e| {
        let body = e.data["body"].as_str().unwrap_or_default();
        body.contains("`mine`") && body.contains(&command) && body.contains("borrowed rights")
    })
    .await;
    for again in [false, true] {
        if again {
            rig.restart().await;
        }
        assert!(processes(&rig, "mine").await.is_empty());
        assert!(rig.node().app.agents.find("shop-helper-1").await.unwrap().is_none(), "set up for nothing");
        all_limited(&rig, &id).await;
    }

    // Taken over by somebody with the right, it is activated, with what they hold.
    let taken = rig.send(&format!("/api/processes/{id}/apply"), json!({"force":true,"wait":true})).await;
    assert_eq!(taken["finished"]["status"], "ok", "{taken}");
    let mine = processes(&rig, "mine").await;
    let owner = actor(&rig).await;
    assert!(!mine.is_empty() && mine.iter().all(|one| owner == one.principal.actor()), "{mine:?}");
    assert!(rig.node().app.agents.find("shop-helper-1").await.unwrap().is_some(), "the agent it names");
    none_limited(&rig, &id).await;
}

/// The projects there are, by their ids.
async fn projects(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/projects").await;
    all["projects"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_string()).collect()
}

/// `std/starter` ships, so an agent on a loan may name it. It takes no `slot`, which what an agent activates is
/// handed, and is refused for that; were it not, `project.begin` is refused, as the next test plays.
#[tokio::test]
async fn a_team_on_a_loan_that_activates_the_starter_begins_no_second_project() {
    let (mut rig, _) = rig().await;
    briefed(&rig).await;
    let before = projects(&rig).await;
    done(&rig, "team.propose", json!({"project":"shop","team":team("activates = [\"std/starter\"]\n")}))
        .await;
    let starter = key(&rig, &STARTER).await;
    let (status, given) = step(&rig, &starter, "team.apply", json!({"project":"shop"})).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let id = given["given"]["fleet"].as_str().unwrap_or_else(|| panic!("{given}")).to_string();
    // The team's process is a first one or an update of one that runs already: its refusal is said by either event.
    rig.event("instance.*", |e| {
        e.data["error"].as_str().is_some_and(|why| why.contains("activating `std/starter`"))
    })
    .await;
    for again in [false, true] {
        if again {
            rig.restart().await;
        }
        assert_eq!(projects(&rig).await, before);
        all_limited(&rig, &id).await;
    }
}

#[tokio::test]
async fn a_starter_under_a_fleet_on_a_loan_begins_no_project_and_the_channel_says_how_the_fleet_is_taken_over()
 {
    let (mut rig, _) = rig().await;
    let id = restricted_fleet(&rig).await;
    let before = projects(&rig).await;
    let command = format!("apply --process {id} --force");
    for again in [false, true] {
        if again {
            rig.restart().await;
        }
        let mark = rig.mark();
        let engine = &rig.node().app.engine;
        // As a step of the fleet's own would start it: as its holder, with what that was lent, and with its limit.
        let fleet = engine.process(&id).await.unwrap();
        let applied = engine
            .apply(runner::Apply {
                project: Some("shop".into()),
                parent: Some(id.clone()),
                key: Some(format!("starter-{again}")),
                labels: fleet.labels.clone(),
                ..runner::Apply::new("std/starter", fleet.principal.clone())
            })
            .await
            .unwrap();
        let run = engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
        let why = run.outputs["why"].as_str().unwrap_or_else(|| panic!("{:?} {:?}", run.outputs, run.error));
        for said in ["`project.begin`", "borrowed rights", &command] {
            assert!(why.contains(said), "no `{said}` in: {why}");
        }
        rig.event("channel.message", |e| {
            let body = e.data["body"].as_str().unwrap_or_default();
            e.seq > mark && body.contains("`project.begin`") && body.contains(&command)
        })
        .await;
        assert_eq!(projects(&rig).await, before);
        all_limited(&rig, &id).await;
    }
}

/// Grace, given shell by the owner, so that a key of hers may start a fleet.
async fn grace_who_starts(rig: &Rig) -> crate::kept::Person {
    let grace = crate::following::grace(rig).await;
    let actor = grace.actor.clone();
    crate::kept::Person { token: crate::fenced::given_shell(rig, grace).await, actor }
}

/// Names Grace on the shop. Its agents are narrowed to it first: one that
/// opened more could not work a board for a member who opens less.
async fn opens_shop(rig: &Rig, grace: &crate::kept::Person) {
    for slot in rig.node().app.agents.slots().await.unwrap() {
        if slot.project.as_deref() == Some("shop") {
            rig.send(&format!("/api/agents/{}/narrow", slot.name), json!({})).await;
        }
    }
    crate::following::membership(rig, grace, "shop", Method::PUT).await;
}

/// All that the fleet requires of whoever applies it, with nothing left to
/// borrow. It takes the whole blueprints area, `blueprints:run` included.
fn whole() -> Vec<&'static str> {
    STARTER.into_iter().chain(["board"]).collect()
}

#[tokio::test]
async fn a_fleet_on_a_loan_forced_by_name_by_somebody_who_may_not_apply_it_stays_as_it_was() {
    let (mut rig, _) = rig().await;
    let id = restricted_fleet(&rig).await;
    let begins = key(&rig, &["projects:begin"]).await;
    let another = key(&rig, &["projects:begin", "run:std/board"]).await;
    let part = key(&rig, &["projects", "records", "run:std/fleet", "agents:write"]).await;
    let grace = grace_who_starts(&rig).await;
    let gone = crate::kept::key(&rig, &grace.token, &whole()).await;
    opens_shop(&rig, &grace).await;
    crate::following::membership(&rig, &grace, "shop", Method::DELETE).await;
    let (before, versions) = standing(&rig, &id).await;
    for again in [false, true] {
        if again {
            rig.restart().await;
        }
        for (token, named) in [
            (&begins, &["`blueprints:run`"][..]),
            (&another, &["`run:std/fleet`"][..]),
            (&part, &["`blueprints`", "`shell`"][..]),
        ] {
            let (status, refused) = by_name(&rig, token, &id, "shop").await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
            let said = crate::held::said(&refused);
            assert!(named.iter().all(|scope| said.contains(scope)), "{said}");
        }
        // Taken off the project, she is answered as for one that never was.
        let (status, refused) = by_name(&rig, &gone, &id, "shop").await;
        let (_, never) = by_name(&rig, &gone, &id, "absent").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
        assert!(crate::held::said(&refused).contains("there is no project `shop`"), "{refused}");
        assert_eq!(refused.to_string(), never.to_string().replace("`absent`", "`shop`"));

        let (after, now) = standing(&rig, &id).await;
        assert_eq!(before.principal, after.principal);
        assert_eq!(before.labels, after.labels);
        assert_eq!((&before.source, &before.revision), (&after.source, &after.revision));
        assert_eq!(versions, now);
        all_limited(&rig, &id).await;
    }
}

#[tokio::test]
async fn a_fleet_on_a_loan_forced_by_name_is_its_new_holders_with_their_own_rights_and_stays_limited() {
    // By a member's key that holds all it takes, and by the owner.
    for member in [true, false] {
        let (mut rig, _) = rig().await;
        let id = restricted_fleet(&rig).await;
        all_limited(&rig, &id).await;
        let (token, who) = if member {
            let grace = grace_who_starts(&rig).await;
            opens_shop(&rig, &grace).await;
            (crate::kept::key(&rig, &grace.token, &whole()).await, grace.actor)
        } else {
            (rig.token.clone(), actor(&rig).await.as_str().unwrap().to_string())
        };
        for again in [false, true] {
            if again {
                rig.restart().await;
            }
            let (status, applied) = by_name(&rig, &token, &id, "shop").await;
            assert_eq!(status, StatusCode::OK, "{applied}");
            assert_eq!(applied["instance"], id.as_str(), "{applied}");
            assert_eq!(applied["finished"]["status"], "ok", "{applied}");
            let holder = standing(&rig, &id).await.0.principal;
            assert_eq!((holder.actor(), holder.key.is_some()), (who.clone(), member));
            assert!(holder.can("blueprints:run"), "held, and still the limit stays");
            if member {
                let (mut held, mut own) = (holder.scopes, whole());
                held.sort();
                own.sort();
                assert_eq!(held, own, "nothing that was lent");
            }
            all_limited(&rig, &id).await;
        }
        refuses_own_stage(&rig).await;
    }
}

#[tokio::test]
async fn a_stage_on_a_loan_goes_on_once_its_holder_is_given_the_project_again_and_refuses_a_replacement() {
    let (mut rig, _) = rig().await;
    briefed(&rig).await;
    let shop = rig.read("/api/projects/shop").await;
    let dir = std::path::PathBuf::from(shop["path"].as_str().unwrap());
    crate::lanes::git(&dir, &["init", "--quiet", "."]);
    crate::lanes::committer(&dir);
    crate::lanes::git(&dir, &["add", "-A"]);
    crate::lanes::git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    let grace = grace_who_starts(&rig).await;
    opens_shop(&rig, &grace).await;
    let starter = crate::kept::key(&rig, &grace.token, &STARTER).await;
    let id = fleet_on_a_loan(&rig, &starter).await;
    let stages = processes(&rig, "std/working").await;
    let stage = stages.into_iter().find(|p| p.status.is_live() && p.key.starts_with("working-")).unwrap();
    assert_eq!(stage.principal.actor(), grace.actor);
    all_limited(&rig, &id).await;
    let path = format!("/api/processes/{}/apply", stage.id);

    // Off the project, what she began is not there for her, by its id.
    crate::following::membership(&rig, &grace, "shop", Method::DELETE).await;
    let force = || Some(json!({"force":true}));
    let (status, hidden) = rig.call(Method::POST, &path, Some(&starter), force()).await;
    let (_, never) = rig.call(Method::POST, "/api/processes/ins_never/apply", Some(&starter), force()).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{hidden}");
    assert_eq!(hidden.to_string(), never.to_string().replace("ins_never", &stage.id));

    // Given it again, the stage takes the next card.
    opens_shop(&rig, &grace).await;
    let card = crate::fleets::detailed(&rig, "Add a cart").await;
    crate::lanes::move_card(&rig, &card, "ready", None).await;
    crate::lanes::moved(&rig, &card, "doing", 0).await;

    let shipped = rig.node().app.engine.behaviour_meta("std/working").unwrap().named();
    let next = crate::replaced::doing_as_it_ships(&shipped);
    let source = crate::replaced::written_from(&rig, "std/working", &next).await;
    crate::replaced::load_for(&rig, "shop", &source).await;
    for again in [false, true] {
        if again {
            rig.restart().await;
        }
        let take = Some(json!({"take":true}));
        let (status, refused) = rig.call(Method::POST, &path, Some(&starter), take).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(crate::held::said(&refused).contains("borrowed rights"), "{refused}");
        let now = rig.node().app.engine.process(&stage.id).await.unwrap();
        assert!(now.status.is_live());
        assert_eq!(now.source, stage.source);
        assert_eq!(
            (now.principal.actor(), now.principal.scopes),
            (grace.actor.clone(), stage.principal.scopes.clone())
        );
        all_limited(&rig, &id).await;
    }
}
