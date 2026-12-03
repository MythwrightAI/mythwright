//! The actions smart connect's blueprint (`std/connect`) decides: the
//! file read, the floor contract guessed, a contract checked (an agent's
//! answer or a person's text), the proposal said to wait, the table made
//! and its rows loaded (`crate::load`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionCx, ActionError, ActionResult, Registry};
use kernel::{BoxFut, Fields, Principal};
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
    names_only: bool,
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
    read::said(path, &bytes, names_only, private).map_err(kernel::Error::invalid)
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
            let names_only = args.get("names_only").and_then(Value::as_bool).unwrap_or(false);
            let said = reading(&studio, &project, &text(&args, "path"), names_only, cx.principal()).await?;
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
            let (tables, pipelines) = taken(&studio, &project, Some(cx.instance()), cx.principal()).await?;
            let floor = guessed::floor(&read, &tables, &pipelines);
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
            let (tables, pipelines) = taken(&studio, &project, Some(cx.instance()), cx.principal()).await?;
            Ok(checked(&args, &read, &floor, &tables, &pipelines))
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
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("place", "the number of what was said, in the journal the project keeps");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let project = project_of(&cx, &args)?;
            let data = json!({
                "project": project, "instance": cx.instance(), "run": cx.run(), "path": text(&args, "path"),
                "pipeline": text(&args, "pipeline"), "table": text(&args, "table"), "by": text(&args, "by"),
                "floor": args.get("floor").and_then(Value::as_bool).unwrap_or(false),
            });
            let said = cx.engine().journal().emit(PROPOSED, cx.source(), data).await?;
            Ok(json!({ "place": said.seq }))
        })
    });

    let held = studio.clone();
    let spec = ActionSpec::new(
        "connect.make",
        "Make the table a file's approved contract fills: its fields as the contract says, written by hand afterwards, kept as private as the file.",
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
                studio.collections.ensure(&project, &name, spec, Some(cx.instance()), cx.principal()).await?;
            let records = studio.collections.count(&made).await?;
            Ok(json!({ "project": project, "name": made.name, "records": records }))
        })
    });

    crate::load::register(registry, studio);
}

/// What checking `args` (an agent's `reply`, or a person's `text`) against
/// the file `read` and its `floor` comes to.
pub fn checked(
    args: &Fields,
    read: &Read,
    floor: &Contract,
    tables: &[String],
    pipelines: &[String],
) -> Value {
    let reply = text(args, "reply");
    let (said, held) = match reply.is_empty() {
        false => (guessed::in_answer(&reply), Some(read.source())),
        true => (Some(text(args, "text")).filter(|one| !one.is_empty()), None),
    };
    let Some(said) = said else {
        return json!({ "wrong": ["it said no contract: one block of TOML, marked `toml`"] });
    };
    let contract = match contract::read_held(&said, held.as_ref()) {
        Ok(contract) => contract,
        Err(wrong) => return json!({ "wrong": wrong }),
    };
    let wrong = guessed::for_file(&contract, read, tables, pipelines);
    if !wrong.is_empty() {
        return json!({ "wrong": wrong });
    }
    json!({
        "wrong": [], "contract": contract, "text": contract::render(&contract),
        "changed": guessed::changed(floor, &contract),
    })
}

/// What a file's table is declared as: its fields as the contract says
/// them, written by people afterwards (`by_hand`), and, where the file is
/// in a folder a table keeps private, read only by whoever holds that.
///
/// A row is known by the contract's first field where that is text (the
/// file's first column, as a person reads the file): it is said to call
/// the row (`calls: 1`), so that the table's bold first column is it and
/// a row is named by it wherever it is named, and not by whichever text
/// comes first by name (`Email` before `Name`).
pub fn declared(contract: &Contract, private: Option<&str>) -> Value {
    let mut fields = serde_json::Map::new();
    for (at, field) in contract.fields.iter().enumerate() {
        let mut about = json!({ "type": field.kind });
        if field.kind == "choice" {
            about["of"] = json!(field.of);
        }
        if at == 0 && field.kind == "text" {
            about["calls"] = json!(1);
        }
        fields.insert(field.to.clone(), about);
    }
    let mut declared = json!({
        "name": kernel::text::slug(&contract.fills),
        "title": contract.name,
        "description": format!("Came from {}, connected once.", contract.source.path),
        "fields": fields,
        "by_hand": true,
        "anew": true,
        // Its columns in the order the contract says them: the fields alone are kept in the order of their letters.
        "views": { "all": { "kind": "table", "columns": contract.fields.iter().map(|field| &field.to).collect::<Vec<_>>() } },
        "history": {
            "record.created": "{actor} added it",
            "record.updated": "{actor} {changes}",
            "record.removed": "{actor} removed it",
        },
    });
    if let Some(scope) = private {
        declared["reads"] = json!(scope);
    }
    declared
}
