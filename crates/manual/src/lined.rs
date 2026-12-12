//! A line for each topic of the help and for each command: what `help
//! --json` and the API (`GET /api/about/help`) say beside each name, so
//! that whoever lists what the program does has a sentence for each
//! without printing every page.
//!
//! Nothing here is written twice. A topic's line is the first sentence of
//! the first paragraph of its page that is said rather than written out
//! (no heading, no command, no table of flags); a command's is its
//! topic's, or, where it has none, what the overview says beside it.

/// The first sentence a page of help says, with what Markdown marks taken
/// off: empty where it says nothing but commands and headings.
pub fn line(text: &str) -> String {
    let program = format!("{} ", brand::CLI);
    let mut fenced = false;
    for paragraph in text.split("\n\n") {
        let first = paragraph.lines().find(|line| !line.trim().is_empty()).unwrap_or_default();
        if first.trim_start().starts_with("```") {
            // A block of code may hold a blank line: what is in it until it is closed is no paragraph.
            fenced = paragraph.matches("```").count() % 2 == 1;
            continue;
        }
        if fenced {
            fenced = paragraph.matches("```").count() % 2 == 0;
            continue;
        }
        // A route written out (`POST /api/otlp/...`) is written out as a command is.
        let routed = first.split_whitespace().next().is_some_and(|word| {
            word.len() > 2 && word.chars().all(|letter| letter.is_ascii_uppercase()) && first.contains(" /")
        });
        let begins_aside = routed
            || first.starts_with(char::is_whitespace)
            || first.starts_with(['#', '-', '*', '|', '>', '<', '['])
            || first.starts_with(&program)
            || first.starts_with("$ ");
        let joined: Vec<&str> = paragraph.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let joined = unmarked(&joined.join(" "));
        // A line that only leads into a list (`In short:`) says nothing yet.
        let leads = joined.ends_with(':') && paragraph.trim().lines().count() == 1;
        if begins_aside || joined.is_empty() || leads {
            continue;
        }
        return sentence(&joined).to_string();
    }
    String::new()
}

/// `text` without Markdown's marks: `**strong**` as its words, and a link
/// as what it says (`[Installing](#installing)` as `Installing`).
fn unmarked(text: &str) -> String {
    let text = text.replace("**", "");
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let link = after.find("](").and_then(|close| {
            let target = &after[close + 2..];
            target.find(')').map(|end| (close, close + 2 + end + 1))
        });
        match link {
            Some((close, end)) if !after[..close].contains('[') => {
                out.push_str(&rest[..open]);
                out.push_str(&after[..close]);
                rest = &after[end..];
            }
            _ => {
                out.push_str(&rest[..=open]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The first sentence of `text`: up to the first full stop followed by a
/// space or by nothing, outside backticks and brackets, and not one of a
/// short form (`e.g.`). All of it where it has none.
fn sentence(text: &str) -> &str {
    let (mut quoted, mut depth) = (false, 0i32);
    let bytes = text.as_bytes();
    for (at, byte) in bytes.iter().enumerate() {
        match byte {
            b'`' => quoted = !quoted,
            b'(' | b'[' if !quoted => depth += 1,
            b')' | b']' if !quoted => depth -= 1,
            b'.' if !quoted && depth <= 0 => {
                let ends = bytes.get(at + 1).is_none_or(|next| *next == b' ');
                let short = ["e.g", "i.e", "etc", "vs"].iter().any(|form| text[..at].ends_with(form));
                if ends && !short {
                    return &text[..=at];
                }
            }
            _ => {}
        }
    }
    text
}

/// What the overview says beside each command: for each line that writes
/// commands out and says something of them after a stretch of three
/// spaces, what it says of each way it writes, where it says as many
/// things as it writes ways (`processes | process <id>   what is alive |
/// one process`), else the first thing it says, for every command on it.
/// `(command, line)`, in the order the overview says them.
pub(crate) fn beside(overview: &str) -> Vec<(&'static str, String)> {
    let mut found: Vec<(&'static str, bool, String)> = Vec::new();
    for line in overview.lines() {
        let written = line.trim_start();
        // Headings and sentences begin at the margin; a line that goes on from the one before names no command.
        if written.len() == line.len() || written.starts_with('[') || written.starts_with("--") {
            continue;
        }
        let Some(gap) = written.find("   ") else { continue };
        let said = written[gap..].trim();
        let mut last: Option<&'static str> = None;
        // Each way's command, and whether it is that command itself, with nothing but what it is handed
        // after it (`processes [--all]`, `stop <id>`), rather than one of its words (`board kinds <project>`).
        let on_line: Vec<(&'static str, bool)> = crate::commands::ways(crate::commands::usage(written))
            .into_iter()
            .enumerate()
            .filter_map(|(place, way)| {
                let mut words = way.split_whitespace();
                let word = words.next().unwrap_or_default().split('|').next().unwrap_or_default();
                let named = crate::commands::command_of(word, place == 0);
                let itself =
                    named.is_some() && words.next().is_none_or(|next| next.starts_with(['<', '[', '-']));
                last = named.or(last);
                last.map(|command| (command, itself))
            })
            .collect();
        if said.is_empty() || on_line.is_empty() {
            continue;
        }
        let pieces = pieces(said);
        for (place, (command, itself)) in on_line.iter().enumerate() {
            let piece = if pieces.len() == on_line.len() { pieces[place] } else { pieces[0] };
            found.push((*command, *itself, unhelped(piece).to_string()));
        }
    }
    // What is said beside the command itself (`help <command>`) before what is said beside one of its words
    // (`help views`), each in the order the overview says it.
    found.sort_by_key(|(_, itself, _)| !itself);
    found.into_iter().map(|(command, _, said)| (command, said)).collect()
}

/// `said` cut where it says ` | ` outside brackets and backticks.
fn pieces(said: &str) -> Vec<&str> {
    let (mut found, mut depth, mut quoted, mut from) = (Vec::new(), 0i32, false, 0);
    let bytes = said.as_bytes();
    for (at, byte) in bytes.iter().enumerate() {
        match byte {
            b'`' => quoted = !quoted,
            b'(' | b'[' if !quoted => depth += 1,
            b')' | b']' if !quoted => depth -= 1,
            b'|' if !quoted
                && depth <= 0
                && at > 0
                && bytes[at - 1] == b' '
                && bytes.get(at + 1) == Some(&b' ') =>
            {
                found.push(said[from..at - 1].trim());
                from = at + 2;
            }
            _ => {}
        }
    }
    found.push(said[from..].trim());
    found
}

/// A piece without the topic of `help` it points to at its end.
fn unhelped(piece: &str) -> &str {
    match piece.rfind(" (help ") {
        Some(at) if piece.ends_with(')') => piece[..at].trim_end(),
        _ => piece,
    }
}
