//! A module of its own: what it exports, what it may import, and the
//! behaviour that runs it.
//!
//! Every value crosses as JSON text in the module's memory: the host asks
//! the module for room (`alloc`) and writes it there, and the module gives
//! back where its answer is, as one `i64` (where it begins, shifted up 32
//! bits, and how long it is). Exports:
//!
//! | export | takes | gives |
//! |---|---|---|
//! | `memory`, `alloc(len) -> ptr` | | |
//! | `meta() -> packed` | | its meta |
//! | `next(ptr, len) -> packed` | the view | its answer |
//!
//! Imports, for a module whose language has no JSON of its own (one
//! written as WebAssembly's text), each a value or two by where they are
//! and how long:
//!
//! - `json.get(doc, key) -> packed`: a field of a JSON object, or 0 where
//!   it is not there;
//! - `json.set(doc, key, value) -> packed`: the object with the field set;
//! - `json.is(doc, key, want) -> 0/1`: whether the field is that value.
//!
//! Nothing else: no clock, no randomness, no system, nothing of the host
//! to ask. A behaviour decides, and the runner does; so a call is a plain
//! function of the view it is handed.

use std::sync::Arc;

use behaviour::{Behaviour, Failed, Meta};
use serde_json::Value;
use wasmtime::{Caller, Extern, Instance, InstancePre, Linker, Store, TypedFunc};

use crate::crashed;
use crate::held::{self, Held, Holds, Limits};

/// What a module's store holds: only its limits, as it may ask the host
/// for nothing but what is worked out from what it hands.
pub struct Calls {
    held: Held,
}

impl Holds for Calls {
    fn held(&mut self) -> &mut Held {
        &mut self.held
    }
}

/// A module of its own, compiled and linked, run fresh for each call.
pub struct Native {
    pre: InstancePre<Calls>,
    limits: Limits,
    meta: Meta,
}

/// Loads `bytes` (a module's binary, or its text) as a behaviour, each
/// call given `fuel`: refused, in a sentence, where it does not export
/// what a behaviour is, imports what is not offered, or answers one of
/// its cases otherwise.
pub fn module(bytes: &[u8], fuel: u64) -> Result<Arc<dyn Behaviour>, String> {
    limited(bytes, Limits::fuel(fuel))
}

/// [`module`], each call held to `limits`.
pub fn limited(bytes: &[u8], limits: Limits) -> Result<Arc<dyn Behaviour>, String> {
    let module = crate::compiled(bytes)?;
    for export in ["memory", "alloc", "meta", "next"] {
        if module.get_export(export).is_none() {
            return Err(format!("it does not export `{export}`, which every blueprint does"));
        }
    }
    let linker = linker().map_err(|error| format!("{error:#}"))?;
    let pre = linker.instantiate_pre(&module).map_err(|error| format!("it cannot be linked: {error:#}"))?;
    let mut native = Native { pre, limits, meta: Meta::default() };
    let said = native.call("meta", None).map_err(|failed| failed.0)?;
    let mut meta = crate::said::meta(&said)?;
    if meta.version.is_empty() {
        meta.version = crate::hash(bytes)[..16].to_string();
    }
    native.meta = meta;
    native.meta.check_cases(&native)?;
    Ok(Arc::new(native))
}

type Mem<'a> = Caller<'a, Calls>;

fn read(caller: &mut Mem<'_>, at: i32, len: i32) -> wasmtime::Result<Vec<u8>> {
    let memory = caller
        .get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or_else(|| wasmtime::Error::msg("it has no memory"))?;
    let (at, len) = (at as u32 as usize, len as u32 as usize);
    let data = memory.data(&*caller);
    data.get(at..at + len)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| wasmtime::Error::msg("it named memory it does not have"))
}

fn text(caller: &mut Mem<'_>, at: i32, len: i32) -> wasmtime::Result<String> {
    String::from_utf8(read(caller, at, len)?)
        .map_err(|_| wasmtime::Error::msg("it handed text that is not UTF-8"))
}

fn json(caller: &mut Mem<'_>, at: i32, len: i32) -> wasmtime::Result<Value> {
    serde_json::from_slice(&read(caller, at, len)?)
        .map_err(|error| wasmtime::Error::msg(format!("not JSON: {error}")))
}

