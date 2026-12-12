//! A pipeline that keeps a table to the rows of its last days (card 887): a contract of the project's `fills` that says
//! `[retain]` (`typed::contract::retained`), kept going by `std/fills` as a `std/retain`, which waits on its timer
//! (`std/later`) or its time of day (`std/pipeline-at`) and asks for each round here (`retain.round`).
//!
//! A round sends the rows past its days to the Trash a window at a time (`studio::expired`), each window one write and
//! one entry, said as [`RETAINED`] in that write, with the rows' turns held only while it is written; or lets them go
//! for good where the contract says so. A row is past its days by its date field, where the contract names one, or
//! by when it was made. What it took away is the factory's own doing for the pipeline (`system:<name>`), never
//! whoever set it, who stays in the pipeline's own history.
//!
//! A table of rows that happened (`by_hand: false`) is kept as what keeps it keeps it, a blueprint that ships: no
//! person's door is asked, and a row somebody mended by hand stays, as a `[keep]`'s does. A table people write is kept
//! too, since whoever set the pipeline chose it and may change its rows. What the factory itself reads (a table of a
//! model, as the board and `fills` are) and a table kept outside its database are never kept so.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Error, Fields, Principal, Result};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Value, json};
use studio::Studio;
use studio::expired::{Expiring, Past};
use typed::contract::{self, CONTRACT, Contract, ON, Retain};

use crate::expiring::WINDOW;

/// What runs a retention pipeline, one for each that is on.
pub const BLUEPRINT: &str = "std/retain";
/// What is said of each window, in its write.
pub const RETAINED: &str = "project.fill.retained";
/// The handlers of `std/retain` whose runs are its rounds: its timer over, and its time of day come.
pub const ROUNDS: [&str; 2] = ["on.waited", "on.due"];
/// How many of a round's windows its run names, each with its entry of the Trash.
const MOST_NAMED: usize = 100;

