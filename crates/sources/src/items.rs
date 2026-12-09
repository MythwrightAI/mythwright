//! A round of a pipeline whose event carries a list of rows (`[source] items`, `std/fill` 4; card 951, O3): what
//! the OpenTelemetry routes say of a project, a span, a point or a log record each an item. `fill.items` shapes each
//! item by the contract's fields, refuses and counts those past [`MOST_ITEMS`], finds the rows already kept with
//! one keyed read of all the event's keys (a filter of the key's column by the list, gathered by that column's
//! index where the table is large), and writes what is added and changed as one write (`Records::lay`), which says
//! `project.fill.items` with it.
//!
//! The cap is held here, where the rows are written, and not only where the routes split a request: an event of the
//! family may also be said through `/api/emit`, in any shape up to what an event may carry.
//!
//! What is written is worked out again from the event and the table each time the step is done, as `sync.write`
//! does: a round stopped after its write finds that write said by its step, and one stopped before it finds the
//! table as it was. So a round taken up after a stop writes nothing twice.
//!
//! Where the contract says `[source] where` (card 1206), an item that does not pass is counted in `filtered` and
//! never shaped; how many is worked out again from the event each time it is asked, so no event says it.
//!
//! The items are read from the event the round's run began with, never handed to the step: a step's arguments are
//! kept with its run, and an event of a thousand items kept twice would be twice the cost of every round.

use std::collections::{HashMap, HashSet};

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Map, Value, json};
use studio::Studio;
use studio::laid::Wanted;
use studio::window::{Asked, Reading};
use typed::Collection;
use typed::contract::{self, Contract, MOST_ITEMS};

use crate::actions::project_of;
use crate::events::ITEMS;
use crate::load::said_before;

/// How many of what was left out a round says, and how many rows of each kind its diff keeps.
const MOST_LEFT: usize = 100;
const MOST_SHOWN: usize = 50;
/// The most rows the table may refuse, each alone, before the round fails.
const MOST_REFUSED: usize = 100;

fn said(value: &Value) -> bool {
    !matches!(value, Value::Null) && value.as_str().is_none_or(|text| !text.trim().is_empty())
}

fn same(a: &Value, b: &Value) -> bool {
    let quiet = |value: &Value| if said(value) { value.clone() } else { Value::Null };
    quiet(a) == quiet(b)
}

/// One item made into a row, by its place in the event (from 1).
struct Row {
    n: usize,
    key: Option<String>,
    cells: Map<String, Value>,
}

/// What a round's items came to before anything is written: the rows, and what was left out.
#[derive(Default)]
struct Shaped {
    rows: Vec<Row>,
    left: Vec<Value>,
    refused: u64,
    /// The items its `[source] where` passed over (card 1206): counted, and no row made of them.
    filtered: u64,
}

impl Shaped {
    fn leave(&mut self, n: usize, field: &str, why: impl Into<String>) {
        self.refused += 1;
        if self.left.len() < MOST_LEFT {
            self.left.push(json!({ "item": n, "field": field, "why": why.into() }));
        }
    }
}

/// Each of `items`, up to [`MOST_ITEMS`], made into a row of `table` as `contract` says: a value that does not fit
/// left out and said, an item that says no key, or a key an item before it said, left out whole. A field kept hashed is
/// hashed with `key`, the project's (card 1206, T6).
fn shaped(contract: &Contract, table: &Collection, items: &[Value], hashing: Option<&[u8]>) -> Shaped {
    let key = contract.sync.key.as_str();
    let mut out = Shaped::default();
    let mut seen: HashSet<String> = HashSet::new();
    for (at, item) in items.iter().take(MOST_ITEMS).enumerate() {
        let n = at + 1;
        let Some(item) = item.as_object() else {
            out.leave(n, "", "it is no object of named values");
            continue;
        };
        if !contract::picks(&contract.source, item) {
            out.filtered += 1;
            continue;
        }
        let made = contract::shape_keyed(contract, item, hashing);
        for one in &made.refused {
            out.leave(n, &one.field, one.why.clone());
        }
        if !made.none.is_empty() {
            out.leave(n, "", made.none);
            continue;
        }
        let mut cells = Map::new();
        for (name, value) in made.fields {
            let Some(field) = table.field(&name) else { continue };
            match typed::fields::fits(table, field, value) {
                Ok(value) => {
                    cells.insert(name, value);
                }
                Err(error) => out.leave(n, &name, error.message),
            }
        }
        let known = match key {
            "" => None,
            key => match cells.get(key).filter(|value| said(value)) {
                Some(value) => Some(kernel::text::display(value)),
                None => {
                    out.leave(n, key, format!("its `{key}`, which a row is known by, is refused"));
                    continue;
                }
            },
        };
        if let Some(known) = &known
            && !seen.insert(known.clone())
        {
            out.leave(n, key, format!("its `{key}` is said by an item before it, and a row is known by it"));
            continue;
        }
        out.rows.push(Row { n, key: known, cells });
    }
    out
}

