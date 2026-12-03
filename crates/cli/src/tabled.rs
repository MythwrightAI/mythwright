//! `table`: what is done to a project's table as a whole (`help table`):
//! it removed into the Trash, with everything of it, given back whole by
//! `trash restore`.

use reqwest::Method;
use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

pub async fn table(client: &Client, args: &Args) -> Result<(), String> {
    if args.word(1) != Some("remove") {
        let said = args.word(1).unwrap_or_default();
        return Err(format!("`{said}` is not something `table` does: remove <project> <table>"));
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
