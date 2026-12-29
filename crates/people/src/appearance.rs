//! How what somebody reads in the client looks for them, kept with their
//! account, so that it follows them to every window and browser they
//! sign in to.
//!
//! Channel history sizes (`back`) share the same row and change event.
//! A reader can change one number without replacing the others or the
//! appearance words. Older clients send only the words and keep the sizes.
//!
//! **Appearance** is eleven words: how big the text of what is read is
//! (`text`, the sizes a theme's look has: [`TEXT`]), how wide it is laid
//! out (`width`: the usual measure, `standard`, or `wide`, the page's
//! width up to a bound), whether the client is light, dark or as the
//! system asks (`colour`: `automatic`, `light`, `dark`), whether a long
//! article shows its contents beside it or keeps them hidden until asked
//! (`contents`: `shown`, `hidden`), and the letters an article or a
//! library's document is read in (`typeface`: `sans`, `serif`), and how a
//! tree of the side panel shows that a line folds (`folds`: `boxes`, a box
//! with a plus or a minus, or `chevrons`, an arrow that turns), and where a
//! page's reading column stands in the room it has (`page`: `left`,
//! `centred` in its middle, or `full` across all of it; nothing until it is
//! chosen, when each page stands as it always did), and how many rows a
//! page of a table shows where its view says nothing of it (`rows`: `25`,
//! `50`, `75`, `100`, or `off`, read as it is scrolled), and whether the
//! row of tabs and the rail fade away while somebody writes (`writing`:
//! `fades`, as Notion's do, or `stays`), and where a link to somewhere
//! outside opens as it is pressed (`links`: `drawer`, its article read in
//! the drawer, or `browser`; Ctrl or Cmd with a press opens it the other
//! way), and how many files attached at once are attached before the reader
//! is asked first (`attaching`: `5`, `10`, `25`, `50`, or `off`, never
//! asked; card 1184). Whether a
//! document's properties stood in a panel at its right (`properties`) went
//! with the panel (card 840): kept before, it is read as nothing. Each not said is
//! as it usually is, the first of [`SETTINGS`]' usual words. It is one row
//! of `appearance`, the factory's own and never a project's, under the
//! account it is of; a copy of the factory keeps it, as it keeps the
//! accounts. It is beside a theme's look, not part of one: a theme is
//! chosen among others and may be shared, and what is read is one
//! reader's.
//!
//! **The daemon stores it and acts on none of it.** What each word comes
//! to on the page is the client's (the classic client's `src/appearance.ts`).
//!
//! **Whose it is.** Nothing here takes an owner from whoever asks: the
//! setting of a request is always the asker's own, a person's
//! (`Principal::actor`, which for a key somebody made is its maker's).
//! It is how the client looks for them, as their themes are, so reading
//! and changing it take what reading and changing those take
//! ([`READ`], [`WRITE`]). An agent and a device keep none.
//!
//! **Who hears.** Every change is one write with what is said of it
//! (`appearance.kept`, the factory's for good: `journal::HERE`), carrying
//! the setting whole, so that another open page follows it with nothing
//! read again; it takes being its owner (`member:own:<actor>`), so nobody
//! else is told it whatever they hold. One that comes to what is kept
//! already is no write, and nothing is said.

use journal::{Journal, optional};
use kernel::principal::own;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What reading one's own setting takes: what reading one's themes does.
pub const READ: &str = crate::themes::READ;
/// What changing it takes.
pub const WRITE: &str = crate::themes::WRITE;
/// How big the text of what is read may be: the sizes a theme's look has.
pub const TEXT: &[&str] = crate::themes::LOOKS[1].1;
/// How wide what is read may be laid out.
pub const WIDTH: &[&str] = &["standard", "wide"];
/// Whether the client is light or dark: as the system asks, or always one.
pub const COLOUR: &[&str] = &["automatic", "light", "dark"];
/// Whether a long article's contents are shown beside it, or hidden until asked for.
pub const CONTENTS: &[&str] = &["shown", "hidden"];
/// The letters an article or a library's document is read in.
pub const TYPEFACE: &[&str] = &["sans", "serif"];
/// How a tree of the side panel shows that a line folds: a box with a plus or a minus, or a chevron.
pub const FOLDS: &[&str] = &["boxes", "chevrons"];
/// Where a page's reading column stands in the room the page has: at its left, in its middle, or across all of it.
/// Until one is chosen it is none of them, and each page stands as it always did.
pub const PAGE: &[&str] = &["left", "centred", "full"];
/// How many rows a page of a table shows where its view says nothing of its pages, or `off`: read as it is scrolled.
pub const ROWS: &[&str] = &["25", "50", "75", "100", "off"];
/// Whether the row of tabs and the rail fade away while somebody writes in a page, back as the pointer moves.
pub const WRITING: &[&str] = &["fades", "stays"];
/// Where a link to somewhere outside opens as it is pressed: both offered at the pointer, the page beside (in the
/// drawer), or a browser tab.
pub const LINKS: &[&str] = &["ask", "beside", "browser"];
/// How many files attached at once (pasted, dropped or chosen) are attached before the reader is asked first, or
/// `off`: never asked.
pub const ATTACHING: &[&str] = &["5", "10", "25", "50", "off"];
/// What a setting whose words are none until one is chosen is where nothing is said (`page`).
pub const UNCHOSEN: &str = "";
/// Each thing a setting says, its words, and the one it is where nothing is said: [`UNCHOSEN`] for one that is none
/// of its words until it is chosen.
pub const SETTINGS: [(&str, &[&str], &str); 11] = [
    ("text", TEXT, crate::themes::USUAL),
    ("width", WIDTH, "standard"),
    ("colour", COLOUR, "automatic"),
    ("contents", CONTENTS, "shown"),
    ("typeface", TYPEFACE, "sans"),
    ("folds", FOLDS, "boxes"),
    ("page", PAGE, UNCHOSEN),
    ("rows", ROWS, "50"),
    ("writing", WRITING, "fades"),
    ("links", LINKS, "ask"),
    ("attaching", ATTACHING, "10"),
];

