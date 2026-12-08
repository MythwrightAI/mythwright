//! A round of a file kept in sync (`std/connect` 2, begun for its pipeline
//! by Sync now, `Connects::sync`): the contract in force and what the
//! rounds before left (`sync.contract`), whether the file's shape changed
//! and the next version that comes to with no agent (`sync.shape`), the
//! next version approved made so (`sync.reshape`), what the file comes to
//! against the table by the contract's key (`sync.plan`), its rows added
//! and changed (`sync.write`) and those it has not got taken away into
//! the Trash (`sync.remove`), and what the round took (`sync.done`).
//!
//! What is written is worked out again from the file and the table each
//! time it is done, so a round stopped anywhere and taken up writes only
//! what is still to be written: a window of rows is one write of the
//! journal's that says it laid them (`project.connect.synced`,
//! `project.connect.removed`), which is what the round's report counts
//! from. A file changed after the round read it is not written: the
//! round fails saying so, and the next Sync now reads it as it is.
//!
//! A row is the file's by the contract's key. What a row of the table
//! says that the file's does not is made what the file says, and named
//! where it was changed since the last round (somebody wrote to a table
//! kept in sync); a row of the table whose key the file has not got is
//! taken away, guarded: more than [`GUARD_PERCENT`] of the table, or a
//! file of no rows, waits for whoever began the round first.

use std::collections::{HashMap, HashSet};

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields, Principal};
use runner::{ActionCx, ActionError, ActionResult, Engine, ProcessFilter, Registry, RunStatus, StepStatus};
use serde_json::{Map, Value, json};
use studio::laid::Wanted;
use studio::{Record, Studio};
use typed::Collection;
use typed::contract::{self, CONTRACT, Contract, ON};
use typed::guessed::{Column, Read};

use crate::actions::{project_of, text};
use crate::events::{REMOVED, SYNCED};
use crate::load::{WINDOW_BYTES, WINDOW_ROWS, said_before};
use crate::read;

/// More of a table's rows than this share, gone from the file, waits for a person first.
pub const GUARD_PERCENT: usize = 20;
/// How many rows of each kind a round's diff keeps, and a guarded round lists.
const MOST_SHOWN: usize = 50;
const MOST_LEFT: usize = 100;
/// The most rows of one window the table may refuse before the round fails.
const MOST_REFUSED: usize = 100;
/// What a round of a pipeline is keyed by: `sync-<its row>-<n>`.
pub const ROUND: &str = "sync-";

fn given<V: serde::de::DeserializeOwned>(args: &Fields, key: &str, what: &str) -> Result<V, ActionError> {
    serde_json::from_value(args.get(key).cloned().unwrap_or_default())
        .map_err(|error| ActionError::new(format!("`{key}` is no {what}: {error}")))
}

/// What connected the file `path` for the pipeline of row `id`, and each
/// round of it since, the latest first, each with its main run whole.
pub async fn rounds_of(
    engine: &Engine,
    project: &str,
    id: &str,
    path: &str,
) -> kernel::Result<Vec<(runner::ProcessInfo, runner::RunInfo)>> {
    let filter = ProcessFilter {
        project: Some(project.to_string()),
        behaviour: Some(crate::BLUEPRINT.into()),
        limit: 500,
        ..Default::default()
    };
    let mut found = Vec::new();
    for one in engine.processes(filter).await? {
        if one.params.get("path").and_then(Value::as_str) != Some(path) {
            continue;
        }
        let round = one.params.get("pipeline").and_then(Value::as_str).filter(|round| !round.is_empty());
        if round.is_some_and(|round| round != id) {
            continue;
        }
        let Some(main) = engine.runs(&one.id, 5).await?.into_iter().find(|run| run.flow == "main") else {
            continue;
        };
        let run = engine.run(&main.id).await?;
        // What connected it is the one whose pipeline it kept is this row.
        let kept = run.steps.iter().any(|step| step.step == "kept" && step.output["id"] == json!(id));
        if round.is_some() || kept {
            found.push((one, run));
        }
    }
    found.sort_by_key(|(one, _)| std::cmp::Reverse(one.created));
    Ok(found)
}

fn ended<'a>(run: &'a runner::RunInfo, key: &str) -> Option<&'a Value> {
    run.steps.iter().find(|step| step.step == key && step.status == StepStatus::Ok).map(|step| &step.output)
}

