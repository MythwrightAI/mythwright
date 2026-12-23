//! A project's pipelines as the command line prints them (`mw pipeline`):
//! each said by what it does, what sets it off and what it writes or runs
//! (`build.ran → builds`, `as main moves → pipelines/gates`, card 901);
//! one that fills a table with its four steps and what they came to, one
//! with its contract and versions, and a round with its diff. Plain
//! functions of what the daemon answers (`/api/fills`, the rows of a
//! project's `triggers`), here and not in the command line so that it is
//! said where the pipelines are.

use serde_json::Value;

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn count(value: &Value, key: &str) -> u64 {
    value[key].as_u64().unwrap_or(0)
}

/// A value as a line says it: words as they are, nothing as nothing.
fn said(value: &Value) -> String {
    match value {
        Value::Null => "nothing".into(),
        Value::String(text) if text.is_empty() => "nothing".into(),
        other => kernel::text::display(other),
    }
}

fn plural(n: u64, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

/// Who said what a round was begun for, the way its first step says it:
/// `the key insights, from build.sh on argrgic-pc`.
pub fn from(said: &Value) -> String {
    let mut line = text(said, "who").to_string();
    if !text(said, "from").is_empty() {
        line.push_str(&format!(", from {}", text(said, "from")));
    }
    if !text(said, "device").is_empty() {
        line.push_str(&format!(" on {}", text(said, "device")));
    }
    line
}

/// One pipeline and its steps, as `pipeline list` prints it; `ago` says a time.
pub fn pipeline(one: &Value, ago: &dyn Fn(i64) -> String) -> String {
    let contract = &one["contract"];
    if text(one, "origin") == "connect" {
        return file(one, ago);
    }
    if text(one, "origin") == "retain" {
        return retained(one, ago);
    }
    let state = if !text(one, "says").is_empty() {
        format!("refused: {}", text(one, "says"))
    } else if one["on"] == false {
        "paused".into()
    } else {
        "on".into()
    };
    let steps = &one["steps"];
    let source = &steps["source"];
    let last = source["last"]
        .as_i64()
        .map_or_else(|| "nothing heard yet".to_string(), |at| format!("last {}", ago(at)));
    let by =
        if source["from"].is_null() { String::new() } else { format!(", said by {}", from(&source["from"])) };
    let reads = &steps["reads"];
    let writes = &steps["writes"];
    let failed: u64 =
        one["failed"].as_object().map_or(0, |all| all.values().map(|one| count(one, "count")).sum());
    let shape = match contract["shape"]["blueprint"].as_str() {
        Some(shape) => format!(", shaped by {shape}"),
        None => String::new(),
    };
    [
        format!(
            "{}  {} → {}  {state}",
            text(one, "name"),
            text(&contract["source"], "topic"),
            text(contract, "fills")
        ),
        format!(
            "  1 Source  event {}{by}; {last} · {} in the last day",
            text(&contract["source"], "topic"),
            count(source, "today")
        ),
        format!(
            "  2 Reads   {} · {} refused, {} left out",
            plural(count(reads, "today"), "event"),
            plural(count(reads, "refused"), "value"),
            count(reads, "none")
        ),
        format!(
            "  3 Shapes  contract v{} · {} fields{shape}",
            count(one, "version"),
            contract["fields"].as_array().map_or(0, Vec::len)
        ),
        format!(
            "  4 Writes  +{} added  ~{} changed  -{} removed · {failed} failed{}",
            count(writes, "added"),
            count(writes, "changed"),
            count(writes, "removed"),
            // Rounds whose rows are of a table not theirs to read are not counted, and said so (card 1000).
            match count(writes, "kept") {
                0 => String::new(),
                kept => format!(" · {} kept from you", plural(kept, "round")),
            }
        ),
    ]
    .join("\n")
}

/// A file made a table (smart connect), once or kept in sync: where its
/// table came from, and what its rounds wrote, as `pipeline list` prints it.
fn file(one: &Value, ago: &dyn Fn(i64) -> String) -> String {
    let contract = &one["contract"];
    let steps = &one["steps"];
    let read = steps["source"]["last"].as_i64().map_or_else(String::new, |at| format!("; read {}", ago(at)));
    let rows = one["rounds"][0]["rows"].as_u64().unwrap_or(0);
    let writes = &steps["writes"];
    let (head, kept, wrote) = match text(&contract["sync"], "when") {
        "once" => (
            format!("{} → {}  once", text(&contract["source"], "path"), text(contract, "fills")),
            "connected once".to_string(),
            format!("+{} added", count(writes, "added")),
        ),
        _ => (
            format!(
                "{} → {}  {}",
                text(&contract["source"], "path"),
                text(contract, "fills"),
                if one["on"] == false { "paused" } else { "on" }
            ),
            format!(
                "kept in sync by `{}`, synced {}",
                text(&contract["sync"], "key"),
                typed::when::of_file(text(&contract["sync"], "when"))
                    .map(|when| when.said())
                    .unwrap_or_default()
            ),
            format!(
                "+{} added  ~{} changed  -{} removed",
                count(writes, "added"),
                count(writes, "changed"),
                count(writes, "removed")
            ),
        ),
    };
    [
        format!("{}  {head}", text(one, "name")),
        format!("  1 Source  file {}, {kept}{read}", text(&contract["source"], "path")),
        format!(
            "  2 Reads   {} · {} left out",
            plural(rows, "row"),
            plural(count(&steps["reads"], "refused"), "value")
        ),
        format!(
            "  3 Shapes  contract v{} · {} fields",
            count(one, "version"),
            contract["fields"].as_array().map_or(0, Vec::len)
        ),
        format!("  4 Writes  {wrote}"),
    ]
    .join("\n")
}

/// A table kept to its last days: its table, how, and what its rounds took away, as `pipeline list` prints it.
fn retained(one: &Value, ago: &dyn Fn(i64) -> String) -> String {
    let retain = &one["contract"]["retain"];
    let steps = &one["steps"];
    let when = text(retain, "when");
    let said = typed::when::of_retain(when).map(|when| when.said()).unwrap_or_else(|_| when.to_string());
    let last = steps["source"]["last"]
        .as_i64()
        .map_or_else(|| "not kept yet".to_string(), |at| format!("last {}", ago(at)));
    let aged = match text(retain, "field") {
        "" => "by when each row was made".to_string(),
        field => format!("by its `{field}`"),
    };
    let goes = if text(retain, "deletes") == "forever" { "let go for good" } else { "to the Trash" };
    let failed: u64 =
        one["failed"].as_object().map_or(0, |all| all.values().map(|one| count(one, "count")).sum());
    [
        format!(
            "{}  {said} → {}  {}",
            text(one, "name"),
            text(retain, "table"),
            if one["on"] == false { "paused" } else { "on" }
        ),
        format!("  1 Source  kept {said}; {last}"),
        format!("  2 Reads   {} in the last day", plural(count(&steps["reads"], "today"), "round")),
        format!(
            "  3 Shapes  contract v{} · its last {} days, {aged}, the rest {goes}",
            count(one, "version"),
            count(retain, "days")
        ),
        format!("  4 Writes  -{} removed · {failed} failed", count(&steps["writes"], "removed")),
    ]
    .join("\n")
}

/// One pipeline as `pipeline show` prints it: its steps, its contract, each
/// version of it and its latest rounds.
pub fn shown(one: &Value, ago: &dyn Fn(i64) -> String) -> String {
    let versions: Vec<String> = one["versions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            let at = ago(v["at"].as_i64().unwrap_or(0));
            format!("  v{} by {}, {at} (history line {})", v["version"], text(v, "by"), v["seq"])
        })
        .collect();
    let rounds: Vec<String> =
        one["rounds"].as_array().into_iter().flatten().map(|r| format!("  {}", round(r, ago))).collect();
    format!(
        "{}\n\n{}\nVersions:\n{}\nRounds:\n{}",
        pipeline(one, ago),
        text(one, "text"),
        versions.join("\n"),
        rounds.join("\n")
    )
}