fn text(args: &Fields, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

/// Why a table cannot be kept to its last days by a pipeline; nothing where it can.
pub fn refused(table: &typed::Collection) -> Option<String> {
    let name = &table.name;
    if name == typed::BOARD || table.model.is_some() {
        return Some(format!(
            "`{name}` holds what the factory itself reads (its {}), which no pipeline takes away by its age: keep a \
             table of rows that happened",
            table.model.as_deref().unwrap_or("cards")
        ));
    }
    if table.store != typed::Store::Local {
        return Some(format!(
            "`{name}` keeps its rows outside the factory's database, where a round cannot take them away a window at a \
             time: keep a table of the factory's own"
        ));
    }
    None
}

/// Why `retain`'s field cannot age the rows of `table`; nothing where it can, or where it names none.
fn unaged(table: &typed::Collection, retain: &Retain) -> Option<String> {
    if retain.field.is_empty() {
        return None;
    }
    let (name, field) = (&table.name, &retain.field);
    match table.field(field) {
        None => Some(format!(
            "`{name}` has no field `{field}` to age its rows by: name a date field of it, or leave `[retain] field` \
             out to age each row by when it was made"
        )),
        Some(one) if !["date", "text"].contains(&one.kind.as_str()) => Some(format!(
            "`{field}` of `{name}` is a {}, and a row is aged by a date: name a date field, or leave `[retain] field` \
             out",
            one.kind
        )),
        Some(_) => None,
    }
}

/// Refuses a retention contract that `by` may not set over its table as it is now: one it may not change the rows
/// of, one the factory reads, or a field that cannot age its rows. A table not made yet is kept from when it is.
pub(crate) async fn allowed(
    studio: &Studio,
    project: &str,
    contract: &Contract,
    by: &Principal,
) -> Result<()> {
    let Some(retain) = &contract.retain else { return Ok(()) };
    let Some(table) = studio.collections.find(project, &kernel::text::slug(&retain.table)).await? else {
        return Ok(());
    };
    table.may_change(by)?;
    if let Some(why) = refused(&table).or_else(|| unaged(&table, retain)) {
        return Err(Error::invalid(why));
    }
    Ok(())
}

/// When a round begun `why` was due: the time of day that came (`at`, as it is handed), or so long after its timer
/// began (`every`, the timer named `later`).
async fn due(cx: &ActionCx, args: &Fields) -> Option<i64> {
    match text(args, "why").as_str() {
        "at" => args.get("due").and_then(|due| due.as_i64().or_else(|| due.as_f64().map(|ms| ms as i64))),
        "every" => {
            let later = cx.engine().process(&text(args, "later")).await.ok()?;
            let after = later.params.get("after").and_then(Value::as_str)?;
            Some(later.created + kernel::duration::parse(after).ok()? as i64)
        }
        _ => None,
    }
}

/// `retain.round`: the rows of the pipeline's table past its days taken away, a window at a time; nothing where it is
/// paused or its table is not made yet, said so.
async fn round((studio, began): (&Studio, i64), cx: &ActionCx, args: &Fields) -> ActionResult {
    let started = std::time::Instant::now();
    let project =
        Some(text(args, "project")).filter(|one| !one.is_empty()).or(cx.project().map(str::to_string));
    let project = project.ok_or_else(|| ActionError::new("which project? give `project`"))?;
    let id = text(args, "pipeline");
    let gone = || ActionError::new(format!("the pipeline `{id}` is gone, and nothing is kept"));
    let (fills, row) = studio.collections.record(&id).await.map_err(|_| gone())?;
    if fills.name != contract::TABLE || fills.project != project {
        return Err(gone());
    }
    let said = row.data.get(CONTRACT).and_then(Value::as_str).unwrap_or_default();
    let contract = contract::read(said).map_err(|wrong| {
        ActionError::new(format!("the contract of `{id}` is refused: {}", wrong.join("; ")))
    })?;
    let retain = contract.retain.clone().ok_or_else(|| {
        ActionError::new(format!("{} fills its table, and keeps none to its last days", contract.name))
    })?;
    let late = match due(cx, args).await {
        Some(due) if due < began => {
            "It was due while the factory was stopped, and began as it started again."
        }
        _ => "",
    };
    let name = kernel::text::slug(&retain.table);
    let mut came = json!({
        "added": 0, "changed": 0, "removed": 0, "refused": [], "none": "", "windows": 0, "table": name,
        "days": retain.days, "field": retain.field, "deletes": retain.deletes, "late": late,
        "began": text(args, "why"), "diff": { "added": [], "changed": [], "removed": [] },
    });
    if row.data.get(ON).and_then(Value::as_bool) == Some(false) {
        came["none"] = json!(format!("{} is paused", contract.name));
        return Ok(came);
    }
    let Some(table) = studio.collections.find(&project, &name).await? else {
        came["none"] = json!(format!("`{name}` is not there yet, so nothing was kept from it"));
        return Ok(came);
    };
    if let Some(why) = refused(&table).or_else(|| unaged(&table, &retain)) {
        return Err(ActionError::new(why));
    }
    let journal = cx.engine().journal();
    let now = journal.now_ms();
    let past = match retain.field.as_str() {
        "" => Past::Made(retain.made_before(now)),
        field => Past::Dated { field: field.to_string(), day: retain.dated_before(now) },
    };
    came["before"] = match &past {
        Past::Dated { day, .. } => json!(day),
        Past::Made(cut) | Past::Written(cut) => json!(cut),
    };
    let called = table.shown.title_chosen.clone().or(table.shown.title.clone()).unwrap_or(name.clone());
    // Credited to the factory for the pipeline, as a row a pipeline writes is (`system:<name>`).
    let mut credit = json!({});
    credit[kernel::worded::CREDIT] = json!(contract.name);
    let (mut removed, mut windows, mut named) = (0, 0, Vec::new());
    loop {
        let mut said = json!({
            "project": project, "pipeline": contract.name, "table": name,
            "instance": cx.process(), "window": windows + 1, "doing": cx.doing(),
        });
        said[kernel::worded::CREDIT] = json!(contract.name);
        let source = cx.source();
        let also: studio::expired::Said = Box::new(move |writing, rows, trash| {
            let mut said = said;
            said["rows"] = json!(rows);
            if let Some(trash) = trash {
                said["trash"] = json!(trash);
            }
            writing.say(RETAINED, source, said).map(|_| ())
        });
        let expiring = Expiring {
            past: past.clone(),
            most: WINDOW,
            trash_days: None,
            also,
            forever: retain.forever(),
            credit: kernel::worded::credited(&credit),
        };
        let window = studio.collections.expire(&table, expiring, cx.principal()).await?;
        if window.rows == 0 {
            break;
        }
        (removed, windows) = (removed + window.rows, windows + 1);
        if named.len() < MOST_NAMED {
            named.push(json!({ "id": format!("{} rows of {called}", window.rows), "trash": window.trash }));
        }
    }
    let took = started.elapsed().as_secs_f64() * 1000.0;
    journal.measure("pipeline.retained", &[("project", project.as_str())], took, true);
    came["removed"] = json!(removed);
    came["windows"] = json!(windows);
    came["took"] = json!(took.round() as u64);
    came["diff"]["removed"] = json!(named);
    Ok(came)
}

/// Registers `retain.round`, which knows when the daemon `began` (by its clock): a round due before then was due while
/// it was stopped, and says so.
pub fn register(registry: &mut Registry, studio: &Studio, began: i64) {
    let spec = ActionSpec::new(
        "retain.round",
        "Keep a retention pipeline's table to the rows of its last days: those past them (by its date field, or by \
         when each was made) sent to the Trash a window at a time, each one write and one entry, or let go for good \
         where it says so; a row mended by hand stays. Nothing where it is paused or its table is not there yet.",
    )
    .idempotent()
    .required("pipeline", T::String, "the pipeline, by its row's id")
    .arg("why", T::String, "what began it: `every` or `at`")
    .arg("due", T::Int, "for `at`: when the time came, in ms")
    .arg("later", T::String, "for `every`: the timer that ended, by its instance's id")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:write")
    .output("removed", "how many rows went")
    .output("windows", "in how many windows, each one write and one entry of the Trash")
    .output("table", "the table kept")
    .output("before", "what a row was past: the day its date was before, or when it was made before, in ms")
    .output("diff", "each window taken away (the first hundred), with its entry of the Trash: `removed`")
    .output("none", "why nothing was done, where nothing was")
    .output("late", "where it was due while the factory was stopped, a sentence saying so")
    .output("took", "how long it took, in ms");
    let given = studio.clone();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = given.clone();
        Box::pin(async move { round((&studio, began), &cx, &args).await })
    });
}
