//! The search's indexes held to the one interface they meet, on the
//! factory's database thread: FTS5 and one kept in memory. What the
//! engine's parts are held to (the query, near words, the settings,
//! ranking) is the engine's own suite (`sifted`).

mod indexes;
mod memory;