/// Whether a round that went well left nothing undone (rows it was to take
/// away kept, a person having declined), and the file's fingerprint as it read it.
fn complete(run: &runner::RunInfo) -> Option<Value> {
    let came = run.outputs["came"].as_str().unwrap_or_default();
    let complete =
        came == "loaded" || (["synced", "same"].contains(&came) && run.outputs["complete"] != json!(false));
    if run.status != RunStatus::Ok || !complete {
        return None;
    }
    let read = ended(run, "read").map(|read| read["fingerprint"].clone());
    run.outputs.get("fingerprint").cloned().or(read)
}

/// The file's fingerprint as the last round of the pipeline of row `id`
/// that left nothing undone read it (or what connected it), where one did.
pub(crate) async fn fingerprint_left(
    engine: &Engine,
    project: &str,
    id: &str,
    path: &str,
) -> kernel::Result<Option<Value>> {
    Ok(rounds_of(engine, project, id, path).await?.iter().find_map(|(_, run)| complete(run)))
}

/// The pipeline of row `id`, kept in sync with a file, as a round begins:
/// its contract, the fingerprint of the file as the last round that left
/// nothing undone read it, its columns as the contract in force was
/// approved with them, and when the last round ended.
async fn in_force(studio: &Studio, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let id = text(args, "pipeline");
    let gone = || ActionError::new(format!("the pipeline `{id}` is gone, and nothing is synced"));
    let (table, row) = studio.collections.record(&id).await.map_err(|_| gone())?;
    if table.name != contract::TABLE || table.project != project {
        return Err(gone());
    }
    let name = row.data.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
    let said = row.data.get(CONTRACT).and_then(Value::as_str).unwrap_or_default().to_string();
    let contract = contract::read(&said).map_err(|wrong| {
        ActionError::new(format!("the contract of {name} is refused: {}", wrong.join("; ")))
    })?;
    if contract.source.kind != "file" || contract.sync.when == "once" {
        return Err(ActionError::new(format!("{name} is not kept in sync with a file, and is not synced")));
    }
    if row.data.get(ON).and_then(Value::as_bool) == Some(false) {
        return Err(ActionError::new(format!("{name} is paused: resume it to sync it")));
    }
    let (mut columns, mut fingerprint, mut since) = (None, None, None);
    for (one, run) in rounds_of(cx.engine(), &project, &id, &contract.source.path).await? {
        if one.id == cx.process() {
            continue;
        }
        let ok = run.status == RunStatus::Ok;
        let came = run.outputs["came"].as_str().unwrap_or_default();
        if since.is_none() && ok {
            since = run.finished;
        }
        if fingerprint.is_none() {
            fingerprint = complete(&run);
        }
        let unchanged =
            ended(&run, "shape").is_some_and(|out| out["changed"].as_array().is_some_and(Vec::is_empty));
        let accepted = ended(&run, "reshaped").is_some() || unchanged || (ok && came == "loaded");
        if columns.is_none() && accepted {
            columns = ended(&run, "read").map(|read| read["columns"].clone());
        }
    }
    Ok(json!({
        "id": id, "name": name, "contract": contract, "text": said,
        "fingerprint": fingerprint.unwrap_or(json!("")), "columns": columns.unwrap_or(json!([])), "since": since.unwrap_or(0),
    }))
}

/// Whether the file's shape changed since the contract in force was
/// approved, and the next version of it that comes to with no agent.
async fn shape(studio: &Studio, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let read: Read = given(args, "read", "file read")?;
    let before: Vec<Column> = given(args, "was", "list of columns")?;
    let was: Contract = given(args, "contract", "contract")?;
    // A file of no rows says nothing of its shape: what it comes to is every row taken away, which its guard asks of.
    // No columns it was approved with is a shape nobody can compare with (the runs of its rounds packed, and their
    // parts gone): every column is new, and the person is asked again, as for a reshaped file.
    let changed = match read.rows == 0 {
        true => Vec::new(),
        false => typed::reshaped::reshaped(&before, &read.columns, &was),
    };
    if changed.is_empty() {
        return Ok(json!({ "changed": [] }));
    }
    let table = studio.collections.get(&project, &kernel::text::slug(&was.fills)).await?;
    let taken: Vec<String> = table.fields.iter().map(|field| field.name.clone()).collect();
    let next = typed::reshaped::next(&was, &before, &read, &taken);
    // As an agent is shown them: their source saying nothing of where the file is.
    let unsourced = |one: &Contract| {
        let mut asked = one.clone();
        asked.source =
            contract::Source { kind: "file".into(), format: one.source.format.clone(), ..Default::default() };
        contract::render(&asked)
    };
    Ok(json!({
        "changed": changed, "contract": next, "text": contract::render(&next), "asked": unsourced(&next),
        "was": unsourced(&was),
    }))
}

