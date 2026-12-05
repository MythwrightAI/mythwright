//! The JavaScript engine blueprints run on, as the build compiled it
//! (`build.rs`): the workspace's one `unsafe`, kept alone in this crate so
//! that every other crate forbids `unsafe_code` and this one file is all a
//! reviewer reads of it. What a program does with the engine, and with
//! none (`modules::ahead`), is `modules`'s.

use wasmtime::{Engine, Module};

/// The engine, as javy releases it: the file `build.rs` names and compiles.
pub const ENGINE: &[u8] = include_bytes!(env!("PRECOMPILED_ENGINE"));

/// What `build.rs` compiled [`ENGINE`] to for the system the program is
/// built for: empty where it could not (a target of another kind of
/// processor than the building machine's).
const BUILT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/engine.cwasm"));

/// The engine as the build compiled it, loaded into `engine`: nothing
/// where the build wrote nothing, and wasmtime's error where it refuses it.
pub fn built(engine: &Engine) -> Option<wasmtime::Result<Module>> {
    if BUILT.is_empty() {
        return None;
    }
    // SAFETY: `Module::deserialize` runs what it is handed as machine code,
    // and is sound when handed exactly what `Engine::precompile_module` or
    // `Module::serialize` of this wasmtime made, unchanged. `BUILT` is
    // that, by where it comes from:
    // - it is made by `build.rs`, with `Engine::precompile_module`, from
    //   the very file `ENGINE` is: the script names that file for both
    //   (`PRECOMPILED_ENGINE`), and is run again whenever it changes;
    // - by the wasmtime this program is built with: the build dependency
    //   and the dependency are one entry of the workspace and one version
    //   in Cargo.lock;
    // - and it is embedded in this program's own file with `include_bytes!`
    //   as the program is compiled, so nothing outside the program is ever
    //   read in its place, and nobody can change it who could not as well
    //   change the program.
    // Wasmtime's own checks as it loads (its version, the system and
    // processor, the settings of `engine`, the processor's features) are a
    // second line behind that, which answers a mismatch with an error, and
    // not what makes this sound.
    #[expect(unsafe_code, reason = "loading the engine as the build compiled it; see SAFETY")]
    let loaded = unsafe { Module::deserialize(engine, BUILT) };
    Some(loaded)
}
