//! The system calls the JavaScript engine's module makes (WASI's first
//! preview), each answered here with nothing of the machine's: what it
//! reads is what it was handed, what it writes is kept for the host, its
//! clock says 0, its random numbers are the same each call, it has no
//! environment and no file but its input and its two outputs. So a call
//! is a plain function of what it is handed, however the engine is
//! written. No call the engine makes reaches the machine: each is
//! answered from what is in [`Io`] alone.

use wasmtime::{Caller, Extern, Linker};

use crate::held::{Held, Holds, Limits};

/// What one call's engine reads and writes.
pub struct Io {
    pub stdin: Vec<u8>,
    pub read: usize,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// What its clock says, in nanoseconds: always 0.
    pub now_ns: u64,
    /// Where its random numbers are drawn from: the same each call.
    pub seed: u64,
    /// What it is held to.
    pub held: Held,
}

impl Io {
    /// A call's input and outputs, held to `limits`, with nothing in them.
    pub fn new(limits: Limits) -> Io {
        Io {
            stdin: Vec::new(),
            read: 0,
            stdout: Vec::new(),
            stderr: Vec::new(),
            now_ns: 0,
            seed: 0,
            held: Held::new(limits),
        }
    }
}

impl Holds for Io {
    fn held(&mut self) -> &mut Held {
        &mut self.held
    }
}

/// The most a call may write, beyond which it fails.
const MOST: usize = 4 << 20;

const SUCCESS: i32 = 0;
const BADF: i32 = 8;
const SPIPE: i32 = 70;

type Io2<'a> = Caller<'a, Io>;

fn memory(caller: &mut Io2<'_>) -> wasmtime::Result<wasmtime::Memory> {
    caller
        .get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or_else(|| wasmtime::Error::msg("it has no memory"))
}

fn put_u32(caller: &mut Io2<'_>, at: i32, value: u32) -> wasmtime::Result<()> {
    memory(caller)?.write(&mut *caller, at as u32 as usize, &value.to_le_bytes())?;
    Ok(())
}

/// The buffers an iovec list at `at` of `count` names: where, how long.
fn iovecs(caller: &mut Io2<'_>, at: i32, count: i32) -> wasmtime::Result<Vec<(usize, usize)>> {
    let memory = memory(caller)?;
    let mut found = Vec::new();
    for n in 0..count as u32 as usize {
        let mut raw = [0u8; 8];
        memory.read(&*caller, at as u32 as usize + n * 8, &mut raw)?;
        let buf = u32::from_le_bytes(raw[..4].try_into().expect("four bytes")) as usize;
        let len = u32::from_le_bytes(raw[4..].try_into().expect("four bytes")) as usize;
        found.push((buf, len));
    }
    Ok(found)
}

pub fn link(linker: &mut Linker<Io>) -> wasmtime::Result<()> {
    const W: &str = "wasi_snapshot_preview1";
    linker.func_wrap(W, "random_get", |mut caller: Io2<'_>, at: i32, len: i32| {
        let mut seed = caller.data().seed | 1;
        let mut bytes = vec![0u8; len as u32 as usize];
        for byte in &mut bytes {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            *byte = seed as u8;
        }
        caller.data_mut().seed = seed;
        memory(&mut caller)?.write(&mut caller, at as u32 as usize, &bytes)?;
        Ok(SUCCESS)
    })?;
    linker.func_wrap(W, "environ_get", |_: Io2<'_>, _: i32, _: i32| Ok(SUCCESS))?;
    linker.func_wrap(W, "environ_sizes_get", |mut caller: Io2<'_>, count: i32, size: i32| {
        put_u32(&mut caller, count, 0)?;
        put_u32(&mut caller, size, 0)?;
        Ok(SUCCESS)
    })?;
    linker.func_wrap(W, "clock_time_get", |mut caller: Io2<'_>, _: i32, _: i64, at: i32| {
        let now = caller.data().now_ns;
        memory(&mut caller)?.write(&mut caller, at as u32 as usize, &now.to_le_bytes())?;
        Ok(SUCCESS)
    })?;
    linker.func_wrap(W, "fd_close", |_: Io2<'_>, _: i32| Ok(SUCCESS))?;
    linker.func_wrap(W, "fd_fdstat_get", |mut caller: Io2<'_>, fd: i32, at: i32| {
        if !(0..=2).contains(&fd) {
            return Ok(BADF);
        }
        // A character device, nothing set, every right.
        let mut stat = [0u8; 24];
        stat[0] = 2;
        stat[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
        stat[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
        memory(&mut caller)?.write(&mut caller, at as u32 as usize, &stat)?;
        Ok(SUCCESS)
    })?;
    linker.func_wrap(W, "fd_read", |mut caller: Io2<'_>, fd: i32, iovs: i32, count: i32, read: i32| {
        if fd != 0 {
            return Ok(BADF);
        }
        let mut total = 0;
        for (buf, len) in iovecs(&mut caller, iovs, count)? {
            let (stdin, at) = (&caller.data().stdin, caller.data().read);
            let chunk: Vec<u8> = stdin[at.min(stdin.len())..].iter().take(len).copied().collect();
            if chunk.is_empty() {
                break;
            }
            memory(&mut caller)?.write(&mut caller, buf, &chunk)?;
            caller.data_mut().read += chunk.len();
            total += chunk.len();
        }
        put_u32(&mut caller, read, total as u32)?;
        Ok(SUCCESS)
    })?;
    linker.func_wrap(W, "fd_seek", |_: Io2<'_>, _: i32, _: i64, _: i32, _: i32| Ok(SPIPE))?;
    linker.func_wrap(W, "fd_write", |mut caller: Io2<'_>, fd: i32, iovs: i32, count: i32, wrote: i32| {
        if fd != 1 && fd != 2 {
            return Ok(BADF);
        }
        let memory = memory(&mut caller)?;
        let mut total = 0;
        for (buf, len) in iovecs(&mut caller, iovs, count)? {
            let mut bytes = vec![0u8; len];
            memory.read(&caller, buf, &mut bytes)?;
            let io = caller.data_mut();
            let to = if fd == 1 { &mut io.stdout } else { &mut io.stderr };
            if to.len() + bytes.len() > MOST {
                return Err(wasmtime::Error::msg("it wrote more than a call may"));
            }
            to.extend_from_slice(&bytes);
            total += len;
        }
        put_u32(&mut caller, wrote, total as u32)?;
        Ok(SUCCESS)
    })?;
    linker.func_wrap(W, "proc_exit", |_: Io2<'_>, code: i32| -> wasmtime::Result<()> {
        Err(wasmtime::Error::msg(format!("it exited, with {code}")))
    })?;
    Ok(())
}
