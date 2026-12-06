//! The actions smart connect's blueprint (`std/connect`) decides: the
//! file read, the floor contract guessed, a contract checked (an agent's
//! answer or a person's text), the proposal said to wait, the table made
//! and its rows loaded (`crate::load`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields, Principal};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Value, json};
use studio::Studio;
use typed::contract::{self, Contract};
use typed::guessed::{self, Read};

use crate::events::PROPOSED;
use crate::read::{self, MOST_BYTES};

pub(crate) fn text(args: &Fields, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

pub(crate) fn project_of(cx: &ActionCx, args: &Fields) -> Result<String, ActionError> {
    Some(text(args, "project"))
        .filter(|one| !one.is_empty())
        .or(cx.project().map(str::to_string))
        .ok_or_else(|| ActionError::new("which project? give `project`"))
}

/// The step `cx` as what lays the rows of `contract`'s pipeline: each is
/// the factory's own doing for that pipeline, and said so by its name
/// (`typed::through`), never as whoever approved the pipeline.
pub(crate) fn for_pipeline(cx: &ActionCx, contract: &Contract) -> typed::through::Through {
    typed::through::Through {
        behaviour: kernel::worded::bare(cx.behaviour()).to_string(),
        source: cx.source(),
        credit: Some(contract.name.clone()),
        ..Default::default()
    }
}

fn given<T: serde::de::DeserializeOwned>(args: &Fields, key: &str, what: &str) -> Result<T, ActionError> {
    serde_json::from_value(args.get(key).cloned().unwrap_or_default())
        .map_err(|error| ActionError::new(format!("`{key}` is no {what}: {error}")))
}

/// The names of the project's tables, but one this instance made, and of
/// its pipelines that fill a table: what a new one may not be called.
pub(crate) async fn taken(
    studio: &Studio,
    project: &str,
    own: Option<&str>,
    by: &Principal,
) -> kernel::Result<(Vec<String>, Vec<String>)> {
    let tables = studio.collections.list(Some(project)).await?;
    let names = tables
        .iter()
        .filter(|table| own.is_none() || table.owner.as_deref() != own)
        .map(|table| table.name.clone())
        .collect();
    let fills = tables
        .iter()
        .any(|table| table.name == contract::TABLE && table.model.as_deref() == Some(contract::MODEL));
    let pipelines = match fills {
        true => studio
            .records
            .list(project, contract::TABLE, by)
            .await?
            .iter()
            .filter_map(|row| row.data.get("title").and_then(Value::as_str).map(str::to_string))
            .collect(),
        false => Vec::new(),
    };
    Ok((names, pipelines))
}

/// Reads the file at `path` of `project` as `by`, who must be one who may
/// read it: what it is, refused in a sentence past [`MOST_BYTES`].
pub async fn reading(
    studio: &Studio,
    project: &str,
    path: &str,
    (names_only, empty): (bool, bool),
    by: &Principal,
) -> kernel::Result<read::Said> {
    by.require("projects:read")?;
    studio.projects.may_read_path(project, path, by).await?;
    let entry = studio.projects.stat(project, path).await?;
    if entry.dir {
        return Err(kernel::Error::invalid(format!("`{path}` is a folder: connect a file of it")));
    }
    if entry.size > MOST_BYTES {
        return Err(kernel::Error::invalid(format!(
            "`{path}` is {} MB, and a file connected once is 16 MB at most: connect a part of it",
            entry.size.div_ceil(1024 * 1024)
        )));
    }
    let bytes = studio.projects.read_bytes(project, path).await?;
    let private = studio.projects.takes_to_read(project, path).is_some();
    read::said(path, &bytes, (names_only, empty), private).map_err(kernel::Error::invalid)
}

pub fn register(registry: &mut Registry, studio: &Studio) {
    let held = studio.clone();
    let spec = ActionSpec::new(
        "source.read",
        "Read a file of the project as rows: what it is, its columns with the kind each is guessed to be, a sample, and its fingerprint.",
    )
    .deciding()
    .idempotent()
    .required("path", T::String, "the file, from the top of the project's folder")
    .arg("names_only", T::Bool, "send no sample: only the columns' names and what they hold")
    .arg("empty", T::Bool, "read a file of no rows as none, as a round of one kept in sync does, rather than refuse it")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("projects:read")
    .output("path", "the file")
    .output("format", "`csv`, `json` or `jsonl`")
    .output("encoding", "how its letters are written")
    .output("separator", "for CSV, what parts a line")
    .output("header", "for CSV, whether its first line names the columns")
    .output("rows", "how many rows it has")
    .output("columns", "each column: its name, how many rows say something in it, how many different things, the longest, and its kind guessed")
    .output("sample", "the first rows, each value cut short; nothing where only names are sent")
    .output("fingerprint", "what says it is the same file when it is read again")
    .output("private", "whether a table keeps it private, so only its names are sent");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = held.clone();
        Box::pin(async move {
            let project = project_of(&cx, &args)?;
            let flag = |name: &str| args.get(name).and_then(Value::as_bool).unwrap_or(false);
            let asked = (flag("names_only"), flag("empty"));
            let said = reading(&studio, &project, &text(&args, "path"), asked, cx.principal()).await?;
            Ok(json!(said))
        })
    });

    let held = studio.clone();
    let spec = ActionSpec::new(
        "connect.floor",
        "The contract a file read comes to with no agent: each column a field of the kind guessed, a table and a pipeline of names the project has not got.",
    )
    .deciding()
    .idempotent()
    .required("read", T::Object, "the file, as `source.read` read it")
    .arg("when", T::String, "`once` (the default), or when it is read again to keep it in sync (`asked`, `every 1h`, `at 02:00 Europe/Zagreb`, `watch`), each row known by a key guessed")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("contract", "the floor contract")
    .output("text", "the same, as TOML")
    .output("asked", "the same as an agent is shown it: its source saying nothing of where the file is");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = held.clone();
        Box::pin(async move {
            let project = project_of(&cx, &args)?;
            let read: Read = given(&args, "read", "file read")?;
            let (tables, pipelines) = taken(&studio, &project, Some(cx.process()), cx.principal()).await?;
            let mut floor = guessed::floor(&read, &tables, &pipelines);
            let when = text(&args, "when");
            if !["", "once"].contains(&when.as_str()) {
                floor = typed::reshaped::kept_in_sync(floor, &read);
                floor.sync.when = when;
            }
            let mut asked = floor.clone();
            asked.source = contract::Source { kind: "file".into(), format: floor.source.format.clone(), ..Default::default() };
            Ok(json!({ "contract": floor, "text": contract::render(&floor), "asked": contract::render(&asked) }))
        })
    });

    let held = studio.clone();
    let spec = ActionSpec::new(
        "connect.check",
        "Check a contract for a file: an agent's answer (its block of TOML, its source held to the file's) or a person's text; what is wrong with it, or it and what it changed from the floor.",
    )
    .deciding()
    .idempotent()
    .required("read", T::Object, "the file, as `source.read` read it")
    .required("floor", T::Object, "the floor contract, as `connect.floor` made it")
    .arg("reply", T::String, "an agent's answer, whose block of TOML is the contract")
    .arg("text", T::String, "a person's contract, as TOML")
    .arg("when", T::String, "what an agent's contract is held to: `once` (the default), or when it is read again, kept in sync (`asked`, `every 1h`, `at …`, `watch`)")
    .arg("was", T::Object, "the contract in force, where this is its next version: the file's shape changed")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("wrong", "what is wrong with it, a sentence each; nothing where it is right")
    .output("contract", "the contract, where it is right")
    .output("text", "the same, as TOML")
    .output("changed", "what it changed from the floor, a sentence each");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = held.clone();
        Box::pin(async move {
            let project = project_of(&cx, &args)?;
            let read: Read = given(&args, "read", "file read")?;
            let floor: Contract = given(&args, "floor", "contract")?;
            let was: Option<Contract> =
                args.get("was").cloned().and_then(|was| serde_json::from_value(was).ok());
            let Some(was) = was else {
                let (tables, pipelines) =
                    taken(&studio, &project, Some(cx.process()), cx.principal()).await?;
                return Ok(checked(&args, &read, &floor, Against::New(&tables, &pipelines)));
            };
            let table = studio.collections.get(&project, &kernel::text::slug(&was.fills)).await?;
            Ok(checked(&args, &read, &floor, Against::Next(&was, &table.fields)))
        })
    });

    let spec = ActionSpec::new(
        "connect.shown",
        "Say that a file's contract waits for whoever asked to approve it; where that was said, which the wait for their answer begins after.",
    )
    .idempotent()
    .required("path", T::String, "the file")
    .required("pipeline", T::String, "what the pipeline is to be called")
    .required("table", T::String, "the table it is to make")
    .arg("by", T::String, "the agent that proposed it, by its name")
    .arg("floor", T::Bool, "whether it is the factory's own guess")
    .arg("asks", T::String, "what waits: `contract` (the default), `changes` (a round's, its pipeline approving every one) or `removals` (more than its guard lets go)")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("place", "the number of what was said, in the journal the project keeps");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let project = project_of(&cx, &args)?;
            let data = json!({
                "project": project, "instance": cx.process(), "run": cx.run(), "path": text(&args, "path"),
                "pipeline": text(&args, "pipeline"), "table": text(&args, "table"), "by": text(&args, "by"),
                "floor": args.get("floor").and_then(Value::as_bool).unwrap_or(false),
                "asks": Some(text(&args, "asks")).filter(|asks| !asks.is_empty()).unwrap_or_else(|| "contract".into()),
            });
            let said = cx.engine().journal().emit(PROPOSED, cx.source(), data).await?;
            Ok(json!({ "place": said.seq }))
        })
    });

    let held = studio.clone();
    let spec = ActionSpec::new(
        "connect.make",
        "Make the table a file's approved contract fills: its fields as the contract says, written by hand afterwards where it was connected once (kept by its pipeline where kept in sync), as private as the file.",
    )
    .idempotent()
    .required("contract", T::Object, "the contract approved")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("projects:write")
    .output("name", "the table")
    .output("records", "how many rows it has");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = held.clone();
        Box::pin(async move {
            let project = project_of(&cx, &args)?;
            let contract: Contract = given(&args, "contract", "contract")?;
            let private = studio.projects.takes_to_read(&project, &contract.source.path);
            let declared = declared(&contract, private.as_deref());
            let fields: Fields = serde_json::from_value(declared).unwrap_or_default();
            let spec = studio::declared(&fields, cx.behaviour())?;
            let name = kernel::text::slug(&contract.fills);
            let made =
                studio.collections.ensure(&project, &name, spec, Some(cx.process()), cx.principal()).await?;
            let records = studio.collections.count(&made).await?;
            Ok(json!({ "project": project, "name": made.name, "records": records }))
        })
    });

    crate::load::register(registry, studio);
}

