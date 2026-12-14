//! A behaviour written as JavaScript, run by one engine built into
//! WebAssembly ahead of time (javy's QuickJS plugin, `engine/`).
//!
//! The text defines what every behaviour is, and may define anything else
//! it uses:
//!
//! ```js
//! var meta = { name: "council", does: ["agent.task"], ends: ["passed", "failed"] };
//! function next(view) { return { end: "passed" } }
//! ```
//!
//! Loading it compiles the text to the engine's bytecode, once, asks it
//! its meta and whether it defines `next`, and runs its cases. Each call
//! is a fresh instance of the engine, handed the view as JSON on its
//! input and writing its answer as JSON on its output, every instruction
//! spending fuel, its memory and its time held ([`crate::held`]).
//!
//! A text loaded once under some limits is loaded once for the program: what
//! it came to is kept by its hash and those limits, and given again to
//! whoever loads the same ([`limited`]).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use behaviour::{Behaviour, Failed, Meta};
use serde_json::{Value, json};
use wasmtime::{Instance, InstancePre, Linker, Store, TypedFunc};

use crate::crashed;
use crate::held::{self, Limits};
use crate::system::{self, Io};

/// The engine, as javy releases it (`engine/`): the file the `precompiled`
/// crate's build script names, and compiles ahead of time for the program
/// to load ready ([`crate::ahead`]).
pub const ENGINE: &[u8] = precompiled::ENGINE;

/// What the engine is set up with as it starts: reading and writing its
/// input and output (`Javy.IO`), and text to bytes and back.
pub(crate) const CONFIG: &str =
    r#"{"javy-stream-io":true,"simd-json-builtins":false,"text-encoding":true,"event-loop":false}"#;

/// How much fuel one call of a behaviour written as JavaScript is given by
/// default, beside what reading its view is given ([`READING`]): the
/// engine starting (some 3.4 million) and the behaviour's call.
pub const FUEL: u64 = 400_000_000;

/// The fuel a call is given beside [`FUEL`] for each byte of what it is
/// handed: twice, and some, the most the engine was measured to spend
/// reading a byte of a view: 81 for one long text, 108 for JSON kept as
/// text, 392 for many small values; 157, 184 and 468 where one letter of
/// it is beyond ASCII, which makes all of it read wide
/// (`crates/modules/tests/suite/costs.rs`).
pub const READING: u64 = 1_000;

/// The fuel given for reading `bytes` handed to a call.
pub fn reading(bytes: usize) -> u64 {
    (bytes as u64).saturating_mul(READING)
}

/// What is put after the behaviour's text: reads what it is asked, asks
/// the behaviour, and writes what that came to. Two askings: `meta` (what
/// it says of itself, and whether it defines `next`) and `next`.
///
/// A table's fields are written as a map, in the order they are to stand
/// in, and JSON read as a map keeps no order: so where a `collection.ensure`
/// that says no `order` writes its fields in an order other than by name,
/// that order is said beside them as its `order` (card 1057). The answers
/// its cases expect are said so too, so that a case answers as before.
const DRIVER: &str = r#"
;(function () {
  // Each object once: one that holds itself is refused by JSON.stringify, as it was before.
  const seen = new Set();
  function ordered(value) {
    if (value === null || typeof value !== "object" || seen.has(value)) return;
    seen.add(value);
    if (Array.isArray(value)) { for (const one of value) ordered(one); return; }
    if (value.do === "collection.ensure") {
      for (const said of Array.isArray(value.with) ? value.with : [value.with]) {
        const fields = said && typeof said === "object" ? said.fields : null;
        if (!fields || typeof fields !== "object" || Array.isArray(fields) || said.order !== undefined) continue;
        const names = Object.keys(fields);
        const byName = names.slice().sort();
        if (names.some((name, at) => name !== byName[at])) said.order = names;
      }
    }
    for (const key of Object.keys(value)) ordered(value[key]);
  }
  const chunks = [];
  let total = 0;
  for (;;) {
    const buffer = new Uint8Array(4096);
    const n = Javy.IO.readSync(0, buffer);
    if (n <= 0) break;
    chunks.push(buffer.subarray(0, n));
    total += n;
  }
  const all = new Uint8Array(total);
  let at = 0;
  for (const chunk of chunks) { all.set(chunk, at); at += chunk.length; }
  const asked = JSON.parse(new TextDecoder().decode(all));
  let said;
  try {
    let out = null;
    switch (asked.call) {
      case "meta":
        out = { next: typeof next === "function", meta: typeof meta === "undefined" ? null : meta };
        if (out.meta && Array.isArray(out.meta.cases)) for (const one of out.meta.cases) ordered(one && one.answer);
        break;
      case "next": out = next(asked.view); ordered(out); break;
    }
    said = JSON.stringify({ out: out === undefined ? null : out });
  } catch (e) {
    const where = e && typeof e.stack === "string" ? e.stack.trim().split("\n")[0].trim() : "";
    said = JSON.stringify({ threw: String(e) + (where ? " (" + where + ")" : "") });
  }
  Javy.IO.writeSync(1, new TextEncoder().encode(said));
})();
"#;

