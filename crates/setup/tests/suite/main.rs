//! Recorded authority checked before the runner takes up a live instance.
use journal::{Db, Journal, Logs};
use kernel::{ManualClock, Principal, PrincipalKind};
use runner::{Engine, Registry};
use std::path::PathBuf;
use std::sync::Arc;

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
