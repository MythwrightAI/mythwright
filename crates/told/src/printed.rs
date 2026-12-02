//! What a line's parts (`kernel::parts`, as `crate::read` hands them out)
//! say in a terminal: what `mw inbox parts` prints. It came out of the
//! command line (`cli`) when that crate was at its ceiling; it asks
//! nothing but what the route answered.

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
            let head = format!(
                "{number}. the cards of {} {listed}; failed go to {}",
                text(part, "project"),
                text(part, "fail_to")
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
                format!("   {}  {}{now}{last}", text(card, "id"), text(card, "title"))
            });
            std::iter::once(head).chain(cards).collect::<Vec<_>>().join("\n")
        }
    }
}