/// What a contract for a file is checked against: a new table, of none of
/// the names the project's tables and pipelines have; or the next version
/// of the contract in force, whose table has the fields it has.
pub enum Against<'a> {
    New(&'a [String], &'a [String]),
    Next(&'a Contract, &'a [typed::Field]),
}

/// What checking `args` (an agent's `reply`, or a person's `text`) against
/// the file `read` and its `floor` comes to. What an agent says is held to
/// the file as read and to how it was asked to be kept (`when`: once, or in
/// sync); a person may say either. What it changed is said from the
/// version in force, where it is the next.
pub fn checked(args: &Fields, read: &Read, floor: &Contract, against: Against<'_>) -> Value {
    let when = match against {
        Against::Next(was, _) => was.sync.when.clone(),
        Against::New(..) => {
            Some(text(args, "when")).filter(|when| !when.is_empty()).unwrap_or_else(|| "once".into())
        }
    };
    let reply = text(args, "reply");
    let source = read.source();
    let (said, held) = match reply.is_empty() {
        false => (guessed::in_answer(&reply), Some((&source, when.as_str()))),
        true => (Some(text(args, "text")).filter(|one| !one.is_empty()), None),
    };
    let Some(said) = said else {
        return json!({ "wrong": ["it said no contract: one block of TOML, marked `toml`"] });
    };
    let contract = match contract::read_held(&said, held) {
        Ok(contract) => contract,
        Err(wrong) => return json!({ "wrong": wrong }),
    };
    let (wrong, from) = match against {
        Against::New(tables, pipelines) => (guessed::for_file(&contract, read, tables, pipelines), floor),
        Against::Next(was, fields) => (typed::reshaped::for_next(&contract, was, read, fields), was),
    };
    if !wrong.is_empty() {
        return json!({ "wrong": wrong });
    }
    json!({
        "wrong": [], "contract": contract, "text": contract::render(&contract),
        "changed": guessed::changed(from, &contract),
    })
}

