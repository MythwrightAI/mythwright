//! The keys somebody bound to the client's commands themselves, kept with
//! their account, so that they follow them to every window and browser
//! they sign in to.
//!
//! **A keymap** is a list of sections, as an editor's `keymap.json` is:
//! each a `context` the keys are bound in (one of [`CONTEXTS`]: anywhere,
//! a page, the side panel, a board, a table, a card, a message, a box being written
//! in, words chosen in one, a design canvas, a prototype being played, a visual
//! or a simulation being played, a line of a
//! tree in the side panel, the drawer) and its `bindings`, each keys to press bound
//! to a command by its id (`format.bold`), or to nothing (`null`), which
//! unbinds whatever the client or a package bound to those keys there.
//! Keys are a press, or presses one after another apart (`g g`); a press
//! is a key after any of `ctrl`, `alt`, `shift`, `meta` and `mod` (Ctrl,
//! or ⌘ on a Mac), joined by `+`. What is kept is written one way: in
//! small letters, the modifiers of a press in that order, one section to
//! a context, in the order of [`CONTEXTS`], each section's keys in order;
//! where two sections of one context bind the same keys, the later is
//! kept. It is one row of `keymaps`, the factory's own and never a
//! project's, under the account it is of; a copy of the factory keeps it,
//! as it keeps the accounts.
//!
//! **Vim mode** is kept beside it, on or off (off where nothing was
//! said), as an editor keeps its `vim_mode`: what the client does with
//! it is the client's (the classic client's `src/vimkeys.ts`), and keys bound in its
//! contexts (`vim`, and `vim_normal`, `vim_visual` and `vim_insert` in a
//! box written in) are heard only while it is on.
//!
//! **The daemon stores it and acts on none of it.** Which commands there
//! are, what each does, the client's own keys, and which of two bindings
//! of the same keys is heard are the client's (the classic client's `src/commands.ts`);
//! here a command is held only to being named as one is. What is refused
//! is refused in the same sentence there (`crates/people/tests/cases/keymapcases.json`).
//!
//! **Whose it is.** As how what somebody reads looks (`appearance`): the
//! keymap of a request is always the asker's own, a person's, reading it
//! and changing it take what reading and changing their themes take
//! ([`READ`], [`WRITE`]), and an agent and a device keep none.
//!
//! **Who hears.** Every change is one write with what is said of it
//! (`keymap.kept`, the factory's for good: `journal::HERE`), carrying the
//! keymap whole, so that another open page follows it with nothing read
//! again; it takes being its owner (`member:own:<actor>`). One that comes
//! to what is kept already is no write, and nothing is said.

use std::collections::BTreeMap;

use journal::{Journal, optional};
use kernel::principal::own;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What reading one's own keymap takes: what reading one's themes does.
pub const READ: &str = crate::themes::READ;
/// What changing it takes.
pub const WRITE: &str = crate::themes::WRITE;
/// Where keys may be bound, from the widest to the narrowest.
pub const CONTEXTS: &[&str] = &[
    "anywhere",
    "page",
    "side",
    "board",
    "table",
    "card",
    "message",
    "editor",
    "selection",
    "canvas",
    "player",
    "visual",
    "graph",
    "tree",
    "drawer",
    "vim",
    "vim_normal",
    "vim_visual",
    "vim_insert",
];
/// What may be held with a key, in the order a press is written with them.
pub const MODIFIERS: &[&str] = &["mod", "ctrl", "alt", "shift", "meta"];
/// The keys named by a word, beside a key that is a single letter, figure or sign.
pub const NAMED: &[&str] = &[
    "escape",
    "enter",
    "tab",
    "space",
    "backspace",
    "delete",
    "insert",
    "home",
    "end",
    "pageup",
    "pagedown",
    "up",
    "down",
    "left",
    "right",
    "plus",
];
/// How many presses keys may be, one after another.
pub const PRESSES: usize = 4;
/// How many keys a keymap may bind, in all its sections.
pub const MOST: usize = 1000;

pub(crate) const SCHEMA: &[&str] = &[
    "
    CREATE TABLE keymaps (
        account TEXT PRIMARY KEY,
        keymap TEXT NOT NULL,
        nth INTEGER NOT NULL,
        changed INTEGER NOT NULL
    ) WITHOUT ROWID;
",
    // Vim mode, kept beside the keymap; off for every account kept before it was.
    "ALTER TABLE keymaps ADD COLUMN vim INTEGER NOT NULL DEFAULT 0;",
];