pub(crate) const SCHEMA: &[&str] = &["
    CREATE TABLE appearance (
        account TEXT PRIMARY KEY,
        setting TEXT NOT NULL,
        nth INTEGER NOT NULL,
        changed INTEGER NOT NULL
    ) WITHOUT ROWID;
"];

/// How what somebody reads looks for them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    pub text: String,
    pub width: String,
    pub colour: String,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "contents_usually")]
    pub contents: String,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "typeface_usually")]
    pub typeface: String,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "folds_usually")]
    pub folds: String,
    /// Nothing until it is chosen: each page then stands as it always did (a topic at the left, a document in the
    /// middle). Kept before it was a word of a setting, a setting says nothing of it, which is the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "rows_usually")]
    pub rows: String,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "writing_usually")]
    pub writing: String,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "links_usually")]
    pub links: String,
    /// Kept before it was a word of a setting, a setting says nothing of it: as usual.
    #[serde(default = "attaching_usually")]
    pub attaching: String,
}

impl Setting {
    /// As it is worn: a word a setting no longer has is as usual (`links: drawer`, kept before both ways were offered
    /// at the pointer, card 1019, is `ask`).
    pub fn worn(mut self) -> Setting {
        if !LINKS.contains(&self.links.as_str()) {
            self.links = links_usually();
        }
        self
    }
}

fn contents_usually() -> String {
    "shown".to_string()
}

fn typeface_usually() -> String {
    "sans".to_string()
}

fn folds_usually() -> String {
    "boxes".to_string()
}

fn rows_usually() -> String {
    "50".to_string()
}

fn writing_usually() -> String {
    "fades".to_string()
}

fn links_usually() -> String {
    "ask".to_string()
}

fn attaching_usually() -> String {
    "10".to_string()
}

/// How a reader goes back through a channel, in messages per request.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Back {
    pub first: u16,
    pub step: u16,
    pub ratio: f64,
    pub most: u16,
}

impl Default for Back {
    fn default() -> Self {
        Self { first: 25, step: 25, ratio: 2.0, most: 200 }
    }
}

fn message_count(name: &str, value: &Value) -> Result<u16> {
    value
        .as_u64()
        .filter(|n| (1..=500).contains(n))
        .map(|n| n as u16)
        .ok_or_else(|| Error::invalid(format!("`{name}` must be a whole number from 1 to 500.")))
}

impl Back {
    fn changed(mut self, patch: &Value) -> Result<Self> {
        if patch.is_null() {
            return Ok(Self::default());
        }
        let fields = patch.as_object().ok_or_else(|| {
            Error::invalid("`back` takes first, step, ratio and most together as an object.")
        })?;
        for (name, value) in fields {
            match name.as_str() {
                "first" => self.first = message_count(name, value)?,
                "step" => self.step = message_count(name, value)?,
                "most" => self.most = message_count(name, value)?,
                "ratio" => {
                    self.ratio = value
                        .as_f64()
                        .filter(|n| (1.0..=10.0).contains(n))
                        .ok_or_else(|| Error::invalid("`ratio` must be a number from 1 to 10."))?
                }
                _ => {
                    return Err(Error::invalid(format!(
                        "`back` takes first, step, ratio and most, not `{name}`."
                    )));
                }
            }
        }
        if self.most < self.step {
            return Err(Error::invalid("`most` must be at least as large as `step`."));
        }
        Ok(self)
    }
}

// Keep old rows readable and the appearance words in their original places.
#[derive(Serialize, Deserialize)]
struct Stored {
    #[serde(flatten)]
    appearance: Setting,
    #[serde(default)]
    back: Back,
}

/// What somebody is handed of their setting.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Kept {
    /// What is kept: nothing for an account that never kept one.
    pub appearance: Option<Setting>,
    pub back: Back,
    /// How many times it was written, which grows with each write: what
    /// a page that hears of two tells the later by.
    pub nth: i64,
    /// When it was last written.
    pub changed: Option<i64>,
}

