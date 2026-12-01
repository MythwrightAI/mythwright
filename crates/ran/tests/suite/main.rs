//! The parts of running a page's blocks that are plain values: which
//! blocks a page holds, what is asked before a run, and the limits a run
//! is held to. A block run behind a wall is played through the API suite
//! (`coderuns.rs`), against a real daemon.

mod asked;
mod blocks;
mod limits;
