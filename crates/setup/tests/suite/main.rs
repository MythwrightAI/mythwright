//! Recorded authority checked before the runner takes up a live instance.
use journal::{Db, Journal, Logs};
use kernel::{ManualClock, Principal, PrincipalKind};
use runner::{Engine, Registry};
use std::path::PathBuf;
use std::sync::Arc;

mod begun;
mod boardsword;
mod limited;
mod ownstep;
#[path = "../../../runs/tests/suite/plan.rs"]
pub mod plan;
mod rearranged;

#[tokio::test]
async fn an_old_fleets_running_and_fallback_definitions_lose_borrowed_write_access() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        studio::Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let engine = Engine::new(journal.clone(), Logs::new(dir), Registry::new()).await.unwrap();
    let mut old = Principal::system();
    old.kind = PrincipalKind::User;
    old.key = Some("gone".into());
    old.scopes = vec!["projects".into(), "agents".into()];
    let text = serde_json::to_string(&old).unwrap();
    journal.db().call(move |db| {
        db.execute("INSERT INTO instances (id,behaviour,revision,source,params,state,status,key,principal,created,updated,previous)
                    VALUES ('old','std/fleet@39','one','','{}','{}','active','shop',?1,1,1,json_object('principal',json(?1)))", [&text])?;
        db.execute("INSERT INTO instance_versions (instance,version,revision,source,params,actor,actor_name,applied,principal)
                    VALUES ('old',1,'one','','{}','user:test','Test',1,?1)", [&text])?;
        Ok(())
    }).await.unwrap();
    setup::borrowed::withdraw(&engine, &studio).await.unwrap();
    let saved = journal.db().call(|db| {
        db.query_row("SELECT i.principal,json_extract(i.previous,'$.principal'),v.principal FROM instances i JOIN instance_versions v ON i.id=v.instance WHERE i.id='old'", [], |row| Ok([row.get::<_,String>(0)?, row.get(1)?, row.get(2)?]))
    }).await.unwrap();
    for text in saved {
        let held: Principal = serde_json::from_str(&text).unwrap();
        assert!(held.can("projects") && held.can("agents:read"));
        assert!(!held.can("agents:write"));
    }
    engine.halt();
    engine.halted().await;
}

#[tokio::test]
async fn a_run_in_hand_loses_the_loan_even_when_its_fleet_has_changed_hands() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        studio::Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let engine = Engine::new(journal.clone(), Logs::new(dir), Registry::new()).await.unwrap();
    let mut old = Principal::system();
    old.kind = PrincipalKind::User;
    old.key = Some("gone".into());
    old.scopes = vec!["agents".into()];
    let text = serde_json::to_string(&old).unwrap();
    let current = serde_json::to_string(&Principal::system()).unwrap();
    journal.db().call(move |db| {
        db.execute("INSERT INTO instances (id,behaviour,revision,source,params,state,status,key,principal,created,updated)
                    VALUES ('fleet','std/fleet','two','','{}','{}','active','shop',?1,1,2)", [&current])?;
        db.execute("INSERT INTO instance_versions (instance,version,revision,source,params,actor,actor_name,applied,principal)
                    VALUES ('fleet',1,'one','','{}','user:test','Test',1,?1)", [&text])?;
        db.execute_batch("INSERT INTO runs (id,instance,flow,revision,status,event,started,project)
            VALUES ('working','fleet','handler','one','running','{}',1,'');")
    }).await.unwrap();
    setup::borrowed::withdraw(&engine, &studio).await.unwrap();
    let (now, prior): (String, String) = journal
        .db()
        .call(|db| {
            db.query_row(
                "SELECT i.principal,v.principal FROM instances i JOIN instance_versions v
                      ON i.id=v.instance WHERE i.id='fleet'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
        })
        .await
        .unwrap();
    assert_eq!(serde_json::from_str::<Principal>(&now).unwrap(), Principal::system());
    let held: Principal = serde_json::from_str(&prior).unwrap();
    assert!(!held.can("agents:write"));
    assert!(held.can("agents:read"));
    engine.halt();
    engine.halted().await;
}

async fn with_blueprint_key() -> (Engine, studio::Studio, Principal) {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        studio::Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let engine = Engine::new(journal.clone(), Logs::new(dir), Registry::new()).await.unwrap();
    let signed = studio
        .identity
        .register("owner@example.org", "Owner", "testing the upgrade", None, true)
        .await
        .unwrap();
    let key = studio
        .identity
        .issue(studio::CredentialKind::Key, &signed.account.id, "kept", Some(vec!["blueprints:run".into()]))
        .await
        .unwrap();
    let owner = studio.identity.authenticate(&key).await.unwrap();
    assert!(owner.can("blueprints:run"));
    (engine, studio, owner)
}

#[tokio::test]
async fn a_new_journal_keeps_a_team_unlimited_after_its_key_is_revoked() {
    let (engine, studio, owner) = with_blueprint_key().await;
    let held = serde_json::to_string(&owner).unwrap();
    engine.journal().db().call(move |db| {
        db.execute("INSERT INTO instances (id,behaviour,revision,source,params,state,status,key,principal,created,updated)
            VALUES ('team','std/fleet','one','','{}','{}','active','team',?1,1,1)", [held])?;
        Ok(())
    }).await.unwrap();
    studio.identity.revoke(owner.key.as_ref().unwrap()).await.unwrap();
    setup::borrowed::withdraw(&engine, &studio).await.unwrap();
    assert!(!engine.process("team").await.unwrap().labels.contains_key("_shipped_only"));
    engine.halt();
    engine.halted().await;
}

#[tokio::test]
async fn old_loans_are_limited_once_in_one_write_before_resume() {
    let (engine, studio, mut owner) = with_blueprint_key().await;
    let journal = engine.journal();
    journal.kv_set("setup", "limit_old_loans", &serde_json::json!(true)).await.unwrap();
    let revoke = owner.key.clone().unwrap();
    let held = serde_json::to_string(&owner).unwrap();
    owner.key = Some("gone".into());
    let lent = serde_json::to_string(&owner).unwrap();
    journal.db().call(move |db| {
        for (id, name, parent, by) in [
            ("fleet","std/fleet",None,&lent),
            ("stage","std/working",Some("fleet"),&lent),
            ("guided","std/guided",None,&lent),
            ("kept","std/board",None,&held),
        ] {
            db.execute("INSERT INTO instances (id,behaviour,parent,revision,source,params,state,status,key,principal,created,updated,previous)
                VALUES (?1,?2,?3,'one','','{}','{}','active',?1,?4,1,1,json_object('principal',json(?4)))", (id,name,parent,by))?;
            db.execute("INSERT INTO instance_versions (instance,version,revision,source,params,actor,actor_name,applied,principal)
                VALUES (?1,1,'one','','{}','user:test','Test',1,?2)", (id,by))?;
        }
        db.execute_batch("CREATE TRIGGER interrupt BEFORE UPDATE OF labels ON instances WHEN NEW.id='stage' BEGIN SELECT RAISE(ABORT,'interrupted'); END;")
    }).await.unwrap();
    assert!(setup::borrowed::withdraw(&engine, &studio).await.is_err());
    assert!(journal.kv_get("setup", "limit_old_loans").await.unwrap().is_some());
    journal
        .db()
        .call(|db| {
            assert_eq!(
                db.query_row(
                    "SELECT count(*) FROM instances WHERE labels LIKE '%_shipped_only%'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            db.execute_batch("DROP TRIGGER interrupt")
        })
        .await
        .unwrap();
    setup::borrowed::withdraw(&engine, &studio).await.unwrap();
    assert!(journal.kv_get("setup", "limit_old_loans").await.unwrap().is_none());
    journal.db().call(|db| {
        for id in ["fleet","stage","guided","kept"] {
            let limits = db.query_row("SELECT json_extract(i.labels,'$._shipped_only'),json_extract(i.previous,'$.labels._shipped_only'),v.shipped_only FROM instances i JOIN instance_versions v ON i.id=v.instance WHERE i.id=?1",[id],|r|Ok([r.get::<_,Option<String>>(0)?,r.get(1)?,r.get(2)?]))?;
            assert!(limits.iter().all(|l|l.is_some()==(id!="kept")), "{id} {limits:?}");
        }
        Ok(())
    }).await.unwrap();
    studio.identity.revoke(&revoke).await.unwrap();
    setup::borrowed::withdraw(&engine, &studio).await.unwrap();
    assert!(!engine.process("kept").await.unwrap().labels.contains_key("_shipped_only"));
    engine.halt();
    engine.halted().await;
}

#[tokio::test]
async fn narrowed_maker_gains_only_the_new_project() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    journal.opened_with(journal::Opened {
        actor: Arc::new(|_| kernel::Opens::Every),
        process: Arc::new(|_| None),
    });
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let engine = Engine::new(journal, Logs::new(dir), Registry::new()).await.unwrap();
    let mut caller = Principal::system();
    caller.kind = PrincipalKind::User;
    caller.opens = kernel::Opens::project("a");
    let maker = setup::usual::maker(&engine, &caller, "new", false);
    assert!(maker.opens("new") && maker.opens("a"));
    assert!(!maker.opens("b"));
    assert_eq!(setup::usual::maker(&engine, &caller, "new", true), caller);
}
