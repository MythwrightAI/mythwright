//! What the one engine of WebAssembly is set up with: fuel spent by every
//! instruction, and an epoch each call's time is held to.
//!
//! Read by the program ([`crate::engine`]) and by the build script that
//! compiles the JavaScript engine ahead of time (the `precompiled` crate's
//! `build.rs`, which takes this file in by its path), so that what the
//! build compiles is for an engine set up as the program's is. Wasmtime checks that as well, as it
//! loads what was compiled, and refuses it where the two differ.

pub fn configure(config: &mut wasmtime::Config) {
    config.consume_fuel(true);
    config.epoch_interruption(true);
}
