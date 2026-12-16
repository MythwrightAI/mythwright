//! `table`: what is done to a project's table as a whole (`help table`):
//! it removed into the Trash, with everything of it, given back whole by
//! `trash restore`; and one of its columns, said or changed as the client
//! changes it from the column's menu (`PATCH …/fields/{field}`): what it is
//! called, what it holds and offers, whether its words open a file, and
//! whether the rows a relation names show the rows that name them, where
//! it stands among the table's columns, and the icon it is drawn with
//! (`…/fields/{field}/icon`); and a column added or taken away, as Add a
//! property and a column's Delete property do (`POST …/fields`, `DELETE
//! …/fields/{field}`). What a table is about, its rows a window at a time and its Analytics, is read by
//! `commanded`'s `rowed` and `analysed`.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

pub async fn table(client: &Client, args: &Args) -> Result<(), String> {
    if args.word(1) == Some("column") {
        return column(client, args).await;
    }
    if args.word(1) == Some("columns") {
        return columns(client, args).await;
    }
    match args.word(1) {
        Some("rows" | "counted" | "commented" | "talked") => {
            return commanded::rowed::table(client, args).await;
        }
        Some("activity") => return commanded::analysed::table(client, args).await,
        Some("remove") => {}
        said => {
            return Err(format!(
                "`{}` is not something `table` does: rows, counted, commented, talked or activity <project> \
                 <table>, remove <project> <table>, column <project> <table> <field>, or columns add|remove \
                 <project> <table> ... (`{} help table`)",
                said.unwrap_or_default(),
                brand::CLI
            ));
        }
    }
    let (project, name) = (args.need(2, "the project")?, args.need(3, "the table")?);
    let gone: Value = client
        .call(Method::DELETE, &format!("/api/collections/{}/{}", encode(project), encode(name)), None)
        .await?;
    show(client, &gone, || match (gone["trash"].as_str(), gone["kept"].as_u64()) {
        (Some(id), kept) => format!(
            "{name} of {project} is in the Trash, whole{}: `{} trash restore {id}` gives it back.",
            kept.map(|days| format!(", for {days} days")).unwrap_or_default(),
            brand::CLI
        ),
        (None, _) => format!("{name} of {project} is gone: this factory keeps nothing deleted in the Trash."),
    });
    Ok(())
}

/// `table columns add <project> <table> <label> [--kind K] [--of a,b] [--like <column>] [--button <json>]`, and
/// `table columns remove <project> <table> <column>`: a column added, as Add a property adds one, or one somebody
/// added taken away with what the rows held in it.
async fn columns(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let doing = args.word(2).unwrap_or_default();
    if !matches!(doing, "add" | "remove") {
        return Err(format!(
            "`table columns` adds a column or removes one: `{cli} table columns add <project> <table> <label>` or \
             `{cli} table columns remove <project> <table> <column>` (`{cli} help table`)"
        ));
    }
    let (project, name) = (args.need(3, "the project")?, args.need(4, "the table")?);
    let at = format!("/api/collections/{}/{}/fields", encode(project), encode(name));
    if doing == "remove" {
        let field = args.need(5, "the column, by its name")?;
        let table: Value = client.call(Method::DELETE, &format!("{at}/{}", encode(field)), None).await?;
        show(client, &table, || {
            format!("{field} is taken away from {name} of {project}, with what its rows held")
        });
        return Ok(());
    }
    let (kind, of, like, button) =
        (args.value("kind"), args.value("of"), args.value("like"), args.value("button"));
    let label = args.need(5, "what the new column is called, as in `Due date`")?;
    let mut body = json!({ "label": label });
    if let Some(kind) = kind {
        body["kind"] = json!(kind);
    }
    if let Some(of) = of {
        body["of"] = json!(of.split(',').map(str::trim).filter(|one| !one.is_empty()).collect::<Vec<_>>());
    }
    if let Some(like) = like {
        body["like"] = json!(like);
    }
    if let Some(button) = button {
        body["button"] = serde_json::from_str(button)
            .map_err(|err| format!("`--button` is what a press does, as JSON (`{cli} help table`): {err}"))?;
    }
    let added: Value = client.post(&at, body).await?;
    let field = added["field"].as_str().unwrap_or_default().to_string();
    let one = added["table"]["fields"]
        .as_array()
        .and_then(|fields| fields.iter().find(|one| one["name"] == field.as_str()))
        .cloned()
        .unwrap_or_else(|| json!({ "name": field }));
    show(client, &added, || format!("added to {name} of {project}: {}", typed::columned::said(&one)));
    Ok(())
}

/// `table column <project> <table> <field> [--label …]`: a column as it is, or changed as one flag says.
async fn column(client: &Client, args: &Args) -> Result<(), String> {
    // The icon it is drawn with is a route of its own: chosen, or as declared again.
    if let Some(icon) = args.value("icon") {
        let (project, name, field) =
            (args.need(2, "the project")?, args.need(3, "the table")?, args.need(4, "the column")?);
        let path =
            format!("/api/collections/{}/{}/fields/{}/icon", encode(project), encode(name), encode(field));
        let table: Value = match icon {
            "declared" => client.call(Method::DELETE, &path, None).await?,
            icon => client.call(Method::PUT, &path, Some(json!({ "icon": icon }))).await?,
        };
        return said_of(client, &table, project, name, field, false);
    }
    let change = typed::columned::asked(
        &|name| args.values(name).into_iter().map(str::to_string).collect(),
        &|name| args.has(name),
    )?;
    let placed = change.as_ref().is_some_and(typed::placed::asks);
    let (project, name, field) =
        (args.need(2, "the project")?, args.need(3, "the table")?, args.need(4, "the column")?);
    let table: Value = match change {
        Some(body) => {
            let path =
                format!("/api/collections/{}/{}/fields/{}", encode(project), encode(name), encode(field));
            client.call(Method::PATCH, &path, Some(body)).await?
        }
        None => {
            let read: Value = client
                .call(Method::GET, &format!("/api/collections?project={}", encode(project)), None)
                .await?;
            let all = read["collections"].as_array().cloned().unwrap_or_default();
            all.into_iter()
                .find(|one| one["name"] == name)
                .ok_or_else(|| format!("{project} has no table called {name}"))?
        }
    };
    said_of(client, &table, project, name, field, placed)
}

/// One column of `table` said as it now is; where it was put somewhere, among the table's columns as they stand.
fn said_of(
    client: &Client,
    table: &Value,
    project: &str,
    name: &str,
    field: &str,
    placed: bool,
) -> Result<(), String> {
    let fields = table["fields"].as_array().cloned().unwrap_or_default();
    let one = fields
        .iter()
        .find(|one| one["name"] == field)
        .cloned()
        .ok_or_else(|| format!("{name} of {project} has no column called {field}"))?;
    // Put somewhere, it is said among the table's columns as they now stand.
    let order: Vec<&str> = fields.iter().filter_map(|one| one["name"].as_str()).collect();
    show(client, &one, || match placed {
        true => format!("{}\nstands among: {}", typed::columned::said(&one), order.join(", ")),
        false => typed::columned::said(&one),
    });
    Ok(())
}
