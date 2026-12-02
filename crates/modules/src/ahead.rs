//! The JavaScript engine ([`crate::script::ENGINE`]) as the build compiled
//! it: machine code for this system, made by `build.rs` and part of the
//! program's own file, so that a program has it in milliseconds. Compiled
//! as a program started, it was 1.7 to 1.8 s of the 1.9 s a daemon took to
//! be ready (measured 2026-12-02).
//!
//! Where the build could not compile it (a program built for a system
//! whose processor the compiler at hand has no code for), or wasmtime will
//! not load what it compiled, the engine is compiled here as it is first
//! needed, as it always was: slower, and the same engine. Which of the two
//! it was is measured as a node starts ([`READY`]), so that a program that
//! compiles it is seen.

use std::sync::OnceLock;
use std::time::Instant;

use journal::Journal;
use wasmtime::Module;

use crate::script::ENGINE;

/// What `build.rs` compiled [`ENGINE`] to for the system the program is
/// built for: empty where it could not.
const BUILT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/engine.cwasm"));

/// What is measured as a node starts: how long it waited for the engine,
/// in milliseconds, labelled with the `kind` of engine the program had:
/// `built`, as the build compiled it, or `compiled` here. (`kind` is one
/// of the names the system's measurements take for themselves, so it is
/// never read as a label a blueprint gave.)
pub const READY: &str = "blueprint.engine";

/// How this program came to have the engine.
#[derive(Clone, Debug)]
pub struct Came {
    /// Whether it is the engine as the build compiled it.
    pub built: bool,
    /// Why it was compiled here, where it was.
    pub why: Option<String>,
}

/// The engine, compiled, once for the program whoever asks.
pub fn module() -> Result<Module, String> {
    had().0.clone()
}

/// How this program came to have the engine, which it has from then on.
pub fn came() -> Came {
    had().1.clone()
}

fn had() -> &'static (Result<Module, String>, Came) {
    static HAD: OnceLock<(Result<Module, String>, Came)> = OnceLock::new();
    HAD.get_or_init(|| {
        let (module, why) = match built() {
            Ok(module) => (Ok(module), None),
            Err(why) => {
                let compiled = Module::new(crate::engine(), ENGINE)
                    .map_err(|error| format!("the JavaScript engine does not compile: {error:#}"));
                (compiled, Some(why))
            }
        };
        (module, Came { built: why.is_none(), why })
    })
}

/// The engine as the build compiled it, or why it is not to be had so.
fn built() -> Result<Module, String> {
    if BUILT.is_empty() {
        return Err("the build could not compile it for this system".to_string());
    }
    // SAFETY: `Module::deserialize` runs what it is handed as machine
    // code, and asks to be handed only what wasmtime itself made with
    // `Engine::precompile_module` or `Module::serialize`, unchanged.
    // `BUILT` is that: `build.rs` made it with `precompile_module` from
    // the very file `ENGINE` is (it names the file for both), with the
    // wasmtime this program is built with (the build dependency and the
    // dependency are one entry of the workspace, one version in
    // Cargo.lock), and it is part of this program's file
    // (`include_bytes!`), so nothing outside the program is read in its
    // place. What would make it wrong for this engine (another version of
    // wasmtime, another processor or system, other settings, a feature of
    // the processor this machine lacks) wasmtime checks as it loads it,
    // and refuses with an error, which is answered by compiling `ENGINE`.
    #[expect(unsafe_code, reason = "loading the engine as the build compiled it; see SAFETY")]
    let loaded = unsafe { Module::deserialize(crate::engine(), BUILT) };
    loaded.map_err(|error| format!("wasmtime refused it as the build compiled it: {error:#}"))
}

/// Has the engine ready for what a node runs, and measures in `journal`
/// how long the node waited for it and how the program came to have it
/// ([`READY`]). Asked as a node starts, before anything it starts asks for
/// the engine: a node after the first in a program waits for nothing.
pub async fn ready(journal: &Journal) {
    let began = Instant::now();
    // Off the node's tasks, for a program that compiles it. One that
    // panicked having it is measured as an engine that failed to compile.
    let had = tokio::task::spawn_blocking(|| (had().0.is_ok(), had().1.built)).await;
    let (ok, built) = had.unwrap_or((false, false));
    let kind = if built { "built" } else { "compiled" };
    journal.measure(READY, &[("kind", kind)], began.elapsed().as_secs_f64() * 1000.0, ok);
}
