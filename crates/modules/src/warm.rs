//! Functions written as JavaScript, called many times a second on an
//! engine kept warm: for a behaviour that is a plain function called once
//! for each of thousands of small actors at every tick of a clock (a
//! swarm's rules), where starting the engine afresh for each call, as a
//! [`crate::script`] does (a couple of milliseconds), would be nearly all
//! of what a tick costs.
//!
//! Each thread that calls keeps one instance of the engine for each text,
//! started once: the text run once in it, so that its functions are
//! defined, and a small driver put in its memory once. A call hands the
//! driver its input as JSON on its standard input, the driver calls the
//! function it names and writes what that gave back, and the instance is
//! kept for the next call. Every call is given its fuel afresh.
//!
//! Not used for a behaviour's `next`, which is always asked fresh: card
//! work asks a behaviour a handful of times a card, where a fresh call's
//! few milliseconds are nothing beside an agent's turn.
//!
//! What a warm engine does not give is a fresh memory for each call:
//! something a text keeps at its top level from one call is there at the
//! next one on that thread. So what is called is held to being a plain
//! function of what it is handed by what it is used for, not by the
//! engine, and needs a guard of its own wherever it is used.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use wasmtime::{InstancePre, TypedFunc};

use crate::crashed;
use crate::held::{self, Limits};
use crate::script::{Started, started};

/// How much fuel one warm call is given by default: a call of a small
/// function, its input read and its answer written, with the engine
/// already started.
pub const FUEL: u64 = 50_000_000;

/// What is put after the text: its functions where the driver finds them,
/// each name written in as itself (`__NAMES__`), whether it has one, and
/// what a call runs (`__go`), kept in the engine with what it reads and
/// writes through so that a call makes as little as it can: reads
/// `[name, args]` from its input, calls that function with those
/// arguments and writes what it gave back.
const EXPORTS: &str = r#"
;globalThis.__warm = { __NAMES__ };
globalThis.__warm.__has = function (name) { return name !== "__has" && typeof globalThis.__warm[name] === "function"; };
(function () {
  const chunk = new Uint8Array(65536);
  const decoder = new TextDecoder();
  const encoder = new TextEncoder();
  let all = new Uint8Array(65536);
  globalThis.__go = function () {
    let n = 0;
    for (;;) {
      const got = Javy.IO.readSync(0, chunk);
      if (got <= 0) break;
      if (n + got > all.length) {
        const bigger = new Uint8Array(Math.max(all.length * 2, n + got));
        bigger.set(all.subarray(0, n));
        all = bigger;
      }
      all.set(got === chunk.length ? chunk : chunk.subarray(0, got), n);
      n += got;
      // What is asked is handed over whole: less than room for it is all.
      if (got < chunk.length) break;
    }
    const [name, args] = JSON.parse(decoder.decode(all.subarray(0, n)));
    const f = globalThis.__warm[name];
    if (typeof f !== "function") throw new Error("it defines no function `" + name + "`");
    const out = f.apply(null, args);
    Javy.IO.writeSync(1, encoder.encode(JSON.stringify(out === undefined ? null : out)));
  };
})();
"#;

/// What each call runs.
const DRIVER: &str = "globalThis.__go();";

/// A text's functions, ready to be called warm.
pub struct Warm {
    id: u64,
    pre: InstancePre<crate::system::Io>,
    text: Vec<u8>,
    driver: Vec<u8>,
    limits: Limits,
    names: Vec<String>,
}

/// One thread's engine for one text: started, the text run in it, the
/// driver in its memory.
struct Kept {
    started: Started,
    invoke: Invoke,
    driver: (i32, i32),
    calls: u32,
}

/// How many calls an engine is kept for before it is started afresh: each
/// call leaves the engine the little program it ran (about 850 bytes that
/// are never given back), so an engine kept for ever grows for ever.
/// Started again (a few milliseconds) every so many calls, it costs a
/// fraction of a microsecond a call and stays within some twenty megabytes.
const CALLS_KEPT: u32 = 20_000;

thread_local! {
    static KEPT: RefCell<HashMap<u64, Kept>> = RefCell::new(HashMap::new());
}

