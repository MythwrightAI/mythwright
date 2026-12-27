//! Before conductors resume, remove the authority old first steps lent
//! to fleets. A key must stand on its own even when its maker is the owner.

use deciding::setups::FLEET_SHIPS;
use kernel::{Principal, PrincipalKind, Result};
use runner::Engine;
use studio::Studio;

/// A handler can finish under an earlier version, and an interrupted
/// update can go back to its previous definition. Check those holders too.
pub async fn withdraw(engine: &Engine, studio: &Studio) -> Result<()> {
    let channels = studio.channels.clone();
    engine.on_restricted(std::sync::Arc::new(move |project, message| {
        let channels = channels.clone();
        Box::pin(async move {
            if let Ok(reader) = channels.may_write(&project, &Principal::system()).await {
                let _ = channels.post_system(&reader, &project, brand::DISPLAY, &message).await;
            }
        })
    }));
    let mut roots: Vec<_> = crate::usual::shipped(engine).into_iter().map(|row| row.behaviour).collect();
    roots.extend([crate::usual::PROJECT.to_owned(), crate::started::INTERVIEW.to_owned()]);
    roots.extend(crate::usual::RETIRED.iter().map(|name| name.to_string()));
    for journal in engine.own_journals() {
        let holders = journal
            .db()
            .call(|db| {
                let mut query = db.prepare(
                    "WITH live AS (
                    SELECT id, principal, previous FROM alive JOIN instances ON id = alive.instance
                    WHERE behaviour = ?1 OR behaviour GLOB ?1 || '@*'
                 )
                 SELECT id, principal FROM live
                 UNION SELECT id, json_extract(previous, '$.principal') FROM live WHERE json_valid(previous)
                 UNION SELECT live.id, v.principal FROM live
                    JOIN instance_versions v ON v.instance = live.id
                    JOIN under_way u ON u.instance = live.id
                    JOIN runs r ON r.id = u.run AND r.revision = v.revision",
                )?;
                let rows = query.query_map([FLEET_SHIPS], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
                })?;
                rows.collect::<std::result::Result<Vec<_>, _>>()
            })
            .await?;
        for (id, text) in holders {
            let Some(text) = text else { continue };
            let Ok(mut by) = serde_json::from_str::<Principal>(&text) else { continue };
            if by.kind == PrincipalKind::System || !by.scopes.iter().any(|scope| scope == "agents") {
                continue;
            }
            let actor = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
            if studio.identity.holder(&actor).await?.is_some_and(|now| now.can("agents:write")) {
                continue;
            }
            by.scopes.retain(|scope| scope != "agents" && scope != "agents:write");
            if !by.can("agents:read") {
                by.scopes.push("agents:read".into());
            }
            let narrowed = serde_json::json!(by).to_string();
            journal.db().call(move |db| {
                let tx = journal::whole(db)?;
                let args = [&id, &text, &narrowed];
                tx.execute("UPDATE instances SET principal = ?3 WHERE id = ?1 AND principal = ?2", args)?;
                tx.execute("UPDATE instances SET previous = json_set(previous, '$.principal', json(?3))
                            WHERE id = ?1 AND json_valid(previous) AND json_extract(previous, '$.principal') = ?2", args)?;
                tx.execute("UPDATE instance_versions SET principal = ?3 WHERE instance = ?1 AND principal = ?2", args)?;
                tx.commit()
            }).await?;
        }
        limit_old(&journal, studio, &roots).await?;
    }
    Ok(())
}

/// Only at the upgrade. A later loss of rights is not evidence of a loan.
/// No conductor runs during this pass. Resolve holders outside the database
/// thread, then change the whole journal and its marker in one transaction.
async fn limit_old(journal: &journal::Journal, studio: &Studio, roots: &[String]) -> Result<()> {
    if journal.kv_get("setup", "limited_loans").await?.is_some() {
        return Ok(());
    }
    let names = serde_json::json!(roots).to_string();
    let rows = journal.db().call(move |db| {
        let mut query = db.prepare(
            "WITH RECURSIVE tree(id) AS (
                SELECT i.id FROM alive a JOIN instances i ON a.instance=i.id
                WHERE substr(i.behaviour,1,instr(i.behaviour || '@','@')-1) IN (SELECT value FROM json_each(?1))
                UNION SELECT i.id FROM tree t JOIN instances i ON i.parent=t.id JOIN alive a ON a.instance=i.id
             )
             SELECT i.id,0,i.principal FROM tree JOIN instances i USING(id)
             UNION ALL SELECT i.id,-1,json_extract(i.previous,'$.principal') FROM tree JOIN instances i USING(id)
                WHERE json_valid(i.previous)
             UNION ALL SELECT v.instance,v.version,v.principal FROM tree JOIN instance_versions v ON v.instance=tree.id")?;
        query.query_map([names],|r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,Option<String>>(2)?)))?.collect::<std::result::Result<Vec<_>,_>>()
    }).await?;
    let mut checked = std::collections::HashMap::new();
    let mut limited = Vec::new();
    for (id, version, text) in rows {
        let Some(text) = text else { continue };
        let by: Principal = serde_json::from_str(&text)
            .map_err(|_| kernel::Error::invalid(format!("Cannot read the holder of process {id}")))?;
        if by.kind == PrincipalKind::System || !by.can("blueprints:run") {
            continue;
        }
        let actor = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
        let held = if let Some(held) = checked.get(&actor) {
            *held
        } else {
            let held = studio.identity.holder(&actor).await?.is_some_and(|p| p.can("blueprints:run"));
            checked.insert(actor, held);
            held
        };
        if !held {
            limited.push((id, version));
        }
    }
    let limited = serde_json::json!(limited).to_string();
    journal.db().call(move |db|{
        let tx=journal::whole(db)?;
        if tx.execute("INSERT OR IGNORE INTO kv(namespace,key,value) VALUES('setup','limited_loans','true')",[])?==0 {
            return tx.commit();
        }
        tx.execute("WITH RECURSIVE tree(id) AS (
            SELECT json_extract(value,'$[0]') FROM json_each(?1) WHERE json_extract(value,'$[1]')=0
            UNION SELECT i.id FROM tree t JOIN instances i ON i.parent=t.id JOIN alive a ON a.instance=i.id)
            UPDATE instances SET labels=json_insert(labels,'$._shipped_only','true')
            WHERE id IN tree", [&limited])?;
        tx.execute("UPDATE instances SET previous=json_insert(previous,'$.labels._shipped_only','true')
            WHERE json_valid(previous) AND (id IN (SELECT json_extract(value,'$[0]') FROM json_each(?1)
                WHERE json_extract(value,'$[1]')=-1) OR (json_extract(previous,'$.principal') IS NULL
                AND json_extract(labels,'$._shipped_only') IS NOT NULL))", [&limited])?;
        tx.execute("UPDATE instance_versions SET shipped_only='true' WHERE shipped_only IS NULL
            AND (instance,version) IN (SELECT json_extract(value,'$[0]'),json_extract(value,'$[1]') FROM json_each(?1))", [&limited])?;
        tx.commit()
    }).await
}
