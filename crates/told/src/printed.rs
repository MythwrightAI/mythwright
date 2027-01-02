//! What a line's parts (`kernel::parts`, as `crate::read` hands them out)
//! say in a terminal: what `mw inbox parts` prints. It came out of the
//! command line (`cli`) when that crate was at its ceiling; it asks
//! nothing but what the route answered. So did how a kind of notice is
//! printed (`mw inbox kinds`), how a line of the inbox is (`mw inbox`),
//! and how a message somebody saved is (`mw saved`), and an ask of a
//! change, or of a run let go on, as `mw asked` prints it.

use serde_json::Value;

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// One part of a line as it is printed: its number, what it is, and of a
/// part of cards each card with where it is and the last thing said on it.
pub fn part((at, part): (usize, &Value)) -> String {
    let number = at + 1;
    match text(part, "kind") {
        "links" => {
            let links: Vec<&str> = list(&part["links"]).iter().filter_map(Value::as_str).collect();
            format!("{number}. links: {}", links.join(" "))
        }
        _ => {
            let (column, kept) = (text(part, "column"), part["kept"] == true);
            let listed = match column {
                "" => format!("labelled {}", text(part, "label")),
                column if kept => format!("that were in {column} as it was told"),
                column => format!("in {column}"),
            };
            let left = match part["left"].as_u64() {
                Some(left) => kernel::parts::left(left as usize, list(&part["cards"]).len()),
                None => String::new(),
            };
            let head = format!(
                "{number}. the cards of {} {listed}; failed go to {}{}",
                text(part, "project"),
                text(part, "fail_to"),
                if left.is_empty() { left } else { format!("; {left}") }
            );
            if let Some(refused) = part["refused"].as_str() {
                return format!("{head}\n   {refused}");
            }
            let cards = list(&part["cards"]).iter().map(|card| {
                let last = list(&card["thread"])
                    .last()
                    .map(|said| format!("  [{}] {}", text(said, "who"), text(said, "words")))
                    .unwrap_or_default();
                // One the line was told of that moved on says where it is now; one taken off the board, that it is gone.
                let now = match (card["gone"] == true, text(card, "status")) {
                    (true, _) => "  (gone)".to_string(),
                    (false, status) if !column.is_empty() && status != column => format!("  (in {status})"),
                    _ => String::new(),
                };
                format!("   {}  {}{now}{}{last}", text(card, "id"), text(card, "title"), decided(card))
            });
            std::iter::once(head).chain(cards).collect::<Vec<_>>().join("\n")
        }
    }
}

/// What a listed card was decided, where somebody did: what it comes to now, or of one to be decided again, what
/// was said of it last.
fn decided(card: &Value) -> String {
    let decided = &card["decided"];
    let (said, who) = match text(decided, "verdict") {
        "pass" => ("passed", text(decided, "who")),
        "fail" => ("failed", text(decided, "who")),
        _ => return String::new(),
    };
    let why = match text(decided, "why") {
        "" => String::new(),
        why => format!(": {why}"),
    };
    match decided["stands"] == true {
        true => format!("  {said} by {who}{why}"),
        false => format!("  (to be decided again; last {said} by {who}{why})"),
    }
}

/// One kind as it is printed: its name, whether it is told whoever asks,
/// what it is called, what it is said from, and who chose.
pub fn kind(kind: &Value) -> String {
    let said = |on: bool| if on { "on" } else { "off" };
    let chose = match (&kind["mine"], &kind["project"]) {
        (Value::Bool(mine), _) => format!("  (you chose {})", said(*mine)),
        (_, Value::Bool(project)) => format!("  (the project chose {})", said(*project)),
        _ => String::new(),
    };
    let from = match text(kind, "topic") {
        // What the daemon tells by itself, with whom it is told in place of whoever it is told as it ships.
        "" if talk::notices::OWN.contains(&text(kind, "kind")) => {
            let whom: Vec<&str> = list(&kind["whom"]).iter().filter_map(Value::as_str).collect();
            match whom.is_empty() {
                true => "the factory's own lines".to_string(),
                false => format!("the factory's own lines, to {}", whom.join(", ")),
            }
        }
        "" => "the inbox's own lines".to_string(),
        topic => format!("from {topic}"),
    };
    let told = if kind["told_now"] == true { "on " } else { "off" };
    format!("{}  {told}  {}  [{from}]{chose}", text(kind, "kind"), text(kind, "label"))
}