/// A behaviour written as JavaScript, compiled to the engine's bytecode.
pub struct Script {
    pre: InstancePre<Io>,
    bytecode: Vec<u8>,
    limits: Limits,
    meta: Meta,
}

/// Loads `source` as a behaviour, each call given `fuel`: refused, in a
/// sentence, where it is not JavaScript the engine reads, does not define
/// `next` or say its meta, or answers one of its cases otherwise.
pub fn script(source: &str, fuel: u64) -> Result<Arc<dyn Behaviour>, String> {
    limited(source, Limits::fuel(fuel))
}

/// The engine, linked to answer its system calls with nothing of the
/// machine's: once for the program.
pub(crate) fn linked() -> Result<InstancePre<Io>, String> {
    let module = crate::ahead::module()?;
    let mut linker = Linker::new(crate::engine());
    system::link(&mut linker).map_err(|error| format!("{error:#}"))?;
    linker.instantiate_pre(&module).map_err(|error| format!("the engine cannot be linked: {error:#}"))
}

/// [`script`], each call held to `limits`: compiled, asked its meta and its cases run once for the program, as the
/// engine's own module is ([`crate::compiled`]). What a text comes to is the same each time it is loaded under the
/// same limits, its calls each a fresh instance of the engine, so whoever loads it again is given what it came to.
/// Each node of a process loaded every text it ran anew, and its cases with it: a thirteenth of the processor time of
/// the API's suite, whose every test is a node of its own (card 1446). What was refused is not kept: it is said
/// again, as it was.
pub fn limited(source: &str, limits: Limits) -> Result<Arc<dyn Behaviour>, String> {
    type Kept = Mutex<HashMap<(String, Limits), Arc<dyn Behaviour>>>;
    static LOADED: OnceLock<Kept> = OnceLock::new();
    let key = (crate::hash(source.as_bytes()), limits);
    let loaded = LOADED.get_or_init(Default::default);
    if let Some(found) = loaded.lock().expect("scripts lock").get(&key) {
        return Ok(found.clone());
    }
    let found = loaded_anew(source, limits)?;
    loaded.lock().expect("scripts lock").insert(key, found.clone());
    Ok(found)
}

/// [`limited`], with nothing kept from before.
fn loaded_anew(source: &str, limits: Limits) -> Result<Arc<dyn Behaviour>, String> {
    let pre = linked()?;
    let text = format!("{source}\n{DRIVER}");
    let mut started = started(&pre, limits).map_err(|(error, held)| crashed("start", error, &held).0)?;
    let bytecode = started.compile(text.as_bytes())?;
    let mut script = Script { pre, bytecode, limits, meta: Meta::default() };
    let said = script.run("meta", &Value::Null).map_err(|failed| failed.0)?;
    if said["next"] != json!(true) {
        return Err("it does not define the function `next`, which every blueprint does".to_string());
    }
    if said["meta"].is_null() {
        return Err(
            "it does not say its meta (`var meta = { name: … }`), which every blueprint does".to_string()
        );
    }
    let mut meta = crate::said::meta(&said["meta"])?;
    if meta.version.is_empty() {
        meta.version = crate::hash(source.as_bytes())[..16].to_string();
    }
    script.meta = meta;
    script.meta.check_cases(&script)?;
    Ok(Arc::new(script))
}

/// One instance of the engine, started.
pub(crate) struct Started {
    pub(crate) store: Store<Io>,
    pub(crate) instance: Instance,
}

/// An instance of the engine, started, its call begun; or why it could not
/// be, with what its holds saw.
pub(crate) fn started(
    pre: &InstancePre<Io>,
    limits: Limits,
) -> Result<Started, (wasmtime::Error, held::Held)> {
    let mut io = Io::new(limits);
    io.stdin = CONFIG.as_bytes().to_vec();
    let mut store = held::store(io).map_err(|error| (error, held::Held::new(limits)))?;
    let begun = (|| {
        let instance = pre.instantiate(&mut store)?;
        let initialize: TypedFunc<(), ()> = instance.get_typed_func(&mut store, "initialize-runtime")?;
        initialize.call(&mut store, ())?;
        Ok(instance)
    })();
    match begun {
        Ok(instance) => Ok(Started { store, instance }),
        Err(error) => Err((error, store.into_data().held)),
    }
}

impl Started {
    /// Room for `bytes` in the engine's memory, with them written there.
    pub(crate) fn put(&mut self, bytes: &[u8]) -> wasmtime::Result<(i32, i32)> {
        let realloc: TypedFunc<(i32, i32, i32, i32), i32> =
            self.instance.get_typed_func(&mut self.store, "cabi_realloc")?;
        let at = realloc.call(&mut self.store, (0, 0, 1, bytes.len() as i32))?;
        let memory = self
            .instance
            .get_memory(&mut self.store, "memory")
            .ok_or_else(|| wasmtime::Error::msg("no memory"))?;
        memory.write(&mut self.store, at as u32 as usize, bytes)?;
        Ok((at, bytes.len() as i32))
    }