/// The rows of `table` whose `key` says one of `keys`, by what it says: one keyed read, a window at a time, as a
/// filtered view is read (the column gathered by its index where the table is large).
async fn kept(
    studio: &Studio,
    cx: &ActionCx,
    table: &Collection,
    key: &str,
    keys: &[String],
) -> Result<HashMap<String, (String, Map<String, Value>)>, ActionError> {
    let mut found = HashMap::new();
    if keys.is_empty() {
        return Ok(found);
    }
    let view =
        json!({ "name": "keyed", "kind": "table", "filter": [{ "field": key, "is": "any", "value": keys }] });
    let mut asked =
        Asked { view: Some("keyed".into()), drafted: Some(view), limit: usize::MAX, ..Asked::default() };
    loop {
        let window = studio.records.window(&table.project, &table.name, &asked, cx.principal()).await?;
        for row in &window.rows {
            let cells = row["data"].as_object().cloned().unwrap_or_default();
            let Some(said) = cells.get(key).filter(|value| said(value)).map(kernel::text::display) else {
                continue;
            };
            let id = row["id"].as_str().unwrap_or_default().to_string();
            found.entry(said).or_insert((id, cells));
        }
        match window.after {
            Some(after) if !window.rows.is_empty() || window.short => asked.reading = Reading::After(after),
            _ => return Ok(found),
        }
    }
}

/// How many of the first [`MOST_ITEMS`] of `items` the `where` of `contract` passes over: worked out again from the
/// event wherever it is asked, so that no event says it (card 1206, the design's first assumption).
fn filtered(contract: &Contract, items: &[Value]) -> u64 {
    let passed_over =
        |item: &&Value| item.as_object().is_some_and(|item| !contract::picks(&contract.source, item));
    items.iter().take(MOST_ITEMS).filter(passed_over).count() as u64
}

/// What the round's write came to, as its event says it.
fn counted(data: &Value) -> (u64, u64, u64) {
    let count = |name: &str| data[name].as_u64().unwrap_or(0);
    (count("added"), count("changed"), count("refused"))
}

/// The key `project`'s telemetry hashes with, where `contract` keeps a field hashed: none where it keeps none, or where
/// the factory keeps no secrets (each such value then left out, and said).
async fn key_of(
    hosting: &hosting::Hosting,
    project: &str,
    contract: &Contract,
) -> Result<Option<Vec<u8>>, ActionError> {
    if !contract.fields.iter().any(|field| field.change == "hash") {
        return Ok(None);
    }
    let Ok(secrets) = hosting.secrets() else { return Ok(None) };
    let project = project.to_string();
    let key = tokio::task::spawn_blocking(move || secrets.telemetry_key(&project))
        .await
        .map_err(|_| ActionError::new("the project's key could not be read"))??;
    Ok(Some(key.into_bytes()))
}

