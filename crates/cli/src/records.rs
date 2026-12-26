//! Commands about the records of a collection a behaviour declared: a
//! project's sprints, its releases, whatever it keeps beside its board.

use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::work::{list, show, text};

/// A value as it is shown: words as they are, anything else as it is written.
fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items.iter().map(shown).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// How something shown begins, where it is too long for a line of a list:
/// its first line, and of that no more than fits.
fn begins(shown: &str) -> String {
    const MOST: usize = 60;
    let first = shown.lines().next().unwrap_or_default();
    let cut: String = first.chars().take(MOST).collect();
    if cut.len() < shown.len() { format!("{}…", cut.trim_end()) } else { cut }
}

/// What a record holds, a field after another, leaving out what it has none of.
fn held(record: &Value) -> Vec<(String, String)> {
    record["data"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| (name.clone(), shown(value)))
        .collect()
}

/// When a record was made and last edited and by whom, which every record
/// has and nobody writes: a line each, after what it holds.
fn stamped(record: &Value) -> Vec<String> {
    let when = |at: &str| record[at].as_i64().filter(|at| *at > 0).map(kernel::clock::rfc3339);
    let who = |by: &str| record[by].as_str().map(|by| format!(" by {by}")).unwrap_or_default();
    let mut lines = Vec::new();
    if let Some(made) = when("created") {
        lines.push(format!("  created: {made}{}", who("created_by")));
    }
    if let Some(edited) = when("edited") {
        lines.push(format!("  last edited: {edited}{}", who("edited_by")));
    }
    lines
}

/// What a project's collection is made of: its fields, each with its `kind`.
pub(crate) async fn fields_of(
    client: &Client,
    project: &str,
    collection: &str,
) -> Result<Vec<Value>, String> {
    let declared = client.get(&format!("/api/collections?project={}", encode(project))).await?;
    Ok(list(&declared["collections"])
        .iter()
        .find(|one| one["name"] == collection)
        .map(|one| list(&one["fields"]).to_vec())
        .unwrap_or_default())
}

fn standard_input() -> Result<String, String> {
    std::io::read_to_string(std::io::stdin())
        .map_err(|why| format!("could not read standard input as text: {why}"))
}

fn file_text(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|why| {
        format!("could not read `{path}` as text: {why}. To give the value directly, omit `--file`.")
    })
}

pub(crate) fn board_body(args: &Args) -> Result<Option<String>, String> {
    let literal = args.has("literal");
    match (args.value("body"), args.values("file").as_slice()) {
        (Some("-"), []) if !literal => standard_input().map(Some),
        (body, []) => Ok(body.map(str::to_owned)),
        (None, [file]) => {
            let path = file
                .strip_prefix("body=")
                .filter(|path| !path.is_empty())
                .ok_or("`board add` takes `--file body=PATH`")?;
            file_text(path).map(Some)
        }
        _ => Err("give the card's details once with `--body TEXT` or `--file body=PATH`".into()),
    }
}

pub(crate) fn assignments(args: &Args, from: usize) -> Result<Vec<String>, String> {
    let mut pairs = args.words_from(from);
    if !args.has("literal") {
        let mut readers = pairs.iter_mut().filter(|pair| matches!(pair.split_once('='), Some((_, "-"))));
        if let Some(pair) = readers.next() {
            if readers.next().is_some() {
                return Err("only one field can read from standard input with `-`".into());
            }
            pair.pop();
            pair.push_str(&standard_input()?);
        }
    }
    // Only explicit file arguments name paths. Handles and page ids begin with @.
    for file in args.values("file") {
        let (name, path) = file
            .split_once('=')
            .filter(|(name, path)| !name.is_empty() && !path.is_empty())
            .ok_or("`--file` needs `field=path`, as in `--file body=details.md`")?;
        pairs.push(format!("{name}={}", file_text(path)?));
    }
    Ok(pairs)
}

/// What the words `name=value` say a record holds, each value made what
/// its field keeps: a number for a number, a list for a list. A field
/// that is not one of the collection's is sent as it was written, and
/// the daemon says which fields there are. `was` is what the record
/// holds now, where it is there already, which `name+=value` adds to.
pub(crate) fn written(
    words: &[String],
    fields: &[Value],
    was: Option<&Value>,
) -> Result<Map<String, Value>, String> {
    let pairs: Vec<_> = words.iter().map(String::as_str).collect();
    if pairs.is_empty() {
        return Err("missing what it holds: one or more of `field=value`, as in `title=November`".into());
    }
    said(&pairs, fields, was)
}

