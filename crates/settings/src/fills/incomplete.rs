//! A pipeline turned on whose rows of the time it was paused may be incomplete (card 1637). Its fill's place is
//! behind what the journal took out (a journal takes out events older than its days, keeping its newest whatever
//! their age, and asks nothing of a paused handler's place); or nothing filled it while it was paused, as an earlier
//! version left it, which kept no place. What it is told is worked out before it is turned on, since its place moves
//! once it is, and said in the `record.updated` of the write that turns it on (`SAID`, beside what changed): with
//! the switch, or not at all, and read from the row's history from then. Never how many: what a journal says it took counts what was there
//! as it was opened, and numbers have gaps.

use runner::Engine;
use serde_json::{Value, json};
use studio::Studio;

/// What the `record.updated` of the write that turns a pipeline on says it was told, where it was told anything.
pub const SAID: &str = typed::contract::INCOMPLETE;

/// What whoever turns it on is told where its fill's place is behind what the journal took out.
pub fn sentence(name: &str) -> String {
    format!(
        "\"{name}\" was paused for longer than the factory keeps what was said, so its rows of that time are \
         possibly incomplete: what was said before the oldest event still kept was not filled"
    )
}

/// What a pipeline paused by an earlier version is told as it is turned on: that version stopped what filled it,
/// and so kept no place among what was said (`std/fills` 4). It fills from when it is turned on.
pub fn unkept(name: &str) -> String {
    format!(
        "\"{name}\" was paused by an earlier version, which kept no place among what was said: what was said \
         while it was paused is not filled, and it fills from now"
    )
}

/// What the pipeline `name` of `row`, about to be turned on, is to be told, where what was said while it was paused
/// may not all be filled; `of_events` where it fills from an event, and so has a fill that keeps a place.
pub async fn missed(
    engine: &Engine,
    project: &str,
    (row, name): (&str, &str),
    of_events: bool,
) -> Option<String> {
    if !of_events {
        return None;
    }
    match filling(engine, project, row).await {
        Ok(Some(fill)) => engine.possibly_missed(&fill).await.then(|| sentence(name)),
        Ok(None) => Some(unkept(name)),
        // What fills it cannot be read: that is said possibly, the side to be wrong on.
        Err(_) => Some(sentence(name)),
    }
}

/// The most live fills of a project read in one go: far more than a project has pipelines.
const MOST_FILLS: usize = 100_000;

/// The live process that fills the pipeline `row` of `project`, by its key; why not, where the project's live fills
/// could not be read whole.
async fn filling(engine: &Engine, project: &str, row: &str) -> kernel::Result<Option<String>> {
    let key = format!("fill-{row}");
    let filter = runner::ProcessFilter {
        project: Some(project.to_string()),
        behaviour: Some(super::ENGINE.into()),
        live_only: true,
        limit: MOST_FILLS,
        ..Default::default()
    };
    let fills = engine.processes(filter).await?;
    let whole = fills.len() < MOST_FILLS;
    match fills.into_iter().find(|one| one.key == key) {
        Some(fill) => Ok(Some(fill.id)),
        None if whole => Ok(None),
        None => Err(kernel::Error::unavailable("more fills than could be read at once")),
    }
}

/// What the pipeline of `row` was told as it was last turned on where its rows may be incomplete, as its page says
/// it: from the row's own history, where the switch's `record.updated` said it.
pub async fn shown(studio: &Studio, row: &str) -> Value {
    let lines = studio.collections.history(row).await.unwrap_or_default();
    let last = lines.iter().rev().find_map(|line| {
        let said = line.data.get(SAID).and_then(Value::as_str).filter(|said| !said.is_empty())?;
        Some(json!({ "at": line.ts, "said": said }))
    });
    last.unwrap_or(Value::Null)
}