/// The setting `said` is, as it is kept, or why it is not one.
pub fn checked(said: &Value) -> std::result::Result<Setting, String> {
    let Some(said) = said.as_object() else {
        return Err(
            "How what one reads looks is a mapping of `text`, `width`, `colour`, `contents`, `typeface`, `folds`, `page`, \
             `rows`, `writing`, `links` and `attaching`."
                .to_string(),
        );
    };
    if let Some(other) = said.keys().find(|key| !SETTINGS.iter().any(|(name, ..)| name == key)) {
        return Err(format!(
            "`{other}` is nothing said of how what one reads looks: it says `text`, `width`, `colour`, `contents`, \
             `typeface`, `folds`, `page`, `rows`, `writing`, `links` and `attaching`."
        ));
    }
    let mut chosen = Vec::with_capacity(SETTINGS.len());
    for (name, words, usual) in SETTINGS {
        let word = match said.get(name) {
            None | Some(Value::Null) => usual,
            Some(word) => match word.as_str().filter(|word| words.contains(word)) {
                Some(word) => word,
                None => {
                    return Err(format!(
                        "`{name}` is one of {}, and {word} is none of them.",
                        words.join(", ")
                    ));
                }
            },
        };
        chosen.push(word.to_string());
    }
    let [text, width, colour, contents, typeface, folds, page, rows, writing, links, attaching]: [String;
        11] = chosen.try_into().unwrap_or_default();
    let page = (page != UNCHOSEN).then_some(page);
    Ok(Setting { text, width, colour, contents, typeface, folds, page, rows, writing, links, attaching })
}

/// The account whose setting `by`'s is: a person's, or a key's maker's.
fn account_of(by: &Principal) -> Result<String> {
    match by.kind {
        PrincipalKind::User => Ok(by.id.clone()),
        _ => Err(Error::invalid(
            "How what one reads looks is kept with a person's account, and an agent or a device has none: sign \
             in as a person.",
        )),
    }
}

fn kept_of(connection: &rusqlite::Connection, account: &str) -> rusqlite::Result<Kept> {
    let row: Option<(String, i64, i64)> = optional(connection.query_row(
        "SELECT setting, nth, changed FROM appearance WHERE account = ?1",
        [account],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ))?;
    Ok(match row {
        Some((setting, nth, changed)) => {
            let stored = serde_json::from_str::<Stored>(&setting).ok();
            let back = stored.as_ref().map(|row| row.back).unwrap_or_default();
            let appearance = stored.map(|row| row.appearance.worn());
            Kept { appearance, back, nth, changed: Some(changed) }
        }
        None => Kept { appearance: None, back: Back::default(), nth: 0, changed: None },
    })
}

/// The keeper of how what everybody reads looks for them.
#[derive(Clone)]
pub struct Appearance {
    journal: Journal,
}

impl Appearance {
    pub async fn open(journal: Journal) -> Result<Appearance> {
        journal.db().migrate("appearance", SCHEMA).await?;
        Ok(Appearance { journal })
    }

    /// What `by` is handed of their setting: what is kept, or nothing
    /// where they never kept one.
    pub async fn of(&self, by: &Principal) -> Result<Kept> {
        by.require(READ)?;
        let account = account_of(by)?;
        self.journal.db().call(move |connection| kept_of(connection, &account)).await
    }

    /// Replace appearance words together and merge any supplied history sizes.
    /// A change to history alone leaves the words as they were.
    pub async fn keep(&self, by: &Principal, said: &Value) -> Result<Kept> {
        by.require(WRITE)?;
        let account = account_of(by)?;
        let mut words = said.clone();
        let patch = words.as_object_mut().and_then(|object| object.remove("back"));
        let only_back = patch.is_some() && words == json!({});
        let setting = checked(&words).map_err(Error::invalid)?;
        let (by, now) = (by.clone(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let was = kept_of(transaction, &account)?;
            // Resolve both limits against the same row that this write replaces.
            let back = match patch.as_ref().map(|p| was.back.changed(p)).transpose() {
                Ok(back) => back.unwrap_or(was.back),
                Err(error) => return Ok(Err(error)),
            };
            let setting = if only_back { was.appearance.clone().unwrap_or(setting) } else { setting };
            if was.appearance.as_ref() == Some(&setting) && was.back == back {
                return Ok(Ok(was));
            }
            let written = serde_json::to_string(&Stored { appearance: setting, back }).unwrap_or_default();
            transaction.execute(
                "INSERT INTO appearance (account, setting, nth, changed) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (account) DO UPDATE
                 SET setting = excluded.setting, nth = excluded.nth, changed = excluded.changed",
                params![account, written, was.nth + 1, now],
            )?;
            let kept = kept_of(transaction, &account)?;
            let owner = format!("user:{account}");
            let source = Source::actor(by.actor()).taking(Some(&own(&owner)));
            let data =
                json!({ "owner": owner, "appearance": kept.appearance, "back": kept.back, "nth": kept.nth });
            writing.say_here("appearance.kept", source, data)?;
            Ok(Ok(kept))
        });
        wrote.await?.0
    }
}
