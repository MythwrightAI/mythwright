//! A table of a person's type (`resources::types`): owned by the type, as
//! `type:<name>`, not by an instance, so that withdrawing a key or
//! stopping a process locks nothing. Its type alone declares it again,
//! through the one door that uses a type, and nothing else does, with
//! `anew` or without, the type's own blueprint included. Its rows are
//! always written by hand: no keeper is found for an owner that is no
//! instance (`keeping`), so its blueprint writes them as anybody does.

use kernel::{Error, Principal, Result};

use crate::collections::Collection;

/// Where the factory keeps the types people made, by name, in its small
/// durable state (`resources::types`), and which a copy takes.
pub const KEPT: &str = "types";

/// What a table's owner begins with where a person's type owns it.
pub const OWNED: &str = "type:";

/// The type that owns a table, by its owner, where one does.
pub fn type_of(owner: Option<&str>) -> Option<&str> {
    owner.and_then(|owner| owner.strip_prefix(OWNED))
}

/// Refuses declaring `there`, a table a type owns, as anything but that
/// type. One kept from whoever asks is refused in words that say nothing of it.
pub(crate) fn declared_by_its_type(there: &Collection, by: &Principal) -> Result<()> {
    let Some(of) = type_of(there.owner.as_deref()) else { return Ok(()) };
    let (name, project) = (&there.name, &there.project);
    Err(Error::conflict(match there.open_to(by) {
        Ok(()) => format!(
            "`{name}` is a table of the type `{of}`, and is changed by updating the type (`{} type update {project} \
             {of}`)",
            brand::CLI
        ),
        Err(_) => format!("`{name}` cannot be made in `{project}`: call this one something else"),
    }))
}

/// Refuses saying a table a type owns is not written by hand.
pub(crate) fn always_by_hand(table: &Collection) -> Result<()> {
    match type_of(table.owner.as_deref()) {
        Some(of) => Err(Error::conflict(format!(
            "`{}` is a table of the type `{of}`, whose rows people and its blueprint write; it is always written by \
             hand",
            table.name
        ))),
        None => Ok(()),
    }
}