/// `source`'s functions `names`, each call given `fuel`: refused, in a
/// sentence, where it is not JavaScript the engine reads or does not
/// define one of them.
pub fn warm(source: &str, names: &[&str], fuel: u64) -> Result<Arc<Warm>, String> {
    static IDS: AtomicU64 = AtomicU64::new(1);
    let limits = Limits::fuel(fuel);
    let pre = crate::script::linked()?;
    if let Some(name) = names
        .iter()
        .find(|name| name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
    {
        return Err(format!("`{name}` is not the name of a function"));
    }
    let listed: Vec<String> = names
        .iter()
        .map(|name| format!("{name}: typeof {name} === \"function\" ? {name} : undefined"))
        .collect();
    let text = format!("{source}\n{}", EXPORTS.replace("__NAMES__", &listed.join(", ")));
    // Each compiled in an engine of its own: one compiles once.
    let compile = |text: &str| {
        started(&pre, limits)
            .map_err(|(error, held)| crashed("start", error, &held).0)?
            .compile(text.as_bytes())
    };
    let (text, driver) = (compile(&text)?, compile(DRIVER)?);
    let warm = Warm {
        id: IDS.fetch_add(1, Ordering::Relaxed),
        pre,
        text,
        driver,
        limits,
        names: names.iter().map(|name| name.to_string()).collect(),
    };
    for name in &warm.names {
        let asked = serde_json::to_vec(&serde_json::json!(["__has", [name]])).expect("json");
        if warm.call_raw(&asked)? != b"true" {
            return Err(format!("it does not define the function `{name}`"));
        }
    }
    Ok(Arc::new(warm))
}

impl Warm {
    /// Calls `name` with `args` (a JSON array, as text): what it gave
    /// back, as JSON text, or why it failed, in a sentence.
    pub fn call(&self, name: &str, args: &str) -> Result<Vec<u8>, String> {
        let mut input = Vec::with_capacity(args.len() + name.len() + 8);
        input.extend_from_slice(b"[");
        input.extend_from_slice(serde_json::to_string(name).expect("a name is text").as_bytes());
        input.extend_from_slice(b",");
        input.extend_from_slice(args.as_bytes());
        input.extend_from_slice(b"]");
        self.call_raw(&input)
    }

    fn call_raw(&self, input: &[u8]) -> Result<Vec<u8>, String> {
        KEPT.with(|kept| {
            let mut kept = kept.borrow_mut();
            let one = match kept.entry(self.id) {
                std::collections::hash_map::Entry::Occupied(one) => one.into_mut(),
                std::collections::hash_map::Entry::Vacant(room) => room.insert(self.start()?),
            };
            let came = self.once(one, input);
            one.calls += 1;
            // An engine a call failed in is not trusted with the next one.
            if came.is_err() || one.calls >= CALLS_KEPT {
                kept.remove(&self.id);
            }
            came
        })
    }

    fn start(&self) -> Result<Kept, String> {
        let mut started =
            started(&self.pre, self.limits).map_err(|(error, held)| crashed("start", error, &held).0)?;
        let ran = (|| {
            let (at, len) = started.put(&self.text)?;
            let invoke = invoker(&mut started)?;
            invoke.call(&mut started.store, (at, len, 0, 0, 0))?;
            let driver = started.put(&self.driver)?;
            Ok((invoke, driver))
        })();
        started.store.data_mut().held.disarm();
        match ran {
            Ok((invoke, driver)) => Ok(Kept { started, invoke, driver, calls: 0 }),
            Err(error) => Err(crashed("start", error, &started.store.data().held).0),
        }
    }

    fn once(&self, kept: &mut Kept, input: &[u8]) -> Result<Vec<u8>, String> {
        let Kept { started, invoke, driver, .. } = kept;
        {
            let io = started.store.data_mut();
            io.stdin.clear();
            io.stdin.extend_from_slice(input);
            io.read = 0;
            io.stdout.clear();
            io.stderr.clear();
        }
        held::begin(&mut started.store)
            .map_err(|error| crashed("call", error, &started.store.data().held).0)?;
        let invoked = invoke.call(&mut started.store, (driver.0, driver.1, 0, 0, 0));
        let io = started.store.data_mut();
        io.held.disarm();
        match invoked {
            Ok(()) => Ok(std::mem::take(&mut io.stdout)),
            Err(error) => {
                let said = String::from_utf8_lossy(&io.stderr).trim().to_string();
                Err(match said.is_empty() || io.held.past_memory() || io.held.past_time() {
                    true => crashed("call", error, &io.held).0,
                    false => format!("it threw: {said}"),
                })
            }
        }
    }
}

/// The engine's `invoke`: bytecode where and how long, and no function named.
type Invoke = TypedFunc<(i32, i32, i32, i32, i32), ()>;

fn invoker(started: &mut Started) -> wasmtime::Result<Invoke> {
    started.instance.get_typed_func(&mut started.store, "invoke")
}