/// One line as it is printed: its id, whether it waits, where it is of
/// and what it says, as far as whoever asks may read that now.
pub fn line(line: &Value) -> String {
    let waits = match (line["away"].is_null(), line["read"].is_null()) {
        (false, _) => "away  ",
        (true, true) => "unread",
        (true, false) => "read  ",
    };
    let times = match (line["new"].as_u64(), line["count"].as_u64().unwrap_or(1)) {
        (Some(0), _) => String::new(),
        (Some(new), _) => format!(" ({new} new)"),
        (None, 0 | 1) => String::new(),
        (None, times) => format!(" ({times} times)"),
    };
    let said = &line["said"];
    let says = if said.is_object() {
        let within = match said["channel_title"].as_str() {
            // A conversation by what it is about, who is in it, and the
            // id it is read and answered by.
            Some(subject) if said["conversation"] == true => {
                let with: Vec<&str> = list(&said["members"]).iter().map(|one| text(one, "name")).collect();
                format!("conversation `{subject}` ({}; with {})", text(line, "place"), with.join(", "))
            }
            Some(title) => format!("`{title}`"),
            None => format!("#{}", text(said, "channel_name")),
        };
        let under = if said["thread"].is_null() { "" } else { ", in a thread" };
        format!("{within}{under}  [{}] {}", text(said, "author_name"), text(said, "body"))
    } else if line["on_record"].is_object() {
        // Something said on a record that named them: the record, who said it and the words; of a
        // page they follow, the change that raised it last, its words or what it did.
        let on = &line["on_record"];
        // A page of a wiki is said by where it is now, too.
        let path: Vec<&str> =
            list(&on["path"]).iter().filter_map(Value::as_str).chain([text(on, "title")]).collect();
        let at = if path.len() > 1 { format!(" ({})", path.join(" › ")) } else { String::new() };
        let words = on["did"].as_str().unwrap_or_else(|| text(on, "body"));
        format!("on {}{at}  [{}] {words}", text(on, "record"), text(on, "who"))
    } else if line["kind"] == "notice" {
        // News said from an event: its own words, which say who did what, and what it opens.
        format!("{}  ({})", text(line, "says"), text(line, "about"))
    } else if line["kind"] == "given" || line["kind"] == "decided" {
        // A card given to an external agent, a page's question answered: its words say who did what.
        text(line, "says").to_string()
    } else if line["kind"] == "invited" {
        // Added to a channel, or asked to join one (card 278): its words say who did it and where.
        match line["why"] == "invited" {
            true => format!(
                "{}  (`inbox accept {id}`, or `inbox decline {id}`)",
                text(line, "says"),
                id = text(line, "id")
            ),
            false => text(line, "says").to_string(),
        }
    } else if line["kind"] == "following" {
        // Something followed that changed, at once or as a digest: its own words say what and how much.
        let digest = if line["why"] == "digest" { "digest: " } else { "" };
        format!("{digest}{}", text(line, "says"))
    } else {
        // What a behaviour told: from the factory's bot, by its name, in
        // the behaviour's own words, with what it is about where the
        // words do not say.
        let (from, says, about) = (text(line, "from"), text(line, "says"), text(line, "about"));
        let by = from.split_once(':').map_or(from, |(_, name)| name);
        match about.is_empty() || says.contains(about) {
            true => format!("[{by}] {says}"),
            false => format!("[{by}] {says}  (about {about})"),
        }
    };
    format!("{}  {waits}  {says}{times}", text(line, "id"))
}

/// A message somebody saved as it is printed: its id, where it was said
/// (in a thread, where it was), who said it and its first line; a line of
/// their inbox saved as itself, as the inbox prints it, but for its first
/// line alone.
pub fn saved(one: &Value) -> String {
    if one["line"].is_object() {
        return line(&one["line"]).lines().next().unwrap_or_default().to_string();
    }
    let message = &one["message"];
    let within = match (one["channel_title"].as_str(), one["conversation"] == true) {
        (Some(subject), true) => format!("conversation `{subject}`"),
        (Some(title), false) => format!("`{title}`"),
        (None, _) => format!("#{}", text(one, "channel_name")),
    };
    let under = if message["thread"].is_null() { "" } else { ", in a thread" };
    let words = text(message, "body").lines().next().unwrap_or_default();
    format!("{}  {within}{under}  [{}] {words}", text(message, "id"), text(message, "author_name"))
}

