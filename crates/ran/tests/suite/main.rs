//! The parts of running a page's blocks that are plain values: which
//! blocks a page holds, what is asked before a run, the limits a run is
//! held to, and how a block's hidden tests are joined, counted and kept
//! out of what a reader is shown. And who a document's blocks answer
//! (`unopened`), asked of the runner itself. A block run behind a wall is played through the API suite
//! (`coderuns.rs`), against a real daemon.

mod asked;
mod blocks;
mod limits;
mod tested;
mod unopened;