/// A round in a line: when, how it went, what it came to.
pub fn round(one: &Value, ago: &dyn Fn(i64) -> String) -> String {
    let when = ago(one["at"].as_i64().unwrap_or(0));
    // A file's round says what it took, and how many rows it left that the file has not got.
    let took = one["took"].as_u64().map_or_else(String::new, |took| format!(" · took {took} ms"));
    let kept = match count(one, "kept") {
        0 => String::new(),
        kept => format!(" · {kept} kept, as asked"),
    };
    match (text(one, "status"), text(one, "none"), text(one, "came")) {
        ("failed", ..) => format!("{}  {when}  failed: {}", text(one, "run"), text(one, "error")),
        ("running", ..) => format!("{}  {when}  under way", text(one, "run")),
        (_, none, _) if !none.is_empty() => format!("{}  {when}  nothing written: {none}", text(one, "run")),
        (_, _, came @ ("declined" | "expired")) => {
            format!("{}  {when}  {came}: nothing written", text(one, "run"))
        }
        (status, ..) => format!(
            "{}  {when}  {status}  +{} ~{} -{} · {} refused{kept}{took}",
            text(one, "run"),
            count(one, "added"),
            count(one, "changed"),
            count(one, "removed"),
            count(one, "refused")
        ),
    }
}