/// The same, of a collection that is asked what it is made of first: for
/// a command that takes what a record holds some other way than as its
/// last words (`board add ... --field after=shop-1,shop-2`), or that
/// reads the record itself (`board set`).
pub async fn held_by(
    client: &Client,
    project: &str,
    collection: &str,
    pairs: &[&str],
    was: Option<&Value>,
) -> Result<Map<String, Value>, String> {
    let fields = fields_of(client, project, collection).await?;
    let mut given = said(pairs, &fields, was)?;
    named_by_title(client, project, &fields, &mut given).await?;
    Ok(given)
}

/// A field that names one record (`record`) given what the record is
/// called, and not its id, given its id: `kind=Bug` is the board's kind
/// called Bug. What names nothing by either is sent as it was written,
/// and the daemon says why it names nothing.
async fn named_by_title(
    client: &Client,
    project: &str,
    fields: &[Value],
    given: &mut Map<String, Value>,
) -> Result<(), String> {
    for field in fields.iter().filter(|field| field["kind"] == "record") {
        let (name, of) = (text(field, "name"), field["of"][0].as_str().unwrap_or_default());
        let Some(Value::String(said)) = given.get(name) else { continue };
        let looks_like_id =
            said.starts_with(&format!("{project}-")) && said.ends_with(|end: char| end.is_ascii_digit());
        if said.trim().is_empty() || looks_like_id {
            continue;
        }
        let path = format!("/api/collections/{}/{}/records", encode(project), encode(of));
        let records = client.get(&path).await?;
        let wanted = said.trim().to_lowercase();
        let found = list(&records["records"]).iter().find(|record| {
            record["data"]["title"].as_str().is_some_and(|title| title.trim().to_lowercase() == wanted)
        });
        if let Some(id) = found.and_then(|record| record["id"].as_str()) {
            given.insert(name.to_string(), json!(id));
        }
    }
    Ok(())
}

/// The things a list is written as after `=`: the words between commas.
pub fn between_commas(value: &str) -> Vec<Value> {
    value.split(',').map(str::trim).filter(|item| !item.is_empty()).map(|item| json!(item)).collect()
}

/// What a list comes to with `value` added to its end as one thing, as it
/// is written, commas and all (`name+=value`): after what was said of
/// the field before it among the same words, and where nothing was, after
/// what the record holds now (`was`, its fields), which is nothing for
/// one that is being added.
pub fn added(given: &Map<String, Value>, was: Option<&Value>, name: &str, value: &str) -> Value {
    let before = match given.get(name) {
        Some(said) => said.clone(),
        None => was.map(|was| was[name].clone()).unwrap_or(Value::Null),
    };
    let mut items = match before {
        Value::Array(items) => items,
        Value::Null => Vec::new(),
        one => vec![one],
    };
    if !value.is_empty() {
        items.push(json!(value));
    }
    Value::Array(items)
}

pub(crate) fn said(
    pairs: &[&str],
    fields: &[Value],
    was: Option<&Value>,
) -> Result<Map<String, Value>, String> {
    let mut given = Map::new();
    for pair in pairs {
        let (name, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("`{pair}` should be `field=value`, as in `title=November`"))?;
        let kind_of =
            |name: &str| fields.iter().find(|field| field["name"] == name).map(|field| text(field, "kind"));
        // One thing more of a list, whole: what holds a comma is said so;
        // and one more record named of those a field names (`after+=shop-4`).
        if let Some(name) = name.strip_suffix('+') {
            if !matches!(kind_of(name), Some("list" | "records")) {
                return Err(format!(
                    "`{name}+=` adds one thing to a list, and `{name}` is no list of this table's: say                      `{name}=<value>`"
                ));
            }
            let value = added(&given, was, name, value);
            given.insert(name.to_string(), value);
            continue;
        }
        let value = match kind_of(name) {
            _ if value.is_empty() => Value::Null,
            Some("number") => {
                serde_json::from_str::<serde_json::Number>(value).map_or_else(|_| json!(value), Value::Number)
            }
            Some("flag") => value.parse::<bool>().map_or_else(|_| json!(value), Value::Bool),
            Some("list") => Value::Array(between_commas(value)),
            _ => json!(value),
        };
        given.insert(name.to_string(), value);
    }
    Ok(given)
}

