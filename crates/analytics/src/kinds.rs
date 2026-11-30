//! What kind of change a line of history tells of: made, moved, finished,
//! given to somebody, labelled, changed, commented on, merged, worked on,
//! taken away, attached to, or something else. A function of the line's
//! topic and what its event said, and nothing else; the same as a test of
//! a row in SQL ([`condition`]), so that a window held to a kind is read by
//! the database and never filled by reading more and leaving lines out.
//!
//! A line is of one kind, the most exact that fits ([`kind_of`]); a kind
//! asked for takes every line it is a part of ([`fits`]): a card finished
//! was moved, and a card given to somebody was changed.

use serde_json::Value;

/// Every kind, in the order they are offered, each with how it is said.
pub const KINDS: &[(&str, &str)] = &[
    ("made", "Made"),
    ("moved", "Moved"),
    ("finished", "Finished"),
    ("assigned", "Assigned"),
    ("labelled", "Labelled"),
    ("changed", "Changed"),
    ("commented", "Commented"),
    ("merged", "Merged"),
    ("worked", "Worked on"),
    ("removed", "Removed"),
    ("attached", "Attached"),
    ("other", "Other"),
];

const MADE: &[&str] = &["board.item.created", "record.created"];
const MOVED: &str = "board.item.moved";
const CHANGED: &[&str] = &["board.item.updated", "record.updated"];
const COMMENTED: &str = "record.commented";
const MERGED: &str = "card.merged";
const WORKED: &[&str] = &["card.worked", "card.planned", "card.went_on"];
const REMOVED: &[&str] = &["board.item.removed", "record.removed"];
const ATTACHED: &[&str] = &["record.attached", "record.detached"];
/// A change of who has it is a change of this field; of its labels, of this.
const ASSIGNEE: &str = "assignee";
const LABELS: &str = "labels";

/// Whether the event changed the field `name`, as its `changed` says.
fn changed(data: &Value, name: &str) -> bool {
    data.get("changed").and_then(Value::as_array).is_some_and(|all| all.iter().any(|one| one == name))
}

/// Whether a line is one `kind` takes. `last` is the column a card that
/// reaches it is finished in: its board's last; nothing for a table that
/// is no board, whose records are never finished.
pub fn fits(kind: &str, topic: &str, data: &Value, last: Option<&str>) -> bool {
    match kind {
        "made" => MADE.contains(&topic),
        "moved" => topic == MOVED,
        "finished" => {
            topic == MOVED && last.is_some_and(|last| data.get("to").and_then(Value::as_str) == Some(last))
        }
        "assigned" => CHANGED.contains(&topic) && changed(data, ASSIGNEE),
        "labelled" => CHANGED.contains(&topic) && changed(data, LABELS),
        "changed" => CHANGED.contains(&topic),
        "commented" => topic == COMMENTED,
        "merged" => topic == MERGED,
        "worked" => WORKED.contains(&topic),
        "removed" => REMOVED.contains(&topic),
        "attached" => ATTACHED.contains(&topic),
        "other" => {
            KINDS.iter().filter(|(one, _)| *one != "other").all(|(one, _)| !fits(one, topic, data, last))
        }
        _ => false,
    }
}

/// The one kind a line is said to be: the most exact that fits.
pub fn kind_of(topic: &str, data: &Value, last: Option<&str>) -> &'static str {
    const EXACT_FIRST: &[&str] = &[
        "finished",
        "moved",
        "made",
        "assigned",
        "labelled",
        "changed",
        "commented",
        "merged",
        "worked",
        "removed",
        "attached",
    ];
    EXACT_FIRST.iter().find(|kind| fits(kind, topic, data, last)).copied().unwrap_or("other")
}

/// Why `kind` is not a kind, where it is not.
pub fn known(kind: &str) -> Result<(), String> {
    match KINDS.iter().any(|(one, _)| *one == kind) {
        true => Ok(()),
        false => {
            let all: Vec<&str> = KINDS.iter().map(|(one, _)| *one).collect();
            Err(format!("`{kind}` is no kind of change; the kinds are {}", all.join(", ")))
        }
    }
}

/// `topics` as a list SQL reads: `'a', 'b'`.
fn listed(topics: &[&str]) -> String {
    topics.iter().map(|topic| format!("'{topic}'")).collect::<Vec<_>>().join(", ")
}

/// The test of a row of `record_history` that [`fits`] is, as SQL over
/// its `topic` and `data`: `?last` stands for the column a card is
/// finished in, bound by whoever asks (nothing, for a table that is no
/// board). Every word here is the program's own, never what was asked.
pub fn condition(kind: &str) -> Option<String> {
    let changing = |name: &str| {
        format!(
            "(topic IN ({}) AND json_valid(data) AND EXISTS (SELECT 1 FROM json_each(data, '$.changed') WHERE \
             value = '{name}'))",
            listed(CHANGED)
        )
    };
    Some(match kind {
        "made" => format!("topic IN ({})", listed(MADE)),
        "moved" => format!("topic = '{MOVED}'"),
        "finished" => {
            format!("(topic = '{MOVED}' AND json_valid(data) AND json_extract(data, '$.to') = ?last)")
        }
        "assigned" => changing(ASSIGNEE),
        "labelled" => changing(LABELS),
        "changed" => format!("topic IN ({})", listed(CHANGED)),
        "commented" => format!("topic = '{COMMENTED}'"),
        "merged" => format!("topic = '{MERGED}'"),
        "worked" => format!("topic IN ({})", listed(WORKED)),
        "removed" => format!("topic IN ({})", listed(REMOVED)),
        "attached" => format!("topic IN ({})", listed(ATTACHED)),
        "other" => {
            let others: Vec<String> = KINDS
                .iter()
                .filter(|(one, _)| *one != "other")
                .filter_map(|(one, _)| condition(one))
                .collect();
            format!("NOT ({})", others.join(" OR "))
        }
        _ => return None,
    })
}
