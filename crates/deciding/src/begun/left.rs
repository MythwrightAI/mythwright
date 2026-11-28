//! Which items were left in hand when whatever had them was stopped.
//!
//! Whoever works the items of a column takes each out of it into the
//! column where items are in hand, and its row says whose it is (`taken`,
//! the column it was taken from) and that a round of it was begun
//! (`again`: `heard`, with which of its moves). A round that ends hands
//! the item on or writes why it did not; so a row that still says only
//! that a round was begun, with nothing at work on it, was left by a
//! round that was stopped. Whoever is first there for a column has such
//! items to take up again: [`left`] says which, from the rows as they
//! stand. It is handed the columns, and knows nothing of what is done in
//! any of them.
//!
//! Whoever is first there may have begun a round of its own by the time
//! it looks, and an item that round has in hand looks just so. So what
//! was found is asked again of each item in its own turn, which such a
//! round holds until it has handed the item on: handed the item's moves
//! as they were when it was found (`seen`, beside its `moved`), an item
//! moved since is not one that was left, since whatever moved it heard
//! that move (card 495).

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use conductor::Registry;
use serde_json::{Value, json};

use crate::add;

/// What [`left`] is asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    /// The items, each a row: its `id`, the column it is in (`status`),
    /// the column it was taken from (`taken`), what its row keeps of its
    /// rounds (`again`) and how it came to be where it is (`moved`); and,
    /// where it was found left before and is asked again, its `moved` as
    /// it was then (`seen`).
    pub items: Vec<Value>,
    /// The column an item is in while it is in hand.
    pub doing: String,
    /// The columns whose items are worked.
    pub worked: Vec<String>,
}

/// What was left: the items in hand that are given again, by their ids,
/// and each with its moves as they are now (`found`, `id` and `moved`);
/// empty where there are none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Left {
    pub given: Vec<String>,
    pub found: Vec<Value>,
}

pub fn left(asked: &Asked) -> Left {
    let text = |row: &Value, cell: &str| row[cell].as_str().unwrap_or_default().to_string();
    let begun = |row: &Value| row["again"].as_array().and_then(|kept| kept.first()) == Some(&json!("heard"));
    let moves = |row: &Value, cell: &str| row[cell].as_array().cloned().unwrap_or_default();
    // Asked again of what was found: moved since, it is not as it was left.
    let unmoved = |row: &Value| row.get("seen").is_none_or(|_| moves(row, "seen") == moves(row, "moved"));
    let rows: Vec<&Value> = asked
        .items
        .iter()
        .filter(|row| {
            !asked.doing.is_empty()
                && text(row, "status") == asked.doing
                && asked.worked.contains(&text(row, "taken"))
                && begun(row)
                && unmoved(row)
                && !text(row, "id").is_empty()
        })
        .collect();
    let given = rows.iter().map(|row| text(row, "id")).collect();
    let found =
        rows.iter().map(|row| json!({ "id": text(row, "id"), "moved": moves(row, "moved") })).collect();
    Left { given, found }
}

/// Adds what is asked here to what a blueprint can do.
pub fn register(registry: &mut Registry) {
    add(
        registry,
        ActionSpec::new(
            "work.left",
            "Say which items were left in hand when whatever had them was stopped: those a round was begun for \
             and neither handed on nor said anything of.",
        )
        .deciding()
        .arg(
            "items",
            T::List,
            "the items, each a row as `rows.read` gives it: `id`, `status`, `taken`, `again`, `moved`; and \
             `seen`, its `moved` as it was when it was found left, where it is asked again",
        )
        .required("doing", T::String, "the column an item is in while it is in hand")
        .arg("worked", T::List, "the columns whose items are worked")
        .output("given", "the items left in hand, which are given again: their ids")
        .output("found", "the same, each with how it came to be where it is: `id` and `moved`")
        .idempotent(),
        move |_, args| async move { left_said(&args) },
    );
}

/// What `work.left` answers for what it is handed.
pub fn left_said(args: &kernel::Fields) -> conductor::ActionResult {
    let list = |key: &str| args.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    let words = |key: &str| list(key).iter().map(kernel::text::display).collect::<Vec<_>>();
    let asked = Asked {
        items: list("items"),
        doing: args.get("doing").and_then(Value::as_str).unwrap_or_default().to_string(),
        worked: words("worked"),
    };
    let came = left(&asked);
    Ok(json!({ "given": came.given, "found": came.found }))
}
