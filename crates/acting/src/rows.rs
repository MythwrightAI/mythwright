//! `rows.read` and `rows.keyed`: a table read as what its rows come to,
//! and the rows whose one cell says one thing, read a window at a time as
//! a page reads a filtered view, and handed back alone (card 843). What
//! the rows come to is the kernel's, read of a table's fields and rows by
//! the studio (`studio::rows`), which leaves out a column somebody added.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::text::slug;
use runner::{ActionError, Registry};
use serde_json::{Map, Value};
use studio::rows::{asked_as, read};

use crate::actions::{add, project_of, text};
use studio::Studio;
use studio::window::{Asked as Windowed, Reading};

/// The most rows `rows.keyed` hands back: a key names one, and a second is said so the caller can tell.
const KEYED: usize = 2;

/// The view a keyed read is: every row whose `cell` says `says`, as a filter of the reader's own says it.
fn keyed_view(cell: &str, says: &Value) -> Value {
    let said = match says {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    serde_json::json!({ "name": "keyed", "kind": "table", "filter": [{ "field": cell, "is": "any", "value": [said] }] })
}

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "rows.keyed",
            "Find the rows of a table whose cell says a thing, read a window at a time as a filtered view is, and \
             nothing else of it: the row a key names, in a table of any size.",
        )
        .deciding()
        .required("collection", T::String, "the table's name")
        .required("cell", T::String, "the cell, by its name")
        .required("says", T::Any, "what it is to say")
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("records:read")
        .output("row", "the first row that says it, its `id` and its cells; none where none does")
        .output("rows", "the rows that say it, two at most, each as `row` is")
        .output("count", "how many those are, two at most")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let name = slug(&text(&args, "collection").unwrap_or_default());
            let cell = text(&args, "cell").unwrap_or_default();
            let collection = studio.collections.get(&project, &name).await?;
            if collection.field(&cell).is_none() {
                return Err(ActionError::new(format!("`{name}` has no cell called `{cell}`")));
            }
            let view = keyed_view(&cell, args.get("says").unwrap_or(&Value::Null));
            let mut asked = Windowed {
                view: Some("keyed".into()),
                drafted: Some(view),
                limit: KEYED,
                ..Windowed::default()
            };
            // A walk that looked at as much as one answer may and found too few says where it got to: read on from there.
            let mut found: Vec<Value> = Vec::new();
            loop {
                let window = studio.records.window(&project, &name, &asked, cx.principal()).await?;
                found.extend(window.rows);
                match window.after {
                    Some(after) if found.len() < KEYED && window.short => asked.reading = Reading::After(after),
                    _ => break,
                }
            }
            found.truncate(KEYED);
            let rows: Vec<Value> = found
                .into_iter()
                .map(|row| {
                    let mut cells = row["data"].as_object().cloned().unwrap_or_default();
                    cells.insert("id".into(), row["id"].clone());
                    Value::Object(cells)
                })
                .collect();
            Ok(serde_json::json!({ "row": rows.first().cloned(), "count": rows.len(), "rows": rows }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "rows.read",
            "Read a table's rows as they are taken: each with what it leaves unsaid filled in, and what can be \
             said of them together.",
        )
        .deciding()
        .required("collection", T::String, "the table's name")
        .arg("project", T::String, "which project (default: this instance's)")
        .arg("written_with", T::String, "require this scope of the reader, the table's writers and whoever authorized each row's cells")
        .arg("fill", T::Object, "what a cell that says nothing is taken to say, by cell: a value or a form. A cell with nothing here is filled by its kind: nothing for a number, false for a flag, none for a list, empty text otherwise")
        .within("fill", kernel::inside::GIVEN)
        .arg("once", T::String, "a cell in which each row is to say what no earlier row says: each row is given `again`, and those that say it again are listed")
        .arg("had", T::List, "the rows there were before, by id, to say which were taken away")
        .arg("adding", T::String, "a cell whose numbers are added up over the rows, leaving out those that say `once` again")
        .arg("counting", T::Object, "for each row, figures over rows of other lists, by the name each is given: the row is given what the figure comes to under the name, and how many rows it was over as `<name>_rows`")
        .within("counting", kernel::inside::COUNTING)
        .arg("giving", T::Object, "what each row is given, by cell, once it is filled, marked (`again`) and counted: a value or a form, as `fill` takes them")
        .within("giving", kernel::inside::GIVEN)
        .arg("gathering", T::Object, "lists of what one cell says, by the name each is given, in the order of the rows")
        .within("gathering", kernel::inside::GATHERING)
        .arg("saying", T::Object, "what a row is to say, by cell, to be one of `those`; a row is one of them when it says all of it")
        .within("saying", kernel::inside::SAYING)
        .arg(
            "only",
            T::List,
            "the only things given back, by name (`chosen`, `count`, `those`, ...): what the step keeps, where it \
             decides on a few rows of a large table and is not to keep the table itself in every run (card 1130)",
        )
        .capability("records:read")
        .output("rows", "each row: its `id`, every cell the table declares or `fill` names, and what `once` and `counting` add")
        .output("ids", "the rows there are now, by id")
        .output("count", "how many rows there are")
        .output("those", "the rows that say what `saying` asks, by id; none where it asks nothing")
        .output("others", "the rows that do not, by id; none where `saying` asks nothing")
        .output("chosen", "the rows that say what `saying` asks, as `rows` gives them; none where it asks nothing")
        .output("gathered", "each list `gathering` asks for, by its name")
        .output("gone", "those of `had` that are no longer there")
        .output("went", "how many those are")
        .output("again", "the rows that say in the `once` cell what an earlier row says, each with that row as `first`")
        .output("sum", "what the `adding` cell comes to")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let name = slug(&text(&args, "collection").unwrap_or_default());
            let collection = studio.collections.get(&project, &name).await?;
            let records = studio.records.list(&project, &name, cx.principal()).await?;
            if let Some(scope) = text(&args, "written_with") {
                studio.check_writers(&collection, &records, &scope, cx.principal()).await?;
            }
            let records: Vec<(String, Map<String, Value>)> =
                records.into_iter().map(|record| (record.id, record.data)).collect();
            let asked = asked_as(&args);
            read(&name, &collection.fields, &records, &asked)
        },
    );
}