/// The next version approved made so: the table given the fields it adds
/// (those it has keep what they hold), and the pipeline's contract set to it.
async fn reshape(studio: &Studio, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let next: Contract = given(args, "contract", "contract")?;
    redeclared(studio, &project, &next, cx.principal()).await?;
    let cells = Map::from_iter([(CONTRACT.to_string(), json!(contract::render(&next)))]);
    studio.records.update(&text(args, "pipeline"), cells, cx.principal(), None).await?;
    Ok(json!({ "fields": next.fields.len() }))
}

/// The table `contract` fills declared again as it says: kept in sync (or
/// once), with the fields it writes, and every field the table has beside
/// them as it is, so that a column gone from the file keeps what its rows say.
pub(crate) async fn redeclared(
    studio: &Studio,
    project: &str,
    contract: &Contract,
    by: &Principal,
) -> kernel::Result<Collection> {
    let table = studio.collections.get(project, &kernel::text::slug(&contract.fills)).await?;
    let mut whole = contract.clone();
    for field in table.fields.iter().filter(|field| !field.added) {
        if !whole.fields.iter().any(|one| one.to == field.name) {
            whole.fields.push(contract::Filled {
                from: field.name.clone(),
                to: field.name.clone(),
                kind: field.kind.clone(),
                of: if field.kind == "choice" { field.of.clone() } else { Vec::new() },
                ..Default::default()
            });
        }
    }
    let mut declared = crate::actions::declared(&whole, table.reads.as_deref());
    declared["anew"] = json!(false);
    let fields: Fields = serde_json::from_value(declared).unwrap_or_default();
    let spec = studio::declared(&fields, crate::BLUEPRINT)?;
    studio.collections.ensure(project, &table.name, spec, None, by).await
}

/// What the file comes to against the table, by the contract's key.
#[derive(Default)]
struct Plan {
    rows: usize,
    /// Rows the table has not got: the file's row number, and its cells.
    adds: Vec<(usize, Map<String, Value>)>,
    changes: Vec<Change>,
    /// Rows the file has not got: each id, and the key it says.
    removes: Vec<(String, Value)>,
    left: Vec<Value>,
    refused: u64,
    /// How many rows the table has.
    total: usize,
}

struct Change {
    id: String,
    cells: Map<String, Value>,
    /// Each field changed, with what it was and is now.
    diff: Map<String, Value>,
    /// Whether it was written since the last round: by somebody, which this overwrites.
    overwritten: bool,
}

fn said(value: &Value) -> bool {
    !(value.is_null() || *value == json!("") || *value == json!([]))
}

fn same(a: &Value, b: &Value) -> bool {
    (!said(a) && !said(b)) || a == b
}

impl Plan {
    fn leave(&mut self, row: usize, field: &str, why: impl Into<String>) {
        self.refused += 1;
        if self.left.len() < MOST_LEFT {
            self.left.push(json!({ "row": row, "field": field, "why": why.into() }));
        }
    }
}

