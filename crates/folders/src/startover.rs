//! A profile started over (card 634): its factory stopped, and its data
//! folder put aside, dated, beside where it was, so that the next start of
//! that profile is a first start again. A profile kept to see what a new
//! person sees is worth starting over now and then; before this it meant a
//! new name, or a folder taken away by hand, which nobody should do.
//!
//! Nothing is deleted: the folder is renamed, whole, and whoever wants it
//! back renames it back with the factory stopped. The factory's own folder
//! (the one a factory with no profile keeps its data in) is never started
//! over, nor the factory that was asked to do it: a command asked of the
//! profile it would start over, or a page of it.
//!
//! The daemon of the profile, where one is running, is stopped as `down`
//! stops it, signed in as its owner by proving this machine can read its
//! folder (`api::opened`, `login --here`): only somebody who can read the
//! folder could take it away anyway. It is said to have stopped when its
//! folder's lock is let go of, waited on and not looked for.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::folder;
use crate::profile::Stamp;

/// How long a daemon that was asked to stop is waited for.
pub const STOPPING: Duration = Duration::from_secs(60);

/// Where a folder is put aside as its profile is started over at `now_ms`:
/// beside it, its name with `.before-` and when, to the second, in UTC
/// (`<product>-newcomer.before-2026-12-01-093012`).
pub fn aside(data: &Path, now_ms: i64) -> PathBuf {
    let seconds = now_ms.div_euclid(1000).rem_euclid(86_400);
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let name = data.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let when = format!("{}-{hour:02}{minute:02}{second:02}", kernel::flags::day_of(now_ms));
    data.with_file_name(format!("{name}.before-{when}"))
}

/// Why the profile `name`, whose folder is `data`, is not started over:
/// it is the factory's own folder (`usual`), it is the factory asking
/// (`asking`), or the folder is no factory of that name. Nothing where it
/// may be.
pub fn refused(
    name: &str,
    data: &Path,
    usual: &Path,
    asking: Option<&Path>,
    stamped: Option<&str>,
) -> Option<String> {
    let cli = brand::CLI;
    if data == usual {
        return Some(format!(
            "`{name}` keeps its data in the factory's own folder ({}), which is never started over: only a \
             profile with a folder of its own is",
            data.display()
        ));
    }
    if asking == Some(data) {
        return Some(format!(
            "`{name}` is the factory this was asked of, which cannot start itself over: ask from another \
             (`{cli} profile reset {name}` with no `--profile`, or from another profile's Settings)"
        ));
    }
    match stamped {
        Some(stamped) if stamped == name => None,
        Some(stamped) => Some(format!(
            "the folder {} is the `{stamped}` factory's, not `{name}`'s: nothing was done",
            data.display()
        )),
        None => Some(format!(
            "there is no factory of the profile `{name}` at {}: `{cli} profiles` lists those there are",
            data.display()
        )),
    }
}

/// Starts the profile `name` over: refused as [`refused`] says, else its
/// daemon stopped where one runs, and its folder put aside. Where it was
/// put.
pub async fn start_over(
    name: &str,
    data: &Path,
    usual: &Path,
    asking: Option<&Path>,
    now_ms: i64,
) -> Result<PathBuf> {
    crate::profile::check_name(name)?;
    let stamped = match data.is_dir() {
        true => Stamp::read(data)?.map(|stamp| stamp.profile),
        false => None,
    };
    if let Some(why) = refused(name, data, usual, asking, stamped.as_deref()) {
        return Err(Error::invalid(why));
    }
    if let Some(at) = folder::served(data) {
        stop(data, at).await?;
    }
    let held = wait_for(data).await?;
    if folder::kept(data) {
        return Err(Error::conflict(format!(
            "something keeps `{name}` running (`{} up --profile {name}`), and would start it again on a new \
             folder: end it first",
            brand::CLI
        )));
    }
    // Let go of before the folder is moved, which a file held open in it would stop on some systems.
    folder::forget(data);
    drop(held);
    let to = aside(data, now_ms);
    std::fs::rename(data, &to).map_err(|err| {
        Error::from(err).context(format!("putting {} aside as {}", data.display(), to.display()))
    })?;
    Ok(to)
}

