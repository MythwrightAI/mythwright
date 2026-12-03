//! A file's rows laid down in the table its contract made (`source.load`):
//! in windows of [`WINDOW_ROWS`] rows or [`WINDOW_BYTES`] bytes, each one
//! write of the journal's (`Records::lay`) that says what it laid in the
//! same write (`project.connect.loaded`), so that a load stopped anywhere
//! goes on after the last window it finds said, and lays no row twice.
//!
//! Each row is made into its fields by the contract (`typed::contract::shape`),
//! and each value is asked of the table as its write would ask it: one
//! that does not fit is left out and said, with its row and why, and the
//! rest of the row is written. A row whose key it says already, or which
//! says none, is left out whole. Where the table is kept private nothing
//! said of the load carries a value: its counts alone.

use std::collections::HashSet;

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionCx, ActionError, ActionResult, Registry};
use journal::EventQuery;
use kernel::BoxFut;
use serde_json::{Map, Value, json};
use studio::Studio;
use studio::laid::Wanted;
use typed::contract::{self, Contract};

use crate::actions::{project_of, text};
use crate::events::LOADED;
use crate::read;

/// The most rows, and bytes of them, laid down in one write.
pub const WINDOW_ROWS: usize = 1_000;
pub const WINDOW_BYTES: usize = 4 * 1024 * 1024;
/// How many of what was left out are said each, and how many rows a run shows as added.
const MOST_LEFT: usize = 100;
const MOST_SHOWN: usize = 20;
/// The most rows of one window the table may refuse before the load fails.
const MOST_REFUSED: usize = 100;

/// What has been laid so far, from the windows said.
#[derive(Default)]
struct Laid {
    windows: u64,
    through: usize,
    added: u64,
    refused: u64,
    left: Vec<Value>,
    shown: Vec<Value>,
}

impl Laid {
    fn take(&mut self, data: &Value) {
        self.windows = self.windows.max(data["window"].as_u64().unwrap_or(0));
        self.through = self.through.max(data["through"].as_u64().unwrap_or(0) as usize);
        self.added += data["added"].as_u64().unwrap_or(0);
        self.refused += data["refused"].as_u64().unwrap_or(0);
        for one in data["left"].as_array().into_iter().flatten() {
            if self.left.len() < MOST_LEFT {
                self.left.push(one.clone());
            }
        }
        if self.shown.is_empty() {
            self.shown = data["shown"].as_array().cloned().unwrap_or_default();
        }
    }
}

/// The windows this doing of the step laid before a stop.
async fn laid_before(cx: &ActionCx, project: &str) -> Result<Laid, ActionError> {
    let mut laid = Laid::default();
    for data in said_before(cx, project, LOADED).await? {
        laid.take(&data);
    }
    Ok(laid)
}

/// What this doing of the step said of `topic` before a stop, in order:
/// found among what was said since its try began, by its run, its step
/// and its doing; nothing where it is not done again.
pub(crate) async fn said_before(
    cx: &ActionCx,
    project: &str,
    topic: &str,
) -> Result<Vec<Value>, ActionError> {
    let mut found = Vec::new();
    if !cx.again() {
        return Ok(found);
    }
    let journal = cx.engine().journal().said_of(Some(project));
    let mut after = match cx.began_at().await {
        Some(since) => journal.place_before(since).await?,
        None => 0,
    };
    loop {
        let page = EventQuery {
            after,
            topics: topic.into(),
            run: Some(cx.run().to_string()),
            limit: 500,
            ..Default::default()
        };
        let said = journal.read(page).await?;
        for event in &said {
            let ours = event.source.step.as_deref() == Some(cx.step())
                && event.data["doing"].as_str() == Some(cx.doing())
                && event.data["instance"].as_str() == Some(cx.instance());
            if ours {
                found.push(event.data.clone());
            }
        }
        match said.last() {
            Some(last) if said.len() == 500 => after = last.seq,
            _ => return Ok(found),
        }
    }
}

/// A value as a size, near enough: what a window is held to.
fn size(cells: &Map<String, Value>) -> usize {
    cells.iter().map(|(name, value)| name.len() + value.to_string().len()).sum()
}

pub fn register(registry: &mut Registry, studio: &Studio) {
    let held = studio.clone();
    let spec = ActionSpec::new(
        "source.load",
        "Lay a file's rows down in the table its contract made, a window at a time, each one write; taken up after a stop from the last window laid.",
    )
    .idempotent()
    .required("contract", T::Object, "the contract approved")
    .required("fingerprint", T::String, "the file's, as it was read: a file changed since is not loaded")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:write")
    .output("added", "how many rows were added")
    .output("refused", "how many values or rows were left out")
    .output("left", "what was left out, each its row, field and why (the first hundred)")
    .output("shown", "the first rows added, each its id and fields")
    .output("rows", "how many rows the file has")
    .output("windows", "how many writes laid them");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = held.clone();
        Box::pin(async move { load(&studio, &cx, &args).await })
    });
}

