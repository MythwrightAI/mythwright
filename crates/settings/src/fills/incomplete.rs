//! A pipeline turned on after a pause longer than its journal keeps what was said (card 1637): a journal takes out
//! events older than its days, keeping its newest whatever their age, and asks nothing of a paused handler's place.
//! Turned on with its place behind what was taken, it fills what is left and says that its rows are possibly
//! incomplete: to whoever turned it on, in the answer, and on its page from then, by an event of its own. Never how
//! many: what a journal says it took counts what was there as it was opened, and numbers have gaps.

use journal::EventQuery;
use kernel::{Principal, Source};
use runner::Engine;
use serde_json::{Value, json};

/// Said as a pipeline is turned on whose fill may have lost what was said while it was paused.
pub const INCOMPLETE: &str = "project.fill.incomplete";

/// What whoever turned it on is told, and its page says.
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

/// Why what was said while a pipeline was paused may not all be filled as it is turned on.
pub enum Missed {
    /// Its fill's place is behind what the journal took out: that fill, by its id.
    Behind(String),
    /// Nothing filled it while it was paused, as an earlier version left it.
    Unkept,
}

/// Whether what was said while the pipeline `row`, about to be turned on, was paused may not all be filled: asked
/// before it is turned on, since its place moves once it is. Nothing is said here: only once it is on ([`said`]).
pub async fn missed(engine: &Engine, project: &str, row: &str) -> Option<Missed> {
    match filling(engine, project, row).await {
        Some(fill) => engine.possibly_missed(&fill).await.then_some(Missed::Behind(fill)),
        None => Some(Missed::Unkept),
    }
}

/// Says, as `by`, why the pipeline `row` called `name`, now on, may be incomplete, under the process that fills it,
/// which its page reads it by; and gives back what to tell them. Nothing where nothing fills it now (a pipeline of
/// a file, or of a table kept to its days, has none to say it of).
pub async fn said(
    engine: &Engine,
    project: &str,
    (row, name): (&str, &str),
    missed: Missed,
    by: &Principal,
) -> Option<String> {
    let (fill, said) = match missed {
        Missed::Behind(fill) => (fill, sentence(name)),
        Missed::Unkept => (filling(engine, project, row).await?, unkept(name)),
    };
    let source = Source { actor: Some(by.actor()), instance: Some(fill.clone()), ..Source::default() };
    let data = json!({ "project": project, "pipeline": name, "row": row, "instance": fill, "said": said });
    // Not said is not lost to whoever turned it on: they are told it in the answer all the same.
    let _ = engine.journal().of(Some(project)).emit(INCOMPLETE, source, data).await;
    Some(said)
}

/// The live process that fills the pipeline `row` of `project`.
async fn filling(engine: &Engine, project: &str, row: &str) -> Option<String> {
    let key = format!("fill-{row}");
    let filter = runner::ProcessFilter {
        project: Some(project.to_string()),
        behaviour: Some(super::ENGINE.into()),
        live_only: true,
        limit: 1000,
        ..Default::default()
    };
    let fills = engine.processes(filter).await.ok()?;
    fills.into_iter().find(|one| one.key == key).map(|one| one.id)
}

/// The last time the pipeline filled by `fill` came on possibly incomplete, as its page says it: when, and the
/// sentence. Read by that process, along the index of the topic, so no other pipeline's notices come before it.
pub async fn shown(engine: &Engine, project: &str, fill: Option<&str>) -> Value {
    let Some(fill) = fill else { return Value::Null };
    let query = EventQuery {
        topics: INCOMPLETE.into(),
        process: Some(fill.to_string()),
        newest_first: true,
        limit: 1,
        ..EventQuery::default()
    };
    let said = engine.journal().of(Some(project)).read(query).await.unwrap_or_default();
    match said.first() {
        Some(event) => json!({ "at": event.ts, "said": event.data["said"] }),
        None => Value::Null,
    }
}