/// What was said of a write, and under it, where something that takes
/// its direction from the row had not taken it when it was answered, so.
fn untaken(answer: &Value, said: String) -> String {
    match answer["untaken"].as_str() {
        Some(untaken) => format!("{said}\n{untaken}"),
        None => said,
    }
}

/// A table's rows as they change (card 947, L1): its live stream (`/api/live`), each row the view shows with a `+`,
/// each that leaves it with a `-`, until the table is taken away. With `--json`, each frame as the stream says it.
async fn follow(client: &Client, project: &str, collection: &str, view: Option<&str>) -> Result<(), String> {
    let view = view.map(|view| format!("?view={}", encode(view))).unwrap_or_default();
    let mut response =
        client.stream(&format!("/api/live/{}/{}{view}", encode(project), encode(collection))).await?;
    let mut buffer = String::new();
    while let Some(chunk) =
        response.chunk().await.map_err(|err| format!("the table's stream broke: {err}"))?
    {
        buffer.push_str(&String::from_utf8_lossy(&chunk));
        while let Some(end) = buffer.find("\n\n") {
            let frame: String = buffer.drain(..end + 2).collect();
            let kind = frame.lines().find_map(|line| line.strip_prefix("event:")).map_or("", str::trim);
            let data = frame.lines().find_map(|line| line.strip_prefix("data:"));
            let Some(said) = data.and_then(|data| serde_json::from_str::<Value>(data.trim()).ok()) else {
                continue;
            };
            if client.json {
                println!("{}", json!({ "kind": kind, "said": said }));
                continue;
            }
            match kind {
                "row" => {
                    let cells: Vec<String> = held(&said["row"])
                        .into_iter()
                        .map(|(name, value)| format!("{name} {}", begins(&value)))
                        .collect();
                    println!("+ {}  {}", text(&said, "id"), cells.join("  "));
                }
                "gone" => println!("- {}", text(&said, "id")),
                "again" => println!("(read again whole: {})", text(&said, "why")),
                "ended" => println!("({})", text(&said, "said")),
                _ => {}
            }
        }
    }
    Ok(())
}

/// What a write asks of the daemon where it mends a row of a table written
/// by what keeps it, by hand (`--override`, `typed::kept`): nothing else.
pub(crate) fn over(args: &Args) -> &'static str {
    if args.has("override") { "?override=true" } else { "" }
}