/// What the file of `contract`, as fingerprinted, comes to against its
/// table now, as `by` reads it; and the table, and whether it is private.
async fn planned(
    studio: &Studio,
    project: &str,
    contract: &Contract,
    (fingerprint, since): (&str, i64),
    by: &Principal,
) -> Result<(Plan, Collection, bool), ActionError> {
    let path = &contract.source.path;
    let bytes = studio.projects.read_bytes(project, path).await?;
    if read::fingerprint(&bytes) != fingerprint {
        return Err(ActionError::new(format!(
            "`{path}` changed after this round read it, and nothing more of it is written: Sync now again to read it as it is"
        )));
    }
    let rows = read::read_any(path, &bytes).map_err(ActionError::new)?;
    let table = studio.collections.get(project, &kernel::text::slug(&contract.fills)).await?;
    let private = table.reads.is_some() || studio.projects.takes_to_read(project, path).is_some();
    let had = studio.records.list(project, &table.name, by).await?;
    let key = contract.sync.key.as_str();
    let mut by_key: HashMap<String, &Record> = HashMap::new();
    for record in &had {
        if let Some(value) = record.data.get(key).filter(|value| said(value)) {
            by_key.entry(kernel::text::display(value)).or_insert(record);
        }
    }
    let mut plan = Plan { rows: rows.rows.len(), total: had.len(), ..Plan::default() };
    let (mut seen, mut stays) = (HashSet::new(), HashSet::new());
    for (at, row) in rows.rows.iter().enumerate() {
        let n = at + 1;
        let shaped = contract::shape(contract, row);
        let mut refused: HashSet<String> = HashSet::new();
        for one in &shaped.refused {
            plan.leave(n, &one.field, one.why.clone());
            refused.insert(one.field.clone());
        }
        if !shaped.none.is_empty() {
            plan.leave(n, "", shaped.none.clone());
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
                    plan.leave(n, &name, error.message);
                    refused.insert(name);
                }
            }
        }
        let Some(value) = cells.get(key).filter(|value| said(value)).cloned() else {
            plan.leave(n, key, format!("its `{key}`, which a row is known by, is refused"));
            continue;
        };
        let known = kernel::text::display(&value);
        if !seen.insert(known.clone()) {
            plan.leave(n, key, format!("its `{key}` is said by a row before it, and a row is known by it"));
            continue;
        }
        let Some(record) = by_key.get(&known) else {
            plan.adds.push((n, cells));
            continue;
        };
        stays.insert(record.id.clone());
        let (mut now, mut diff) = (Map::new(), Map::new());
        for field in contract.fields.iter().filter(|field| !refused.contains(&field.to)) {
            if table.field(&field.to).is_none() || now.contains_key(&field.to) {
                continue;
            }
            let new = cells.get(&field.to).cloned().unwrap_or(Value::Null);
            let was = record.data.get(&field.to).cloned().unwrap_or(Value::Null);
            if !same(&was, &new) {
                diff.insert(field.to.clone(), json!({ "was": was, "now": new }));
                now.insert(field.to.clone(), new);
            }
        }
        if !now.is_empty() {
            let overwritten = since > 0 && record.updated > since;
            plan.changes.push(Change { id: record.id.clone(), cells: now, diff, overwritten });
        }
    }
    for record in had.iter().filter(|record| !stays.contains(&record.id)) {
        plan.removes.push((record.id.clone(), record.data.get(key).cloned().unwrap_or(Value::Null)));
    }
    Ok((plan, table, private))
}

fn round_of(args: &Fields) -> Result<(Contract, String, i64), ActionError> {
    let contract: Contract = given(args, "contract", "contract")?;
    let since = args.get("since").and_then(Value::as_i64).unwrap_or(0);
    Ok((contract, text(args, "fingerprint"), since))
}

/// What a round will write, before it writes: how many rows it adds,
/// changes and takes away, those changed here since the last round, those
/// it takes away (each by its key), and whether its guard asks first.
async fn plan(studio: &Studio, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let (contract, fingerprint, since) = round_of(args)?;
    let (plan, _, private) =
        planned(studio, &project, &contract, (&fingerprint, since), cx.principal()).await?;
    let removes = plan.removes.len();
    let guarded = removes > 0
        && contract.sync.deletes == "trash"
        && (plan.rows == 0 || removes * 100 > plan.total * GUARD_PERCENT);
    let why = match (guarded, plan.rows) {
        (false, _) => String::new(),
        (true, 0) => format!("the file has no rows, and all {removes} of the table's would go"),
        (true, _) => format!(
            "{removes} of the table's {} rows would go, more than {GUARD_PERCENT}% of them",
            plan.total
        ),
    };
    let removing: Vec<Value> = plan
        .removes
        .iter()
        .take(MOST_SHOWN)
        .map(|(id, key)| json!({ "id": id, "key": if private { Value::Null } else { key.clone() } }))
        .collect();
    let overwritten: Vec<&str> = plan
        .changes
        .iter()
        .filter(|one| one.overwritten)
        .take(MOST_SHOWN)
        .map(|one| one.id.as_str())
        .collect();
    Ok(json!({
        "rows": plan.rows, "adds": plan.adds.len(), "changes": plan.changes.len(), "removes": removes,
        "total": plan.total, "refused": plan.refused, "guarded": guarded, "why": why,
        "removing": removing, "overwritten": overwritten,
    }))
}

