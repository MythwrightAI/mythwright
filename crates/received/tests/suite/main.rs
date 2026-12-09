//! One test binary for the crate; add modules here. The cases are written
//! against the pinned release under `proto/` (`pinned`): every request is
//! encoded by the numbers its `.proto` files give.

mod attributed;
mod captured;
mod logs;
mod metrics;
mod pb;
mod pinned;
mod redacted;
mod rules;
mod spans;
mod way;
