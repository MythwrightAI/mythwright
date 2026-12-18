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

/// How far back its page looks for that, among what its journal says of it.
const LOOKED: usize = 200;

/// What whoever turned it on is told, and its page says.
pub fn sentence(name: &str) -> String {
    format!(
        "\"{name}\" was paused for longer than the factory keeps what was said, so its rows of that time are \
         possibly incomplete: what was said before the oldest event still kept was not filled"
    )
}

/// Whether the fill of the pipeline `row`, about to be turned on, may have lost what was said while it was paused;
/// and if so, said, as `by`.
pub async fn noticed(
    engine: &Engine,
    project: &str,
    (row, name): (&str, &str),
    by: &Principal,
) -> Option<String> {
    let key = format!("fill-{row}");
    let filter = runner::ProcessFilter {
        project: Some(project.to_string()),
        behaviour: Some(super::ENGINE.into()),
        live_only: true,
        limit: 1000,
        ..Default::default()
    };
    let fills = engine.processes(filter).await.ok()?;
    let fill = fills.iter().find(|one| one.key == key)?;
    if !engine.possibly_missed(&fill.id).await {
        return None;
    }
    let said = sentence(name);
    let source = Source { actor: Some(by.actor()), ..Source::default() };
    let data = json!({ "project": project, "pipeline": name, "row": row, "instance": fill.id, "said": said });
    let _ = engine.journal().of(Some(project)).emit(INCOMPLETE, source, data).await;
    Some(said)
}

/// The last time the pipeline `row` came on possibly incomplete, as its page says it: when, and the sentence.
pub async fn shown(engine: &Engine, project: &str, row: &str) -> Value {
    let query =
        EventQuery { topics: INCOMPLETE.into(), newest_first: true, limit: LOOKED, ..EventQuery::default() };
    let said = engine.journal().of(Some(project)).read(query).await.unwrap_or_default();
    match said.iter().find(|event| event.data["row"] == row) {
        Some(event) => json!({ "at": event.ts, "said": event.data["said"] }),
        None => Value::Null,
    }
}
