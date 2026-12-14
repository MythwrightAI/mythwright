//! What every store is held to: its fuel, its memory and its time.
//!
//! Memory is held by the store's limiter, which stops a call the moment
//! it asks to grow past [`crate::MEMORY`] (rather than letting the growth
//! fail and the engine go on without it), and says so for the sentence.
//!
//! Time is held by the engine's epochs: every store's code looks at the
//! epoch as it runs, and is stopped by its deadline callback once the
//! world's clock is past the call's deadline. What moves the epoch is one
//! thread for the program ([`watch`]), which waits only while a call is
//! in hand, and only until the earliest deadline of those that are: it is
//! told of each call as it begins and as it ends, and looks at nothing on
//! a timer. A program that asks no behaviour has no such thread.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use wasmtime::{ResourceLimiter, Store, UpdateDeadline};

/// What one call is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Limits {
    /// The instructions it may run.
    pub fuel: u64,
    /// The bytes of memory its instance may have.
    pub memory: usize,
    /// How long it may take on the world's clock.
    pub time: Duration,
}

impl Limits {
    /// `fuel`, with the memory and the time every call is held to.
    pub fn fuel(fuel: u64) -> Limits {
        Limits { fuel, memory: crate::MEMORY, time: crate::TIME }
    }
}

impl Default for Limits {
    fn default() -> Limits {
        Limits::fuel(crate::script::FUEL)
    }
}

/// A time as a sentence says it.
pub fn time_said(time: Duration) -> String {
    match time.as_millis() {
        ms if ms < 1_000 => format!("{ms} ms"),
        1_000 => "a second".to_string(),
        ms if ms.is_multiple_of(1_000) => format!("{} seconds", ms / 1_000),
        ms => format!("{:.1} seconds", ms as f64 / 1_000.0),
    }
}

/// What a store's data holds for its limits: kept in the data, so that the
/// limiter and the deadline callback can say what they stopped.
pub struct Held {
    limits: Limits,
    deadline: Instant,
    watched: Option<Watched>,
    past_memory: bool,
    past_time: bool,
}

impl Held {
    pub fn new(limits: Limits) -> Held {
        Held { limits, deadline: Instant::now(), watched: None, past_memory: false, past_time: false }
    }

    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Whether a call was stopped for asking for more memory than it may.
    pub fn past_memory(&self) -> bool {
        self.past_memory
    }

    /// Whether a call was stopped for running past its time.
    pub fn past_time(&self) -> bool {
        self.past_time
    }

    /// A call begins: its time from now, watched until it ends.
    fn arm(&mut self) {
        self.deadline = Instant::now() + self.limits.time;
        self.watched = Some(watch(self.deadline));
        self.past_memory = false;
        self.past_time = false;
    }

    /// The call is over: nothing waits on its deadline any more.
    pub fn disarm(&mut self) {
        self.watched = None;
    }
}

impl ResourceLimiter for Held {
    fn memory_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        if desired > self.limits.memory {
            self.past_memory = true;
            return Err(wasmtime::Error::msg("it asked for more memory than it may have"));
        }
        Ok(true)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        // A table's element is a pointer: held to the memory as well.
        Ok(desired.saturating_mul(size_of::<usize>()) <= self.limits.memory)
    }

    fn instances(&self) -> usize {
        1
    }

    fn memories(&self) -> usize {
        1
    }
}

/// What a store's data is, for holding it to its limits.
pub trait Holds: 'static {
    fn held(&mut self) -> &mut Held;
}

/// A store for `data`, held to its limits, its call begun.
pub fn store<T: Holds>(data: T) -> wasmtime::Result<Store<T>> {
    let mut store = Store::new(crate::engine(), data);
    store.limiter(|data| data.held());
    store.epoch_deadline_callback(|mut state| {
        let held = state.data_mut().held();
        if Instant::now() >= held.deadline {
            held.past_time = true;
            return Err(wasmtime::Error::msg("it ran past its time"));
        }
        Ok(UpdateDeadline::Continue(1))
    });
    begin(&mut store)?;
    Ok(store)
}

/// A call begins on `store` (a new one, or one kept warm): its fuel given
/// afresh and its time from now.
pub fn begin<T: Holds>(store: &mut Store<T>) -> wasmtime::Result<()> {
    let fuel = store.data_mut().held().limits.fuel;
    store.set_fuel(fuel)?;
    store.data_mut().held().arm();
    store.set_epoch_deadline(1);
    Ok(())
}

/// The calls in hand, by their deadlines, and what wakes the watch.
struct Watch {
    due: Mutex<BTreeSet<(Instant, u64)>>,
    told: Condvar,
}

fn the_watch() -> &'static Watch {
    static WATCH: OnceLock<Watch> = OnceLock::new();
    WATCH.get_or_init(|| {
        let watch = Watch { due: Mutex::new(BTreeSet::new()), told: Condvar::new() };
        std::thread::Builder::new()
            .name("behaviours' time".into())
            .spawn(|| watching(the_watch()))
            .expect("a thread for the blueprints' time");
        watch
    })
}

/// Waits for the earliest deadline of the calls in hand, or for a call to
/// begin where none is, and moves the epoch at each deadline, so that the
/// call past it is stopped. A call that ends first is taken off, and the
/// watch waits for the next.
fn watching(watch: &Watch) {
    let mut due = watch.due.lock().expect("the watch");
    loop {
        let Some(&(at, _)) = due.first() else {
            due = watch.told.wait(due).expect("the watch");
            continue;
        };
        let now = Instant::now();
        if now < at {
            due = watch.told.wait_timeout(due, at - now).expect("the watch").0;
            continue;
        }
        while due.first().is_some_and(|(at, _)| *at <= now) {
            due.pop_first();
        }
        crate::engine().increment_epoch();
    }
}

/// One call watched: taken off as it is let go of.
struct Watched {
    at: (Instant, u64),
}

fn watch(deadline: Instant) -> Watched {
    static IDS: AtomicU64 = AtomicU64::new(0);
    let at = (deadline, IDS.fetch_add(1, Ordering::Relaxed));
    let watch = the_watch();
    watch.due.lock().expect("the watch").insert(at);
    watch.told.notify_one();
    Watched { at }
}

impl Drop for Watched {
    fn drop(&mut self) {
        let watch = the_watch();
        let mut due = watch.due.lock().expect("the watch");
        // Where it was the earliest, the watch waits for the next instead.
        let first = due.first() == Some(&self.at);
        due.remove(&self.at);
        if first {
            watch.told.notify_one();
        }
    }
}
