//! The WebAssembly host: behaviours loaded while the daemon runs, each a
//! [`behaviour::Behaviour`] like one written in Rust.
//!
//! Two kinds (`docs/working/behaviours.md`, *Two kinds, one interface*):
//!
//! - **A script** ([`script`]): JavaScript text defining `function
//!   next(view)` and `var meta = {…}`, run by one engine built ahead of
//!   time into WebAssembly (QuickJS, as javy's plugin builds it,
//!   `engine/`), so that changing one is saving the text and loading it:
//!   nothing to install, nothing to build.
//! - **A module of its own** ([`module`]): WebAssembly from any language
//!   (or its text), exporting `memory`, `alloc`, `meta` and `next`, and
//!   importing only what is listed in [`abi`].
//!
//! What either does is bounded and kept apart:
//!
//! - **Fuel.** Every instruction spends it; a call that runs out is
//!   stopped, and its asking fails with a sentence.
//! - **Memory.** Every store is held to [`MEMORY`]; a call that asks for
//!   more is stopped.
//! - **Time.** Every call is held to a time on the world's clock
//!   ([`TIME`]), for what fuel does not count (a host slowed down, an
//!   engine stuck between two instructions it counts): one that runs past
//!   it is stopped ([`held`]).
//! - **Nothing of the machine's.** A call is handed the view and gives
//!   back its answer, and reaches nothing: the engine's system calls are
//!   answered here with nothing of the machine's ([`system`]: the clock
//!   says 0, random numbers are the same each call, no files, no
//!   environment), and a module of its own may import only `json.*`.
//! - **A fresh instance each call**, from what was compiled once: nothing
//!   a call leaves in memory is there for the next, so the view is all a
//!   call has, and `next` is pure whatever the text does.
//!
//! A failure of any of these is the asking's ([`behaviour::Failed`]), and
//! never the host's: the daemon goes on.

pub mod abi;
pub mod ahead;
pub mod begins;
pub mod brought;
mod configured;
pub mod drawn;
pub mod events;
pub mod filed;
pub mod forked;
pub mod held;
pub mod kept;
mod known;
pub mod said;
pub mod script;
pub mod shipped;
pub mod simacted;
pub mod simmed;
pub mod system;
pub mod warm;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use behaviour::{Behaviour, Failed, Kind, Loads};
use sha2::{Digest, Sha256};
use wasmtime::{Config, Engine, Module, Trap};

pub use abi::module;
pub use brought::Brought;
pub use held::Limits;
pub use kept::{Kept, Loading};
pub use said::{kind_of, kind_of_file, kind_word};
pub use script::script;
pub use shipped::Scripts;

/// How much memory one store may have: an instance's memory is held to it,
/// and a call that asks for more is stopped.
pub const MEMORY: usize = 64 << 20;

/// How long one call may take on the world's clock before it is stopped.
/// Fuel bounds what a call runs; this bounds what fuel does not see, and
/// is far beyond what a fresh call takes (a few milliseconds).
pub const TIME: Duration = Duration::from_secs(10);

/// How much fuel one call into a module of its own is given by default:
/// some millions of instructions, far beyond what a behaviour's call
/// needs, and a moment of a processor.
pub const FUEL: u64 = 20_000_000;

/// The one engine of WebAssembly a program compiles and runs with, set up
/// as [`configured`] says: as the build's is, which compiles the
/// JavaScript engine for it ahead of time ([`ahead`]).
pub fn engine() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(|| {
        let mut config = Config::new();
        configured::configure(&mut config);
        Engine::new(&config).expect("an engine with fuel and epochs")
    })
}

/// A text's or a module's hash, as hex: what a version is where it says
/// none, and what a module is compiled once by.
pub fn hash(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `bytes` compiled, once for the program whoever asks: a module's binary,
/// or its text.
pub fn compiled(bytes: &[u8]) -> Result<Module, String> {
    static COMPILED: OnceLock<Mutex<HashMap<String, Module>>> = OnceLock::new();
    let key = hash(bytes);
    let compiled = COMPILED.get_or_init(Default::default);
    if let Some(module) = compiled.lock().expect("modules lock").get(&key) {
        return Ok(module.clone());
    }
    let module = Module::new(engine(), bytes)
        .map_err(|error| format!("it is not a module that can be run: {error:#}"))?;
    compiled.lock().expect("modules lock").insert(key, module.clone());
    Ok(module)
}

/// A number with its thousands marked, as a sentence says it.
fn said(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (nth, digit) in digits.chars().enumerate() {
        if nth > 0 && (digits.len() - nth).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// What a call that failed comes to: why, in a sentence. What the store's
/// holds saw is said first, since what stopped a call past its memory or
/// its time is a trap like any other.
pub(crate) fn crashed(what: &str, error: wasmtime::Error, held: &held::Held) -> Failed {
    let limits = held.limits();
    if held.past_memory() {
        return Failed(format!(
            "its `{what}` asked for more than {} MB and was stopped",
            limits.memory >> 20
        ));
    }
    if held.past_time() {
        return Failed(format!(
            "its `{what}` ran for more than {} and was stopped",
            held::time_said(limits.time)
        ));
    }
    Failed(match error.downcast_ref::<Trap>() {
        Some(Trap::OutOfFuel) => {
            format!("its `{what}` ran out of fuel ({} instructions) and was stopped", said(limits.fuel))
        }
        Some(trap) => format!("its `{what}` trapped: {trap}"),
        None => format!("its `{what}` failed: {error:#}"),
    })
}

/// What loads a kept text as a behaviour, each call held to its kind's
/// limits: handed to the factory's keeper as a
/// [`behaviour::Loads`], so that nothing below `api` links this host.
#[derive(Clone, Copy, Debug)]
pub struct Loader {
    /// What a script's call (or one written as TypeScript) is held to.
    pub script: Limits,
    /// What a call of a module of its own is held to.
    pub module: Limits,
}

impl Default for Loader {
    fn default() -> Loader {
        Loader::new()
    }
}

impl Loader {
    pub fn new() -> Loader {
        Loader { script: Limits::fuel(script::FUEL), module: Limits::fuel(FUEL) }
    }
}

impl Loads for Loader {
    fn load(&self, kind: Kind, source: &str) -> Result<Arc<dyn Behaviour>, String> {
        match kind {
            Kind::Script => script::limited(source, self.script),
            // TypeScript is read once a behaviour is written in it (the
            // design's question 3, `docs/working/behaviours.md`): until
            // then it is refused plainly.
            Kind::TypeScript => Err("a blueprint written as TypeScript is not read here yet: write it as \
                                     JavaScript, which is TypeScript with its types left out"
                .to_string()),
            Kind::Module => abi::limited(source.as_bytes(), self.module),
        }
    }
}
