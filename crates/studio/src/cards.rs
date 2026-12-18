//! What a card keeps beyond where it is, and what follows from it, asked
//! as actions by what looks after the cards of a board (`std/cards`). What
//! is decided is a function of plain values and the kernel's
//! (`kernel::cards`), offered here under the names it always had; what
//! reads the rows and registers the actions that ask it is `acting`'s.

pub(crate) use kernel::cards::AFTER;
pub use kernel::cards::{
    After, Arrived, Awaited, Came, Columns, Kept, Row, SENT, Said, Sending, after, came, held, rounds_lacked,
    said, sending, turn, waiting_for, waits_on_others,
};
