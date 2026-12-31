//! How a factory's work is given out and taken up, as plain values and
//! functions of them, each with a table of cases: what a card keeps and
//! what follows from it (`cards`), what a column asks before a thing is
//! taken up (`pressed`), the tickets a plan lists (`tickets`) and those
//! that are things already (`gathered`), who is given a place (`pool`),
//! what an agent's queue does (`queues`), and whose turn it is when agents
//! talk something over (`discussed`), who a step's work is named for
//! (`named`), what an agent's program remembered of a conversation
//! (`remembered`), the agents' tables as text (`slots`), and whether a
//! card's being part of another would close a circle (`parted`), which kinds
//! of card a board lets be part of which (`nested`), which moves of a card
//! a row that guards a column lets by (`guarded`), and how often an agent
//! may have a card worked again (`putback`).
//!
//! It stands on nothing in the workspace, and is below `kernel`, which
//! offers each module under the name it always had (`kernel::cards`, …):
//! split out of `kernel` to keep that crate under its size (card 905).

pub mod cards;
pub mod discussed;
pub mod gathered;
pub mod guarded;
pub mod named;
pub mod nested;
pub mod parted;
pub mod pool;
pub mod pressed;
pub mod putback;
pub mod queues;
pub mod remembered;
pub mod slots;
pub mod tickets;
