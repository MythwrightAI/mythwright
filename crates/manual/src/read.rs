//! What the command line prints of what the daemon answered: plain
//! functions of the answer, a board's Analytics, who opens what and how the
//! factory's parts stand. They came out of the command line (`cli`'s
//! `analysed.rs`, `members.rs` and `parted.rs`) when that crate was at its
//! ceiling.

use serde_json::Value;

use crate::printed::{table, took};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Who is in what, a line each.
pub fn members(kept: &Value) -> String {
    let mut lines = Vec::new();
    for (workspace, members) in kept["workspaces"].as_object().into_iter().flatten() {
        let all: Vec<String> = members
            .as_object()
            .into_iter()
            .flatten()
            .map(|(member, reach)| format!("{member} ({})", reach.as_str().unwrap_or_default()))
            .collect();
        lines.push(format!(
            "workspace {workspace}: {}",
            if all.is_empty() { "nobody".into() } else { all.join(", ") }
        ));
    }
    for (project, named) in kept["projects"].as_object().into_iter().flatten() {
        let all: Vec<&str> = named.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        lines.push(format!("project {project}: named {}", all.join(", ")));
    }
    let closed: Vec<&str> =
        kept["closed"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !closed.is_empty() {
        lines.push(format!("closed to their workspace: {}", closed.join(", ")));
    }
    lines.join("\n")
}

/// Who looked at `looked_at` (`shop's board or its cards`), and how many views each day.
pub fn views(looked_at: &str, views: &Value) -> String {
    let mut said = Vec::new();
    if views["kept"] == false {
        said.push("Views are not kept in this factory just now.".to_string());
    }
    let viewers = list(&views["viewers"]);
    if viewers.is_empty() {
        said.push(format!("Nobody looked at {looked_at} in this span."));
    } else {
        let mut rows = vec![vec!["who".to_string(), "views".to_string(), "last".to_string()]];
        rows.extend(viewers.iter().map(|one| {
            vec![
                text(one, "who").to_string(),
                one["views"].to_string(),
                kernel::clock::rfc3339(one["last"].as_i64().unwrap_or(0)),
            ]
        }));
        said.push(table(&rows));
        let mut days = vec![vec!["day".to_string(), "views".to_string(), "viewers".to_string()]];
        days.extend(list(&views["days"]).iter().map(|day| {
            vec![text(day, "day").to_string(), day["views"].to_string(), day["viewers"].to_string()]
        }));
        said.push(table(&days));
    }
    said.join("\n\n")
}

/// Who did what to its `rows` (`cards`), a row each, in the order of who did anything last.
pub fn counts(counts: &Value, rows: &str) -> String {
    let all = list(counts);
    if all.is_empty() {
        return format!("Nobody did anything to its {rows} in this span.");
    }
    let heads = ["who", "made", "moved", "finished", "changed", "commented", "lines"];
    let mut rows = vec![heads.iter().map(|head| head.to_string()).collect::<Vec<_>>()];
    rows.extend(all.iter().map(|one| {
        heads
            .iter()
            .map(|head| if *head == "who" { text(one, "who").to_string() } else { one[*head].to_string() })
            .collect()
    }));
    table(&rows)
}

/// How long each card of a window took, a line each: its card, where it
/// is, how long in all (or so far), each column it was in, how often it
/// was sent back, its rounds and who worked it.
pub fn times(read: &Value, now: i64) -> String {
    let mut rows = vec![
        ["card", "where", "in all", "in each column", "back", "rounds", "worked by"]
            .map(String::from)
            .to_vec(),
    ];
    for card in list(&read["cards"]) {
        let added = card["added"].as_i64();
        let all = match (added, card["done"].as_i64()) {
            (Some(added), Some(done)) => took(done - added),
            (Some(added), None) => format!("{} so far", took(now - added)),
            _ => "-".into(),
        };
        let each: Vec<String> = list(&card["spent"])
            .iter()
            .filter(|one| one["ms"].as_i64().unwrap_or(0) > 0)
            .map(|one| format!("{} {}", text(one, "column"), took(one["ms"].as_i64().unwrap_or(0))))
            .collect();
        let worked: Vec<&str> = list(&card["worked"]).iter().filter_map(Value::as_str).collect();
        let number = |key: &str| card[key].as_i64().unwrap_or(0).to_string();
        rows.push(vec![
            format!("{} {}", text(card, "card"), text(card, "title")),
            text(card, "status").to_string(),
            all,
            each.join(", "),
            number("back"),
            number("rounds"),
            worked.join(", "),
        ]);
    }
    let mut said = table(&rows);
    if let Some(after) = read["after"].as_str() {
        said.push_str(&format!("\nmore: --after {after}"));
    }
    said
}

/// Each part not as it ships, a line each, under how the factory stands.
pub fn parts(listed: &Value) -> String {
    let product = brand::DISPLAY;
    let mut lines = vec![match listed["workspace"].as_str() {
        Some("given") => format!("the {product} workspace: {} holds the parts", text(listed, "application")),
        Some("offered") => format!(
            "the {product} workspace is offered: `{} part set-up` gives it, `{} part decline` turns it down{}",
            brand::CLI,
            brand::CLI,
            makes(&listed["makes"])
        ),
        Some("declined") => format!("the {product} workspace was turned down"),
        _ => format!("this factory has no {product} workspace"),
    }];
    let changed: Vec<&Value> =
        list(&listed["parts"]).iter().filter(|part| part["standing"] != "shipped").collect();
    for part in &changed {
        let card = part["card"].as_str().map(|card| format!("  {card}")).unwrap_or_default();
        lines.push(format!("{}  {}{card}", text(part, "path"), text(part, "standing")));
    }
    let all = list(&listed["parts"]).len();
    if all > 0 {
        lines.push(format!("{} of {all} parts as they ship", all - changed.len()));
    }
    lines.join("\n")
}

/// What setting the workspace up would make, and a project of the
/// internal one's kind it could take in place of making one.
fn makes(makes: &Value) -> String {
    let made: Vec<&str> =
        [&makes["application"], &makes["internal"]].iter().filter_map(|name| name.as_str()).collect();
    let mut said = match made.as_slice() {
        [] => String::new(),
        names => format!("\nit would make the projects {}", names.join(" and ")),
    };
    if let Some(like) = list(&makes["internal_like"]).first().and_then(Value::as_str) {
        said.push_str(&format!(
            "\n`{like}` can be the internal project in place of a new one: `{} part set-up --internal {like}`",
            brand::CLI
        ));
    }
    said
}

/// How the factory's own stylesheet stands, in a line.
pub fn styled(stands: &Value) -> String {
    let path = text(stands, "path");
    let switched = match stands["on"].as_bool() {
        Some(false) => format!("switched off: no page wears it (`{} part css on` puts it back)", brand::CLI),
        _ => format!("switched on: every page wears it (`{} part css off` takes it off)", brand::CLI),
    };
    match (stands["there"].as_bool(), stands["project"].as_str()) {
        (Some(true), Some(project)) => format!("{path} of {project}, {switched}"),
        (_, Some(project)) => format!("{path} of {project} is not there; {switched}"),
        _ => format!("this factory has no application project to hold {path}; {switched}"),
    }
}

/// How the loading screen stands: its picture and its sheet, a line each,
/// and a line for each thing left out of them.
pub fn booting(stands: &Value) -> String {
    let Some(project) = stands["project"].as_str() else {
        return format!(
            "this factory has no application project to hold {}: the usual mark is shown, saying the lines that ship",
            text(stands, "path")
        );
    };
    let on = stands["on"].as_bool() != Some(false);
    let one = |path: &str, there: &str, used: &str, why: &str| {
        let path = text(stands, path);
        match (stands[there].as_bool(), stands[used].as_bool(), stands[why].as_str()) {
            (Some(true), Some(true), _) => format!("{path} of {project}: shown as the client starts"),
            (Some(true), _, Some(why)) => format!("{path} of {project} is not used: {why}"),
            (Some(true), _, None) if !on => {
                format!("{path} of {project}: not shown, switched off with the stylesheet")
            }
            (Some(true), _, None) => format!("{path} of {project}: not used"),
            _ => format!("{path} of {project} is not there"),
        }
    };
    let mut lines =
        vec![one("path", "there", "used", "why"), one("sheet", "sheet_there", "sheet_used", "sheet_why")];
    lines.push(said_lines(&stands["lines"], project, on));
    if stands["drawn"] == "image" && on {
        lines.push(
            "it moves by its own animations, which a picture in the page begins only once the page has loaded, so it \
             is drawn as an image of its own: its sheet places and sizes it (`#booting > img`) but does not reach inside"
                .to_string(),
        );
    }
    if !on {
        lines.push(format!(
            "switched off with the factory's own stylesheet: the usual mark is shown (`{} part css on` puts it back)",
            brand::CLI
        ));
    }
    for said in list(&stands["left"]) {
        lines.push(format!("  {}", said.as_str().unwrap_or_default()));
    }
    lines.join("\n")
}

/// What the loading screen says under the mark (`start/booting.txt`), in a
/// line.
fn said_lines(lines: &Value, project: &str, on: bool) -> String {
    let path = lines["path"].as_str().unwrap_or("start/booting.txt");
    let count = lines["count"].as_u64().unwrap_or(0);
    let each = if count == 1 { "line" } else { "lines" };
    match (lines["standing"].as_str(), lines["why"].as_str()) {
        _ if !on => format!("{path} of {project}: nothing said, switched off with the stylesheet"),
        (Some("refused"), Some(why)) => format!("{path} of {project} is not used: {why}"),
        _ if count == 0 => format!("{path} of {project} says nothing: the screen shows the mark alone"),
        (Some("own"), _) => {
            format!("{path} of {project}: {count} {each} of its own, one at a time as the client starts")
        }
        _ => format!("{path} of {project}: the {count} {each} that ship, one at a time as the client starts"),
    }
}

/// How the start screen stands, in a line, and its sections, a line each.
pub fn started(stands: &Value) -> String {
    let path = text(stands, "path");
    let head = match (stands["standing"].as_str(), stands["project"].as_str()) {
        (Some("refused"), Some(project)) => format!(
            "{path} of {project} is not shown: {}",
            stands["why"].as_str().unwrap_or("it cannot be read")
        ),
        (Some("own"), Some(project)) => {
            format!("{path} of {project}: this factory's own, shown in every window")
        }
        (_, Some(project)) => format!("{path} of {project}: as it ships"),
        _ => format!("this factory has no application project to hold {path}: it is as it ships"),
    };
    let mut lines = vec![head];
    for section in list(&stands["screen"]["sections"]) {
        let title = section["title"].as_str().map(|title| format!(" {title}")).unwrap_or_default();
        let more = match section["kind"].as_str() {
            Some("buttons") => {
                let commands: Vec<&str> =
                    list(&section["buttons"]).iter().filter_map(|one| one["command"].as_str()).collect();
                format!(": {}", commands.join(", "))
            }
            Some("recent" | "pinned") => format!(", {}", section["count"]),
            _ => String::new(),
        };
        lines.push(format!("  {}{title}{more}", text(section, "kind")));
    }
    lines.join("\n")
}

/// The tabs every channel's Tools panel comes with, as `part tools` prints them: whether the file is used, and the tabs.
pub fn tooled(stands: &Value) -> String {
    let path = text(stands, "path");
    let head = match (stands["standing"].as_str(), stands["project"].as_str()) {
        (Some("refused"), Some(project)) => format!(
            "{path} of {project} is not used: {}",
            stands["why"].as_str().unwrap_or("it cannot be read")
        ),
        (Some("own"), Some(project)) => format!("{path} of {project}: this factory's own, for every channel"),
        (_, Some(project)) => format!("{path} of {project}: as it ships"),
        _ => format!("this factory has no application project to hold {path}: the tabs are as they ship"),
    };
    let tabs: Vec<&str> = list(&stands["tabs"]).iter().filter_map(Value::as_str).collect();
    let said =
        if tabs.is_empty() { "none: every tab is each person's own".to_string() } else { tabs.join(", ") };
    format!("{head}\n  every channel comes with: {said}")
}
