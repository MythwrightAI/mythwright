//! The factory's own stylesheet: `styles/custom.css` of the application
//! project, which the client puts after its own styles for everybody using
//! the factory, taken up as it is saved. It is the factory's alone: nothing
//! of it ships, so it is never written by the factory, never merged on an
//! upgrade and never refused. A switch kept with the parts turns it off for
//! everybody (`mw part css off`), for when it breaks the client; the
//! client's `?nocss` leaves it out of one window.
//!
//! What it names beside it (a picture, a font), by a path from where it is,
//! is reached through the daemon (`kernel::sheet`): a file of the
//! application project, and only a picture or a font. What it names
//! elsewhere is refused by the client's own policy
//! (`served::client::CLIENT_POLICY`), so nothing leaves the machine.

use kernel::{Principal, Result};
use serde_json::{Value, json};

use crate::Shaped;

/// Where the sheet is in the application project.
pub const SHEET: &str = "styles/custom.css";
/// The folder it is in, which what it names is read from.
pub const FOLDER: &str = "styles";

impl Shaped {
    /// How the sheet stands: where it is, in which project, whether it is
    /// there and switched on, and its version (a hash of its text).
    pub fn styled(&self) -> Value {
        let text = self.file(SHEET);
        json!({
            "path": SHEET,
            "project": self.application(),
            "there": text.is_some(),
            "on": !self.state().style_off,
            "version": text.map(|text| modules::hash(text.as_bytes())),
        })
    }

    /// The sheet's text, where there is one and it is switched on, with
    /// each file it names beside it given the address `to` makes of that
    /// file's path in the application project.
    pub fn sheet(&self, to: impl Fn(&str) -> String) -> Option<String> {
        if self.state().style_off {
            return None;
        }
        Some(kernel::sheet::reached(&self.file(SHEET)?, FOLDER, to))
    }

    /// A picture or a font of the application project at `path`, which the
    /// sheet names, and what kind it is; nothing for a file of any other kind.
    pub fn sheet_file(&self, path: &str) -> Option<(Vec<u8>, &'static str)> {
        if !projects::own::is_safe_name(path) {
            return None;
        }
        let kind = drawn(path)?;
        Some((std::fs::read(self.folder()?.join(path)).ok()?, kind))
    }

    /// Switches the sheet on or off for everybody: what managing the
    /// factory takes. Said as `part.style` with how it then stands.
    pub async fn switch_style(&self, on: bool, who: &Principal) -> Result<Value> {
        who.require("admin")?;
        if self.state().style_off != on {
            return Ok(self.styled());
        }
        let mut said = self.styled();
        said["on"] = json!(on);
        said["by"] = json!(who.actor());
        self.keep(move |state| state.style_off = !on, Some(("part.style", said))).await?;
        Ok(self.styled())
    }

    /// Says `part.style` where the sheet's text is other than when it was
    /// last said: saved, made or taken away.
    pub(crate) async fn restyled(&self) {
        let version = self.file(SHEET).map(|text| modules::hash(text.as_bytes()));
        if self.state().style == version {
            return;
        }
        let said = self.styled();
        let _ = self.keep(move |state| state.style = version, Some(("part.style", said))).await;
    }
}

/// What a picture or a font a sheet may name is, by its name.
fn drawn(path: &str) -> Option<&'static str> {
    let ending = path.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default();
    match ending.as_str() {
        "woff2" => Some("font/woff2"),
        "woff" => Some("font/woff"),
        "ttf" => Some("font/ttf"),
        "otf" => Some("font/otf"),
        _ => Some(kernel::brought::media_of(path)).filter(|kind| kind.starts_with("image/")),
    }
}
