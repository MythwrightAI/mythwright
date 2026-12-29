//! What a decision about a card is asked with beside the card: the commit
//! of its branch whoever decides looked at, and the stages of its project
//! that look cards over; and why one was not made.
//!
//! Somebody who names a commit decides about that commit. Where the card's
//! branch is elsewhere as they decide, nothing is written, and they are told
//! which it was and which it is ([`Undecided::Later`]), as fields too: a page
//! shows them the change again without reading a sentence. Whoever asks git
//! hands the tip in, for nothing here knows a repository.

use kernel::looked::{self, Looked, SEEN};
use kernel::{Error, Principal, Result};
use serde_json::Value;

/// Why a card was not decided.
#[derive(Debug)]
pub enum Undecided {
    /// Refused, as anything is.
    Refused(Error),
    /// The card's branch is not at the commit that was looked at.
    Later { card: String, looked: Looked },
}

impl From<Error> for Undecided {
    fn from(error: Error) -> Self {
        Undecided::Refused(error)
    }
}

impl Undecided {
    /// The same as an error with nothing beside its sentence.
    pub fn error(self) -> Error {
        match self {
            Undecided::Refused(error) => error,
            Undecided::Later { card, looked } => Error::conflict(looked.refused(&card)),
        }
    }
}

/// How the card's stages take an approval of it.
#[derive(Clone, Debug, Default)]
pub struct Stage {
    /// Where the stage that looks it over where it is hands what passes; none where it hands it nowhere, or no such
    /// stage has its column.
    pub to: Option<String>,
    /// The columns of the project's stages that look cards over, in their order; none where it has no such stage.
    pub looks: Vec<String>,
}

impl Stage {
    /// Refused where the project has stages that look cards over and the card is in the column of none of them: nobody
    /// waits for it to be decided, and it was moved on or sent back since whoever approves it saw it.
    pub(crate) fn waits(&self, item: &studio::Item) -> Result<()> {
        if self.looks.is_empty() || self.looks.contains(&item.status) {
            return Ok(());
        }
        Err(Error::conflict(format!(
            "`{}` does not wait to be looked over: it is in {}, and cards are looked over in {}. Nothing was approved",
            item.id,
            item.status,
            self.looks.join(" or ")
        )))
    }
}

/// The commit of the card's branch that `body` says was looked at, with where the branch is now (`tip`, asked only
/// where one is said). What a repository has is read by whoever may read the project's files, so naming a commit of
/// one takes that.
pub async fn looked(
    who: &Principal,
    item: &studio::Item,
    body: &Value,
    tip: impl AsyncFnOnce(&studio::Item) -> Result<Option<String>>,
) -> Result<Option<Looked>> {
    let Some(seen) = looked::named(body.get(SEEN))? else { return Ok(None) };
    who.require("projects:read")?;
    let now = tip(item).await?.unwrap_or_default();
    Ok(Some(Looked { seen, now }))
}

/// Refused, with both commits, where the branch of `card` is not at the one looked at.
pub fn stands(card: &str, looked: Option<&Looked>) -> std::result::Result<(), Undecided> {
    match looked.filter(|looked| !looked.stands()) {
        Some(looked) => Err(Undecided::Later { card: card.to_string(), looked: looked.clone() }),
        None => Ok(()),
    }
}
