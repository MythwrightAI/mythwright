//! The tabs every channel's Tools panel comes with, as a part (card 1178):
//! `channels/tools.toml` of the application project. The client draws these
//! with no ×, always there; a tab a person adds with the + is theirs to
//! close. So a person who wants other tabs on every channel changes the list
//! here, for everybody, rather than closing them one by one. It ships
//! (`tools.toml` beside this), is written into the application project as
//! every part is, is carried across an upgrade by the three-way merge, and is
//! what every window takes up from the moment it is saved (`part.tools`).
//!
//! What a tab can be is the client's: one it does not know is passed over
//! there. A file that cannot be read is passed over for the tabs as they
//! ship, and what is handed the client says why, a sentence; the person who
//! was given the parts is told once too (`followed`).

use serde_json::{Value, json};
use toml::Value as Toml;

use crate::Shaped;

/// Where the list is in the application project.
pub const TABS: &str = "channels/tools.toml";
/// The folder it is in.
pub const FOLDER: &str = "channels";

/// The list as it ships.
pub const SHIPPED: &str = include_str!("tools.toml");

/// How many tabs the list may name, and how long a tab's name may be.
const MOST: usize = 24;
const LONGEST: usize = 64;

/// A file of the list read: the tabs it names, in order; or why it cannot
/// be read, a sentence.
pub fn read(text: &str) -> Result<Vec<String>, String> {
    let table: toml::Table = toml::from_str(text).map_err(|why| {
        format!("it is not TOML: {}", why.to_string().split_whitespace().collect::<Vec<_>>().join(" "))
    })?;
    if let Some(key) = table.keys().find(|key| key.as_str() != "tabs") {
        return Err(format!("`{key}` is nothing this file says: it says `tabs`, a list of the tabs' names"));
    }
    let Some(Toml::Array(all)) = table.get("tabs") else {
        return Err(
            "it says no `tabs`: a list of the tabs' names, as `tabs = [\"docs\", \"channel\"]`".into()
        );
    };
    if all.len() > MOST {
        return Err(format!("it names {} tabs: a channel comes with {MOST} at most", all.len()));
    }
    let mut tabs: Vec<String> = Vec::new();
    for (at, one) in all.iter().enumerate() {
        let Toml::String(name) = one else {
            return Err(format!("tab {} is to be a name in quotes, as \"docs\"", at + 1));
        };
        if name.trim().is_empty() || name.len() > LONGEST || name.contains(char::is_whitespace) {
            return Err(format!(
                "tab {} is to be one word of at most {LONGEST} letters, as \"docs\"",
                at + 1
            ));
        }
        if tabs.contains(name) {
            return Err(format!("it names `{name}` twice: each tab is named once"));
        }
        tabs.push(name.clone());
    }
    Ok(tabs)
}

impl Shaped {
    /// The tabs every channel comes with: the application project's file
    /// where it is there and reads, else as they ship, with why where a
    /// file is there that is not used; whether it is the factory's own; and
    /// a version, which changes as the file does.
    pub fn channel_tools(&self) -> Value {
        let shipped = || read(SHIPPED).expect("the tabs that ship read");
        let file = self.file(TABS);
        let (tabs, standing, why) = match &file {
            None => (shipped(), "shipped", None),
            Some(text) if crate::merged::has_conflicts(text) => (
                shipped(),
                "refused",
                Some(format!(
                    "it still marks a place both it and the new version changed (`{}`), so the tabs are as they ship \
                     until that is put right",
                    crate::merged::MINE
                )),
            ),
            Some(text) => match read(text) {
                Ok(tabs) if text == SHIPPED => (tabs, "shipped", None),
                Ok(tabs) => (tabs, "own", None),
                Err(why) => (
                    shipped(),
                    "refused",
                    Some(format!("{why}; the tabs are as they ship until that is put right")),
                ),
            },
        };
        json!({
            "path": TABS,
            "project": self.application(),
            "standing": standing,
            "why": why,
            "version": version_of(file.as_deref()),
            "tabs": tabs,
        })
    }

    /// Says `part.tools` where the list's file is other than when it was
    /// last said: saved, made or taken away. Nothing is said in a factory
    /// that never had one.
    pub(crate) async fn retooled(&self) {
        let file = self.file(TABS);
        let kept = file.as_deref().map(|text| modules::hash(text.as_bytes()));
        if self.state().tools == kept {
            return;
        }
        let shown = self.channel_tools();
        let said = json!({
            "path": TABS,
            "project": shown["project"],
            "standing": shown["standing"],
            "why": shown["why"],
            "version": shown["version"],
        });
        let _ = self.keep(move |state| state.tools = kept, Some(("part.tools", said))).await;
    }
}

/// What the list's file is known by: a hash of its text, or of what ships where there is none.
fn version_of(file: Option<&str>) -> String {
    match file {
        Some(text) => modules::hash(text.as_bytes()),
        None => format!("shipped-{}", modules::hash(SHIPPED.as_bytes())),
    }
}
