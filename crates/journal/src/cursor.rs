//! Where somebody has read to in what the factory says, as text.
//!
//! Whoever follows events is handed a place to go on from (`cursor` of
//! what `/api/events/recent` and `/api/fleet` answer, the `id` of each
//! frame of the stream) and hands it back as it was (`since`, `after`,
//! `Last-Event-ID`). It is text, and what is in it is this program's to
//! know: a place in each journal the factory keeps, its own and each
//! project's ([`Places`]). Nobody who kept the text unread has
//! anything to change as that comes to be more than one number.
//!
//! So it is written so that it is no number, and nobody adds to it. A
//! number is still taken, and means after every event numbered that or
//! below: what was handed out while there was one journal, and what an
//! event's own `seq` is. Of the journal that event is in, that is just
//! after it; of another it is what was numbered later, which is not the
//! same as what was said later. Whoever wants neither more nor less
//! than what was said after a place hands back a `cursor`.
//!
//! It came out of the daemon (`api`), which hands it out and takes it
//! back, when that crate was at its ceiling.

use kernel::{Error, Result};

use crate::Places;

/// What every place written here begins with; what follows is the
/// journal's own.
const WRITTEN: &str = "at-";

/// A place among the events, as it is handed out.
pub fn at(place: &Places) -> String {
    format!("{WRITTEN}{}", place.text())
}

/// A place somebody handed back: one written here, or an event's number.
pub fn read(place: &str) -> Result<Places> {
    let place = place.trim();
    Places::parse(place.strip_prefix(WRITTEN).unwrap_or(place)).ok_or_else(|| {
        Error::invalid(format!(
            "`{place}` is not a place among the events: hand back a `cursor` or a stream's `id` as it was \
             given, or an event's number (`seq`) to read what was numbered after it"
        ))
    })
}

/// A place somebody may have handed back, where they handed one.
pub fn said(place: Option<&str>) -> Result<Option<Places>> {
    place.filter(|place| !place.trim().is_empty()).map(read).transpose()
}

/// Journal names can contain a project's id. Only hand out positions the reader opens.
pub fn for_reader(journal: &crate::Journal, place: &Places, who: &kernel::Principal) -> String {
    let mut kept = place.clone();
    // Pin even unnamed places before the floor rises, using the original
    // place to resolve journals moved apart since the reader last came.
    for one in journal.every() {
        if place.named(one.name()).is_none() {
            kept.name(one.name(), journal.place_in(place, &one));
        }
    }
    kept.retain(|name| visible(journal, name, who));
    at(&kept)
}

/// Only the factory and the reader's projects may cause a refresh notice.
pub fn visible(journal: &crate::Journal, name: &str, who: &kernel::Principal) -> bool {
    name == crate::FACTORY
        || who.opens.every()
        || journal.project_named(name).is_some_and(|id| who.opens(&id))
}

/// A named cursor predating a grant has no reliable position for that project.
/// A bare sequence number carries no evidence of which projects were open.
pub fn needs_refresh(journal: &crate::Journal, place: &Places, who: &kernel::Principal) -> bool {
    place.has_names()
        && journal.every().iter().any(|one| {
            one.name() != crate::FACTORY
                && visible(journal, one.name(), who)
                && place.named(one.name()).is_none()
        })
}
