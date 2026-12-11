//! Which kinds of line of its inbox an external agent is delivered (card 1155, E3 of
//! `docs/design/external-agents.md`): a setting of its slot (`hears`), set on the row alone by whoever may change
//! agents, never by the agent itself. Nothing is told or not told by it, and its box keeps every line: it says only
//! which of them are handed on to what delivers its box to it, which asks [`heard`] of each line as it hands it on,
//! so a change holds from the next line told.

use kernel::{Error, Result};
use studio::inbox::Kind;

/// Every kind of line an agent can be told, in the order they are listed: not `notice`, which is told only a person.
pub const KINDS: [Kind; 8] = [
    Kind::Named,
    Kind::Message,
    Kind::Commented,
    Kind::Told,
    Kind::Given,
    Kind::Decided,
    Kind::Followed,
    Kind::Following,
];

/// Whether a line of `kind` is delivered to an agent whose slot hears `hears`: none said is every kind.
pub fn heard(hears: &[String], kind: &str) -> bool {
    hears.is_empty() || hears.iter().any(|one| one == kind)
}

/// What `asked` comes to as a slot's `hears`: each a kind of line an agent can be told, once, in the order of
/// [`KINDS`]; none is every kind. A word that is no such kind is refused, with the kinds there are.
pub fn said(asked: &[String]) -> Result<Vec<String>> {
    let words: Vec<&str> = asked.iter().map(|word| word.trim()).filter(|word| !word.is_empty()).collect();
    if let Some(none) = words.iter().find(|word| !KINDS.iter().any(|kind| kind.as_str() == **word)) {
        return Err(Error::invalid(format!(
            "`{none}` is no kind of line an agent is told. The kinds are {}; none said is every kind",
            listed()
        )));
    }
    Ok(KINDS
        .iter()
        .map(|kind| kind.as_str())
        .filter(|kind| words.contains(kind))
        .map(str::to_string)
        .collect())
}

/// The kinds there are, as a sentence lists them.
pub fn listed() -> String {
    KINDS.iter().map(|kind| format!("`{}`", kind.as_str())).collect::<Vec<_>>().join(", ")
}

/// Why `name`, an agent the factory starts, has no `hears`.
pub fn not_external(name: &str) -> String {
    format!(
        "`{name}` is an agent this factory starts: it is asked by turns, not delivered its inbox, so what it \
         hears is said only of an external agent"
    )
}
