//! Why a card was closed (card 36), as issue trackers keep it: a card in its board's last column is
//! closed, and says why where it was closed for something other than its work being done (`closed_as`: completed,
//! not planned, or a duplicate, of the card it duplicates, `duplicate_of`). Said as a card is moved to the last
//! column, or changed there; let go of as it is moved out of it, which is opening it again. A closed card that says
//! nothing was completed, which is what closing a card means where nobody says otherwise.
//!
//! What the two fields come to is worked out here, from what the card held and what was said, with nothing of the
//! board read: the studio asks it in the write that moves or changes the card.

use serde_json::{Map, Value};

/// The field of a card that says why it was closed.
pub const CLOSED_AS: &str = "closed_as";

/// The field of a card closed as a duplicate that names the card it duplicates.
pub const DUPLICATE_OF: &str = "duplicate_of";

/// Both, as a change names them.
pub const FIELDS: [&str; 2] = [CLOSED_AS, DUPLICATE_OF];

/// What a card may be closed as, in the order they are offered.
pub const REASONS: [&str; 3] = ["completed", "not-planned", "duplicate"];

/// What a card closed as a duplicate is closed as.
pub const DUPLICATE: &str = "duplicate";

/// What a move or a change said of why a card is closed: each `None` where it said nothing of it, and `Some("")`
/// where it said to take it away.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Closing {
    pub reason: Option<String>,
    pub of: Option<String>,
}

/// Why a card is closed, as it holds it: each `None` where it holds nothing.
pub type Held = (Option<String>, Option<String>);

/// What a card holds of why it was closed, of what its board keeps beyond a card's own: the two are the board's own
/// fields and no field of a card's model, since a model's field is on every board said to be of it, and a choice and a
/// relation stand only where a board says what they offer and name (`crate::models`).
pub fn held(more: &Map<String, Value>) -> Held {
    let text =
        |name: &str| more.get(name).and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty());
    (text(CLOSED_AS).map(str::to_string), text(DUPLICATE_OF).map(str::to_string))
}

/// `more`, what a board keeps of a card beyond a card's own, holding `held` of why it was closed: each it holds
/// nothing of, nothing.
pub fn keep(more: &mut Map<String, Value>, (reason, of): Held) {
    for (name, said) in [(CLOSED_AS, reason), (DUPLICATE_OF, of)] {
        match said {
            Some(said) => more.insert(name.to_string(), Value::String(said)),
            None => more.remove(name),
        };
    }
}

impl Closing {
    /// What `fields` say of it, taken out of them: words, or nothing (null, or none) to take it away.
    pub fn taken(fields: &mut Map<String, Value>) -> Closing {
        let mut take = |name: &str| {
            fields.remove(name).map(|value| match value {
                Value::String(said) => said.trim().to_string(),
                _ => String::new(),
            })
        };
        Closing { reason: take(CLOSED_AS), of: take(DUPLICATE_OF) }
    }

    /// What it says, as a change of a card's fields says it: each it said, by its name, words or none.
    pub fn fields(&self) -> Map<String, Value> {
        [(CLOSED_AS, &self.reason), (DUPLICATE_OF, &self.of)]
            .into_iter()
            .filter_map(|(name, said)| {
                said.as_ref().map(|said| (name.to_string(), Value::String(said.clone())))
            })
            .collect()
    }

    /// Whether it says anything of why the card is closed.
    pub fn is_said(&self) -> bool {
        self.reason.is_some() || self.of.is_some()
    }

    /// Whether it says the card is closed for some reason, or as a duplicate of a card: more than taking them away.
    fn says_some(&self) -> bool {
        [&self.reason, &self.of].into_iter().flatten().any(|said| !said.is_empty())
    }
}

/// A reason as it is kept (`not-planned`, a choice's word), from how it may be written: `not planned`, `not_planned`,
/// `Not-Planned`.
pub fn reason(said: &str) -> Result<String, String> {
    let words = said.trim().to_lowercase().replace(['_', ' '], "-");
    match REASONS.iter().find(|one| **one == words) {
        Some(one) => Ok(one.to_string()),
        None => Err(format!(
            "a card is closed as `completed`, `not-planned` or `duplicate`, and `{}` is none of them",
            said.trim()
        )),
    }
}

/// What a card `id` holds of why it is closed once it is moved to `to` on a board whose last column is `last`: what
/// it held (`was`), and what the move said (`said`). Moved anywhere but the last column, it is open and
/// holds nothing; moved there, or within it, it holds what was said, and what it held where nothing was. A reason
/// said of a move to any other column is refused.
pub fn moved(id: &str, to: &str, last: &str, was: Held, said: &Closing) -> Result<Held, String> {
    if to != last {
        if said.says_some() {
            return Err(format!(
                "a card is closed by moving it to `{last}`, the board's last column, and only then says why: `{id}` \
                 is being moved to `{to}`"
            ));
        }
        return Ok((None, None));
    }
    settled(id, was, said)
}

/// What a card `id` in column `at` holds of why it is closed once a change that said `said` of it is made, on a
/// board whose last column is `last`. A card that is not in it is open, and is refused any reason.
pub fn changed(id: &str, at: &str, last: &str, was: Held, said: &Closing) -> Result<Held, String> {
    if at != last && said.says_some() {
        return Err(format!(
            "`{id}` is open: a card says why it was closed once it is in `{last}`, the board's last column; move it \
             there and say why as it is moved"
        ));
    }
    settled(id, was, said)
}

/// What was said over what was held: a card named as what it duplicates makes it a duplicate; a reason that is no
/// duplicate lets go of the card it named; a card is no duplicate of itself.
fn settled(id: &str, (was_reason, was_of): Held, said: &Closing) -> Result<Held, String> {
    let named = said.of.clone().filter(|of| !of.is_empty());
    let mut reason = match &said.reason {
        Some(one) if !one.is_empty() => Some(reason(one)?),
        Some(_) => None,
        None => was_reason,
    };
    if named.is_some() && said.reason.is_none() {
        reason = Some(DUPLICATE.to_string());
    }
    let of = match (reason.as_deref(), named) {
        (Some(DUPLICATE), named) => named.or(if said.of.is_some() { None } else { was_of }),
        (_, Some(of)) => {
            return Err(format!(
                "only a card closed as a duplicate names the card it duplicates: `{id}` is not closed as one, and \
                 named `{of}`"
            ));
        }
        // Closed as something else, or opened, it names no card it duplicates.
        (_, None) => None,
    };
    if of.as_deref() == Some(id) {
        return Err(format!("`{id}` cannot be a duplicate of itself"));
    }
    Ok((reason, of))
}

/// Why a card was closed in words, as its history says it: `completed`, `not planned`, `a duplicate of shop-3`.
pub fn worded(reason: &str, of: Option<&str>) -> String {
    match (reason, of) {
        (DUPLICATE, Some(of)) => format!("a duplicate of {of}"),
        (DUPLICATE, None) => "a duplicate".to_string(),
        (other, _) => other.replace('-', " "),
    }
}