/// Asks the daemon serving `data` at `at` to stop, as its owner.
async fn stop(data: &Path, at: SocketAddr) -> Result<()> {
    let data = data.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let asked = post(at, "/api/auth/once/asked", &json!({}), None)?;
        let nonce =
            asked["nonce"].as_str().ok_or_else(|| Error::internal("the factory gave nothing to prove"))?;
        let own = gateway::own::Own::kept(&data).map_err(|err| Error::invalid(err.to_string()))?;
        let proved = json!({ "nonce": nonce, "proof": own.proves(nonce) });
        let made = post(at, "/api/auth/once/proved", &proved, None)?;
        let once = made["once"].as_str().ok_or_else(|| Error::internal("the factory made no link"))?;
        let signed = post(at, "/api/auth/link", &json!({ "once": once }), None)?;
        let token =
            signed["token"].as_str().ok_or_else(|| Error::internal("the factory signed nobody in"))?;
        post(at, "/api/system/stop", &json!({}), Some(token)).map(|_| ())
    })
    .await
    .map_err(|err| Error::internal(format!("stopping the factory crashed: {err}")))?
}

/// The folder's lock, once whatever has it lets go of it: waited on, for
/// as long as a daemon asked to stop is given.
async fn wait_for(data: &Path) -> Result<std::fs::File> {
    let path = data.join(folder::LOCK);
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|err| Error::from(err).context(path.display()))?;
    let taken = tokio::task::spawn_blocking(move || lock.lock().map(|()| lock));
    match tokio::time::timeout(STOPPING, taken).await {
        Ok(Ok(Ok(lock))) => Ok(lock),
        Ok(Ok(Err(err))) => Err(Error::from(err).context(path.display())),
        Ok(Err(err)) => Err(Error::internal(format!("waiting for the factory to stop crashed: {err}"))),
        Err(_) => Err(Error::conflict(format!(
            "the factory at {} was asked to stop and had not after {} s: nothing was moved",
            data.display(),
            STOPPING.as_secs()
        ))),
    }
}

/// One request to a daemon on this machine, as a page would send it: the
/// answer, or what it said was wrong. Nothing here leaves the machine.
fn post(at: SocketAddr, path: &str, body: &Value, token: Option<&str>) -> Result<Value> {
    let unreachable = |err: std::io::Error| {
        Error::conflict(format!("the factory at {} did not answer: {err}", crate::own_url(at)))
    };
    let mut stream = TcpStream::connect_timeout(&at, Duration::from_secs(5)).map_err(unreachable)?;
    let _ = stream.set_read_timeout(Some(STOPPING));
    let body = body.to_string();
    let bearer = token.map(|token| format!("Authorization: Bearer {token}\r\n")).unwrap_or_default();
    let request = format!(
        "POST {path} HTTP/1.0\r\nHost: {at}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{bearer}\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).map_err(unreachable)?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).map_err(unreachable)?;
    let answer = String::from_utf8_lossy(&answer);
    let code: u16 = answer.split_whitespace().nth(1).and_then(|code| code.parse().ok()).unwrap_or(0);
    let said = answer.split_once("\r\n\r\n").map(|(_, said)| said).unwrap_or_default();
    let value: Value = serde_json::from_str(said).unwrap_or(Value::Null);
    if (200..300).contains(&code) {
        return Ok(value);
    }
    let why = value["error"]["message"].as_str().or(value["error"].as_str()).unwrap_or(said.trim());
    Err(Error::conflict(format!("the factory at {} refused {path} ({code}): {why}", crate::own_url(at))))
}
