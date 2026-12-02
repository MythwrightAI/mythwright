//! `study`: a table's rows that are due asked one at a time in the
//! terminal, as flashcards, as the client's Study layout asks them: what
//! a row is called, Enter for its answer, and a grade of four, written in
//! the row's grade field. What day a row graded is next due on is the
//! schedule's (`std/spaced`), where one is applied to the table: this
//! grades and does nothing more, and says so where none is.
//!
//! A row is due where its due day is today or before, or where it says
//! none. Today is the day it is in the zone the schedule counts in, else
//! the asker's own, else UTC. Due rows come by their day, the earliest
//! first, and those with none after them, as the table has them.

use std::io::BufRead;

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, text};

/// What a schedule applied to a table names its fields, or these where none is.
const USUAL: [(&str, &str); 2] = [("due", "due"), ("grade", "grade")];
const GRADES: [&str; 4] = ["again", "hard", "good", "easy"];

/// What a table is studied by: its fields, as a schedule applied to it names them.
struct Studied {
    due: String,
    grade: String,
    grades: Vec<String>,
    zone: Option<String>,
    /// Whether a schedule is applied to it at all.
    scheduled: bool,
}

pub async fn study(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(1, "project")?.to_string();
    let table = args.need(2, "table")?.to_string();
    let filters: Vec<(String, String)> = args
        .values("filter")
        .into_iter()
        .map(|said| {
            said.split_once('=')
                .map(|(field, value)| (field.trim().to_string(), value.trim().to_string()))
                .ok_or_else(|| {
                    format!("`--filter {said}` should be `field=value`, as in `--filter page=tests`")
                })
        })
        .collect::<Result<_, _>>()?;
    let answer_asked = args.value("answer").map(str::to_string);
    args.heed().check()?;

    let declared = client.get(&format!("/api/collections?project={}", encode(&project))).await?;
    let Some(found) = list(&declared["collections"]).iter().find(|one| one["name"] == table.as_str()) else {
        return Err(format!(
            "`{project}` has no table called `{table}`; `mw project show {project}` lists its tables"
        ));
    };
    let fields: Vec<String> =
        list(&found["fields"]).iter().map(|field| text(field, "name").to_string()).collect();
    let studied = studied_by(client, &project, &table).await?;
    if !fields.contains(&studied.grade) {
        return Err(format!(
            "`{table}` has no field `{}` to grade a row in: add a choice field of {} to it, or apply std/spaced naming the one it has (`--param grade=<field>`)",
            studied.grade,
            studied.grades.join(", ")
        ));
    }
    let answer = answer_asked.or_else(|| {
        ["answer", "body"]
            .iter()
            .find(|name| fields.iter().any(|field| field == *name))
            .map(|name| name.to_string())
    });
    let today = today(client, studied.zone.as_deref()).await;

    let rows =
        client.get(&format!("/api/collections/{}/{}/records", encode(&project), encode(&table))).await?;
    let held = |row: &Value| filters.iter().all(|(field, value)| says(&row["data"][field.as_str()], value));
    let rows: Vec<Value> = list(&rows["records"]).iter().filter(|row| held(row)).cloned().collect();
    let due = due_of(&rows, &studied.due, &today);

    if !studied.scheduled {
        println!(
            "No schedule is applied to {table}: a grade is written, and no day it is next due. To have one: mw apply std/spaced --project {project} --key spaced-{table} --param project={project} --param table={table}"
        );
    }
    if due.is_empty() {
        let next = rows
            .iter()
            .filter_map(|row| row["data"][studied.due.as_str()].as_str())
            .filter(|day| *day > today.as_str())
            .min();
        match next {
            Some(day) => println!("Nothing due in {table}. Next on {day}."),
            None => println!("Nothing due in {table}."),
        }
        return Ok(());
    }
    println!("{} due in {table}.", due.len());
    let keys: Vec<String> =
        studied.grades.iter().enumerate().map(|(at, word)| format!("{} {word}", at + 1)).collect();
    let mut input = std::io::stdin().lock().lines();
    let mut graded = 0;
    for (at, row) in due.iter().enumerate() {
        let id = text(row, "id");
        let question = row["data"]["title"].as_str().filter(|title| !title.trim().is_empty()).unwrap_or(id);
        println!();
        println!("{} of {}  {question}", at + 1, due.len());
        println!("Enter shows the answer; q stops.");
        match input.next() {
            Some(Ok(line)) if line.trim() == "q" => break,
            Some(Ok(_)) => {}
            _ => break,
        }
        let said = answer
            .as_deref()
            .and_then(|name| row["data"][name].as_str())
            .filter(|said| !said.trim().is_empty());
        println!("{}", said.unwrap_or("(no answer written)"));
        println!("{}; Enter passes it by, q stops.", keys.join(" · "));
        let line = match input.next() {
            Some(Ok(line)) => line,
            _ => break,
        };
        let typed = line.trim();
        if typed == "q" {
            break;
        }
        let Some(word) = typed.parse::<usize>().ok().and_then(|nth| studied.grades.get(nth.wrapping_sub(1)))
        else {
            println!("Passed by.");
            continue;
        };
        let change = json!({ "fields": { studied.grade.as_str(): word } });
        client.call(Method::PATCH, &format!("/api/records/{}", encode(id)), Some(change)).await?;
        graded += 1;
        println!("Graded {word}.");
    }
    println!();
    println!("{graded} of {} graded.", due.len());
    Ok(())
}