/// One ask as it is printed: its id, how it stands, the record and each
/// cell from what it held to what it is to hold, with what it takes.
pub fn ask(ask: &Value) -> String {
    match text(ask, "kind") {
        "go" => return go(ask),
        "take" => return take(ask),
        _ => {}
    }
    let cells: Vec<String> = list(&ask["cells"])
        .iter()
        .map(|cell| {
            let takes: Vec<String> = list(&cell["takes"])
                .iter()
                .map(|scope| match scope["held"] == true {
                    true => text(scope, "scope").to_string(),
                    false => format!("{} (not held)", text(scope, "scope")),
                })
                .collect();
            let takes =
                if takes.is_empty() { String::new() } else { format!("; takes {}", takes.join(", ")) };
            // The cards of a board whoever asks may not read are taken out of both.
            let kept = match cell["withheld"].is_object() {
                true => "; and cards you may not read, left out",
                false => "",
            };
            format!("  {}: {} -> {}{kept}{takes}", text(cell, "name"), cell["before"], cell["after"])
        })
        .collect();
    // What changing the record at all takes, where whoever asks does not hold all of it.
    let whole: Vec<String> = list(&ask["takes"])
        .iter()
        .map(|scope| match scope["held"] == true {
            true => text(scope, "scope").to_string(),
            false => format!("{} (not held)", text(scope, "scope")),
        })
        .collect();
    let whole = match whole.iter().any(|one| one.ends_with("(not held)")) {
        true => format!("\n  changing it at all takes {}", whole.join(", ")),
        false => String::new(),
    };
    let why = match text(ask, "why") {
        "" => String::new(),
        why => format!("\n  why: {why}"),
    };
    // Who decided it, and why where they said: the factory, for one stale, expired or of an asker taken away.
    let decided = decided_by(ask);
    format!(
        "{}  {}  {} of {}, asked by {}{why}\n{}{whole}{decided}",
        text(ask, "ask"),
        text(ask, "status"),
        text(ask, "record"),
        text(ask, "collection"),
        text(&ask["asker"], "name"),
        cells.join("\n")
    )
}

/// Who decided an ask, and why where they said: nothing while it waits.
fn decided_by(ask: &Value) -> String {
    match (&ask["decided"], text(ask, "status")) {
        (Value::Null, _) | (_, "waiting") => String::new(),
        (decided, status) => {
            let by = match text(decided, "name") {
                "" => "the factory",
                name => name,
            };
            let why = match text(decided, "why") {
                "" => String::new(),
                why => format!(": {why}"),
            };
            format!("\n  {status} by {by}{why}")
        }
    }
}

/// A take an agent asked for, as it is printed: its id, how it stands,
/// what it moves onto which version, whom it runs as, what that version
/// may use, and who decided it.
fn take(ask: &Value) -> String {
    let keys: Vec<&str> = list(&ask["instances"]).iter().map(|one| text(one, "key")).collect();
    let needs: Vec<&str> = list(&ask["needs"]).iter().filter_map(Value::as_str).collect();
    format!(
        "{}  {}  take {} of {} in {} onto version {}, asked by {}\n  runs as {} before and after; the version may use {}{}",
        text(ask, "ask"),
        text(ask, "status"),
        keys.join(", "),
        text(ask, "blueprint"),
        text(ask, "project"),
        text(ask, "version"),
        text(&ask["asker"], "name"),
        text(&ask["applier"], "name"),
        needs.join(", "),
        decided_by(ask)
    )
}

/// What `mw blueprint take` says it came to: what took the version now,
/// what was asked of whom (an agent's take of what somebody else
/// applied), and what was neither, with why.
pub fn took(name: &str, project: &str, took: &Value) -> String {
    let version = text(took, "version");
    fn keys(of: &Value) -> Vec<&str> {
        list(of).iter().map(|one| one.as_str().unwrap_or(text(one, "key"))).collect()
    }
    let mut lines = Vec::new();
    let now = keys(&took["instances"]);
    if !now.is_empty() {
        lines.push(format!("{} take version {version} of `{name}` now", now.join(", ")));
    }
    for asked in list(&took["asked"]) {
        let to: Vec<&str> = list(&asked["to"]).iter().filter_map(Value::as_str).collect();
        lines.push(format!(
            "{} asked of {}: {} take version {version} once approved, running as before",
            text(asked, "ask"),
            to.join(", "),
            keys(&asked["instances"]).join(", ")
        ));
    }
    for left in list(&took["left"]) {
        lines.push(format!("{} not taken: {}", text(left, "key"), text(left, "why")));
    }
    match lines.is_empty() {
        true => format!("everything of `{name}` that stands in {project} runs version {version} already"),
        false => lines.join("\n"),
    }
}

/// A run that waits to be let go on, as it is printed: its id, how it
/// stands, the run and what it runs, under which environment, what it says
/// is to go on, and who decided it.
fn go(ask: &Value) -> String {
    let under = match text(ask, "environment") {
        "" => String::new(),
        environment => format!(" under {environment}"),
    };
    let says = match text(ask, "says") {
        "" => String::new(),
        says => format!("\n  {says}"),
    };
    let decided = decided_by(ask);
    format!(
        "{}  {}  run {} of {}{under}, started by {}{says}{decided}",
        text(ask, "ask"),
        text(ask, "status"),
        text(ask, "run"),
        text(ask, "blueprint"),
        text(&ask["asker"], "name")
    )
}