async fn items(studio: &Studio, hosting: &hosting::Hosting, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let contract: Contract = serde_json::from_value(args.get("contract").cloned().unwrap_or_default())
        .map_err(|error| ActionError::new(format!("`contract` is no contract: {error}")))?;
    let name = contract.source.items.clone();
    if name.is_empty() {
        return Err(ActionError::new(
            "this pipeline's event is one row, and says no `[source] items`: its round is `fill.shape`",
        ));
    }
    let run = cx.engine().run(cx.run()).await?;
    let items = match run.event.get("data").and_then(|data| data.get(&name)) {
        Some(Value::Array(items)) => items.clone(),
        None | Some(Value::Null) => Vec::new(),
        Some(_) => {
            return Err(ActionError::new(format!(
                "the event's `{name}` is no list of items, and nothing is written"
            )));
        }
    };
    let over = items.len().saturating_sub(MOST_ITEMS) as u64;
    let table = studio.collections.get(&project, &kernel::text::slug(&contract.fills)).await?;
    let private = table.reads.is_some();
    // The write is one, and says so: a round stopped after it has nothing more to write.
    if let Some(data) = said_before(cx, &project, ITEMS).await?.pop() {
        let (added, changed, refused) = counted(&data);
        return Ok(json!({
            "added": added, "changed": changed, "refused": refused, "over": data["over"], "items": items.len(),
            "filtered": filtered(&contract, &items),
            "left": data["left"].as_array().cloned().unwrap_or_default(), "diff": data["diff"],
        }));
    }
    let key = key_of(hosting, &project, &contract).await?;
    let mut made = shaped(&contract, &table, &items, key.as_deref());
    let key = contract.sync.key.clone();
    let keys: Vec<String> = made.rows.iter().filter_map(|row| row.key.clone()).collect();
    let had = match key.as_str() {
        "" => HashMap::new(),
        key => kept(studio, cx, &table, key, &keys).await?,
    };
    // What each wanted write is, with what its diff says and the item it came of.
    let mut queue: Vec<(Wanted, Value, usize)> = Vec::new();
    for row in std::mem::take(&mut made.rows) {
        match row.key.as_ref().and_then(|known| had.get(known)) {
            Some((id, was)) => {
                let (mut now, mut diff) = (Map::new(), Map::new());
                for (field, value) in &row.cells {
                    let before = was.get(field).cloned().unwrap_or(Value::Null);
                    if !same(&before, value) {
                        diff.insert(field.clone(), json!({ "was": before, "now": value }));
                        now.insert(field.clone(), value.clone());
                    }
                }
                if !now.is_empty() {
                    let said = json!({ "id": id, "fields": diff });
                    queue.push((Wanted::Change { id: id.clone(), cells: now }, said, row.n));
                }
            }
            None if !contract.sync.makes => {
                made.leave(
                    row.n,
                    &key,
                    format!(
                        "no row of {key} {} is kept, and this pipeline makes none",
                        row.key.unwrap_or_default()
                    ),
                );
            }
            None => {
                let said = json!({ "fields": row.cells });
                queue.push((Wanted::Add { table: table.name.clone(), cells: row.cells }, said, row.n));
            }
        }
    }
    if queue.is_empty() {
        return Ok(json!({
            "added": 0, "changed": 0, "refused": made.refused, "over": over, "items": items.len(), "filtered": made.filtered,
            "left": if private { json!([]) } else { json!(made.left) }, "diff": { "added": [], "changed": [] },
        }));
    }
    let history = contract.sync.history && !private;
    let data = loop {
        let last = studio.collections.last_number_of(&table).await?;
        let adds = queue.iter().filter(|one| matches!(one.0, Wanted::Add { .. })).count();
        let mut data = json!({
            "project": project, "instance": cx.process(), "table": table.name, "added": adds,
            "changed": queue.len() - adds, "refused": made.refused, "over": over, "doing": cx.doing(),
        });
        if !private {
            data["left"] = json!(made.left);
        }
        if history {
            // Rows added are given the numbers after the last, in the order they are laid.
            let mut number = last;
            let added: Vec<Value> = queue
                .iter()
                .filter(|one| matches!(one.0, Wanted::Add { .. }))
                .map(|one| {
                    number += 1;
                    json!({ "id": windowed::record_id(&project, &table.name, number), "fields": one.1["fields"] })
                })
                .take(MOST_SHOWN)
                .collect();
            let changed: Vec<&Value> = queue
                .iter()
                .filter(|one| matches!(one.0, Wanted::Change { .. }))
                .map(|one| &one.1)
                .take(MOST_SHOWN)
                .collect();
            data["diff"] = json!({ "added": added, "changed": changed });
        }
        let (source, said) = (cx.source(), data.clone());
        let also: studio::whole::Also =
            Box::new(move |writing: &mut journal::Writing<'_>| writing.say(ITEMS, source, said).map(|_| ()));
        let wanted: Vec<Wanted> = queue.iter().map(|one| one.0.clone()).collect();
        let through = crate::actions::for_pipeline(cx, &contract);
        match studio.records.lay(&project, wanted, (cx.principal(), Some(&through)), Some(also)).await {
            Ok(_) => break data,
            // A row the table refuses as a whole is left out, and the rest written.
            Err(studio::laid::Refused { at: Some(index), error })
                if (made.refused as usize) < MOST_REFUSED + MOST_LEFT && index < queue.len() =>
            {
                let (_, _, n) = queue.remove(index);
                made.leave(n, "", error.message);
                if queue.is_empty() {
                    break json!({ "added": 0, "changed": 0, "refused": made.refused, "over": over, "left": made.left });
                }
            }
            Err(refused) => {
                return Err(ActionError::new(format!(
                    "the table `{}` refused the rows of this event: {}",
                    table.name, refused.error.message
                )));
            }
        }
    };
    let (added, changed, refused) = counted(&data);
    Ok(json!({
        "added": added, "changed": changed, "refused": refused, "over": over, "items": items.len(), "filtered": made.filtered,
        "left": if private { json!([]) } else { json!(made.left) },
        "diff": if history { data["diff"].clone() } else { json!({ "added": [], "changed": [] }) },
    }))
}

pub fn register(registry: &mut Registry, studio: &Studio, hosting: &hosting::Hosting) {
    let held = studio.clone();
    let hosted = hosting.clone();
    let spec = ActionSpec::new(
        "fill.items",
        "Write the rows an event's list of items comes to, as a pipeline's contract says: each item shaped, those \
         past the most one event carries refused and counted, the rows already kept found by their keys in one \
         read, and what is added and changed written as one; taken up after a stop, nothing written twice.",
    )
    .idempotent()
    .required("contract", T::Object, "the contract, as `fill.contract` read it; its `[source] items` names the list")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:write")
    .output("added", "how many rows were added")
    .output("changed", "how many rows were changed")
    .output("refused", "how many values or items were left out")
    .output("over", "how many items were past the most one event carries, and refused")
    .output("items", "how many items the event carried")
    .output("filtered", "how many items the contract's `[source] where` passed over, of which no row is made")
    .output("left", "what was left out, each its item (from 1), field and why (the first hundred)")
    .output("diff", "where the contract keeps history, the rows added with their fields and changed with what each was and is now (the first fifty of each)");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let (studio, hosting) = (held.clone(), hosted.clone());
        Box::pin(async move { items(&studio, &hosting, &cx, &args).await })
    });
}
