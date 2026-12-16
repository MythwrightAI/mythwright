//! What a table is about, as the client reads it beside its rows: a window of the rows a view shows
//! (`GET …/rows`), what is counted of the view (`…/rows/counted`), how many comments each row has and who spoke on
//! each (`…/commented`, `…/talked`), and the rows that name a row (`GET /api/records/{id}/named`). Each is a door to
//! the route the client calls, read as whoever asks may read it; nothing is worked out here.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode, table as laid};
use crate::shown::{list, show, text};

/// `table rows|counted|commented|talked <project> <table> ...`.
pub async fn table(client: &Client, args: &Args) -> Result<(), String> {
    let doing = args.word(1).unwrap_or_default();
    let (project, name) = (args.need(2, "the project")?, args.need(3, "the table")?);
    let at = format!("/api/collections/{}/{}", encode(project), encode(name));
    match doing {
        "rows" => rows(client, args, &at, name).await,
        "counted" => counted(client, args, &at, name).await,
        "commented" => {
            let read = client.get(&format!("{at}/commented")).await?;
            show(client, &read, || {
                let lines: Vec<Vec<String>> = read["commented"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(row, many)| vec![row.clone(), plural(many.as_u64().unwrap_or(0), "comment")])
                    .collect();
                match lines.is_empty() {
                    true => format!("nothing is said on any row of {name}"),
                    false => laid(&lines),
                }
            });
            Ok(())
        }
        _ => {
            let read = client.get(&format!("{at}/talked")).await?;
            show(client, &read, || {
                let lines: Vec<Vec<String>> = read["talked"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(row, who)| {
                        let names: Vec<&str> = list(who).iter().map(|one| text(one, "who")).collect();
                        vec![row.clone(), names.join(", ")]
                    })
                    .collect();
                match lines.is_empty() {
                    true => format!("nobody has said anything on a row of {name}"),
                    false => laid(&lines),
                }
            });
            Ok(())
        }
    }
}

fn plural(many: u64, one: &str) -> String {
    if many == 1 { format!("1 {one}") } else { format!("{many} {one}s") }
}

/// What is asked of a view, as the address says it: each flag given, by the name the route reads it by.
fn asked(args: &Args, flags: &[(&str, &str)]) -> String {
    let said: Vec<String> = flags
        .iter()
        .filter_map(|(flag, key)| args.value(flag).map(|value| format!("{key}={}", encode(value))))
        .collect();
    if said.is_empty() { String::new() } else { format!("?{}", said.join("&")) }
}

/// `table rows <project> <table> [--view V] [--sort a,-b] [--find W] [--query LINE] [--fields a,b] [--limit N]
/// [--after P | --before P]`: a window of the rows, a row a line with what it holds.
async fn rows(client: &Client, args: &Args, at: &str, name: &str) -> Result<(), String> {
    let flags = [
        ("view", "view"),
        ("sort", "sort"),
        ("find", "find"),
        ("query", "q"),
        ("fields", "fields"),
        ("limit", "limit"),
        ("after", "after"),
        ("before", "before"),
    ];
    let read = client.get(&format!("{at}/rows{}", asked(args, &flags))).await?;
    show(client, &read, || {
        let lines: Vec<Vec<String>> = list(&read["rows"])
            .iter()
            .map(|row| {
                let held =
                    row["data"].as_object().into_iter().flatten().filter(|(_, value)| !value.is_null());
                let said: Vec<String> =
                    held.map(|(field, value)| format!("{field} {}", worded(value))).collect();
                vec![text(row, "id").to_string(), said.join("  ")]
            })
            .collect();
        let mut said = match lines.is_empty() {
            true => format!("no row of {name} is in this window"),
            false => laid(&lines),
        };
        if let Some(after) = read["after"].as_str() {
            said.push_str(&format!("\n(more: --after {after})"));
        }
        said
    });
    Ok(())
}

/// A value as a line shows it: words as they are, and of something long how it begins.
fn worded(value: &Value) -> String {
    const MOST: usize = 60;
    let whole = match value {
        Value::String(words) => words.clone(),
        Value::Array(items) => items.iter().map(worded).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    };
    let first = whole.lines().next().unwrap_or_default();
    let cut: String = first.chars().take(MOST).collect();
    if cut.len() < whole.len() { format!("{}…", cut.trim_end()) } else { cut }
}

/// `table counted <project> <table> [--view V] [--figures points:sum,...] [--find W] [--query LINE]`: how many rows
/// the view shows of the table, its bands and its figures.
async fn counted(client: &Client, args: &Args, at: &str, name: &str) -> Result<(), String> {
    let flags = [("view", "view"), ("figures", "figures"), ("find", "find"), ("query", "q")];
    let read = client.get(&format!("{at}/rows/counted{}", asked(args, &flags))).await?;
    show(client, &read, || {
        let count = read["count"].as_u64().unwrap_or(0);
        let of = read["of"].as_u64().unwrap_or(0);
        let mut lines = vec![match read["whole"].as_bool() {
            Some(false) => format!(
                "at least {count} of {of} rows of {name} so far, {} of them looked through",
                read["looked"].as_u64().unwrap_or(0)
            ),
            _ => format!("{count} of {of} rows of {name}"),
        }];
        for band in list(&read["bands"]) {
            let key = match &band["key"] {
                Value::Null => "(nothing)".to_string(),
                key => worded(key),
            };
            lines.push(format!("  {key}: {}", band["count"].as_u64().unwrap_or(0)));
        }
        if let Some(more) = read["more_bands"].as_u64().filter(|more| *more > 0) {
            lines.push(format!("  and {more} more bands"));
        }
        for (field, figure) in read["figures"].as_object().into_iter().flatten() {
            let figure = if figure.is_null() { "-".to_string() } else { worded(figure) };
            lines.push(format!("{field}: {figure}"));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `record named <record> [--table T --field F]`: the rows that name a row, by each relation shown on its table, or
/// by the one said.
pub async fn named(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the record")?;
    let query = asked(args, &[("table", "table"), ("field", "field")]);
    let read = client.get(&format!("/api/records/{}/named{query}", encode(id))).await?;
    show(client, &read, || {
        let mut lines = Vec::new();
        for relation in list(&read["named"]) {
            let rows = list(&relation["rows"]);
            let of = format!("{} by {}", text(relation, "table"), text(relation, "field"));
            if rows.is_empty() {
                lines.push(format!("{of}: none"));
                continue;
            }
            lines.push(format!("{of}:"));
            for row in rows {
                let title =
                    row["data"]["title"].as_str().map(|title| format!("  {title}")).unwrap_or_default();
                lines.push(format!("  {}{title}", text(row, "id")));
            }
        }
        match lines.is_empty() {
            true => format!(
                "nothing is shown naming {id}: name a relation with `--table <table> --field <column>`, or turn one \
                 on to show on its table (`{} table column <project> <table> <column> --show-on on`)",
                brand::CLI
            ),
            false => lines.join("\n"),
        }
    });
    Ok(())
}