/// What a round's run said it came to: each row added with its fields,
/// each changed with what each field was and is now, each removed; and
/// each value left out with why.
pub fn diff(run: &Value) -> String {
    let said = &run["outputs"];
    let mut lines = Vec::new();
    if !text(said, "none").is_empty() {
        lines.push(format!("Nothing written: {}.", text(said, "none")));
    }
    let diff = &said["diff"];
    for added in diff["added"].as_array().into_iter().flatten() {
        lines.push(format!("+ {}", text(added, "id")));
        for (field, value) in added["fields"].as_object().into_iter().flatten() {
            lines.push(format!("    {field}: {}", self::said(value)));
        }
    }
    for changed in diff["changed"].as_array().into_iter().flatten() {
        lines.push(format!("~ {}", text(changed, "id")));
        for (field, was) in changed["fields"].as_object().into_iter().flatten() {
            lines.push(format!("    {field}: {} -> {}", self::said(&was["was"]), self::said(&was["now"])));
        }
    }
    for removed in diff["removed"].as_array().into_iter().flatten() {
        let key = removed["key"].as_str().map_or_else(String::new, |key| format!(" {key}"));
        lines.push(format!("- {}{key} (in the Trash)", text(removed, "id")));
    }
    for refused in said["refused"].as_array().into_iter().flatten() {
        lines.push(format!("left out {}: {}", text(refused, "field"), text(refused, "why")));
    }
    if said["diff"].is_null() && text(said, "none").is_empty() && text(run, "status") == "ok" {
        lines.push(format!(
            "+{} ~{} -{}; this pipeline keeps no history (`history = false`).",
            count(said, "added"),
            count(said, "changed"),
            count(said, "removed")
        ));
    }
    if lines.is_empty() {
        lines.push(match text(run, "status") {
            "failed" => format!("It failed: {}", text(run, "error")),
            _ => "Nothing changed.".into(),
        });
    }
    lines.join("\n")
}

/// What sets off the pipeline a row of a project's `triggers` runs, in a few words (`as main moves`, `every 1h`); nothing
/// for a row that says none it knows.
fn starts(row: &Value) -> String {
    let cell = |key: &str, none: &str| match text(row, key) {
        "" => none.to_string(),
        said => said.to_string(),
    };
    match text(row, "on") {
        "hand" => "by hand".into(),
        "branch" => format!("as {} moves", cell("branch", "a branch")),
        "column" => format!("as a card comes to {}", cell("column", "a column")),
        "every" => format!("every {}", cell("every", "so often")),
        "at" => format!("at {}", cell("at", "a time of day")),
        _ => String::new(),
    }
}

/// The pipelines a project's `triggers` run (each row's fields, `data` of a record), as `pipeline list` prints them
/// after those that fill a table: a line each, its name, what sets it off and what it runs, and whether every row that
/// names it is paused. In the order each is first named.
pub fn runs(rows: &[Value]) -> Vec<String> {
    let mut names: Vec<&str> = Vec::new();
    for row in rows {
        let name = text(row, "pipeline");
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names
        .into_iter()
        .map(|name| {
            let own: Vec<&Value> = rows.iter().filter(|row| text(row, "pipeline") == name).collect();
            let paused = own.iter().all(|row| row["paused"] == true);
            let mut said: Vec<String> = Vec::new();
            for row in own.iter().filter(|row| row["paused"] != true) {
                let one = starts(row);
                if !one.is_empty() && !said.contains(&one) {
                    said.push(one);
                }
            }
            let short = name.strip_prefix("pipelines/").filter(|short| !short.is_empty()).unwrap_or(name);
            let set_off = if said.is_empty() { "by hand".to_string() } else { said.join("; ") };
            format!("{short}  {set_off} → {name}  {}", if paused { "paused" } else { "on" })
        })
        .collect()
}

/// A pipeline set (`PUT /api/fills/<project>`): that it is, and each
/// sentence of what its table was given as it was set.
pub fn set(answer: &Value) -> String {
    let said = answer["said"].as_array().into_iter().flatten().filter_map(Value::as_str);
    said.fold(format!("{} is set.", text(&answer["pipeline"]["data"], "title")), |all, one| all + "\n" + one)
}

/// The blueprint a trigger names, as in the pipeline listing.
pub fn pipeline_of(row: &Value) -> Option<&str> {
    row["pipeline"].as_str()
}
