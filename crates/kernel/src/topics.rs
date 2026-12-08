//! A forum's topics, as plain values: everything of a page but its visuals
//! is `paged`'s, below this crate, and offered here under the names it
//! always had (`kernel::topics::tree`, …). A page's visuals are here
//! (`visual`), since they are said in the words of `why` and `anchor`.

pub use paged::topics::*;
pub mod visual;