/// Writes `bytes` into the module's memory where it gives room: where,
/// packed with how long.
fn give(caller: &mut Mem<'_>, bytes: &[u8]) -> wasmtime::Result<i64> {
    let alloc = caller
        .get_export("alloc")
        .and_then(Extern::into_func)
        .ok_or_else(|| wasmtime::Error::msg("it exports no `alloc`"))?;
    let at = alloc.typed::<i32, i32>(&*caller)?.call(&mut *caller, bytes.len() as i32)?;
    let memory = caller.get_export("memory").and_then(Extern::into_memory).expect("read above");
    memory.write(&mut *caller, at as u32 as usize, bytes)?;
    Ok(packed(at, bytes.len()))
}

fn packed(at: i32, len: usize) -> i64 {
    ((at as u32 as i64) << 32) | len as u32 as i64
}

fn linker() -> wasmtime::Result<Linker<Calls>> {
    let mut linker = Linker::new(crate::engine());
    linker.func_wrap(
        "json",
        "get",
        |mut caller: Mem<'_>, doc: i32, doc_len: i32, key: i32, key_len: i32| {
            let (doc, key) = (json(&mut caller, doc, doc_len)?, text(&mut caller, key, key_len)?);
            match doc.get(&key) {
                Some(value) => give(&mut caller, value.to_string().as_bytes()),
                None => Ok(0),
            }
        },
    )?;
    linker.func_wrap(
        "json",
        "set",
        |mut caller: Mem<'_>, doc: i32, doc_len: i32, key: i32, key_len: i32, at: i32, len: i32| {
            let (mut doc, key) = (json(&mut caller, doc, doc_len)?, text(&mut caller, key, key_len)?);
            let value = json(&mut caller, at, len)?;
            let Some(object) = doc.as_object_mut() else {
                return Err(wasmtime::Error::msg("`json.set` of what is not an object"));
            };
            object.insert(key, value);
            give(&mut caller, doc.to_string().as_bytes())
        },
    )?;
    linker.func_wrap(
        "json",
        "is",
        |mut caller: Mem<'_>, doc: i32, doc_len: i32, key: i32, key_len: i32, at: i32, len: i32| {
            let (doc, key) = (json(&mut caller, doc, doc_len)?, text(&mut caller, key, key_len)?);
            let want = json(&mut caller, at, len)?;
            Ok(i32::from(doc.get(&key) == Some(&want)))
        },
    )?;
    Ok(linker)
}

/// One call's instance, and how to hand it values.
struct Call<'a> {
    store: &'a mut Store<Calls>,
    instance: Instance,
}

impl Call<'_> {
    fn put(&mut self, value: &[u8]) -> wasmtime::Result<(i32, i32)> {
        let alloc: TypedFunc<i32, i32> = self.instance.get_typed_func(&mut *self.store, "alloc")?;
        let at = alloc.call(&mut *self.store, value.len() as i32)?;
        let memory = self.instance.get_memory(&mut *self.store, "memory").expect("checked as it was loaded");
        memory.write(&mut *self.store, at as u32 as usize, value)?;
        Ok((at, value.len() as i32))
    }

    fn take(&mut self, packed: i64) -> wasmtime::Result<Value> {
        let (at, len) = ((packed >> 32) as u32 as usize, packed as u32 as usize);
        let memory = self.instance.get_memory(&mut *self.store, "memory").expect("checked as it was loaded");
        let bytes = memory
            .data(&*self.store)
            .get(at..at + len)
            .ok_or_else(|| wasmtime::Error::msg("it gave back memory it does not have"))?;
        serde_json::from_slice(bytes)
            .map_err(|error| wasmtime::Error::msg(format!("it gave back what is not JSON: {error}")))
    }
}

impl Native {
    /// Calls `what` (`meta`, with nothing; `next`, with the view) in an
    /// instance of its own: what it gave back, or why it failed.
    fn call(&self, what: &str, view: Option<&Value>) -> Result<Value, Failed> {
        let mut store = held::store(Calls { held: Held::new(self.limits) })
            .map_err(|error| crashed(what, error, &Held::new(self.limits)))?;
        let came = (|| -> wasmtime::Result<Value> {
            let instance = self.pre.instantiate(&mut store)?;
            let mut call = Call { store: &mut store, instance };
            let packed = match view {
                None => {
                    let export = call.instance.get_typed_func::<(), i64>(&mut *call.store, what)?;
                    export.call(&mut *call.store, ())?
                }
                Some(view) => {
                    let (at, len) = call.put(view.to_string().as_bytes())?;
                    let export = call.instance.get_typed_func::<(i32, i32), i64>(&mut *call.store, what)?;
                    export.call(&mut *call.store, (at, len))?
                }
            };
            call.take(packed)
        })();
        let held = &mut store.data_mut().held;
        held.disarm();
        came.map_err(|error| crashed(what, error, held))
    }
}

impl Behaviour for Native {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        self.call("next", Some(view))
    }
}