/// What a file's table is declared as: its fields as the contract says
/// them, written by people afterwards (`by_hand`) where it was connected
/// once, and kept by its pipeline where kept in sync (the client offers no
/// writing of its rows: what is written otherwise is made what the file
/// says by the next round, and named in its report); and, where the file
/// is in a folder a table keeps private, read only by whoever holds that.
///
/// A row is known by the contract's first field where that is text (the
/// file's first column, as a person reads the file): it is said to call
/// the row (`calls: 1`), so that the table's bold first column is it and
/// a row is named by it wherever it is named, and not by whichever text
/// comes first by name (`Email` before `Name`).
pub fn declared(contract: &Contract, private: Option<&str>) -> Value {
    let synced = contract.sync.when != "once";
    let mut fields = serde_json::Map::new();
    for (at, field) in contract.fields.iter().enumerate() {
        let mut about = json!({ "type": field.kind });
        if field.kind == "choice" {
            about["of"] = json!(field.of);
        }
        if at == 0 && field.kind == "text" {
            about["calls"] = json!(1);
        }
        if let serde_json::Value::Object(about) = &mut about {
            about.extend(field.said());
        }
        fields.insert(field.to.clone(), about);
    }
    let mut declared = json!({
        "name": kernel::text::slug(&contract.fills),
        "title": contract.name,
        "description": match synced {
            true => format!("Kept in sync with {} by `{}`.", contract.source.path, contract.sync.key),
            false => format!("Came from {}, connected once.", contract.source.path),
        },
        "fields": fields,
        "by_hand": !synced,
        "anew": true,
        // Its columns in the order the contract says them: the fields alone are kept in the order of their letters.
        "views": { "all": { "kind": "table", "columns": contract.fields.iter().map(|field| &field.to).collect::<Vec<_>>() } },
        "history": typed::through::history(),
    });
    if let Some(scope) = private {
        declared["reads"] = json!(scope);
    }
    declared
}
