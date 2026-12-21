//! The speaker: the one bot that says what the factory's behaviours say.
//!
//! A behaviour's step that posts to a channel, and names no bot to speak
//! as, is not a member of anything: it is one of a dozen texts the
//! conductor is running. So what it says is said by one bot, a member of
//! the channel like any other, and which behaviour said it, in which run,
//! is kept on the message for whoever opens it ([`SaidBy`]). What the
//! factory's own code has to say in a channel (that an agent could not
//! answer, say) is said by the same bot: there is one voice for the
//! factory, and an agent's name is on what its program said and nothing
//! else.
//!
//! What the bot is called is a setting of the whole factory, with a
//! default. It is kept in the journal's small durable state, because it is
//! true of the factory and of nothing smaller: no project, behaviour or
//! environment owns it, and a copy of a factory takes it along, so that a
//! channel goes on under the name it had. Changing it changes nothing that
//! was said: a message keeps the name it was said under.
//!
//! The bot has no model. What is said to it is handed, with the key of
//! whoever said it, to whatever the daemon gave it to hear with
//! ([`Speaker::hear_with`]); nothing here reads a message for meaning.
//!
//! What it may ask is a ceiling, kept with its name ([`Speaker::holds`]):
//! it holds nothing of its own, and does what it is told as whoever told
//! it, held to no more than the ceiling (`kernel::Principal::within`).
//! Nothing said is the usual: everything its commands reach, so nothing
//! changes until somebody narrows it. What a behaviour says as the bot is
//! whoever applied it, and is not narrowed by it.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

use journal::Journal;
use kernel::{BoxFut, Error, Principal, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::channels::{Message, addressed};

/// The namespace of the journal's small durable state the name is kept in.
pub const NAMESPACE: &str = "speaker";
/// Where the forms switched off in each workspace's channels are kept, in [`NAMESPACE`].
const OFF: &str = "off";
/// How many of the messages it heard are remembered, to answer each once.
const REMEMBERED: usize = 1024;
/// What the bot is called until somebody says otherwise.
pub const DEFAULT: &str = "conductor";

/// Which step of which behaviour said a message, for one a behaviour said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaidBy {
    #[serde(rename = "blueprint", alias = "behaviour")]
    pub behaviour: String,
    pub instance: String,
    pub run: String,
    pub step: String,
    /// Which element of the list it was said for, where the step is done
    /// once for each of one: what tells one such message of a run's step
    /// from the next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<usize>,
    /// Which of the things done under the step's name in its run said
    /// it: the step's own action or an entry of what is done around it,
    /// at which try, for which of a list, inside which steps done as one
    /// (`runner::ActionCx::doing`). What tells what one of them said
    /// from what another did. Nothing, on a message a program from before
    /// this kept, which is told by its element alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doing: Option<String>,
    /// More than the message says, for whoever opens it: the whole of an
    /// error whose reason the message gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The run the message is about, where it is about one: a run that
    /// failed, whose page is opened from the message at the step that
    /// failed. Not the run that said it, which is `run`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about_run: Option<String>,
}

/// What is done with a message that names the bot: handed whoever said it,
/// as they were let in, and the message.
pub type Hearing = Arc<dyn Fn(Principal, Message) -> BoxFut<'static, ()> + Send + Sync>;

#[derive(Clone)]
pub struct Speaker {
    journal: Journal,
    name: Arc<Mutex<String>>,
    /// What it may ask, at most; nothing for the usual.
    holds: Arc<Mutex<Option<Vec<String>>>>,
    /// The forms of the command line's catalogue switched off in each workspace's channels, by workspace.
    off: Arc<Mutex<HashMap<String, Vec<String>>>>,
    /// The messages it has lately heard, the latest last: what it is told twice it answers once.
    heard: Arc<Mutex<VecDeque<String>>>,
    /// What it was called before, each until when, the earliest first.
    was: Arc<Mutex<Vec<Was>>>,
    hearing: Arc<OnceLock<Hearing>>,
    /// What each project is called, by its id, as the daemon keeps it
    /// told: what a project's conductor is named after.
    projects: Arc<Mutex<HashMap<String, String>>>,
}

/// A name the factory's bot had, and until when: what it said under it
/// then is its own, whatever it is called now, and what a bot of the
/// same name said after is not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Was {
    pub name: String,
    pub until: i64,
}

impl Speaker {
    pub(crate) async fn open(journal: Journal) -> Result<Speaker> {
        let kept = journal.kv_get(NAMESPACE, "name").await?;
        let name = kept.as_ref().and_then(|name| name.as_str()).unwrap_or(DEFAULT).to_string();
        let holds =
            journal.kv_get(NAMESPACE, "holds").await?.and_then(|kept| serde_json::from_value(kept).ok());
        let was: Vec<Was> = journal
            .kv_get(NAMESPACE, "was")
            .await?
            .and_then(|kept| serde_json::from_value(kept).ok())
            .unwrap_or_default();
        let off: HashMap<String, Vec<String>> = journal
            .kv_get(NAMESPACE, OFF)
            .await?
            .and_then(|kept| serde_json::from_value(kept).ok())
            .unwrap_or_default();
        let (name, holds, was) =
            (Arc::new(Mutex::new(name)), Arc::new(Mutex::new(holds)), Arc::new(Mutex::new(was)));
        Ok(Speaker {
            journal,
            name,
            holds,
            off: Arc::new(Mutex::new(off)),
            heard: Arc::default(),
            was,
            hearing: Arc::default(),
            projects: Arc::default(),
        })
    }

