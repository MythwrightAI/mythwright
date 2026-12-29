//! A slot set again by what brings it up, as the daemon starts or its row changes, where it
//! has come to say otherwise of what its program may do.
//!
//! What an agent's program may do unasked (its `permission`), its wall and
//! what that shows it (`reads`, `changes`), the repository (`git`), going
//! on without the daemon (`outlives`) and the web (`web`) are what the
//! instance that brings it up was applied with: an instance of `std/agent`
//! keyed by its name, which a fleet's `std/role` calls with a row of the
//! project's `agents`, and which a person's change of an agent added by
//! hand applies again. Its turns are started as its slot says.
//!
//! A slot is written by whatever ensures it, and a `call` of a child with
//! the params it already has runs nothing. So a slot something else wrote
//! over stays as that wrote it, while its row, its role and its own
//! instance all say otherwise, and nothing that runs looks again: an
//! earlier build's tree left alive beside the fleet's (an arrangement that
//! had failed, whose roles had not stopped) was applied once more as that
//! build started, and set a worker whose row said `full` back to `edit`,
//! with nothing shown to it but its work. Its turns were refused every
//! command from then on.
//!
//! So each start reads, for every agent an instance of `std/agent` holds,
//! what that instance's params would make of its slot ([`Agents::would_be`],
//! held as `agent.ensure` holds it, but for the turn at choosing: nothing is
//! written, and that turn is had by every card given out meanwhile, behind
//! each of which a start waited, 447 s of one, card 862), and where that differs from the slot
//! in any of these, applies the instance again as it is, as whoever applied
//! it: its steps run, the slot is what they say, and that it was is said
//! (`agent.slot.set_again`). One that cannot be applied again is left as it
//! is, and that is said too.

use agents::{Agents, SlotSpec};
use journal::Journal;
use kernel::{Fields, Source};
use runner::{Engine, ProcessFilter, ProcessInfo};
use serde_json::{Value, json};

use crate::byhand::TEXT;

/// Sets every slot that has come to differ from what brings it up again
/// by that. Asked as the daemon starts, once what was running has been
/// taken up and the agents are up.
pub async fn take_up(engine: &Engine, agents: &Agents, journal: &Journal, studio: &studio::Studio) {
    let live = ProcessFilter { live_only: true, limit: 100_000, ..ProcessFilter::default() };
    let Ok(mut instances) = engine.processes(live.clone()).await else { return };
    // A previous daemon may have saved the row but never reached its role.
    // Have the arrangement read its tables under its own authority. Never
    // copy raw cells into a slot or replay stale child settings afterwards.
    let mut refreshed = false;
    for arrangement in instances.iter().filter(|one| is(one, behaviours::arrangement::NAME)) {
        let holder = engine.holder_now(arrangement);
        if needs_refresh(studio, &instances, arrangement, &holder).await {
            let again = engine.apply_again(&arrangement.id, holder, true, false).await;
            let _ = outcome(engine, again).await;
            refreshed = true;
        }
    }
    if refreshed {
        let Ok(now) = engine.processes(live).await else { return };
        instances = now;
    }
    reconcile(engine, agents, journal, &instances, None).await;
}

fn is(instance: &ProcessInfo, name: &str) -> bool {
    instance.behaviour.split('@').next() == Some(name)
}

async fn needs_refresh(
    studio: &studio::Studio,
    instances: &[ProcessInfo],
    arrangement: &ProcessInfo,
    holder: &kernel::Principal,
) -> bool {
    let Some(project) = arrangement.project.as_deref() else { return false };
    // Older working stages never look for cards whose worker went away, and
    // no older stage finds a card that was due as its role emptied, where
    // somebody was back at once. Reapply their arrangement so that its own
    // rows and grants survive.
    let looks_since = [
        (behaviours::working::NAME, 27),
        (behaviours::reviewing::NAME, 24),
        (behaviours::planning::NAME, 10),
    ];
    let older = |one: &ProcessInfo| {
        let version = one.behaviour.rsplit_once('@').and_then(|(_, version)| version.parse::<u32>().ok());
        looks_since
            .iter()
            .any(|(name, since)| is(one, name) && version.is_some_and(|version| version < *since))
    };
    if instances.iter().any(|one| one.parent.as_ref() == Some(&arrangement.id) && older(one)) {
        return true;
    }
    for role in instances
        .iter()
        .filter(|one| one.parent.as_ref() == Some(&arrangement.id) && is(one, behaviours::role::NAME))
    {
        let Some(id) = role.key.strip_prefix("role-") else { continue };
        let Ok(row) = studio.records.get(id, holder).await else { continue };
        if row.project != project || row.collection != "agents" {
            continue;
        }
        // Leave defaults and the interpretation of empty cells to the
        // arrangement. An explicit value is handed through unchanged.
        for field in [
            "commands",
            "permission",
            "adapter",
            "model",
            "steps",
            "web",
            "outlives",
            "git",
            "wall",
            "reads",
            "changes",
        ] {
            if let Some(value) = row.data.get(field)
                && !value.is_null()
                && value != ""
                && role.params.get(field) != Some(value)
            {
                return true;
            }
        }
    }
    false
}