/// Whether a cell says `value`: as its words, or as one of a list's.
fn says(cell: &Value, value: &str) -> bool {
    match cell {
        Value::String(words) => words == value,
        Value::Array(items) => items.iter().any(|item| says(item, value)),
        Value::Null => value.is_empty(),
        other => serde_json::from_str::<Value>(value).is_ok_and(|said| said == *other),
    }
}

/// The rows due on `today`, those with a day first by their day, then those with none.
fn due_of(rows: &[Value], due: &str, today: &str) -> Vec<Value> {
    let day = |row: &Value| row["data"][due].as_str().filter(|day| !day.is_empty()).map(str::to_string);
    let mut dated: Vec<Value> =
        rows.iter().filter(|row| day(row).is_some_and(|day| day.as_str() <= today)).cloned().collect();
    dated.sort_by_key(|row| day(row));
    dated.extend(rows.iter().filter(|row| day(row).is_none()).cloned());
    dated
}

/// What the schedule applied to `table`, where one is, calls the fields it goes by.
async fn studied_by(client: &Client, project: &str, table: &str) -> Result<Studied, String> {
    let running = client.get(&format!("/api/instances?live=true&project={}", encode(project))).await?;
    let found = list(&running["instances"]).iter().find(|one| {
        text(one, "blueprint").split('@').next() == Some("std/spaced") && one["params"]["table"] == table
    });
    let param = |name: &str, usual: &str| {
        found
            .and_then(|one| one["params"][name].as_str())
            .filter(|said| !said.is_empty())
            .unwrap_or(usual)
            .to_string()
    };
    let grades: Vec<String> = found
        .and_then(|one| one["params"]["grades"].as_array())
        .map(|words| words.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .filter(|words: &Vec<String>| words.len() == 4)
        .unwrap_or_else(|| GRADES.map(str::to_string).to_vec());
    Ok(Studied {
        due: param(USUAL[0].0, USUAL[0].1),
        grade: param(USUAL[1].0, USUAL[1].1),
        grades,
        zone: found.and_then(|one| one["params"]["zone"].as_str()).map(str::to_string),
        scheduled: found.is_some(),
    })
}

/// The day it is now in `zone`, else in the asker's own zone, else in UTC.
async fn today(client: &Client, zone: Option<&str>) -> String {
    let own = match zone {
        Some(zone) => Some(zone.to_string()),
        None => client
            .get("/api/clock")
            .await
            .ok()
            .and_then(|kept| kept["clock"]["zone"].as_str().map(str::to_string)),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64);
    let day = |zone: &str| behaviour::at::days_from(now, 0, zone).ok().map(|(today, _)| today);
    own.as_deref().and_then(day).or_else(|| day("UTC")).unwrap_or_default()
}
