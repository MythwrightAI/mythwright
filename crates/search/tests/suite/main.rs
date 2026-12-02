//! The search's parts, each held to its cases: the indexes against the
//! one interface they meet, what a query is read as, how far words are
//! from one another, the settings and their checks, and what the
//! defaults rank first.

mod indexes;
mod memory;
mod near;
mod queried;
mod ranked;
mod tuned;
