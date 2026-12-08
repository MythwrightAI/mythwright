//! Where a slot of no project works: in its own folder whatever it is asked about, or where it is asked (`works`);
//! and a slot as it works a turn kept as of a place (`Slot::at`).

use kernel::{Error, Result};

use crate::Slot;

/// The word of a slot of no project that works where it is asked.
pub const ASKED: &str = "asked";
/// And of one that works in its own folder whatever it is asked about.
pub const OWN: &str = "own";

/// `said` as where an agent works, or why it is not one.
pub fn works(said: &str) -> Result<String> {
    match said {
        OWN | ASKED => Ok(said.to_string()),
        other => Err(Error::invalid(format!(
            "`{other}` is not where an agent works: say `own` (its own folder, whatever it is asked about) or \
             `asked` (the project of what it is asked about, where it is of no project)"
        ))),
    }
}

impl Slot {
    /// This slot as it works a turn kept as of `place`: with that as its
    /// project, where it is of none. The turn's row says the place, and
    /// it is worked there whatever the slot says of `works` since.
    pub fn at(mut self, place: Option<&str>) -> Slot {
        if self.project.is_none()
            && let Some(place) = place.filter(|place| !place.is_empty())
        {
            self.project = Some(place.to_string());
            self.placed = true;
        }
        self
    }
}
