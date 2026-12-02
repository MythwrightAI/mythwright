//! Compiles the JavaScript engine (`crates/modules/engine/`) to machine
//! code once, as the program is built, so that a program has it ready
//! (`modules::ahead`, through this crate) where compiling it took nearly
//! two seconds of every start.
//!
//! It is compiled for the system cargo builds for (`TARGET`), with no
//! feature of this machine's processor assumed, so that a program built
//! here runs on any processor of its kind. Where the compiler at hand has
//! no code for that system's processor (Cranelift is built here for this
//! machine's kind of processor alone), nothing is written, the build says
//! so, and the program compiles the engine as it first needs it, as it
//! did before.
//!
//! Both files it reads are the `modules` crate's, which runs the engine:
//! the engine itself, and the engine's settings (`src/configured.rs`), so
//! that what is compiled here is for an engine set up as the program's.
//!
//! It watches those two files, which always exist, and reads nothing of
//! the clock; of the environment only what
//! cargo sets for a build script (docs/build-times.md, *Build scripts
//! watch only what exists, and never the clock*). So it runs again only
//! when one of the two changes, or wasmtime does.

use std::path::PathBuf;
use std::{env, fs};

#[path = "../modules/src/configured.rs"]
mod configured;

/// The engine, as javy releases it. Named here alone: the program reads
/// it from where this says (`PRECOMPILED_ENGINE`, `precompiled::ENGINE`),
/// so that what it runs and what was compiled for it are always the same
/// file.
const ENGINE: &str = "../modules/engine/javy-plugin-9.1.0.wasm";
/// The engine's settings, which `modules::engine()` reads as well.
const SETTINGS: &str = "../modules/src/configured.rs";

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets this"));
    let engine = manifest.join(ENGINE);
    println!("cargo:rerun-if-changed={}", engine.display());
    println!("cargo:rerun-if-changed={}", manifest.join(SETTINGS).display());
    println!("cargo:rustc-env=PRECOMPILED_ENGINE={}", engine.display());

    let bytes = fs::read(&engine).unwrap_or_else(|err| panic!("cannot read {}: {err}", engine.display()));
    let target = env::var("TARGET").expect("cargo sets this");
    let compiled = compiled(&bytes, &target).unwrap_or_else(|err| {
        println!(
            "cargo:warning=the JavaScript engine is not compiled ahead of time for {target} ({err}): a \
             program built so compiles it as it starts"
        );
        Vec::new()
    });
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets this")).join("engine.cwasm");
    fs::write(&out, compiled).unwrap_or_else(|err| panic!("cannot write {}: {err}", out.display()));
}

/// `bytes` compiled for `target` by an engine set up as the program's.
/// Naming the target, even where it is this machine's, is what keeps
/// wasmtime from using what this machine's processor has beyond the
/// least of its kind.
fn compiled(bytes: &[u8], target: &str) -> wasmtime::Result<Vec<u8>> {
    let mut config = wasmtime::Config::new();
    configured::configure(&mut config);
    config.target(target)?;
    wasmtime::Engine::new(&config)?.precompile_module(bytes)
}
