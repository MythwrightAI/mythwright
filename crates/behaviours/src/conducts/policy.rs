//! What a conductor decides of a failure it looks after, as a pure
//! function with its table of cases (`crates/behaviours/tests/suite/conducted.rs`).
//!
//! A conductor tells, and begins nothing again. What had stood (a run of
//! its main steps ended well) is told: once in its project's channel and
//! to whoever applied it. What never stood was told by whatever applied
//! it and waited, or is listed as failed on its first run, and nothing
//! more is done. What a newer process under its key stands in the place
//! of is let be: the newer one is what matters.

/// It is told: in its project's channel, without why, and to whoever applied it, with why.
pub const TOLD: &str = "told";
/// Nothing is done: it never stood, or a newer one stands in its place.
pub const NOTHING: &str = "nothing";
/// It is to be told, and its word could not be said in its project's
/// channel (the conductor is no member there): kept as owed, said once it
/// can be, and then told. Never decided by [`decided`]: what is said
/// decides it.
pub const UNSAID: &str = "unsaid";

/// What is decided of a failure, by whether it had stood and whether a
/// newer process is under its key, live or not.
pub fn decided(stood: bool, newer: bool) -> &'static str {
    match (stood, newer) {
        (_, true) => NOTHING,
        (true, false) => TOLD,
        (false, false) => NOTHING,
    }
}

/// Each case: (had stood, a newer one under its key, what is decided).
pub const CASES: &[(bool, bool, &str)] =
    &[(true, false, TOLD), (false, false, NOTHING), (true, true, NOTHING), (false, true, NOTHING)];
