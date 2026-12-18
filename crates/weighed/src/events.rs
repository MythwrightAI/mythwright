//! What is said of the factory's counts: that a whole count ended (`storage.counted`), with when and how long it
//! took and nothing of what it found, since the route says that to each reader as they may read it; and that the
//! factory's settings of its counts were changed (`storage.set`). Each in the write that keeps what it says.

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
            .field("took_ms", Int, "how long it took")
            .field("projects", Int, "how many projects it counted")
            .field("by", String, "who asked for it, as an actor"),
        ],
        &[("storage.counted", "projects:read")],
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