pub async fn record(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("list") if args.has("follow") => {
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the collection")?);
            follow(client, project, collection, args.value("view")).await?;
        }
        Some("list") => {
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the collection")?);
            let found = client
                .get(&format!("/api/collections/{}/{}/records", encode(project), encode(collection)))
                .await?;
            show(client, &found, || {
                let rows: Vec<Vec<String>> = list(&found["records"])
                    .iter()
                    .map(|record| {
                        // A line a record: of something long (a document's
                        // text), how it begins. `show` has the whole of it.
                        let said: Vec<String> = held(record)
                            .into_iter()
                            .map(|(name, value)| format!("{name} {}", begins(&value)))
                            .collect();
                        vec![text(record, "id").to_string(), said.join("  ")]
                    })
                    .collect();
                if rows.is_empty() { format!("`{collection}` has no records yet") } else { table(&rows) }
            });
        }
        Some("add") => {
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the collection")?);
            let over = over(args);
            let words = assignments(args, 4)?;
            let fields = written(&words, &fields_of(client, project, collection).await?, None)?;
            let path = format!("/api/collections/{}/{}/records{over}", encode(project), encode(collection));
            let added = client.post(&path, json!({ "fields": fields })).await?;
            show(client, &added, || {
                untaken(&added, format!("added {} to {}", text(&added, "id"), text(&added, "collection")))
            });
        }
        Some("named") => commanded::rowed::named(client, args).await?,
        Some("show") => {
            let id = args.need(2, "the record")?;
            let found = client.get(&format!("/api/records/{}", encode(id))).await?;
            show(client, &found, || {
                let mut lines = vec![format!("{}  of {}", text(&found, "id"), text(&found, "collection"))];
                lines.extend(held(&found).into_iter().map(|(name, value)| format!("  {name}: {value}")));
                lines.extend(stamped(&found));
                lines.join("\n")
            });
        }
        Some("set") => {
            let (id, over) = (args.need(2, "the record")?, over(args));
            let words = assignments(args, 3)?;
            let path = format!("/api/records/{}", encode(id));
            let was = client.get(&path).await?;
            let declared = fields_of(client, text(&was, "project"), text(&was, "collection")).await?;
            let fields = written(&words, &declared, Some(&was["data"]))?;
            let now = client
                .call(Method::PATCH, &format!("{path}{over}"), Some(json!({ "fields": fields })))
                .await?;
            show(client, &now, || untaken(&now, format!("changed {}", text(&now, "id"))));
        }
        Some("remove") => {
            let (id, over) = (args.need(2, "the record")?, over(args));
            let gone =
                client.call(Method::DELETE, &format!("/api/records/{}{over}", encode(id)), None).await?;
            show(client, &gone, || {
                let said = match gone["with"].as_u64() {
                    Some(1) => format!("took {id} away, with the record under it"),
                    Some(with) => format!("took {id} away, with the {with} records under it"),
                    None => format!("took {id} away"),
                };
                untaken(&gone, said)
            });
        }
        Some("earlier") => crate::earlier::earlier(client, args).await?,
        Some(doing @ ("attach" | "attachments" | "detach")) => {
            crate::attached::record(client, args, doing).await?
        }
        // What was said is edited by whoever said it, and redacted or deleted by whoever manages the factory.
        Some("comment") if matches!(args.word(2), Some("edit" | "redact" | "delete")) => {
            let (id, seq) = (args.need(3, "the record")?, args.need(4, "the number it was said at")?);
            let path =
                format!("/api/records/{}/comments/{}", encode(id), encode(seq.trim_start_matches('#')));
            let (does, words, note) = (args.word(2).unwrap_or_default(), args.rest(5), args.value("note"));
            let (method, asked) = match does {
                "delete" if words.is_empty() => (Method::DELETE, json!({ "note": note })),
                "delete" => {
                    return Err("a comment that is deleted says nothing more: `--note` says why".into());
                }
                _ => (Method::PATCH, json!({ "body": words, "note": note, "redact": does == "redact" })),
            };
            let changed = client.call(method, &path, Some(asked)).await?;
            show(client, &changed, || match changed["stays"].as_str() {
                Some(stays) => format!("{}\n{stays}", text(&changed, "said")),
                None => text(&changed, "said").to_string(),
            });
        }
        Some("comment") => {
            let id = args.need(2, "the record")?;
            let said = args.rest(3);
            // Marks what was said on the words `--on` names resolved, or open again: it may then say nothing else.
            let resolved = match (args.has("resolve"), args.has("reopen")) {
                (true, true) => return Err("`--resolve` or `--reopen`, not both".into()),
                (true, false) => Some(true),
                (false, true) => Some(false),
                (false, false) => None,
            };
            if said.is_empty() && resolved.is_none() {
                return Err("missing what to say: `record comment <record> <words...>`".into());
            }
            // Private unless said: `--public` marks it, wherever among
            // the words it is written, and after `--` it is a word.
            let public = args.has("public");
            // About a few words of a document (`--on`), with what is either side of them and the headings over
            // them, which the daemon checks; without, it is about the whole record.
            let mut asked = json!({ "body": said, "public": public });
            if let Some(resolved) = resolved {
                asked["resolved"] = json!(resolved);
            }
            // A reply to a comment of the record, by its number (`seq`, which `board history` says):
            // put in that comment's thread.
            let reply_to = match args.value("reply-to") {
                Some(seq) => Some(seq.trim_start_matches('#').parse::<u64>().map_err(|_| {
                    format!("`--reply-to` takes the number of the comment it answers (its `seq` in the record's history), not `{seq}`")
                })?),
                None => None,
            };
            if let Some(seq) = reply_to {
                asked["parent"] = json!(seq);
            }
            if let Some(line) = args.value("line") {
                asked["line"] = json!(line);
            }
            if let Some(quote) = args.value("on") {
                let (before, after) = (args.value("before").unwrap_or(""), args.value("after").unwrap_or(""));
                let under = args.values("under");
                asked["anchor"] = json!({ "quote": quote, "before": before, "after": after, "under": under });
                // Words of an article the page links to, read beside it (card 1272): the part of the page they are in.
                if let Some(url) = args.value("article") {
                    asked["anchor"]["part"] = json!(kernel::onarticle::part_of(url.trim()));
                }
            } else if args.value("article").is_some() {
                return Err("`--article` says whose words `--on` quotes: give the words with `--on`".into());
            }
            let path = format!("/api/records/{}/comments", encode(id));
            let on = client.post(&path, asked).await?;
            show(client, &on, || match reply_to {
                Some(seq) => format!(
                    "replied {}to {seq} on {}",
                    if public { "publicly " } else { "" },
                    text(&on, "id")
                ),
                None => format!("said {}on {}", if public { "publicly " } else { "" }, text(&on, "id")),
            });
        }
        Some("title") => {
            // What a table is called for people, for everybody; its name stays what everything knows it by.
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let (said, usual) = (args.rest(4), args.has("usual"));
            if said.trim().is_empty() == !usual {
                return Err(format!(
                    "say what `{collection}` is to be called, or `--usual` to call it what the blueprint that made it calls it again, \
                     not both: `record title {project} {collection} <words...>`"
                ));
            }
            let path = format!("/api/collections/{}/{}/title", encode(project), encode(collection));
            let table = match usual {
                true => client.call(Method::DELETE, &path, None).await?,
                false => client.call(Method::PUT, &path, Some(json!({ "title": said }))).await?,
            };
            show(client, &table, || {
                let called = table["title_chosen"].as_str().or(table["title"].as_str()).unwrap_or(collection);
                format!("`{collection}` of `{project}` is called {called} now; its name is as it was")
            });
        }
        Some("kept") => {
            // Whether people write a table's rows, or only the commands and blueprints that keep it do.
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let by_hand = match args.need(4, "`by-hand` or `kept`")? {
                "by-hand" => true,
                "kept" => false,
                other => {
                    return Err(format!(
                        "`{other}` is neither: `record kept {project} {collection} kept` has its rows written only by \
                         what keeps it, and `by-hand` has people write them too"
                    ));
                }
            };
            let path = format!("/api/collections/{}/{}/by-hand", encode(project), encode(collection));
            let table = client.call(Method::PUT, &path, Some(json!({ "by_hand": by_hand }))).await?;
            show(client, &table, || match by_hand {
                true => format!("the rows of `{collection}` of `{project}` are written by hand"),
                false => format!(
                    "the rows of `{collection}` of `{project}` are written by what keeps it: the client offers nothing that writes one"
                ),
            });
        }
        Some("press") => {
            // A button of a row pressed: what it does, done as whoever presses it. Of a column of several, which one,
            // counted from 1 in the order they stand in its cells.
            let (record, button) =
                (args.need(2, "the record")?, args.need(3, "the button, by its column's name")?);
            let path = match args.word(4) {
                None => format!("/api/records/{}/press/{}", encode(record), encode(button)),
                Some(which) => {
                    let which: usize = which.parse().ok().filter(|which| *which > 0).ok_or_else(|| {
                        format!(
                            "`{which}` is not which of the column's buttons: say its number, counted from 1"
                        )
                    })?;
                    format!("/api/records/{}/press/{}/{which}", encode(record), encode(button))
                }
            };
            let done = client.post(&path, json!({})).await?;
            show(client, &done, || format!("`{button}` of `{record}` was pressed: {}", done["did"]));
        }
        Some("views") if args.word(4) == Some("remove") => {
            // A saved view removed, as its menu's Delete view does: never the last one everybody sees.
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let view = args.need(5, "the view, by its name as `record views` lists it")?;
            let path =
                format!("/api/collections/{}/{}/views/{}", encode(project), encode(collection), encode(view));
            let left = client.call(Method::DELETE, &path, None).await?;
            show(client, &left, || {
                let names: Vec<&str> =
                    list(&left["views"]).iter().filter_map(|one| one["name"].as_str()).collect();
                format!("`{view}` of `{collection}` is removed; its views now: {}", names.join(", "))
            });
        }
        Some("views") => {
            // The views of a table whoever asks sees, each with who sees it, and whether they changed it unsaved.
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let path = format!("/api/collections/{}/{}/views", encode(project), encode(collection));
            let found = client.get(&path).await?;
            show(client, &found, || views_said(&found));
        }
        Some("draft") => crate::drafted::draft(client, args).await?,
        Some("batch") => crate::drafted::batch(client, args).await?,
        Some("filter") => {
            // A view's filter said, or written whole as JSON: conditions all of which hold, groups of them joined by
            // "and" or by "or" (`{"any": [...]}`, `{"all": [...]}`), or `--none`.
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let view = args.need(4, "the view")?;
            let (none, given) = (args.has("none"), args.word(5));
            let path = format!("/api/collections/{}/{}/views", encode(project), encode(collection));
            let found = client.get(&path).await?;
            let mut saved =
                list(&found["views"]).iter().find(|one| one["name"] == view).cloned().ok_or_else(|| {
                    format!("`{collection}` of `{project}` has no view called `{view}` that you see")
                })?;
            let filter = match (none, given) {
                (true, _) => Value::Null,
                (false, Some(said)) => {
                    let filter: Value = serde_json::from_str(said).map_err(|error| {
                        format!(
                            "the filter is JSON, a list of conditions and groups, as `[{{\"field\": \"ms\", \"is\": \"ge\", \"value\": 20}}, {{\"any\": [...]}}]`: {error}"
                        )
                    })?;
                    if !filter.is_array() {
                        return Err(
                            "the filter is a list of conditions and groups, `[...]`, or `--none` for none"
                                .into(),
                        );
                    }
                    filter
                }
                (false, None) => {
                    let said = &saved["filter"];
                    show(client, said, || match said {
                        Value::Null => format!("`{view}` of `{collection}` is filtered by nothing"),
                        filter => serde_json::to_string_pretty(filter).unwrap_or_default(),
                    });
                    return Ok(());
                }
            };
            saved["filter"] = filter;
            saved["only"] = Value::Null;
            let kept = client.post(&path, saved).await?;
            show(client, &kept, || match none {
                true => format!("`{view}` of `{collection}` is filtered by nothing now"),
                false => format!("`{view}` of `{collection}` is filtered as you said"),
            });
        }
        Some(action @ ("share" | "unshare")) => {
            let (project, collection) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let view = args.need(4, "the view")?;
            let path = format!(
                "/api/collections/{}/{}/views/{}/share",
                encode(project),
                encode(collection),
                encode(view)
            );
            if action == "unshare" {
                let found = client.call(Method::DELETE, &path, None).await?;
                show(client, &found, || format!("only you see `{view}` of `{collection}` now"));
                return Ok(());
            }
            let found = client.post(&path, json!({})).await?;
            show(client, &found, || {
                format!("`{view}` of `{collection}` is shared: everybody who may read the table sees it now")
            });
        }
        Some(other) => {
            return Err(format!(
                "`record {other}` is not a command; try list, add, show, named, set, batch, comment, attach, attachments, detach, title, kept, press, views, filter, share, unshare, draft or remove"
            ));
        }
        None => {
            return Err("missing what to do: `record list <project> <collection>`, `record add <project> <collection> <field=value>...`, `record show <record>`, `record set <record> <field=value>...`, `record comment <record> <words...>`, `record title <project> <collection> <words...>`, `record kept <project> <collection> by-hand|kept`, `record press <record> <button> [<which>]`, `record views <project> <collection>` or `record remove <record>`".into());
        }
    }
    Ok(())
}

/// A table's views, a line each: its name, its layout, who sees it, and
/// whether whoever asks has changed it and kept that to themselves.
fn views_said(found: &Value) -> String {
    let drafted: Vec<&str> = list(&found["drafts"]).iter().filter_map(|one| one["name"].as_str()).collect();
    let rows: Vec<Vec<String>> = list(&found["views"])
        .iter()
        .map(|view| {
            let name = text(view, "name");
            let who = match text(view, "visibility") {
                "private" => "private: only you".to_string(),
                _ => "shared: everybody".to_string(),
            };
            let unsaved = if drafted.contains(&name) { "changed by you, not saved" } else { "" };
            vec![name.to_string(), text(view, "kind").to_string(), who, unsaved.to_string()]
        })
        .collect();
    if rows.is_empty() { "no views are kept of it: it is shown as it is".to_string() } else { table(&rows) }
}
