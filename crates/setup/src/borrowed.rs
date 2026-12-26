//! Before conductors resume, remove the authority old first steps lent
//! to fleets. A key must stand on its own even when its maker is the owner.

use deciding::setups::FLEET_SHIPS;
use kernel::{Principal, PrincipalKind, Result};
use runner::Engine;
use studio::Studio;

/// A handler can finish under an earlier version, and an interrupted
/// update can go back to its previous definition. Check those holders too.
pub async fn withdraw(engine: &Engine, studio: &Studio) -> Result<()> {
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
    }
    Ok(())
}
