//! Two texts set side by side a line at a time, and three put together:
//! what a part's new version changes against what it began from, what the
//! factory's own copy changes against the same, and the two changes made
//! one where they do not meet, marked where they do. The machinery is
//! `kernel::merged`, which a topic's page uses too.

pub use kernel::merged::*;