/// Keys bound in one context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub context: String,
    /// Keys, as written, to a command's id, or to nothing where they are unbound.
    pub bindings: BTreeMap<String, Option<String>>,
}

/// What somebody is handed of their keymap.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Kept {
    /// What is kept: nothing for an account that never kept one.
    pub keymap: Option<Vec<Section>>,
    /// Whether Vim mode is on.
    pub vim: bool,
    /// How many times it was written, which grows with each write.
    pub nth: i64,
    /// When it was last written.
    pub changed: Option<i64>,
}

const SHAPE: &str = "A keymap is a list of sections, each a `context` and its `bindings`: [{ \"context\": \"anywhere\", \
                     \"bindings\": { \"ctrl+shift+p\": \"palette.show\" } }].";

/// Whether `key` is a key a press ends in: a word of [`NAMED`], `f1` to `f24`, or one sign that is not a space or `+`.
fn is_key(key: &str) -> bool {
    if NAMED.contains(&key) {
        return true;
    }
    if let Some(nth) = key.strip_prefix('f').and_then(|nth| nth.parse::<u8>().ok()) {
        return (1..=24).contains(&nth) && key == format!("f{nth}");
    }
    let mut chars = key.chars();
    matches!((chars.next(), chars.next()), (Some(one), None) if !one.is_whitespace() && !one.is_control() && one != '+')
}

/// One press as it is kept: in small letters, its modifiers in their order. `None` where it is not one.
fn press(written: &str) -> Option<String> {
    let lower = written.to_lowercase();
    let parts: Vec<&str> = lower.split('+').collect();
    let (key, held) = parts.split_last()?;
    if !is_key(key) {
        return None;
    }
    let mut ordered = Vec::new();
    for modifier in MODIFIERS {
        match held.iter().filter(|one| *one == modifier).count() {
            0 => {}
            1 => ordered.push(*modifier),
            _ => return None,
        }
    }
    if ordered.len() != held.len() {
        return None;
    }
    ordered.push(key);
    Some(ordered.join("+"))
}

/// Keys as they are kept, or why they are none.
pub fn keys(written: &str) -> std::result::Result<String, String> {
    let presses: Vec<&str> = written.split_whitespace().collect();
    if presses.len() > PRESSES {
        return Err(format!("`{written}` is more than {PRESSES} presses one after another."));
    }
    let kept: Option<Vec<String>> = presses.iter().map(|one| press(one)).collect();
    match kept {
        Some(kept) if !kept.is_empty() => Ok(kept.join(" ")),
        _ => Err(format!(
            "`{written}` is no keys to press: a press is a key after any of ctrl, alt, shift, meta and mod, joined \
             by `+` (`ctrl+shift+p`), and presses one after another are written apart (`g g`)."
        )),
    }
}

/// Whether `id` is named as a command is: words of small letters, figures and `-`, joined by dots, at least two.
fn is_command(id: &str) -> bool {
    let words: Vec<&str> = id.split('.').collect();
    id.len() <= 80
        && words.len() >= 2
        && words.iter().all(|word| {
            word.chars().next().is_some_and(|first| first.is_ascii_lowercase())
                && word.chars().all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-')
        })
}

/// The keymap `said` is, as it is kept, or why it is not one.
pub fn checked(said: &Value) -> std::result::Result<Vec<Section>, String> {
    let Some(sections) = said.as_array() else { return Err(SHAPE.to_string()) };
    let mut bound: BTreeMap<usize, BTreeMap<String, Option<String>>> = BTreeMap::new();
    for (nth, section) in sections.iter().enumerate() {
        let Some(section) = section.as_object() else {
            return Err(format!(
                "Section {} of the keymap is not a mapping of `context` and `bindings`.",
                nth + 1
            ));
        };
        if let Some(other) = section.keys().find(|key| *key != "context" && *key != "bindings") {
            return Err(format!(
                "`{other}` is nothing a section of a keymap says: it says `context` and `bindings`."
            ));
        }
        let context = match section.get("context") {
            None | Some(Value::Null) => "anywhere",
            Some(context) => match context.as_str() {
                Some(word) if CONTEXTS.contains(&word) => word,
                _ => {
                    return Err(format!(
                        "{context} is no context keys are bound in: it is one of {}.",
                        CONTEXTS.join(", ")
                    ));
                }
            },
        };
        let at = CONTEXTS.iter().position(|one| *one == context).unwrap_or_default();
        let Some(bindings) = section.get("bindings").and_then(Value::as_object) else {
            return Err(format!(
                "The `bindings` of section {} are a mapping of keys to a command, or to null to unbind them.",
                nth + 1
            ));
        };
        let into = bound.entry(at).or_default();
        for (written, command) in bindings {
            let kept = keys(written)?;
            let command = match command {
                Value::Null => None,
                Value::String(id) if is_command(id) => Some(id.clone()),
                other => {
                    return Err(format!(
                        "{other} (for `{written}`) is no command: a command is named by its id, as `format.bold` \
                         is, and null unbinds the keys."
                    ));
                }
            };
            into.insert(kept, command);
        }
    }
    let count: usize = bound.values().map(BTreeMap::len).sum();
    if count > MOST {
        return Err(format!("A keymap binds at most {MOST} keys, and this one binds {count}."));
    }
    Ok(bound
        .into_iter()
        .filter(|(_, bindings)| !bindings.is_empty())
        .map(|(at, bindings)| Section { context: CONTEXTS[at].to_string(), bindings })
        .collect())
}

