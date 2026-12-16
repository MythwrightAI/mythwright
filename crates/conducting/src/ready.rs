//! What checks a card that went past a gate of a project (`std/ready`, or the
//! blueprint a gate's row names in `ready`): each project's conductor
//! applies each such blueprint the project's gates name, as itself and looked
//! after by it (`ready.keep`), while the project has a row that guards a
//! column, and stops one no row names any more. What it checks and what it
//! does are that blueprint and the rows' cells, never this.
//!
//! This is safety, not policy: running something as the conductor is a grant
//! of the conductor's authority (decision 0024), so only an installed
//! conductor grants it, to its own project's checker alone, holding beside
//! the conductor's own only what putting a card back takes
//! (`kernel::principal::CHECKING_SCOPES`). Which blueprint is a cell, and
//! naming one takes applying any (`blueprints:run`).

use behaviour::ActionSpec;
use kernel::{BoxFut, Principal, Result};
use runner::{ActionResult, Apply, Engine, Registry};
use serde_json::json;

use crate::Conducting;
use crate::actions::failed;

/// What the key each checker is applied under begins with: `ready-` and its name.
pub const KEY: &str = "ready-";

/// The key `checker` is applied under at the top of its project.
pub fn key_of(checker: &str) -> String {
    let bare = checker.split('@').next().unwrap_or(checker);
    format!("{KEY}{}", bare.replace(['/', ':'], "-"))
}

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "ready.keep",
            "Have the conductor asking check the cards that go past its project's gates: each blueprint the gates' \
             rows name in `ready` (`std/ready` where one names none) applied as it and looked after by it, while a row \
             guards a column; one no row names any more is stopped.",
        )
        .output("instances", "the processes that check, one for each blueprint named")
        .output("stopped", "how many were stopped, no row naming them any more")
        .idempotent(),
        move |cx, _| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let Some(project) = cx.project().map(str::to_string) else {
                    return Ok(json!({ "instances": [], "stopped": 0 }));
                };
                let (instances, stopped) = keep(cx.engine(), &it, &project, &me.id).await.map_err(failed)?;
                Ok(json!({ "instances": instances, "stopped": stopped }))
            })
        },
    );
}

/// Applies each checker the gates of `project` name, as its conductor and looked after by `by`, and stops those
/// no row names any more: the instances that check, and how many were stopped.
pub async fn keep(
    engine: &Engine,
    conducting: &Conducting,
    project: &str,
    by: &str,
) -> Result<(Vec<String>, usize)> {
    let named = match conducting.there(project).await {
        true => conducting.studio.board.checkers(project).await?,
        false => Vec::new(),
    };
    let wanted: Vec<String> = named.iter().map(|checker| key_of(checker)).collect();
    let mut instances = Vec::new();
    for checker in &named {
        let mut apply = Apply::new(checker, Principal::conductor_checking(project));
        apply.key = Some(key_of(checker));
        apply.project = Some(project.to_string());
        // The daemon's own, applied by no person: under none of the project's environments.
        apply.environment = Some(String::new());
        apply.params.insert("project".into(), json!(project));
        apply.supervisor = Some(by.to_string());
        instances.push(engine.apply(apply).await?.instance);
    }
    let mut stopped = 0;
    for one in of(engine, project).await? {
        if !wanted.contains(&one.key) {
            engine.stop(&one.id).await?;
            stopped += 1;
        }
    }
    Ok((instances, stopped))
}

/// The live processes that check the cards of `project` past its gates.
pub async fn of(engine: &Engine, project: &str) -> Result<Vec<runner::ProcessInfo>> {
    let filter = runner::ProcessFilter {
        live_only: true,
        roots_only: true,
        project: Some(project.to_string()),
        limit: 1000,
        ..runner::ProcessFilter::default()
    };
    let all = engine.processes(filter).await?;
    Ok(all.into_iter().filter(|one| one.key.starts_with(KEY) && one.parent.is_none()).collect())
}
