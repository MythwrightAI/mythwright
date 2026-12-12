//! The search's engine, each part held to its cases (what a query is read
//! as, how far words are from one another, the settings and their checks,
//! what the defaults rank first), and the whole of it driven with seeded
//! entries and no factory.

mod corpus;
mod near;
mod parted;
mod queried;
mod ranked;
mod read;
mod sifting;
mod timed;
mod tuned;
