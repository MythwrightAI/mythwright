//! What a start takes up for the conductors, last before the door opens:
//! when conductors first ran here, kept once ever; the factory's
//! conductor's own channel made (`greeted`); the answer installed; and the
//! factory's conductor applied, not waited for. What it then does
//! (each project's conductor, the sweeps) is its runs', as the factory runs.

use behaviours::conducts::KEY;
use journal::Journal;
use kernel::{Principal, Result};
use runner::{Apply, Engine};
use serde_json::json;

use crate::Conducting;

/// Where what is kept once ever is kept, in the factory's own journal.
pub const KEPT: &str = "conductor";
/// Whether the factory was new when conductors first ran: `new`, where
/// that start made its owner, else `before`.
pub const BORN: &str = "born";
/// When conductors first ran here: what failed with nothing looking after
/// it from then is read and decided, and what failed before never is.
pub const SINCE: &str = "since";

/// Takes up the conductors, as the start that read the time `since` before
/// anything was taken up, and that made the factory's owner where `made`.
/// What keeps the answer by what is said from now, for as long as the
/// daemon runs, is put among the start's `tasks` the moment it is begun:
/// a step after it may fail, and the start then ends it.
pub async fn take_up(
    conducting: &Conducting,
    engine: &Engine,
    journal: &Journal,
    (made, since): (bool, i64),
    tasks: &mut Vec<tokio::task::AbortHandle>,
) -> Result<()> {
    if journal.kv_get(KEPT, BORN).await?.is_none() {
        journal.kv_set(KEPT, BORN, &json!(if made { "new" } else { "before" })).await?;
    }
    if journal.kv_get(KEPT, SINCE).await?.is_none() {
        journal.kv_set(KEPT, SINCE, &json!(since)).await?;
    }
    if let Some(kept) = self::since(journal).await {
        let _ = conducting.since.set(kept);
    }
    if let Some(born) = journal.kv_get(KEPT, BORN).await?.and_then(|born| born.as_str().map(str::to_string)) {
        let _ = conducting.born.set(born);
    }
    // The factory's conductor's own channel, made as the owner before the factory's conductor runs to speak in it.
    // One that cannot be made is no reason for the daemon not to start: it is made at the next, and until then
    // nothing is said there.
    if conducting.greeting.get().is_some() {
        let _ = conducting.make_own().await;
    }
    // What the factory's conductor reads of what it owes is in place: a run of it taken up before this goes on.
    conducting.taken.cancel();
    // What is said from here is followed, and what the rows say now is read after: nothing falls between.
    let after = journal.now();
    conducting.named().await?;
    for one in crate::answer::live(engine).await? {
        conducting.answer.set(one.project.as_deref(), &one.id);
        // Each project's conductor has the factory's bot's place in its channels, from before as from now.
        if let Some(project) = one.project.as_deref() {
            conducting.channels.hand_over(project).await?;
        }
    }
    // And what keeps each place's runs, applied again as what it is applied with changes.
    let runs_kept = crate::kept::follow(conducting.clone(), engine.clone(), journal.clone(), after.clone());
    let answered = crate::answer::follow(conducting.clone(), engine.clone(), journal.clone(), after);
    let kept = tokio::spawn(async move {
        tokio::join!(answered, runs_kept);
    });
    tasks.push(kept.abort_handle());
    engine.set_supervisors(conducting.answer.clone());
    factorys(engine, conducting).await?;
    Ok(())
}

/// Applies the factory's conductor, as itself and looked after by nobody:
/// found where it runs, applied with its settings as they stand.
pub async fn factorys(engine: &Engine, conducting: &Conducting) -> Result<runner::Applied> {
    let mut apply = Apply::new(conducting.blueprint(), Principal::conductor(None));
    apply.key = Some(KEY.to_string());
    apply.params.insert("project".into(), json!(""));
    let applied = engine.apply(apply).await?;
    conducting.answer.set(None, &applied.instance);
    Ok(applied)
}

/// When conductors first ran here, as it was kept; none before they have.
pub async fn since(journal: &Journal) -> Option<i64> {
    journal.kv_get(KEPT, SINCE).await.ok().flatten().and_then(|value| value.as_i64())
}
