//! What a behaviour is held to and kept from: no file, no network, no
//! clock or chance of the machine's; and a throw, a runaway, one that
//! grows past its memory and one that runs past its time are each an
//! asking that failed with a sentence, after which the host asks the next
//! behaviour as before.

use std::time::{Duration, Instant};

use behaviour::Behaviour;
use modules::Limits;
use serde_json::json;

use crate::js;
use crate::modules_own::base;

/// Whatever failed before, the host still asks a behaviour as it did.
fn the_host_goes_on() {
    let well =
        modules::script(&js("return { end: \"passed\", said: { view: view } }"), modules::script::FUEL)
            .unwrap();
    assert_eq!(well.next(&json!({ "kept": 1 })).unwrap()["said"]["view"]["kept"], json!(1));
}

fn failed(behaviour: &dyn Behaviour) -> String {
    behaviour.next(&json!({})).unwrap_err().0
}

#[test]
fn the_engine_asks_the_system_only_what_is_answered_with_nothing_of_the_machines() {
    let engine = modules::ahead::module().unwrap();
    let asked: Vec<String> =
        engine.imports().map(|import| format!("{}.{}", import.module(), import.name())).collect();
    // None of them opens a file, a socket or a process, reads the
    // environment's values, or sleeps: each is answered from the call's
    // own input and outputs (`modules::system`).
    let answered = [
        "clock_time_get",
        "environ_get",
        "environ_sizes_get",
        "fd_close",
        "fd_fdstat_get",
        "fd_read",
        "fd_seek",
        "fd_write",
        "proc_exit",
        "random_get",
    ];
    for one in &asked {
        let name = one
            .strip_prefix("wasi_snapshot_preview1.")
            .unwrap_or_else(|| panic!("{one} is not a system call"));
        assert!(answered.contains(&name), "the engine asks for {one}, which is not answered here");
    }
    assert!(!asked.is_empty());
}

/// The engine a program has is the one the build compiled for this system,
/// and not one compiled as the program runs: compiling it was nearly two
/// seconds of every program that runs a blueprint.
#[test]
fn the_engine_a_program_has_is_the_one_the_build_compiled() {
    modules::ahead::module().unwrap();
    let came = modules::ahead::came();
    assert!(came.built, "the engine was compiled in the program: {:?}", came.why);
}

/// Where the build wrote nothing (a program built for another kind of
/// processor, as one for macOS is from here) or wasmtime refused what it
/// wrote, the engine is compiled as it is first needed: the same engine,
/// said to be compiled and why.
#[test]
fn where_the_build_has_no_engine_or_it_is_refused_the_engine_is_compiled_and_says_why() {
    let imports = |had: &modules::ahead::Had| -> Vec<String> {
        let module = had.0.as_ref().unwrap();
        module.imports().map(|import| format!("{}.{}", import.module(), import.name())).collect()
    };
    let built = imports(&(modules::ahead::module(), modules::ahead::came()));
    let refused = "wasmtime refused it as the build compiled it: not a precompiled module".to_string();
    for (asked, why) in [
        (None, "the build could not compile it for this system".to_string()),
        (Some(Err(refused.clone())), refused),
    ] {
        let had = modules::ahead::chosen(asked);
        assert_eq!(imports(&had), built);
        assert!(!had.1.built);
        assert_eq!(had.1.why, Some(why));
    }
}

