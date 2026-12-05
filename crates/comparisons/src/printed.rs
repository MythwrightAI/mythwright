//! A comparison as the command line prints it: one line of where it stands,
//! what it counts, and what was measured under each way laid beside the
//! others (`beside`), each way's each text a column. It prints counts and
//! times and says nothing of which is better. Plain functions of what the
//! daemon answers; they came out of the command line (`cli`'s
//! `compare.rs`) when that crate was at its ceiling.

use manual::printed::{ago, amount, now_ms, table, took};
use serde_json::Value;

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// Each way's share and its part of a hundred, the rule its shares change
/// by with what it has read, and each time they were said again with
/// why, as the daemon lays it out (`beside`'s `rolled`).
fn rolled(laid: &Value) -> String {
    let rolled = &laid["rolled"];
    if rolled.is_null() {
        return String::new();
    }
    let parts: Vec<String> = list(&rolled["parts"])
        .iter()
        .map(|part| format!("{} {}%", text(part, "way"), part["percent"]))
        .collect();
    let mut said = vec![format!("Its things are shared out {}.", parts.join(", "))];
    let rule = &rolled["rule"];
    if !rule.is_null() {
        let read: Vec<String> = list(&rule["read"])
            .iter()
            .map(|read| format!("{} {} of {}", text(read, "way"), read["came"], read["things"]))
            .collect();
        let state = match rule["done"].as_bool() {
            Some(true) => "It has taken its way as far as it goes.".to_string(),
            _ => format!(
                "Since its shares were last set it has read {} (of {} each it reads before it decides).",
                read.join(", "),
                rule["over"]
            ),
        };
        said.push(format!("Its rule: {}. {state}", text(rule, "said")));
    }
    for shared in list(&rolled["shared"]) {
        let by = match text(shared, "by") {
            "rule" => "the rule".to_string(),
            by => by.to_string(),
        };
        said.push(format!(
            "{} by {by}: {}",
            ago(now_ms(), shared["at"].as_i64().unwrap_or(0)),
            text(shared, "why")
        ));
    }
    said.join("\n")
}

/// What a comparison counts of what comes of its things, by what each count is called.
fn counted(one: &Value) -> Vec<&str> {
    let mut names: Vec<&str> = list(&one["counts"]).iter().map(|count| text(count, "name")).collect();
    names.dedup();
    names
}

/// The same in a line, for when one is started; nothing where it counts nothing.
pub fn counting(one: &Value) -> String {
    match counted(one) {
        names if names.is_empty() => String::new(),
        names => {
            let accepts: Vec<String> = list(&one["counts"])
                .iter()
                .flat_map(|count| list(&count["accepts"]).iter().map(move |word| (count, word)))
                .map(|(count, word)| format!("{} {}", text(count, "name"), word.as_str().unwrap_or_default()))
                .collect();
            let accepted = match accepts.is_empty() {
                true => String::new(),
                false => format!("\nA thing is accepted where it comes to {}.", accepts.join(" or ")),
            };
            format!("\nIt counts what comes of each thing: {}.{accepted}", names.join(", "))
        }
    }
}

/// What a way starts and hands, in a few words.
fn does(way: &Value) -> String {
    let mut said = Vec::new();
    if let Some(starts) = way["blueprint"].as_str() {
        said.push(match way["version"].as_str() {
            Some(version) => format!("starts {starts} at version {version}"),
            None => format!("starts {starts}"),
        });
    }
    if let Some(with) = way["with"].as_object() {
        said.extend(with.iter().map(|(param, value)| match value {
            Value::String(text) => format!("{param}={text}"),
            other => format!("{param}={other}"),
        }));
    }
    if let Some(reads) = way["prompts"].as_object() {
        said.extend(
            reads.iter().map(|(linked, reads)| format!("reads {} for {linked}", text(reads, "name"))),
        );
    }
    match said.is_empty() {
        true => "as it is written".into(),
        false => said.join(", "),
    }
}

