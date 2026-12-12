//! `down` waiting, on this machine, until the daemon it asked to stop has
//! stopped: until nothing has its data folder, and nothing keeps it running.
//!
//! A stop is not over when the daemon says yes. It ends what it serves at
//! once, and then lets git come to its end, says its agents away, puts
//! its databases away and lets its address go, each with a bound of its
//! own: on a busy machine more than ten seconds in all. `down` used to end
//! with the yes, and whoever went on from there to start the factory again
//! met a daemon still stopping and a keeper (`up`) still waiting on it,
//! which ends with its daemon and starts nothing (card 1333: the owner's
//! factory was left down that way after an install, with nothing in its
//! log to say why). So `down` ends when the stop has, or says that it has
//! not, and why, and fails.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::client::Client;

/// How long `down` waits at most: longer than the stop's own bounds
/// together (git 10 s, the databases 60 s, the address 2 s, the end of the
/// program 10 s).
const PATIENCE: Duration = Duration::from_secs(90);

/// How long the stop goes on before `down` says what it waits for: most
/// are over in less.
const QUIET: Duration = Duration::from_secs(2);

/// How often the folder is asked again. A lock held by another process is
/// asked of, as what keeps a daemon running asks it (`serve::keeps`):
/// waiting on it outright would leave a thread waiting past the bound.
const AGAIN: Duration = Duration::from_millis(50);

/// Waits until the daemon that answered `answer` has stopped, where it is
/// on this machine: its answer says where its data is, and a daemon at an
/// address of another machine is not waited on, nor one whose folder is
/// free already.
pub async fn waited(client: &Client, answer: &Value) -> Result<(), String> {
    let Some(data) = answer["data"].as_str().map(PathBuf::from) else { return Ok(()) };
    if !on_this_machine(&client.url) || !api::folder::is_held(&data) {
        return Ok(());
    }
    let began = Instant::now();
    let (mut said, mut free, mut stopping) = (false, None::<Instant>, false);
    let after = loop {
        // Held and saying nowhere it is served is a daemon stopping, which
        // the one asked says first of all a moment after its yes; held and
        // saying where, after that, is another daemon, which has it now.
        let held = api::folder::is_held(&data);
        let serving = held && api::folder::served(&data).is_some();
        if serving && stopping {
            break ", and another daemon has its folder now";
        }
        stopping |= !serving;
        // What kept it running ends a moment after it; one that goes on
        // past that is starting it again.
        if !held {
            if !api::folder::kept(&data) {
                break "";
            }
            if free.get_or_insert_with(Instant::now).elapsed() >= QUIET {
                break ", and what keeps it running is starting it again";
            }
        }
        if began.elapsed() >= PATIENCE {
            return Err(still(&data, began.elapsed()));
        }
        if !said && began.elapsed() >= QUIET && !client.json {
            println!("waiting for the stop to be over: the daemon puts its databases away first");
            said = true;
        }
        tokio::time::sleep(AGAIN).await;
    };
    if !client.json {
        println!("the daemon has stopped, in {}{after}", served::started::seconds(began.elapsed()));
    }
    Ok(())
}

/// Why `down` ended before the stop did: something still has the folder.
fn still(data: &std::path::Path, waited: Duration) -> String {
    let cli = brand::CLI;
    format!(
        "the daemon has not finished stopping after {} s: something still has {}. What its stop waits for \
         is said where it was started (what `{cli} up` prints), under the line that says it is stopping; \
         `{cli} up` started now says so too, and starts it once that is over",
        waited.as_secs(),
        data.display()
    )
}

/// Whether the daemon at `url` is on this machine, where its folder can be
/// asked of.
fn on_this_machine(url: &str) -> bool {
    let host = url.split("://").nth(1).unwrap_or(url);
    let host = host.split('/').next().unwrap_or_default();
    // The port after the last colon, where there is one: an address of
    // six words has colons of its own, in brackets.
    let host = match host.rfind(':') {
        Some(at) if host[at + 1..].chars().all(|c| c.is_ascii_digit()) => &host[..at],
        _ => host,
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}