/// What the windows of a round's writes came to so far.
#[derive(Default)]
struct Wrote {
    windows: u64,
    added: u64,
    changed: u64,
    removed: u64,
    refused: u64,
    left: Vec<Value>,
    overwritten: Vec<Value>,
    diff_added: Vec<Value>,
    diff_changed: Vec<Value>,
    rows: Vec<Value>,
}

impl Wrote {
    fn take(&mut self, data: &Value) {
        self.windows = self.windows.max(data["window"].as_u64().unwrap_or(0));
        for (count, name) in
            [(&mut self.added, "added"), (&mut self.changed, "changed"), (&mut self.removed, "removed")]
        {
            *count += data[name].as_u64().unwrap_or(0);
        }
        self.refused += data["refused"].as_u64().unwrap_or(0);
        let lists = [
            (&mut self.left, "left", MOST_LEFT),
            (&mut self.overwritten, "overwritten", MOST_SHOWN),
            (&mut self.rows, "rows", MOST_SHOWN),
        ];
        for (list, name, most) in lists {
            list.extend(
                data[name].as_array().into_iter().flatten().take(most.saturating_sub(list.len())).cloned(),
            );
        }
        for (list, name) in [(&mut self.diff_added, "added"), (&mut self.diff_changed, "changed")] {
            let more = data["diff"][name].as_array().into_iter().flatten();
            list.extend(more.take(MOST_SHOWN.saturating_sub(list.len())).cloned());
        }
    }
}

/// A value as a size, near enough: what a window is held to.
fn size(cells: &Map<String, Value>) -> usize {
    cells.iter().map(|(name, value)| name.len() + value.to_string().len()).sum()
}

/// Writes the rows the file adds and changes, a window at a time.
async fn write(studio: &Studio, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let (contract, fingerprint, since) = round_of(args)?;
    let (plan, table, private) =
        planned(studio, &project, &contract, (&fingerprint, since), cx.principal()).await?;
    let mut wrote = Wrote::default();
    for data in said_before(cx, &project, SYNCED).await? {
        wrote.take(&data);
    }
    // What each wanted write is, as a diff says it: changes first, then what is added.
    let mut queue: Vec<(Wanted, Value, bool)> = Vec::new();
    for change in plan.changes {
        let said = json!({ "id": change.id, "fields": change.diff });
        queue.push((Wanted::Change { id: change.id, cells: change.cells }, said, change.overwritten));
    }
    for (n, cells) in plan.adds {
        let said = json!({ "row": n, "fields": cells });
        queue.push((Wanted::Add { table: table.name.clone(), cells }, said, false));
    }
    let mut queue = queue.into_iter().peekable();
    while queue.peek().is_some() {
        let (mut window, mut bytes) = (Vec::new(), 0usize);
        while let Some(next) = queue.next_if(|_| window.len() < WINDOW_ROWS && bytes < WINDOW_BYTES) {
            bytes += match &next.0 {
                Wanted::Add { cells, .. } | Wanted::Change { cells, .. } => size(cells),
                Wanted::Remove { .. } => 0,
            };
            window.push(next);
        }
        let mut refusals = Vec::new();
        let data = loop {
            let last = studio.collections.last_number_of(&table).await?;
            let mut data = json!({
                "project": project, "instance": cx.process(), "table": table.name, "window": wrote.windows + 1,
                "added": window.iter().filter(|one| matches!(one.0, Wanted::Add { .. })).count(),
                "changed": window.iter().filter(|one| matches!(one.0, Wanted::Change { .. })).count(),
                "refused": refusals.len(), "doing": cx.doing(),
                "overwritten": window.iter().filter(|one| one.2).map(|one| one.1["id"].clone()).collect::<Vec<_>>(),
            });
            if !private {
                // Rows added are given the numbers after the last, in the order they are laid.
                let mut number = last;
                let added: Vec<Value> = window
                    .iter()
                    .filter(|one| matches!(one.0, Wanted::Add { .. }))
                    .map(|one| {
                        number += 1;
                        json!({ "id": windowed::record_id(&project, &table.name, number), "fields": one.1["fields"] })
                    })
                    .collect();
                let changed: Vec<&Value> = window
                    .iter()
                    .filter(|one| matches!(one.0, Wanted::Change { .. }))
                    .map(|one| &one.1)
                    .collect();
                data["diff"] = json!({ "added": added, "changed": changed });
                data["left"] = json!(refusals);
            }
            let (source, said) = (cx.source(), data.clone());
            let also: studio::whole::Also = Box::new(move |writing: &mut journal::Writing<'_>| {
                writing.say(SYNCED, source, said).map(|_| ())
            });
            let wanted: Vec<Wanted> = window.iter().map(|one| one.0.clone()).collect();
            let through = crate::actions::for_pipeline(cx, &contract);
            match studio.records.lay(&project, wanted, (cx.principal(), Some(&through)), Some(also)).await {
                Ok(_) => break data,
                Err(studio::laid::Refused { at: Some(index), error })
                    if refusals.len() < MOST_REFUSED && index < window.len() =>
                {
                    let (_, said, _) = window.remove(index);
                    let row = said.get("row").cloned().unwrap_or_else(|| said["id"].clone());
                    refusals.push(json!({ "row": row, "field": "", "why": error.message }));
                }
                Err(refused) => {
                    return Err(ActionError::new(format!(
                        "the table `{}` refused the rows of `{}`: {}",
                        table.name, contract.source.path, refused.error.message
                    )));
                }
            }
        };
        wrote.take(&data);
    }
    let mut left = plan.left;
    left.extend(wrote.left.iter().cloned());
    Ok(json!({
        "added": wrote.added, "changed": wrote.changed, "refused": plan.refused + wrote.refused,
        "left": if private { json!([]) } else { json!(left) }, "overwritten": wrote.overwritten,
        "diff": { "added": wrote.diff_added, "changed": wrote.diff_changed }, "windows": wrote.windows,
    }))
}

