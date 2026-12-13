//! The device a factory that runs no programs itself sends steps' programs
//! to (`hosting::elsewhere`): one of its fleet, named by whoever manages
//! the factory, kept in its journal and changed while it runs.
//!
//! A step whose action could as well be done on a linked device
//! (`ActionSpec::sendable`, as `shell` is), and whose step names no device,
//! goes there as a step that names it does: it waits for a device that is
//! not linked, saying so in its log, and fails once the hub's grace has
//! passed (`hub::DEFAULT_GRACE`), which is what its step's `must` and
//! retries then decide about. With none named, the step is refused, saying
//! where it should go. A factory that runs its own programs runs them here
//! whatever is named: the device is only where they go instead.

use kernel::{Error, Principal, Result, Source};
use runner::Placed;
use serde_json::{Value, json};

use crate::Gateway;

/// Where the device is kept: the factory's own, and no part of a copy,
/// whose fleet has nobody in it (`crate::copy`).
pub(crate) const PROGRAMS: &str = "gateway.programs";
const KEY: &str = "device";

impl Gateway {
    /// The device this factory sends steps' programs to, where it names one.
    pub async fn programs_go_to(&self) -> Option<String> {
        match self.inner.journal.kv_get(PROGRAMS, KEY).await {
            Ok(Some(Value::String(device))) if !device.is_empty() => Some(device),
            _ => None,
        }
    }

    /// Names the device steps' programs go to in a factory that runs none
    /// itself, or none (`None`), by whoever manages the factory's devices. A
    /// device of this fleet, linked or only invited; never this one.
    pub async fn send_programs_to(&self, device: Option<&str>, by: &Principal) -> Result<Option<String>> {
        by.require("admin")?;
        let device = device.filter(|device| !device.is_empty() && *device != "local");
        if let Some(device) = device {
            if device == self.inner.journal.device() {
                return Err(Error::invalid(format!(
                    "`{device}` is this device: a factory that runs no programs sends them to another of its fleet"
                )));
            }
            if !self.names().await?.iter().any(|name| name == device) {
                return Err(Error::not_found(format!(
                    "there is no device called `{device}` in this fleet: invite it first (`{} device invite {device}`)",
                    brand::CLI
                )));
            }
        }
        if self.programs_go_to().await.as_deref() == device {
            return Ok(device.map(str::to_string));
        }
        let kept = json!(device.unwrap_or_default());
        let said = json!({ "device": device.unwrap_or_default(), "by": by.actor() });
        let source = Source::actor(by.actor());
        let write = self.inner.journal.write(move |writing| {
            writing.keep(PROGRAMS, KEY, &kept)?;
            writing.say("device.programs", source, said)
        });
        write.await?;
        Ok(device.map(str::to_string))
    }

    /// Where a step that starts a program a linked device could run as well,
    /// and whose step sends it nowhere, is done.
    pub(crate) async fn placed(&self) -> Placed {
        if self.inner.hosting.runs() == hosting::Runs::Here {
            return Placed::Here;
        }
        match self.programs_go_to().await {
            Some(device) => Placed::On(device),
            None => Placed::Refused(hosting::elsewhere::step()),
        }
    }
}