/// A role changing its count can call an existing agent with identical
/// settings. Its call then does no work even if somebody edited the slot.
/// Check only this row's children, under their own original principals.
pub async fn written(engine: &Engine, agents: &Agents, journal: &Journal, project: &str, id: &str) -> bool {
    let live = ProcessFilter {
        project: Some(project.into()),
        live_only: true,
        limit: 100_000,
        ..Default::default()
    };
    let Ok(instances) = engine.processes(live).await else { return false };
    let key = format!("role-{id}");
    let Some(role) = instances.iter().find(|one| {
        one.key == key
            && is(one, behaviours::role::NAME)
            && instances.iter().any(|parent| {
                Some(&parent.id) == one.parent.as_ref() && is(parent, behaviours::arrangement::NAME)
            })
    }) else {
        return true;
    };
    reconcile(engine, agents, journal, &instances, Some(role)).await
}

async fn reconcile(
    engine: &Engine,
    agents: &Agents,
    journal: &Journal,
    instances: &[ProcessInfo],
    role: Option<&ProcessInfo>,
) -> bool {
    let mut taken = true;
    // Each applied again before any is waited for: their runs go on side by side, and a start waits for
    // the longest of them, not for them one after another (card 862).
    let mut applied = Vec::new();
    for (name, instance) in bringing(instances) {
        if role.is_some_and(|role| instance.parent.as_ref() != Some(&role.id)) {
            continue;
        }
        let Ok(Some(slot)) = agents.find(&name).await else { continue };
        if slot.external() || !slot.active || slot.leaving {
            continue;
        }
        let spec = spec_of(&name, &instance.params);
        let holder = engine.holder_now(&instance);
        let Ok(Some(would)) = agents.would_be(spec, &holder).await else {
            taken = false;
            continue;
        };
        let differs = Agents::program_changes(&slot, &would);
        if differs.is_empty() {
            continue;
        }
        let again = engine.apply_again(&instance.id, holder, true, false).await;
        applied.push((name, instance, slot, differs, again));
    }
    for (name, instance, slot, differs, again) in applied {
        let run = outcome(engine, again).await;
        let mut data = json!({ "slot": name, "instance": instance.id, "differed": differs });
        if let Some(project) = &slot.project {
            data["project"] = json!(project);
        }
        taken &= matches!(run.as_deref(), Ok("ok"));
        if let Some(row) = role.and_then(|role| role.key.strip_prefix("role-")) {
            data["row"] = json!(row);
        }
        match run {
            Ok(status) => data["run"] = json!(status),
            Err(why) => data["error"] = json!(why.message),
        }
        let _ = journal.emit("agent.slot.set_again", Source::process(&instance.id), data).await;
    }
    taken
}

/// Each agent an instance of the text agents are set up by holds, with
/// that instance: the one keyed by the agent's name. An agent two such
/// instances hold is left to them, as nothing here can say which is right.
fn bringing(instances: &[ProcessInfo]) -> Vec<(String, ProcessInfo)> {
    let mut found: Vec<(String, ProcessInfo)> = Vec::new();
    let mut twice: Vec<String> = Vec::new();
    for one in instances {
        if one.behaviour.split('@').next() != Some(TEXT) {
            continue;
        }
        if !one.holds.iter().any(|hold| hold.strip_prefix("agent:") == Some(one.key.as_str())) {
            continue;
        }
        if found.iter().any(|(name, _)| *name == one.key) {
            twice.push(one.key.clone());
        }
        found.push((one.key.clone(), one.clone()));
    }
    found.retain(|(name, _)| !twice.contains(name));
    found
}

/// What the text's params say of what an agent's program may do, as the
/// slot's settings: what they leave unsaid is as it was.
fn spec_of(name: &str, params: &Fields) -> SlotSpec {
    let text = |key: &str| params.get(key).and_then(Value::as_str).filter(|said| !said.is_empty());
    let on = |key: &str| match text(key) {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    let list = |key: &str| {
        params.get(key).and_then(Value::as_array).map(|list| list.iter().map(kernel::text::display).collect())
    };
    SlotSpec {
        name: name.to_string(),
        adapter: text("adapter").map(str::to_string),
        model: params.get("model").and_then(Value::as_str).map(str::to_string),
        steps: on("steps"),
        permission_mode: text("permission").map(str::to_string),
        wall: on("wall"),
        reads: list("reads"),
        changes: list("changes"),
        git: text("git").map(str::to_string),
        outlives: on("outlives"),
        web: on("web"),
        commands: list("commands"),
        ..SlotSpec::default()
    }
}

async fn outcome(engine: &Engine, again: kernel::Result<runner::Applied>) -> kernel::Result<String> {
    match again {
        Ok(again) => match again.run {
            Some(run) => engine.wait_run(&run).await.map(|run| run.status.as_str().to_string()),
            None => Ok("unchanged".to_string()),
        },
        Err(why) => Err(why),
    }
}