/// Takes the rows the file has not got away, into the Trash, a window at a time.
async fn remove(studio: &Studio, cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let (contract, fingerprint, _) = round_of(args)?;
    let (plan, table, private) =
        planned(studio, &project, &contract, (&fingerprint, 0), cx.principal()).await?;
    let mut wrote = Wrote::default();
    for data in said_before(cx, &project, REMOVED).await? {
        wrote.take(&data);
    }
    for window in plan.removes.chunks(WINDOW_ROWS) {
        let rows: Vec<Value> = window
            .iter()
            .map(|(id, key)| json!({ "id": id, "key": if private { Value::Null } else { key.clone() } }))
            .collect();
        let data = json!({
            "project": project, "instance": cx.process(), "table": table.name, "window": wrote.windows + 1,
            "removed": window.len(), "rows": rows, "doing": cx.doing(),
        });
        let (source, said) = (cx.source(), data.clone());
        let also: studio::whole::Also = Box::new(move |writing: &mut journal::Writing<'_>| {
            writing.say(REMOVED, source, said).map(|_| ())
        });
        let wanted = window.iter().map(|(id, _)| Wanted::Remove { id: id.clone() }).collect();
        let through = crate::actions::for_pipeline(cx, &contract);
        let laid = studio.records.lay(&project, wanted, (cx.principal(), Some(&through)), Some(also));
        laid.await.map_err(|refused| {
            ActionError::new(format!(
                "the rows of `{}` were not taken away: {}",
                table.name, refused.error.message
            ))
        })?;
        wrote.take(&data);
    }
    // Where each went in the Trash, so that it can be put back from the round's diff.
    let ids: HashSet<&str> = wrote.rows.iter().filter_map(|row| row["id"].as_str()).collect();
    let mut trash: HashMap<String, String> = HashMap::new();
    if !ids.is_empty() {
        let journal = cx.engine().journal().records_of(Some(&project));
        for entry in studio::trash::rows(&journal, None).await? {
            if ids.contains(entry.thing.as_str()) && !trash.contains_key(&entry.thing) {
                trash.insert(entry.thing.clone(), entry.id.clone());
            }
        }
    }
    let rows: Vec<Value> = wrote
        .rows
        .iter()
        .map(|row| {
            let id = row["id"].as_str().unwrap_or_default();
            json!({ "id": id, "key": row["key"], "trash": trash.get(id) })
        })
        .collect();
    Ok(json!({ "removed": wrote.removed, "rows": rows }))
}

/// What the round took, measured, from when its run began.
async fn done(cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let began = cx.engine().run(cx.run()).await.map(|run| run.started).unwrap_or(0);
    let journal = cx.engine().journal();
    let took = (journal.now_ms() - began).max(0);
    let written = args.get("written").and_then(Value::as_u64).unwrap_or(0).to_string();
    journal.measure("pipeline.synced", &[("project", &project), ("written", &written)], took as f64, true);
    Ok(json!({ "took": took }))
}

