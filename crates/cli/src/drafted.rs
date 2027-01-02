//! `record draft`: what whoever asks changed of a table's view and kept to themselves, as the client keeps it while
//! a view's filter or order is changed and not saved (`…/views/{view}/draft`): said, kept as given, saved for
//! everybody, or thrown away. And `record batch`: one thing done to many rows of a table at once, as a choice of
//! rows in the client does (`…/records/batch`): the same values given to each, or all of them put in the Trash as
//! one thing.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::records::{fields_of, over, written};
use crate::work::{list, show};

/// `record draft <project> <table> <view> [keep <view-json> | save | reset]`.
pub async fn draft(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
    let view = args.need(4, "the view, by its name as `record views` lists it")?;
    let at =
        format!("/api/collections/{}/{}/views/{}/draft", encode(project), encode(collection), encode(view));
    match args.word(5) {
        None => {
            let path = format!("/api/collections/{}/{}/views", encode(project), encode(collection));
            let found = client.get(&path).await?;
            let mine =
                list(&found["drafts"]).iter().find(|one| one["name"] == view).cloned().unwrap_or(Value::Null);
            show(client, &mine, || match &mine {
                Value::Null => {
                    format!("you have changed nothing of `{view}` of `{collection}` that is not saved")
                }
                changed => serde_json::to_string_pretty(changed).unwrap_or_default(),
            });
        }
        Some("keep") => {
            let said = args.need(6, "the view as you changed it, as JSON, as saving one says it")?;
            let changed: Value = serde_json::from_str(said).map_err(|err| {
                format!(
                    "the view is JSON, as saving one says it (`{{\"kind\": \"table\", \"filter\": [...]}}`, \
                     `{cli} help record`): {err}"
                )
            })?;
            let kept = client.call(Method::PUT, &at, Some(changed)).await?;
            show(client, &kept, || {
                format!(
                    "your change to `{view}` of `{collection}` is kept, yours alone until saved: \
                     `{cli} record draft {project} {collection} {view} save` saves it for everybody"
                )
            });
        }
        Some("save") => {
            let saved = client.post(&format!("{at}/save"), json!({})).await?;
            show(client, &saved, || {
                format!("`{view}` of `{collection}` is saved as you changed it, for everybody")
            });
        }
        Some("reset") => {
            let reset = client.call(Method::DELETE, &at, None).await?;
            show(client, &reset, || format!("`{view}` of `{collection}` is as it is saved again, for you"));
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not done to a view's draft: keep <view-json>, save or reset (`{cli} help record`)"
            ));
        }
    }
    Ok(())
}

/// `record batch <project> <table> <record>[,<record>...] <field=value>... | remove [--override]`.
pub async fn batch(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let over = over(args);
    let literal = args.has("literal");
    let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
    let ids: Vec<&str> = args
        .need(4, "the rows, each by its id, a comma between")?
        .split(',')
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .collect();
    let said = args.words_from(5);
    let remove = said.iter().any(|word| word == "remove");
    let body = match (remove, said.len()) {
        (true, 1) => json!({ "ids": ids, "remove": true }),
        (true, _) => {
            return Err(
                "one thing to the rows at once: the values given to each, or `remove`, not both".into()
            );
        }
        (false, 0) => {
            return Err(format!(
                "say what is done to each: `field=value`... as `{cli} record set` takes them, or `remove`"
            ));
        }
        (false, _) => {
            let fields = written(&said, &fields_of(client, project, collection).await?, None, literal)?;
            json!({ "ids": ids, "fields": fields })
        }
    };
    let path = format!("/api/collections/{}/{}/records/batch{over}", encode(project), encode(collection));
    let done = client.post(&path, body).await?;
    show(client, &done, || match done["trash"].as_str() {
        Some(trash) => format!(
            "{} rows of {collection} are in the Trash, as one: `{cli} trash restore {trash}` gives them back together",
            done["removed"].as_u64().unwrap_or(ids.len() as u64)
        ),
        None if remove => {
            format!("{} rows of {collection} are gone", done["removed"].as_u64().unwrap_or_default())
        }
        None => {
            let changed: Vec<&str> = list(&done["changed"]).iter().filter_map(Value::as_str).collect();
            match changed.is_empty() {
                true => format!("each of the {} rows held that already", ids.len()),
                false => format!("changed {}", changed.join(", ")),
            }
        }
    });
    Ok(())
}
