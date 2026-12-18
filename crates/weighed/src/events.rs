//! What is said of the factory's counts: that a whole count ended (`storage.counted`), with when and how long it
//! took and nothing of what it found (not even how many projects there are), since the route says that to each reader as they may read it; and that the
//! factory's settings of its counts were changed (`storage.set`); and that a try could not read everything
//! (`storage.failed`). Each in the write that keeps what it says.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let mut all = behaviour::events::heard(
        vec![
            EventSpec::new(
                "storage.counted",
                "What the factory takes on disk was counted again, whole: `GET /api/storage` says it as whoever \
                 asks may read it.",
            )
            .field("began", Int, "when the count began, in milliseconds since the epoch")
            .field("ended", Int, "when it ended")
            .field("took_ms", Int, "how long it took, from before what it read to after what it walked")
            .field("by", String, "who asked for it, as an actor"),
            EventSpec::new(
                "storage.failed",
                "A count could not read everything, so nothing of it was kept and the last count stays: \
                 `GET /api/storage` says what could not be read, to whoever manages the factory.",
            )
            .field("began", Int, "when the try began, in milliseconds since the epoch")
            .field("ended", Int, "when it ended")
            .field("why", String, "what came of it, in a sentence")
            .field("by", String, "who asked for it, as an actor"),
        ],
        &[("storage.counted", "projects:read"), ("storage.failed", "projects:read")],
    );
    all.extend(behaviour::events::heard(
        vec![
            EventSpec::new("storage.set", "The factory's settings of its counts were changed.")
                .field("built", List, "the names of the folders counted as what a build makes")
                .field("fresh_minutes", Int, "how old a count may be before `mw storage` counts again first")
                .field("floor_seconds", Int, "how long after a count another is not begun")
                .field("by", String, "who changed them, as an actor"),
        ],
        &[("storage.set", "admin")],
    ));
    all
}