pub fn register(registry: &mut Registry, studio: &Studio) {
    let round = |name: &str, says: &str| {
        ActionSpec::new(name, says)
            .required("contract", T::Object, "the contract in force")
            .required(
                "fingerprint",
                T::String,
                "the file's, as this round read it: a file changed since is not written",
            )
            .arg(
                "since",
                T::Int,
                "when the last round ended, in ms: a row written after was written by somebody",
            )
            .arg("project", T::String, "which project (default: this instance's)")
    };
    let specs = [
        ActionSpec::new(
            "sync.contract",
            "Read a pipeline kept in sync with a file as a round begins: its contract, the file's fingerprint as the last round left it, its columns as approved, and when the last round ended.",
        )
        .deciding()
        .idempotent()
        .required("pipeline", T::String, "the pipeline, by its row's id")
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("records:read")
        .output("contract", "the contract in force")
        .output("fingerprint", "the file's as the last round that left nothing undone read it")
        .output("columns", "the file's columns as the contract in force was approved with them")
        .output("since", "when the last round ended, in ms"),
        ActionSpec::new(
            "sync.shape",
            "Say whether a file kept in sync changed its shape (a column new, gone, or of another kind) and the next version of its contract that comes to with no agent.",
        )
        .deciding()
        .idempotent()
        .required("read", T::Object, "the file, as `source.read` read it")
        .required("was", T::List, "its columns as the contract in force was approved with them")
        .required("contract", T::Object, "the contract in force")
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("records:read")
        .output("changed", "what changed of its shape, a sentence each; nothing where nothing did")
        .output("contract", "the next version, where it changed")
        .output("text", "the same, as TOML")
        .output("asked", "the same as an agent is shown it"),
        ActionSpec::new(
            "sync.reshape",
            "Make a pipeline's next version, approved: the fields it adds given to its table, and its contract set to it.",
        )
        .idempotent()
        .required("pipeline", T::String, "the pipeline, by its row's id")
        .required("contract", T::Object, "the next version, approved")
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("projects:write")
        .output("fields", "how many fields it has"),
        round("sync.plan", "Say what a round of a file kept in sync will write: rows added, changed and taken away, and whether its guard asks first.")
            .deciding()
            .idempotent()
            .capability("records:read")
            .output("adds", "how many rows it adds")
            .output("changes", "how many it changes")
            .output("removes", "how many the file has not got")
            .output("guarded", "whether so many go (more than a fifth of the table, or all of them) that a person is asked first")
            .output("removing", "the first of those, each its id and key")
            .output("overwritten", "the rows it changes that were written since the last round"),
        round("sync.write", "Write the rows a file kept in sync adds and changes, a window at a time, each one write; taken up after a stop, only what is still to be written.")
            .idempotent()
            .capability("records:write")
            .output("added", "how many rows were added")
            .output("changed", "how many were changed")
            .output("diff", "the first rows added, and changed with what each field was and is now")
            .output("overwritten", "the rows changed that somebody wrote since the last round"),
        round("sync.remove", "Take the rows a file kept in sync has not got away, into the Trash, a window at a time, each one write.")
            .idempotent()
            .capability("records:write")
            .output("removed", "how many rows were taken away")
            .output("rows", "the first of them, each its id, key and where it is in the Trash"),
        ActionSpec::new("sync.done", "Measure what a round of a file kept in sync took.")
            .idempotent()
            .arg("written", T::Int, "how many rows it wrote")
            .arg("project", T::String, "which project (default: this instance's)")
            .output("took", "how long the round took, in ms"),
    ];
    for spec in specs {
        let (held, named) = (studio.clone(), spec.name.clone());
        registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
            let (studio, name) = (held.clone(), named.clone());
            Box::pin(async move {
                match name.as_str() {
                    "sync.contract" => in_force(&studio, &cx, &args).await,
                    "sync.shape" => shape(&studio, &cx, &args).await,
                    "sync.reshape" => reshape(&studio, &cx, &args).await,
                    "sync.plan" => plan(&studio, &cx, &args).await,
                    "sync.write" => write(&studio, &cx, &args).await,
                    "sync.remove" => remove(&studio, &cx, &args).await,
                    _ => done(&cx, &args).await,
                }
            })
        });
    }
}