    /// What it may ask at most, as scopes; nothing where nobody narrowed
    /// it, which is everything its commands reach.
    pub fn holds(&self) -> Option<Vec<String>> {
        self.holds.lock().expect("speaker lock").clone()
    }

    /// Narrows what it may ask to `holds`, or gives it the usual again
    /// with nothing. The owner's to say, as its name is, and nobody gives
    /// it what they do not hold themselves. Kept where its name is, in
    /// one write with what is said of it; the same again writes nothing.
    pub(crate) async fn hold(
        &self,
        holds: Option<Vec<String>>,
        by: &Principal,
    ) -> Result<Option<Vec<String>>> {
        by.require("admin")?;
        let mut holds = holds;
        if let Some(scopes) = holds.as_mut() {
            scopes.sort();
            scopes.dedup();
            if let Some(scope) = scopes.iter().find(|scope| !kernel::principal::named(scope)) {
                return Err(Error::invalid(format!("`{scope}` is no scope the factory checks")));
            }
            kernel::principal::refuse_kept(scopes, "the bot")?;
            if let Some(scope) = scopes.iter().find(|scope| !by.can(scope)) {
                return Err(Error::denied(format!(
                    "{} does not hold `{scope}`, so it is not theirs to let the bot ask",
                    by.name
                )));
            }
        }
        if holds == self.holds() {
            return Ok(holds);
        }
        let (kept, name, actor) = (holds.clone(), self.name(), by.actor());
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                match &kept {
                    Some(scopes) => transaction.execute(
                        "INSERT INTO kv (namespace, key, value) VALUES (?1, 'holds', ?2)
                         ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                        [NAMESPACE, &json!(scopes).to_string()],
                    )?,
                    None => transaction
                        .execute("DELETE FROM kv WHERE namespace = ?1 AND key = 'holds'", [NAMESPACE])?,
                };
                writing.say_here(
                    "channel.speaker_held",
                    kernel::Source::actor(&actor),
                    json!({ "name": name, "holds": kept }),
                )?;
                Ok(())
            })
            .await?;
        *self.holds.lock().expect("speaker lock") = holds.clone();
        Ok(holds)
    }

    /// The forms of the command line's catalogue switched off in the channels of `workspace`.
    pub fn off_in(&self, workspace: &str) -> Vec<String> {
        self.off.lock().expect("speaker lock").get(workspace).cloned().unwrap_or_default()
    }

    /// Every workspace's forms switched off, by workspace.
    pub fn off(&self) -> HashMap<String, Vec<String>> {
        self.off.lock().expect("speaker lock").clone()
    }

    /// Switches the form `key` off in the channels of `workspace`, or on again: what it answers. A form a channel
    /// may say is the only one there is to switch, and switching only takes away from what its mark lets a channel
    /// say. The owner's to say, as what it may ask is. Kept in one write with what is said of it; the same again
    /// writes nothing.
    pub async fn switch(&self, workspace: &str, key: &str, on: bool, by: &Principal) -> Result<Vec<String>> {
        by.require("admin")?;
        if !catalogue::sayable().any(|form| form.key == key) {
            let all: Vec<String> = catalogue::sayable().map(|form| format!("`{}`", form.key)).collect();
            return Err(Error::invalid(format!(
                "`{key}` is no command a channel may say, so there is nothing to switch: those are {}",
                all.join(", ")
            )));
        }
        let mut all = self.off();
        let now = all.entry(workspace.to_string()).or_default();
        let before = now.clone();
        now.retain(|one| one != key);
        if !on {
            now.push(key.to_string());
            now.sort();
        }
        let after = now.clone();
        if after == before {
            return Ok(after);
        }
        all.retain(|_, off| !off.is_empty());
        let (kept, name, actor, space, form) =
            (json!(all), self.name(), by.actor(), workspace.to_string(), key.to_string());
        self.journal
            .write(move |writing| {
                writing.transaction().execute(
                    "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
                     ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                    [NAMESPACE, OFF, &kept.to_string()],
                )?;
                writing.say_here(
                    "channel.speaker_switched",
                    kernel::Source::actor(&actor),
                    json!({ "name": name, "workspace": space, "command": form, "on": on }),
                )?;
                Ok(())
            })
            .await?;
        *self.off.lock().expect("speaker lock") = all;
        Ok(after)
    }

    /// Whether the message `id` is heard for the first time: a message is answered once, however often it is
    /// handed on, so that what it asked is done once. Only as long as it is among the last [`REMEMBERED`] heard,
    /// and in memory: after a start nothing is known of what was heard before. That is harmless for what does
    /// nothing said twice (a restore said again finds nothing in the Trash); a command that is not safe said twice
    /// must keep its own mark of having been done, lastingly, in the write that does it.
    pub fn first_heard(&self, id: &str) -> bool {
        let mut heard = self.heard.lock().expect("speaker lock");
        if heard.iter().any(|one| one == id) {
            return false;
        }
        if heard.len() == REMEMBERED {
            heard.pop_front();
        }
        heard.push_back(id.to_string());
        true
    }

    /// What the bot is called now.
    pub fn name(&self) -> String {
        self.name.lock().expect("speaker lock").clone()
    }

    /// Calls it something else from here on. The owner's to say: it is the
    /// name on everything the factory says of itself.
    pub(crate) async fn call(&self, name: &str, by: &Principal) -> Result<(String, String)> {
        by.require("admin")?;
        let name = kernel::text::slug(name);
        if name.is_empty() {
            return Err(Error::invalid(
                "what the factory speaks as needs a name with at least one letter or digit",
            ));
        }
        let now = self.name();
        if now != name {
            // Kept before the name: stopped between the two, what it said is
            // still read as its own (`said_as`).
            let mut was = self.was.lock().expect("speaker lock").clone();
            was.push(Was { name: now, until: self.journal.now_ms() });
            self.journal.kv_set(NAMESPACE, "was", &json!(was)).await?;
            *self.was.lock().expect("speaker lock") = was;
        }
        self.journal.kv_set(NAMESPACE, "name", &json!(name)).await?;
        let was = std::mem::replace(&mut *self.name.lock().expect("speaker lock"), name.clone());
        Ok((was, name))
    }

    /// Says that the project `id` is called `name` now, or, with none,
    /// that it is gone: what its conductor is named after.
    pub fn project_called(&self, id: &str, name: Option<&str>) {
        let mut projects = self.projects.lock().expect("speaker lock");
        match name {
            Some(name) => projects.insert(id.to_string(), name.to_string()),
            None => projects.remove(id),
        };
    }

    /// What the factory's bot is called in `project` (none: the
    /// factory's own), which is that project's conductor there: the
    /// project's name and the bot's ("Shop conductor"), the project's id
    /// where its name has not been told.
    pub fn name_in(&self, project: Option<&str>) -> String {
        let Some(project) = project else { return self.name() };
        let called = self.projects.lock().expect("speaker lock").get(project).cloned();
        format!("{} {}", called.as_deref().unwrap_or(project), self.name())
    }

    /// The project a record's id `record` is of, by the projects told:
    /// the longest of their ids it begins with, then a dash (an id like
    /// `shop-2-5` may be `shop`'s or `shop-2`'s).
    pub fn project_of(&self, record: &str) -> Option<String> {
        let projects = self.projects.lock().expect("speaker lock");
        let of = |id: &&String| record.starts_with(&format!("{id}-"));
        projects.keys().filter(of).max_by_key(|id| id.len()).cloned()
    }

    /// What names the bot in `project` after `@` (`shop-conductor`); the
    /// bot's name for none.
    pub fn handle_in(&self, project: Option<&str>) -> String {
        kernel::text::slug(&self.name_in(project))
    }

    /// Every actor it has taken part as, now and before.
    pub fn actors(&self) -> Vec<String> {
        let mut all: Vec<String> = self
            .was
            .lock()
            .expect("speaker lock")
            .iter()
            .map(|one| crate::channels::bot_actor(&one.name))
            .collect();
        all.push(crate::channels::bot_actor(&self.name()));
        all.sort();
        all.dedup();
        all
    }

    /// Whether what `author` said at `at` was said by it: under the name
    /// it had then, by the names it had until each was changed.
    pub fn said_as(&self, author: &str, at: i64) -> bool {
        let was = self.was.lock().expect("speaker lock");
        let then = was.iter().find(|one| at <= one.until).map_or_else(|| self.name(), |one| one.name.clone());
        crate::channels::bot_actor(&then) == author
    }

    /// Says what is done with a message that names the bot. Said once, by
    /// the daemon as it starts; until then the bot hears nothing.
    pub fn hear_with(&self, hearing: Hearing) {
        let _ = self.hearing.set(hearing);
    }

    /// Hands on a message that names the bot, with who said it as they
    /// were let in: what comes of it is done as them and with what their
    /// key holds, which is why it is handed on here, where the key is, and
    /// not worked out later from the name on the message.
    pub(crate) fn heard(&self, by: &Principal, message: &Message) {
        let Some(hearing) = self.hearing.get() else { return };
        // Itself, or a project's conductor (`<project>-<name>`): which
        // one, and whether it is that channel's, is answered where the
        // channel is read (`bidden::answer`). Named in code or a quotation, it is shown, not spoken to.
        let name = self.name();
        let conductor = format!("-{name}");
        if addressed(&message.body).iter().any(|one| *one == name || one.ends_with(&conductor)) {
            tokio::spawn(hearing(by.clone(), message.clone()));
        }
    }
}