/// One line for a comparison: what it is of and where it stands.
pub fn stands(one: &Value) -> String {
    let place = match text(one, "project") {
        "" => String::new(),
        project => format!(" in {project}"),
    };
    let state = match (one["ended"].is_null(), one["goes"].as_str()) {
        (true, _) => format!("going, started {}", ago(now_ms(), one["started"].as_i64().unwrap_or(0))),
        (false, Some(goes)) => format!("ended; everything goes `{goes}`"),
        (false, None) => "ended; everything goes as it is written".into(),
    };
    let asked = match one["asked"].as_bool() {
        Some(true) => ", its ways named by the start",
        _ => "",
    };
    format!("{} of {}{place}{asked}: {state}", text(one, "name"), text(one, "of"))
}

/// A text a way ran, as it is said: the version it says, the start of
/// its revision, and whether it is the one the way runs now.
fn ran(way: &Value, text: &str) -> String {
    let texts = list(&way["texts"]);
    let Some(at) = texts.iter().position(|one| text == self::text(one, "text")) else {
        return if text.is_empty() { "-".into() } else { text.to_string() };
    };
    let version =
        texts[at]["version"].as_str().map(|version| format!("version {version} ")).unwrap_or_default();
    let now = if at + 1 == texts.len() && texts.len() > 1 { " (now)" } else { "" };
    format!("{version}{text}{now}")
}