async fn load(studio: &Studio, cx: &ActionCx, args: &kernel::Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let contract: Contract = serde_json::from_value(args.get("contract").cloned().unwrap_or_default())
        .map_err(|error| ActionError::new(format!("`contract` is no contract: {error}")))?;
    let path = contract.source.path.clone();
    let bytes = studio.projects.read_bytes(&project, &path).await?;
    if read::fingerprint(&bytes) != text(args, "fingerprint") {
        return Err(ActionError::new(format!(
            "`{path}` changed after it was read, and what was approved was made of it as it was: connect it again"
        )));
    }
    let rows = read::read(&path, &bytes).map_err(ActionError::new)?;
    let table = studio.collections.get(&project, &kernel::text::slug(&contract.fills)).await?;
    let private = table.reads.is_some() || studio.projects.takes_to_read(&project, &path).is_some();
    let mut laid = laid_before(cx, &project).await?;
    let key = contract.sync.key.clone();
    // The keys of the rows before where it goes on from, which a row after may not say again.
    let mut keys: HashSet<String> = HashSet::new();
    let shaped_of = |row: &Map<String, Value>| contract::shape(&contract, row);
    if !key.is_empty() {
        for row in &rows.rows[..laid.through.min(rows.rows.len())] {
            if let Some(value) = shaped_of(row).key {
                keys.insert(kernel::text::display(&value));
            }
        }
    }
    let mut at = laid.through;
    while at < rows.rows.len() {
        let window = laid.windows + 1;
        let (mut wanted, mut numbers, mut left) = (Vec::new(), Vec::new(), Vec::new());
        let mut bytes = 0usize;
        let mut refused = 0u64;
        while at < rows.rows.len() && wanted.len() < WINDOW_ROWS && bytes < WINDOW_BYTES {
            let n = at + 1;
            let mut shaped = shaped_of(&rows.rows[at]);
            at += 1;
            for one in std::mem::take(&mut shaped.refused) {
                refused += 1;
                left.push(json!({ "row": n, "field": one.field, "why": one.why }));
            }
            if !shaped.none.is_empty() {
                refused += 1;
                left.push(json!({ "row": n, "field": "", "why": shaped.none }));
                continue;
            }
            if let Some(value) = &shaped.key
                && !keys.insert(kernel::text::display(value))
            {
                refused += 1;
                let why = format!("its `{key}` is said by a row before it, and a row is known by it");
                left.push(json!({ "row": n, "field": key, "why": why }));
                continue;
            }
            let mut cells = Map::new();
            for (name, value) in shaped.fields {
                let Some(field) = table.field(&name) else { continue };
                match typed::fields::fits(&table, field, value) {
                    Ok(value) => {
                        cells.insert(name, value);
                    }
                    Err(error) => {
                        refused += 1;
                        left.push(json!({ "row": n, "field": name, "why": error.message }));
                    }
                }
            }
            bytes += size(&cells);
            wanted.push(Wanted::Add { table: table.name.clone(), cells });
            numbers.push(n);
        }
        // A row the table refuses as a whole is left out, and the rest laid.
        let mut refusals = 0;
        let added = loop {
            let mut data = json!({
                "project": project, "instance": cx.instance(), "table": table.name, "window": window,
                "through": at, "added": wanted.len(), "refused": refused + refusals as u64, "doing": cx.doing(),
            });
            if !private {
                data["left"] = json!(left.iter().take(MOST_LEFT).collect::<Vec<_>>());
            }
            // The first rows of a table made for them are its first numbers, said with the write that adds them.
            if window == 1 && !private {
                let first = wanted.iter().take(MOST_SHOWN).enumerate().filter_map(|(at, one)| match one {
                    Wanted::Add { cells, .. } => Some(json!({
                        "id": windowed::record_id(&project, &table.name, at as i64 + 1), "fields": cells,
                    })),
                    _ => None,
                });
                data["shown"] = json!(first.collect::<Vec<_>>());
            }
            let (source, said) = (cx.source(), data.clone());
            let also: studio::whole::Also = Box::new(move |writing: &mut journal::Writing<'_>| {
                writing.say(LOADED, source, said).map(|_| ())
            });
            let through = crate::actions::for_pipeline(cx, &contract);
            match studio
                .records
                .lay(&project, wanted.clone(), (cx.principal(), Some(&through)), Some(also))
                .await
            {
                Ok(_) => break data,
                Err(studio::laid::Refused { at: Some(index), error })
                    if refusals < MOST_REFUSED && index < wanted.len() =>
                {
                    refusals += 1;
                    wanted.remove(index);
                    let n = numbers.remove(index);
                    left.push(json!({ "row": n, "field": "", "why": error.message }));
                }
                Err(refused) => {
                    return Err(ActionError::new(format!(
                        "the table `{}` refused the rows of `{path}` from row {}: {}",
                        table.name,
                        numbers.first().copied().unwrap_or(at),
                        refused.error.message
                    )));
                }
            }
        };
        laid.take(&added);
    }
    Ok(json!({
        "added": laid.added, "refused": laid.refused, "left": laid.left, "shown": laid.shown,
        "rows": rows.rows.len(), "windows": laid.windows,
    }))
}
