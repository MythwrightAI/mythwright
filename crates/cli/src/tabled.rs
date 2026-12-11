//! `table`: what is done to a project's table as a whole (`help table`):
//! it removed into the Trash, with everything of it, given back whole by
//! `trash restore`; and one of its columns, said or changed as the client
//! changes it from the column's menu (`PATCH …/fields/{field}`): what it is
//! called, what it holds and offers, whether its words open a file, and
//! whether the rows a relation names show the rows that name them, and
//! where it stands among the table's columns.

use reqwest::Method;
use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

pub async fn table(client: &Client, args: &Args) -> Result<(), String> {
    if args.word(1) == Some("column") {
        return column(client, args).await;
    }
    if args.word(1) != Some("remove") {
        let said = args.word(1).unwrap_or_default();
        return Err(format!(
            "`{said}` is not something `table` does: remove <project> <table>, or column <project> <table> <field>"
        ));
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

/// `table column <project> <table> <field> [--label …]`: a column as it is, or changed as one flag says.
async fn column(client: &Client, args: &Args) -> Result<(), String> {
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