/// The figures of one kind of row, as they are headed and written: for
/// each column two, side by side.
struct Kind {
    /// What the rows of this kind are, over their names.
    head: &'static str,
    figures: [&'static str; 2],
}

fn kind(word: &str) -> Kind {
    match word {
        "came" => Kind { head: "came of them", figures: ["how many", "after"] },
        "chose" => Kind { head: "chosen", figures: ["how many", "average"] },
        "spent" => Kind { head: "added up", figures: ["in all", "a thing"] },
        "accepted" => Kind { head: "accepted", figures: ["how many", "of those given"] },
        "per_accepted" => Kind { head: "for what was accepted", figures: ["in all", "each accepted"] },
        _ => Kind { head: "measured", figures: ["how many", "average"] },
    }
}

/// One figure of the two a column has for a row.
fn figures(row: &Value, cell: &Value) -> [String; 2] {
    if cell.is_null() {
        return ["-".into(), String::new()];
    }
    let number = |key: &str| cell[key].as_f64().unwrap_or(0.0);
    let or_none = |figure: Option<String>| figure.unwrap_or_else(|| "-".into());
    match (text(row, "kind"), row["unit"].as_str()) {
        // How many were accepted, and that over how many were given.
        ("accepted", _) => {
            let rate = cell["rate"].as_f64().map(|rate| format!("{:.0}%", rate * 100.0));
            return [cell["count"].to_string(), or_none(rate)];
        }
        // What was spent in all, over how many were accepted.
        ("per_accepted", Some(unit)) => {
            let each = cell["per_accepted"].as_f64().map(|each| amount(each, unit));
            return [amount(number("sum"), unit), or_none(each)];
        }
        _ => {}
    }
    if let Some(unit) = row["unit"].as_str() {
        // What it came to in all, and for each thing the column was given.
        let each = cell["per_thing"].as_f64().map(|each| amount(each, unit));
        return [amount(number("sum"), unit), each.unwrap_or_else(|| "-".into())];
    }
    let count = match cell["errors"].as_u64().unwrap_or(0) {
        0 => cell["count"].to_string(),
        failed => format!("{} ({failed} failed)", cell["count"]),
    };
    [count, took(number("avg") as i64)]
}

/// What was measured under a comparison, laid beside each other as the
/// daemon lays it (`beside`): a column for each text of each way, with
/// how many things it was given, and under that what came of them, what
/// was chosen, what was added up and what else was measured. One screen;
/// nothing in it says which column is the better.
fn beside(one: &Value, laid: &Value) -> String {
    let (columns, rows) = (list(&laid["columns"]), list(&laid["rows"]));
    let across = |cells: &dyn Fn(&Value) -> [String; 2]| columns.iter().flat_map(cells).collect::<Vec<_>>();
    let line = |first: &str, rest: Vec<String>| [vec![first.to_string()], rest].concat();
    let ways = list(&one["ways"]);
    let way = |column: &Value| ways.iter().find(|way| text(way, "name") == text(column, "way"));
    let mut lines = vec![line("", across(&|column| [text(column, "way").to_string(), String::new()]))];
    // Which text each column is of, where any is known: a way that ran several has a column for each.
    if columns.iter().any(|column| !text(column, "text").is_empty()) {
        let said = |column: &Value| match way(column) {
            Some(way) => [ran(way, text(column, "text")), String::new()],
            None => [text(column, "text").to_string(), String::new()],
        };
        lines.push(line("", across(&said)));
    }
    // Which words each column was run with, where a way reads others in place of a file that is linked.
    let mut linked: Vec<&str> =
        columns.iter().flat_map(|column| list(&column["reads"])).map(|reads| text(reads, "for")).collect();
    linked.sort_unstable();
    linked.dedup();
    for file in linked {
        let read = |column: &Value| {
            let reads = list(&column["reads"]).iter().find(|reads| text(reads, "for") == file);
            match reads {
                Some(reads) => [
                    format!("{} {}", text(reads, "name"), text(reads, "words")).trim().to_string(),
                    String::new(),
                ],
                None => ["as it is linked".to_string(), String::new()],
            }
        };
        lines.push(line(file, across(&read)));
    }
    let given = |column: &Value| match column["given"].as_u64() {
        Some(given) => [given.to_string(), String::new()],
        None => ["-".into(), String::new()],
    };
    lines.push(line("things given", across(&given)));
    let mut last = "";
    for row in rows {
        // Each kind is headed once, with what its two figures are.
        if text(row, "kind") != last {
            last = text(row, "kind");
            let kind = kind(last);
            lines.push(Vec::new());
            lines.push(line(kind.head, across(&|_| kind.figures.map(str::to_string))));
        }
        let by = list(&row["by"]);
        lines.push(line(text(row, "what"), by.iter().flat_map(|cell| figures(row, cell)).collect()));
    }
    table(&lines)
}

/// A comparison, its ways, and what was measured: each way's each text a
/// column of its own, so that what one text did is never added to what
/// another did.
pub fn shown(found: &Value) -> String {
    let one = &found["comparison"];
    let ways = list(&one["ways"]);
    let mut rows = vec![vec!["way".to_string(), "share".into(), "went".into(), "what".into(), "runs".into()]];
    for way in ways {
        let now = list(&way["texts"]).last().map(|last| ran(way, text(last, "text")).replace(" (now)", ""));
        rows.push(vec![
            text(way, "name").into(),
            way["share"].to_string(),
            way["went"].to_string(),
            does(way),
            now.unwrap_or_else(|| "-".into()),
        ]);
    }
    let per = match text(one, "per") {
        "" => "a thing is a place in the tree".to_string(),
        per => format!("a thing is what `{per}` says"),
    };
    let laid = &found["beside"];
    let accepted = match list(&laid["rows"]).iter().any(|row| text(row, "kind") == "accepted") {
        true => {
            " `of those given` is how many of the things a way was given were accepted; `each accepted` is \
                 what it spent in all, its work that was not accepted with it, over how many were."
        }
        false => "",
    };
    let measured = match list(&laid["rows"]).is_empty() {
        true => "nothing has been measured under it yet".to_string(),
        false => format!(
            "{}\n\n`after` is how long after a thing was given its way, on average; `a thing` is what was added \
             up, for each thing given.{accepted} Which way did better is yours to say.",
            beside(one, laid)
        ),
    };
    let counts = match counted(one) {
        names if names.is_empty() => String::new(),
        names => format!("; it counts {}", names.join(", ")),
    };
    let rolled = match rolled(laid) {
        said if said.is_empty() => said,
        said => format!("\n{said}"),
    };
    format!("{}; {per}{counts}\n{}{rolled}\n\n{measured}", stands(one), table(&rows))
}
