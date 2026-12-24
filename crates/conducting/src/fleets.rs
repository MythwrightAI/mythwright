//! Check only the children of each fleet's own arrangement. Two fleets
//! over one board use the same keys, but each has its own parent.

use behaviour::ActionSpec;
use kernel::{BoxFut, Principal, Result};
use runner::{ActionCx, ActionResult, Engine, InstanceStatus, ProcessFilter, ProcessInfo, Registry};
use serde_json::{Value, json};

use crate::{Conducting, actions::failed, answer::named, take_up::KEPT, unsaid::Speaks};

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new("conductor.restore", "Check the project's fleets, report missing stages and pools and apply the affected fleets again as they stand.")
            .output("restored", "the fleets applied again")
            .idempotent(),
        move |cx, _| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let Some(project) = cx.project() else { return Ok(json!({"restored":[]})) };
                let restored = it.check_fleets(&cx, project, &me.id).await.map_err(failed)?;
                Ok(json!({"restored":restored}))
            })
        },
    );
}

async fn children(engine: &Engine, parent: &str, live_only: bool) -> Result<Vec<ProcessInfo>> {
    engine
        .processes(ProcessFilter {
            parent: Some(parent.into()),
            live_only,
            limit: i64::MAX as usize,
            ..Default::default()
        })
        .await
}

// The last successful arrangement kept the ids of the stages it took.
// The table may already have changed again. A row being taken away or
// changed to another kind of stage must not start a repair.
async fn missing(engine: &Engine, fleet: &ProcessInfo) -> Result<Option<(String, String)>> {
    let under = children(engine, &fleet.id, true).await?;
    let Some(arranged) = under.iter().find(|one| one.key == "arrangement") else {
        return lost(engine, &fleet.id, &["arrangement".into()]).await;
    };
    if arranged.status != InstanceStatus::Active {
        return Ok(None);
    }
    let parts = children(engine, &arranged.id, true).await?;
    for id in
        arranged.state.get("stages").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str)
    {
        let pool = format!("pool-{id}");
        if !parts.iter().any(|part| part.key == pool) {
            return lost(engine, &arranged.id, &[pool]).await;
        }
        let stages = ["working", "reviewing", "planning"].map(|kind| format!("{kind}-{id}"));
        if !parts.iter().any(|part| stages.contains(&part.key)) {
            return lost(engine, &arranged.id, &stages).await;
        }
    }
    Ok(None)
}

// A repeated look at the same loss says it once. Another loss after
// repair has a different instance id, even under the same key.
async fn lost(engine: &Engine, parent: &str, keys: &[String]) -> Result<Option<(String, String)>> {
    let all = children(engine, parent, false).await?;
    let mut found = all.iter().filter(|one| keys.contains(&one.key));
    if found.clone().any(|one| one.status.is_live())
        || engine.process(parent).await?.status != InstanceStatus::Active
    {
        return Ok(None);
    }
    Ok(Some(match found.next() {
        Some(one) => (one.id.clone(), format!("{} ({})", named(&one.behaviour), one.key)),
        None => (format!("{parent}/{}", keys[0]), keys.join(" or ")),
    }))
}

impl Conducting {
    async fn check_fleets(&self, cx: &ActionCx, project: &str, supervisor: &str) -> Result<Vec<String>> {
        let engine = cx.engine();
        let mut restored = Vec::new();
        if !self.there(project).await || engine.hold_of(project).is_some() {
            return Ok(restored);
        }
        let mut fleets = engine
            .processes(ProcessFilter {
                project: Some(project.into()),
                behaviour: Some(behaviours::fleet::NAME.into()),
                roots_only: true,
                live_only: true,
                limit: i64::MAX as usize,
                ..Default::default()
            })
            .await?;
        if fleets.len() > 1 {
            // Prefer the ordinary key, then the oldest instance.
            fleets.reverse();
            fleets.sort_by_key(|one| !matches!(one.key.as_str(), "std/fleet" | "fleet"));
            let keep = &fleets[0];
            let keys = fleets.iter().map(|one| one.key.as_str()).collect::<Vec<_>>().join(", ");
            let body = format!(
                "Several fleets work the same board in {project} ({keys}). Keep {} and stop the other copies.",
                keep.key
            );
            let once = format!("copies {}", keep.id);
            self.fleet_inbox(keep, &body, &once, true).await?;
        }
        for fleet in fleets {
            if fleet.status != InstanceStatus::Active || fleet.supervisor.as_deref() != Some(supervisor) {
                continue;
            }
            let Some((lost, part)) = missing(engine, &fleet).await? else { continue };
            let body = format!(
                "Fleet {} in {project} lost {part}. The conductor is applying the fleet again with its current settings.",
                fleet.key
            );
            let once = format!("missing {lost}");
            let notice = self.fleet_notice(cx, &fleet, &body, &once).await;
            if let Some(run) = engine.restore_steps(&fleet, supervisor).await? {
                // A call with unchanged arguments returns the last successful
                // result. If that left the same hole, repeat the arrangement
                // itself under its original parent and authority.
                if engine.wait_run(&run).await?.status == runner::RunStatus::Ok
                    && missing(engine, &fleet).await?.is_some_and(|(id, _)| id == lost)
                    && let Some(arranged) = children(engine, &fleet.id, true).await?.into_iter().find(|one| {
                        one.key == "arrangement" && named(&one.behaviour) == behaviours::arrangement::NAME
                    })
                {
                    let _ = engine.restore_steps(&arranged, &fleet.id).await?;
                }
                restored.push(fleet.id);
            }
            notice?;
        }
        Ok(restored)
    }

    async fn fleet_notice(&self, cx: &ActionCx, fleet: &ProcessInfo, body: &str, once: &str) -> Result<()> {
        let inbox = self.fleet_inbox(fleet, body, once, false).await;
        if let Speaks::In(channel) = self.speaks_in(cx.project()).await? {
            let own = talk::Channels::daemon("a conductor reports a missing part in its project's channel");
            let by = crate::told::said_by(cx, "");
            let key = crate::greeted::once_key(once);
            let place = talk::Place {
                said_by: Some(&by),
                about: cx.project(),
                once: Some((KEPT, &key)),
                ..Default::default()
            };
            if let Err(err) = self.channels.post_speaker(&own, &channel, body, place).await
                && err.message != talk::said::ONCE
            {
                return Err(err);
            }
        }
        inbox
    }

    async fn fleet_inbox(&self, fleet: &ProcessInfo, body: &str, once: &str, copies: bool) -> Result<()> {
        let actor = fleet.principal.actor();
        let to = if !copies && self.identity.holder(&actor).await?.is_some() {
            Some(actor)
        } else {
            self.identity.owner().await?
        };
        let Some(to) = to else { return Ok(()) };
        let telling = talk::telling::Telling {
            to: vec![to],
            says: body.into(),
            why: if copies { "fleets" } else { "missing" }.into(),
            about: fleet.id.clone(),
            place: fleet.id.clone(),
            said_by: format!("once conductor {once}"),
            parts: Vec::new(),
            agent: String::new(),
            notice: None,
            // Told as the card was written, before the daemon's own lines named their kind; giving it one of its own is
            // left to a card of its own, since a new kind is a choice people make whether to be told.
            kind: String::new(),
        };
        self.channels.tell(&Principal::system(), telling).await?;
        Ok(())
    }
}