#[test]
fn a_script_reaches_no_file_no_network_and_no_program() {
    let looks = js(r#"
        const there = {};
        for (const name of ["fetch", "XMLHttpRequest", "WebSocket", "require", "process", "Deno", "std", "os", "import", "setTimeout"]) {
          there[name] = typeof globalThis[name];
        }
        let read = "nothing";
        try { Javy.IO.readSync(3, new Uint8Array(16)); read = "read"; } catch (e) { read = String(e); }
        let wrote = "nothing";
        try { Javy.IO.writeSync(4, new Uint8Array(4)); wrote = "wrote"; } catch (e) { wrote = String(e); }
        return { end: "passed", said: { there: there, read: read, wrote: wrote } };
    "#);
    let said =
        modules::script(&looks, modules::script::FUEL).unwrap().next(&json!({})).unwrap()["said"].take();
    for (name, kind) in said["there"].as_object().unwrap() {
        assert_eq!(kind, "undefined", "a script has `{name}`");
    }
    assert_ne!(said["read"], "read", "a script read a file it was not handed: {said}");
    assert_ne!(said["wrote"], "wrote", "a script wrote a file it was not handed: {said}");
}

#[test]
fn a_script_sees_no_clock_or_chance_of_the_machines_and_the_same_view_gives_the_same_answer() {
    let chance = js(r#"
        const bytes = [];
        for (let i = 0; i < 8; i++) bytes.push(Math.floor(Math.random() * 256));
        return { end: "passed", said: { now: Date.now(), date: new Date().toISOString(), chance: bytes, view: view } };
    "#);
    let behaviour = modules::script(&chance, modules::script::FUEL).unwrap();
    let view = json!({ "about": { "seats": 3 }, "kept": { "had": ["a"] } });
    let first = behaviour.next(&view).unwrap();
    assert_eq!(first["said"]["now"], json!(0));
    assert_eq!(first["said"]["date"], json!("1970-01-01T00:00:00.000Z"));
    for _ in 0..3 {
        assert_eq!(behaviour.next(&view).unwrap(), first);
    }
    // And loaded again, as after a restart: the same.
    assert_eq!(modules::script(&chance, modules::script::FUEL).unwrap().next(&view).unwrap(), first);
}

#[test]
fn a_behaviour_that_throws_fails_its_asking_with_what_it_threw() {
    let throws = modules::script(&js("return view.votes.length"), modules::script::FUEL).unwrap();
    let said = failed(&*throws);
    assert!(
        said.starts_with("its `next` threw: ") && said.contains("cannot read property 'length' of undefined"),
        "{said}"
    );
    assert!(said.contains("at next (function.mjs:2"), "where in the text it threw is said: {said}");
    let own =
        modules::script(&js("throw new RangeError(\"no seat is free\")"), modules::script::FUEL).unwrap();
    assert!(failed(&*own).contains("its `next` threw: RangeError: no seat is free"), "{}", failed(&*own));
    let cyclic = modules::script(&js("const a = {}; a.a = a; return a"), modules::script::FUEL).unwrap();
    assert!(failed(&*cyclic).starts_with("its `next` threw: "), "{}", failed(&*cyclic));
    the_host_goes_on();
}

#[test]
fn a_runaway_runs_out_of_fuel_and_is_stopped_as_javascript_and_as_a_module() {
    let spins = modules::script(&js("for (;;) {}"), modules::script::FUEL).unwrap();
    assert_eq!(failed(&*spins), "its `next` ran out of fuel (400,000,000 instructions) and was stopped");
    let module =
        base("(func (export \"next\") (param i32 i32) (result i64) (loop $ever (br $ever)) (i64.const 0))");
    let spins = modules::module(module.as_bytes(), 1_000_000).unwrap();
    assert_eq!(failed(&*spins), "its `next` ran out of fuel (1,000,000 instructions) and was stopped");
    the_host_goes_on();
}

#[test]
fn a_behaviour_that_grows_past_its_memory_is_stopped() {
    let grows = modules::script(
        &js("const kept = new Uint8Array(100 * 1024 * 1024); return { end: \"passed\" }"),
        modules::script::FUEL,
    )
    .unwrap();
    assert_eq!(failed(&*grows), "its `next` asked for more than 64 MB and was stopped");
    let little = js("const all = []; for (;;) all.push(new ArrayBuffer(1 << 20))");
    let grows = modules::script(&little, modules::script::FUEL).unwrap();
    assert_eq!(failed(&*grows), "its `next` asked for more than 64 MB and was stopped");
    let module = base(
        "(func (export \"next\") (param i32 i32) (result i64) (drop (memory.grow (i32.const 1100))) (i64.const 0))",
    );
    let grows = modules::module(module.as_bytes(), modules::FUEL).unwrap();
    assert_eq!(failed(&*grows), "its `next` asked for more than 64 MB and was stopped");
    // What is under it is had.
    let fits = modules::script(
        &js("const kept = new Uint8Array(32 * 1024 * 1024); return { end: \"passed\" }"),
        modules::script::FUEL,
    )
    .unwrap();
    assert_eq!(fits.next(&json!({})).unwrap(), json!({ "end": "passed" }));
    the_host_goes_on();
}

#[test]
fn a_behaviour_that_runs_past_its_time_is_stopped_whatever_fuel_it_has() {
    let time = Duration::from_millis(300);
    let limits = Limits { fuel: u64::MAX, time, ..Limits::default() };
    let module =
        base("(func (export \"next\") (param i32 i32) (result i64) (loop $ever (br $ever)) (i64.const 0))");
    let hangs = modules::abi::limited(module.as_bytes(), limits).unwrap();
    let began = Instant::now();
    assert_eq!(failed(&*hangs), "its `next` ran for more than 300 ms and was stopped");
    assert!(began.elapsed() >= time && began.elapsed() < time * 20, "{:?}", began.elapsed());

    let hangs = modules::script::limited(&js("for (;;) {}"), limits).unwrap();
    let began = Instant::now();
    assert_eq!(failed(&*hangs), "its `next` ran for more than 300 ms and was stopped");
    assert!(began.elapsed() < time * 20, "{:?}", began.elapsed());
    the_host_goes_on();
}

#[test]
fn askings_side_by_side_are_each_held_to_their_own_time() {
    let module =
        base("(func (export \"next\") (param i32 i32) (result i64) (loop $ever (br $ever)) (i64.const 0))");
    let short = Limits { fuel: u64::MAX, time: Duration::from_millis(200), ..Limits::default() };
    let long = Limits { time: Duration::from_millis(1_500), ..short };
    let (short, long) = (
        modules::abi::limited(module.as_bytes(), short).unwrap(),
        modules::abi::limited(module.as_bytes(), long).unwrap(),
    );
    let began = Instant::now();
    let long_one = std::thread::spawn(move || (failed(&*long), began.elapsed()));
    let (said, took) = (failed(&*short), began.elapsed());
    assert_eq!(said, "its `next` ran for more than 200 ms and was stopped");
    assert!(took < Duration::from_millis(1_500), "the short one waited for the long one: {took:?}");
    let (said, took) = long_one.join().unwrap();
    assert_eq!(said, "its `next` ran for more than 1.5 seconds and was stopped");
    assert!(took >= Duration::from_millis(1_500), "{took:?}");
}

#[test]
fn an_answer_that_is_not_json_is_a_failed_asking() {
    let module = base(
        "(data (i32.const 600) \"not json\") (func (export \"next\") (param i32 i32) (result i64) (call $pack (i32.const 600) (i32.const 8)))",
    );
    let said = failed(&*modules::module(module.as_bytes(), modules::FUEL).unwrap());
    assert!(said.contains("it gave back what is not JSON"), "{said}");
    let module = base("(func (export \"next\") (param i32 i32) (result i64) (i64.const 0x7fffffff00000010))");
    let said = failed(&*modules::module(module.as_bytes(), modules::FUEL).unwrap());
    assert!(said.contains("it gave back memory it does not have"), "{said}");
}
