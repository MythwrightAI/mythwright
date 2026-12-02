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

/// The engine and how it was had: what [`module`] and [`came`] read.
pub type Had = (Result<Module, String>, Came);

fn had() -> &'static Had {
    static HAD: OnceLock<Had> = OnceLock::new();
    HAD.get_or_init(|| chosen(built()))
}

/// Which engine a program has, from what came of loading it as the build
/// compiled it (`built`: nothing, where the build wrote nothing, or what
/// wasmtime made of the bytes, with why in a sentence where it refused
/// them): that engine where it loaded, and otherwise [`ENGINE`] compiled
/// here, with why. It is apart from the loading, and safe, so that the
/// way every program built for another kind of processor goes (one for
/// macOS built from here) is tested on a machine whose build loads.
pub fn chosen(built: Option<Result<Module, String>>) -> Had {
    let why = match built {
        Some(Ok(module)) => return (Ok(module), Came { built: true, why: None }),
        Some(Err(why)) => why,
        None => "the build could not compile it for this system".to_string(),
    };
    // Compiled once for the program whoever asks (`crate::compiled`).
    let compiled =
        crate::compiled(ENGINE).map_err(|error| format!("the JavaScript engine does not compile: {error}"));
    (compiled, Came { built: false, why: Some(why) })
}

/// What came of loading the engine as the build compiled it: nothing
/// where the build wrote nothing.
fn built() -> Option<Result<Module, String>> {
    if BUILT.is_empty() {
        return None;
    }
    // SAFETY: `Module::deserialize` runs what it is handed as machine code,
    // and is sound when handed exactly what `Engine::precompile_module` or
    // `Module::serialize` of this wasmtime made, unchanged. `BUILT` is
    // that, by where it comes from:
    // - it is made by `build.rs`, with `Engine::precompile_module`, from
    //   the very file `ENGINE` is: the script names that file for both
    //   (`MODULES_ENGINE`), and is run again whenever it changes;
    // - by the wasmtime this program is built with: the build dependency
    //   and the dependency are one entry of the workspace and one version
    //   in Cargo.lock;
    // - and it is embedded in this program's own file with `include_bytes!`
    //   as the program is compiled, so nothing outside the program is ever
    //   read in its place, and nobody can change it who could not as well
    //   change the program.
    // Wasmtime's own checks as it loads (its version, the system and
    // processor, the settings, the processor's features) are a second line
    // behind that, which answers a mismatch with an error (`chosen`), and
    // not what makes this sound.
    #[expect(unsafe_code, reason = "loading the engine as the build compiled it; see SAFETY")]
    let loaded = unsafe { Module::deserialize(crate::engine(), BUILT) };
    Some(loaded.map_err(|error| format!("wasmtime refused it as the build compiled it: {error:#}")))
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