/// The account whose keymap `by`'s is: a person's, or a key's maker's.
fn account_of(by: &Principal) -> Result<String> {
    match by.kind {
        PrincipalKind::User => Ok(by.id.clone()),
        _ => Err(Error::invalid(
            "A keymap is kept with a person's account, and an agent or a device has none: sign in as a person.",
        )),
    }
}

fn kept_of(connection: &rusqlite::Connection, account: &str) -> rusqlite::Result<Kept> {
    let row: Option<(String, bool, i64, i64)> = optional(connection.query_row(
        "SELECT keymap, vim, nth, changed FROM keymaps WHERE account = ?1",
        [account],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    ))?;
    Ok(match row {
        Some((keymap, vim, nth, changed)) => {
            Kept { keymap: serde_json::from_str(&keymap).ok(), vim, nth, changed: Some(changed) }
        }
        None => Kept { keymap: None, vim: false, nth: 0, changed: None },
    })
}

/// The keeper of the keys everybody bound themselves.
#[derive(Clone)]
pub struct Keymaps {
    journal: Journal,
}

impl Keymaps {
    pub async fn open(journal: Journal) -> Result<Keymaps> {
        journal.db().migrate("keymaps", SCHEMA).await?;
        Ok(Keymaps { journal })
    }

    /// What `by` is handed of their keymap: what is kept, or nothing
    /// where they never kept one.
    pub async fn of(&self, by: &Principal) -> Result<Kept> {
        by.require(READ)?;
        let account = account_of(by)?;
        self.journal.db().call(move |connection| kept_of(connection, &account)).await
    }

    /// Keeps `said` as `by`'s keymap, whole. One that comes to what is
    /// kept is as it was, and nothing is said. Either way the answer is
    /// what is kept from then.
    pub async fn keep(&self, by: &Principal, said: &Value) -> Result<Kept> {
        by.require(WRITE)?;
        account_of(by)?;
        let keymap = checked(said).map_err(Error::invalid)?;
        self.kept(by, move |was| Kept { keymap: Some(keymap), ..was }).await
    }

    /// Turns Vim mode on or off for `by`, their keymap as it was.
    pub async fn vim(&self, by: &Principal, on: bool) -> Result<Kept> {
        self.kept(by, move |was| Kept { vim: on, ..was }).await
    }

    /// Writes what `change` makes of what `by` keeps, and says so, where it changed anything.
    async fn kept(&self, by: &Principal, change: impl FnOnce(Kept) -> Kept + Send + 'static) -> Result<Kept> {
        by.require(WRITE)?;
        let account = account_of(by)?;
        let (by, now) = (by.clone(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let was = kept_of(transaction, &account)?;
            let next = change(was.clone());
            if next.keymap == was.keymap && next.vim == was.vim {
                return Ok(was);
            }
            // An account that turned Vim on and bound nothing keeps no keymap: `null`, read as none.
            let written = serde_json::to_string(&next.keymap).unwrap_or_default();
            transaction.execute(
                "INSERT INTO keymaps (account, keymap, vim, nth, changed) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (account) DO UPDATE
                 SET keymap = excluded.keymap, vim = excluded.vim, nth = excluded.nth, changed = excluded.changed",
                params![account, written, next.vim, was.nth + 1, now],
            )?;
            let kept = kept_of(transaction, &account)?;
            let owner = format!("user:{account}");
            let source = Source::actor(by.actor()).taking(Some(&own(&owner)));
            let data = json!({ "owner": owner, "keymap": kept.keymap, "vim": kept.vim, "nth": kept.nth });
            writing.say_here("keymap.kept", source, data)?;
            Ok(kept)
        });
        Ok(wrote.await?.0)
    }
}