    fn bytes(&mut self, at: usize, len: usize) -> wasmtime::Result<Vec<u8>> {
        let memory = self
            .instance
            .get_memory(&mut self.store, "memory")
            .ok_or_else(|| wasmtime::Error::msg("no memory"))?;
        let data = memory.data(&self.store);
        data.get(at..at + len)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| wasmtime::Error::msg("it named memory it does not have"))
    }

    fn word(&mut self, at: usize) -> wasmtime::Result<u32> {
        let bytes = self.bytes(at, 4)?;
        Ok(u32::from_le_bytes(bytes.try_into().expect("four bytes")))
    }

    /// The engine's bytecode of `text`, or why it is not JavaScript it reads.
    pub(crate) fn compile(&mut self, text: &[u8]) -> Result<Vec<u8>, String> {
        let mut run = || -> wasmtime::Result<Result<Vec<u8>, String>> {
            let (at, len) = self.put(text)?;
            let compile: TypedFunc<(i32, i32), i32> =
                self.instance.get_typed_func(&mut self.store, "compile-src")?;
            let answer = compile.call(&mut self.store, (at, len))? as u32 as usize;
            let tag = self.bytes(answer, 1)?[0];
            let (at, len) = (self.word(answer + 4)? as usize, self.word(answer + 8)? as usize);
            let bytes = self.bytes(at, len)?;
            Ok(match tag {
                0 => Ok(bytes),
                _ => Err(String::from_utf8_lossy(&bytes).into_owned()),
            })
        };
        match run() {
            Ok(Ok(bytecode)) => Ok(bytecode),
            Ok(Err(why)) => Err(format!("it is not JavaScript the engine reads: {why}")),
            Err(error) => Err(crashed("compile", error, &self.store.data().held).0),
        }
    }
}

impl Script {
    /// Asks the behaviour `call` with `view`, in an instance of its own:
    /// what it came to, or why it failed, in a sentence.
    fn run(&self, call: &str, view: &Value) -> Result<Value, Failed> {
        self.spending(call, view).0
    }

    /// [`Script::run`], with the fuel the call spent (the engine started
    /// for it, the view read, the behaviour asked and its answer written).
    fn spending(&self, call: &str, view: &Value) -> (Result<Value, Failed>, Option<u64>) {
        let asked = json!({ "call": call, "view": view }).to_string().into_bytes();
        let mut started = match started(&self.pre, self.limits) {
            Ok(started) => started,
            Err((error, held)) => return (Err(crashed(call, error, &held)), None),
        };
        // Reading what it is handed is given beside its fuel, so that what its steps gave, however long, is not what
        // runs it out: its fuel is for what it does.
        let beside = reading(asked.len());
        let given = self.limits.fuel.saturating_add(beside);
        if let Err(error) =
            started.store.get_fuel().and_then(|left| started.store.set_fuel(left.saturating_add(beside)))
        {
            return (Err(crashed(call, error, &started.store.data().held)), None);
        }
        started.store.data_mut().stdin = asked;
        started.store.data_mut().read = 0;
        let invoked = (|| {
            let (at, len) = started.put(&self.bytecode)?;
            let invoke: TypedFunc<(i32, i32, i32, i32, i32), ()> =
                started.instance.get_typed_func(&mut started.store, "invoke")?;
            invoke.call(&mut started.store, (at, len, 0, 0, 0))
        })();
        let spent = started.store.get_fuel().ok().map(|left| given.saturating_sub(left));
        let io = started.store.data_mut();
        io.held.disarm();
        if let Err(error) = invoked {
            let said = String::from_utf8_lossy(&io.stderr).trim().to_string();
            if io.held.past_memory() || io.held.past_time() || said.is_empty() {
                return (Err(crashed(call, error, &io.held)), spent);
            }
            return (Err(Failed(format!("its `{call}` threw: {said}"))), spent);
        }
        let read = match serde_json::from_slice::<Value>(&io.stdout) {
            Ok(out) if out["threw"].is_string() => {
                Err(Failed(format!("its `{call}` threw: {}", out["threw"].as_str().unwrap_or_default())))
            }
            Ok(mut out) => Ok(out["out"].take()),
            Err(_) => Err(Failed(format!(
                "its `{call}` gave back what is not JSON: {}",
                String::from_utf8_lossy(&io.stdout)
            ))),
        };
        (read, spent)
    }
}

impl Behaviour for Script {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        self.run("next", view)
    }

    fn next_spending(&self, view: &Value) -> (Result<Value, Failed>, Option<u64>) {
        self.spending("next", view)
    }
}
