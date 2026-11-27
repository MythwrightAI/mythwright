//! A module of its own, written as WebAssembly's text: loaded, asked as a
//! behaviour like any other, and refused where it is not one.

use behaviour::{Answer, Decision, Kind, Loads};
use serde_json::json;

use crate::asked;

/// `text` laid at `at` in a module's memory, as WebAssembly's text says it.
fn data(at: usize, text: &str) -> String {
    format!("(data (i32.const {at}) \"{}\")", text.replace('\\', "\\\\").replace('"', "\\\""))
}

pub const META: &str = r#"{"name":"gate","does":["board.get"],"ends":["passed"]}"#;
const PASSED: &str = r#"{"end":"passed"}"#;
const ASKS: &str = r#"{"do":[{"key":"card","do":"board.get"}]}"#;

/// What every module here has: its memory, room handed out from 1024 up
/// (the memory grown where it must be), and a place packed with its length.
pub fn base(more: &str) -> String {
    format!(
        r#"(module
  (import "json" "get" (func $get (param i32 i32 i32 i32) (result i64)))
  (import "json" "is" (func $is (param i32 i32 i32 i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  (global $next (mut i32) (i32.const 4096))
  {meta}
  (func $alloc (export "alloc") (param $len i32) (result i32)
    (local $at i32) (local $end i32)
    (local.set $at (global.get $next))
    (local.set $end (i32.and (i32.add (i32.add (local.get $at) (local.get $len)) (i32.const 7)) (i32.const -8)))
    (block $fits
      (loop $grow
        (br_if $fits (i32.le_u (local.get $end) (i32.mul (memory.size) (i32.const 65536))))
        (drop (memory.grow (i32.const 1)))
        (br $grow)))
    (global.set $next (local.get $end))
    (local.get $at))
  (func $pack (param $at i32) (param $len i32) (result i64)
    (i64.or (i64.shl (i64.extend_i32_u (local.get $at)) (i64.const 32)) (i64.extend_i32_u (local.get $len))))
  (func (export "meta") (result i64) (call $pack (i32.const 0) (i32.const {meta_len})))
  {more})"#,
        meta = data(0, META),
        meta_len = META.len(),
    )
}

/// The gate: it ends passed where what is kept says `go`, and asks for the
/// card where it does not, reading the view with `json.get` and `json.is`.
pub fn gate() -> String {
    base(&format!(
        r#"{kept} {go} {yes} {passed} {asks}
  (func (export "next") (param $v i32) (param $vl i32) (result i64)
    (local $kept i64)
    (local.set $kept (call $get (local.get $v) (local.get $vl) (i32.const 512) (i32.const 4)))
    (if (i64.ne (local.get $kept) (i64.const 0))
      (then
        (if (call $is
              (i32.wrap_i64 (i64.shr_u (local.get $kept) (i64.const 32))) (i32.wrap_i64 (local.get $kept))
              (i32.const 528) (i32.const 2) (i32.const 544) (i32.const 4))
          (then (return (call $pack (i32.const 576) (i32.const {passed_len})))))))
    (call $pack (i32.const 640) (i32.const {asks_len})))"#,
        kept = data(512, "kept"),
        go = data(528, "go"),
        yes = data(544, "true"),
        passed = data(576, PASSED),
        asks = data(640, ASKS),
        passed_len = PASSED.len(),
        asks_len = ASKS.len(),
    ))
}

#[test]
fn a_module_written_as_webassembly_text_meets_the_behaviour_interface() {
    let module = modules::module(gate().as_bytes(), modules::FUEL).unwrap();
    assert_eq!(module.meta().name, "gate");
    assert_eq!(module.meta().version, modules::hash(gate().as_bytes())[..16]);
    assert_eq!(
        asked(&*module, &json!({ "kept": {} })),
        Answer::Do(vec![Decision {
            key: "card".into(),
            does: "board.get".into(),
            with: Default::default(),
            device: None
        }])
    );
    assert_eq!(
        asked(&*module, &json!({ "kept": { "go": true } })),
        Answer::End { outcome: "passed".into(), said: json!({}) }
    );
    // As a kept text is loaded: by its kind, from its text.
    let loaded = modules::Loader::new().load(Kind::Module, &gate()).unwrap();
    assert_eq!(loaded.next(&json!({ "kept": { "go": true } })).unwrap(), json!({ "end": "passed" }));
}

#[test]
fn a_module_is_refused_at_load_with_what_it_lacks_or_asks_for() {
    let refused = modules::module(b"(module (memory (export \"memory\") 1))", modules::FUEL).err().unwrap();
    assert!(refused.contains("does not export `alloc`"), "{refused}");
    let wasi = gate().replace(
        "(memory (export",
        "(import \"wasi_snapshot_preview1\" \"path_open\" (func (param i32 i32 i32 i32 i32 i64 i64 i32 i32) (result i32)))\n  (memory (export",
    );
    let refused = modules::module(wasi.as_bytes(), modules::FUEL).err().unwrap();
    assert!(refused.contains("cannot be linked"), "{refused}");
    for host in ["\"actor\" \"record\"", "\"env\" \"now\""] {
        let asks = gate().replace(
            "(memory (export",
            &format!("(import {host} (func (param i32 i32)))\n  (memory (export"),
        );
        let refused = modules::module(asks.as_bytes(), modules::FUEL).err().unwrap();
        assert!(refused.contains("cannot be linked"), "{host}: {refused}");
    }
    assert!(modules::module(b"not a module", modules::FUEL).err().unwrap().contains("not a module"));
    let nom = format!("{:width$}", r#"{"nom":"gate"}"#, width = META.len());
    let unread = gate().replace(&META.replace('"', "\\\""), &nom.replace('"', "\\\""));
    let refused = modules::module(unread.as_bytes(), modules::FUEL).err().unwrap();
    assert!(refused.contains("its meta says `nom`"), "{refused}");
}
