//! What a behaviour tells somebody: a line in their box, in the
//! behaviour's own words.
//!
//! A step says whom (`inbox.tell`): whoever applied its instance, an
//! actor, a handle, or a list of those. Who a handle names is asked
//! where who a word after an `@` names is ([`crate::inboxed::Naming`]),
//! and of an agent by whether one of that name holds anything; each is
//! read in the write that tells, so that everybody is told or nobody
//! is. A handle that names nobody, and an actor that is a bot or is
//! nobody's, are refused before anything is written. An agent of a
//! project the applier does not open is a name nobody has
//! ([`Hides`], decision 0012).
//!
//! **Said as its applier.** The words are the behaviour's, and telling
//! takes what changing a box takes ([`crate::inbox::WRITE`]) of whoever
//! applied it, as what a behaviour says in a channel takes writing
//! there. Nothing is read for whoever is told: not what the line is
//! about, and not what opens it. Those are ids, opened through the
//! routes there are, which ask whether whoever opens one may read it.
//!
//! **From the factory's bot**, as what a behaviour says in a channel
//! is, with which step said it kept on the line ([`Tell::said_by`]): the
//! same step done again, the daemon having stopped in the middle of it,
//! finds its line and tells nothing twice. A step may say which telling
//! it is in words of its own (`once`), which are kept in that place: any
//! run that tells with the same words, as one begun again after a stop
//! does, tells nothing twice. Another telling of the same thing for the
//! same reason raises the line there is; one about nothing is a line of
//! its own each time ([`crate::inbox`]).
//!
//! **The cards a part names.** A part of a board's cards in one column
//! keeps which cards that column held as it is told (`kernel::parts::keep`),
//! so that the line goes on listing what it was told of once they have
//! moved on. This crate knows no board: what keeps it says how a column
//! is read ([`Channels::columns_with`]), and it is read just before the
//! write that tells, as whoever keeps the board reads it, by the column's
//! own index. It cannot be read in that write: a project's cards are kept
//! in its own journal's file, and the factory's thread, which writes the
//! line, never waits on a project's. A telling done again reads the
//! column again and tells nothing; one that raises the line keeps the
//! column as it is then. Nothing of it is read for whoever is told: the
//! line hands out none of the cards (`kernel::parts::shown`), which are
//! read for its owner only as they may read the board.
//!
//! **Passed over.** Somebody who holds no reading of a box has none: an
//! agent the factory starts, so far. Such a one is told nothing, nothing
//! is written, and the step is told so.
//!
//! **The factory's own.** What the daemon tells by itself, with no
//! blueprint and nobody's automation behind it, names its kind of notice
//! ([`Telling::kind`], one of `crate::notices::OWN` or a kind said from
//! the same event). It is told whom the kind's `whom` names, where that
//! is somebody who can be told, in place of those the daemon would tell;
//! and nobody who chose to be told none of that kind, nor anybody while
//! the kind is off, is told it, as the write that tells finds it
//! (`crate::notices::chosen`). What a blueprint tells names no kind: its
//! own settings say whom it tells and whether.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use kernel::principal::covers;
use kernel::{Error, ErrorKind, Opens, Principal, Result};

use crate::Channels;
use crate::channels::{bot_actor, kind_of};
use crate::inbox::{Kind, READ, Tell};

/// The word that names whoever applied the instance that asks.
pub const APPLIER: &str = "applier";
/// Why a line is there, where the step that tells says no word.
pub const TOLD: &str = "told";

/// What a step asks to have told.
#[derive(Clone, Debug)]
pub struct Telling {
    /// Whom: each [`APPLIER`], an actor, or a handle with or without `@`.
    pub to: Vec<String>,
    pub says: String,
    /// Why, in a word of the behaviour's own.
    pub why: String,
    /// The id of what it is about, or nothing.
    pub about: String,
    /// What opens it, where that is not what it is about.
    pub place: String,
    /// Which thing done under which step of which run says it; or the
    /// words that say which telling it is, whoever says it (`once ...`).
    pub said_by: String,
    /// What it tells with beside its words, as they are kept
    /// (`kernel::parts::read`): nothing where it was told with none.
    pub parts: Vec<serde_json::Value>,
    /// Whose words it hands on, where they are an agent's, by its name:
    /// kept with the line (`Line::agent`). Nothing otherwise.
    pub agent: String,
    /// What it is of, where it is told a person as a notice: a line of
    /// news in their inbox that opens what it is about, passed over once
    /// they may not read that (`crate::noticing::Noticed`). An agent is
    /// told no notice: it is told a line that waits on it. Nothing where it
    /// waits on whoever is told.
    pub notice: Option<crate::noticing::Noticed>,
    /// The kind of notice it is, where the daemon tells it by itself: what
    /// says whether it is told, and whom in place of `to`
    /// (`crate::notices::OWN`). Nothing where a blueprint or somebody's
    /// automation tells it.
    pub kind: String,
}

/// What reads the cards a column of a project's board holds, by their ids
/// in the column's order: handed the project and the column. A board that
/// is not there answers as not found, and its part keeps nothing.
pub type Columns =
    dyn Fn(String, String) -> Pin<Box<dyn Future<Output = Result<Vec<String>>> + Send>> + Send + Sync;

/// Whether the agent of a name is kept from whoever opens these: one of a
/// project they do not open (decision 0012). A name that is no agent's is
/// kept from nobody, there being nothing to keep. Asked in the write that
/// tells, and of a connection for that: what keeps agents answers it
/// (`agents::found`), since this crate knows no slot.
pub type Hides = dyn Fn(&rusqlite::Connection, &str, &Opens) -> rusqlite::Result<bool> + Send + Sync;

/// Who a telling came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// Each actor the line is in the box of, in the order they were named.
    pub told: Vec<String>,
    /// Each that has no box, and was told nothing. Somebody who chose to
    /// be told none of its kind is in neither.
    pub passed: Vec<String>,
}

/// Why a word of `to` could not be told, as a sentence.
fn nobody(word: &str) -> String {
    format!(
        "`{word}` names nobody to tell: say `{APPLIER}`, an actor (`user:<id>`, `agent:<name>`), or what \
         somebody with an account, or an agent, is called after `@`"
    )
}

impl Channels {
    /// Puts a line in the box of each of those `asked.to` names, for
    /// `by`, whose instance asks, and says each, as one write: who was
    /// told, and who was passed over.
    pub async fn tell(&self, by: &Principal, asked: Telling) -> Result<Told> {
        by.require(crate::inbox::WRITE)?;
        if asked.says.trim().is_empty() {
            return Err(Error::invalid("a telling says something: `says` is empty"));
        }
        if asked.why.is_empty() || asked.why.chars().any(char::is_whitespace) {
            return Err(Error::invalid(format!(
                "`why` is one word of the blueprint's own, such as `asked`; it was given `{}`",
                asked.why
            )));
        }
        let mut asked = asked;
        self.keep_cards(&mut asked.parts).await?;
        let applier = by.actor();
        // Whom the factory's own line is for is the daemon's to say, or the owner's: nobody's asking hides any of them.
        let opens = if asked.kind.is_empty() { by.opens.clone() } else { Opens::Every };
        let from = bot_actor(&self.speaker.name());
        let (channels, now) = (self.clone(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            // The factory's own line is told whom its kind names, where one of them can be told.
            let own = !asked.kind.is_empty();
            let mut to = asked.to.clone();
            if own {
                let mut named = Vec::new();
                for one in crate::notices::named(writing.transaction(), &asked.kind)? {
                    let held = channels.inbox.holds_now(writing.transaction(), &one)?;
                    let boxed = held.is_none_or(|held| covers(&held, READ));
                    if boxed && channels.named_by(writing.transaction(), &one, &applier, &opens)?.is_ok() {
                        named.push(one);
                    }
                }
                if !named.is_empty() {
                    to = named;
                }
            }
            let of = asked.notice.as_ref().and_then(|notice| notice.project.clone()).unwrap_or_default();
            // Who each word names, as this write finds them; then what
            // each holds, which says whether they have a box at all.
            let mut owners: Vec<String> = Vec::new();
            for word in &to {
                let named = match channels.named_by(writing.transaction(), word, &applier, &opens)? {
                    Ok(named) => named,
                    Err(why) => return Ok(Err(why)),
                };
                for owner in named {
                    if !owners.contains(&owner) {
                        owners.push(owner);
                    }
                }
            }
            let mut came = Told::default();
            for owner in owners {
                let held = channels.inbox.holds_now(writing.transaction(), &owner)?;
                if held.is_some_and(|held| !covers(&held, READ)) {
                    came.passed.push(owner);
                    continue;
                }
                // Nobody who chose to be told none of its kind is told what the factory says by itself.
                if own && !crate::notices::chosen(writing.transaction(), &owner, &of, &asked.kind)? {
                    continue;
                }
                let rung = asked.notice.clone().filter(|_| kind_of(&owner) == "user");
                let tell = Tell {
                    owner: owner.clone(),
                    kind: if rung.is_some() { Kind::Notice } else { Kind::Told },
                    about: asked.about.clone(),
                    place: if asked.place.is_empty() { asked.about.clone() } else { asked.place.clone() },
                    from: from.clone(),
                    why: asked.why.clone(),
                    says: Some(asked.says.clone()),
                    said_by: Some(asked.said_by.clone()),
                    parts: (!asked.parts.is_empty()).then(|| serde_json::Value::from(asked.parts.clone())),
                    agent: (!asked.agent.trim().is_empty()).then(|| asked.agent.trim().to_string()),
                    noticed: rung,
                    // Told on purpose to whom it names, whatever they open.
                    project: None,
                };
                channels.inbox.tell_in(writing, &tell, now)?;
                came.told.push(owner);
            }
            Ok(Ok(came))
        });
        wrote.await?.0.map_err(Error::invalid)
    }

    /// Whom `to` names, for `by`, whose instance asks, as a telling would
    /// find them: each that has a box (`told`), and each that has none
    /// (`passed`). Nothing is written, and nobody is told: it is for what
    /// names them in words somebody reads (a question said on a record,
    /// whose naming is what tells them). A word that names nobody is
    /// refused, as a telling refuses it, and so is one that names only an
    /// agent `by` is not shown.
    pub async fn whom(&self, by: &Principal, to: &[String]) -> Result<Told> {
        self.whom_opening(by, to, by.opens.clone()).await
    }

    /// [`Channels::whom`] of words `by` did not say, among everybody: those
    /// somebody else wrote (whoever a question on a page asks), of which
    /// `by` is told nothing, or those of whoever holds `admin`.
    pub async fn whom_of_all(&self, by: &Principal, to: &[String]) -> Result<Told> {
        self.whom_opening(by, to, Opens::Every).await
    }

    async fn whom_opening(&self, by: &Principal, to: &[String], opens: Opens) -> Result<Told> {
        let (channels, to, applier) = (self.clone(), to.to_vec(), by.actor());
        let found = self
            .journal
            .db()
            .call(move |connection| {
                let mut owners: Vec<String> = Vec::new();
                for word in &to {
                    match channels.named_by(connection, word, &applier, &opens)? {
                        Ok(named) => {
                            for one in named {
                                if !owners.contains(&one) {
                                    owners.push(one);
                                }
                            }
                        }
                        Err(why) => return Ok(Err(why)),
                    }
                }
                let mut came = Told::default();
                for owner in owners {
                    match channels.inbox.holds_now(connection, &owner)? {
                        Some(held) if !covers(&held, READ) => came.passed.push(owner),
                        _ => came.told.push(owner),
                    }
                }
                Ok(Ok(came))
            })
            .await?;
        found.map_err(Error::invalid)
    }

    /// Says what answers whether an agent is kept from somebody who names
    /// it, for every keeper of these channels. Said once; a second is not
    /// taken. With nothing said there are no agents, and none is kept.
    pub fn hides_with(&self, hides: Arc<Hides>) {
        let _ = self.hides.set(hides);
    }

    /// Whether the agent called `name` is kept from `who`, for a door that
    /// is to answer it as a name nobody has. It is not kept from itself.
    pub async fn hides_agent(&self, name: &str, who: &Principal) -> Result<bool> {
        if who.actor() == format!("agent:{name}") {
            return Ok(false);
        }
        let (channels, name, opens) = (self.clone(), name.to_string(), who.opens.clone());
        self.journal.db().call(move |connection| channels.hidden_in(connection, &name, &opens)).await
    }

    pub(crate) fn hidden_in(
        &self,
        connection: &rusqlite::Connection,
        name: &str,
        opens: &Opens,
    ) -> rusqlite::Result<bool> {
        match self.hides.get() {
            Some(hides) => hides(connection, name, opens),
            None => Ok(false),
        }
    }

    /// Says what reads which cards a column of a board holds, for every
    /// keeper of these channels. Said once; a second is not taken.
    pub fn columns_with(&self, columns: Arc<Columns>) {
        let _ = self.columns.set(columns);
    }

    /// Each part of `parts` that lists a column's cards, with the cards
    /// that column holds now kept on it. With nothing said of how a
    /// column is read, and for a board that is not there, none is kept,
    /// and the part lists what is there when it is read.
    async fn keep_cards(&self, parts: &mut [serde_json::Value]) -> Result<()> {
        let Some(columns) = self.columns.get() else { return Ok(()) };
        for part in parts.iter_mut() {
            let Some((project, column)) = kernel::parts::keeps(part) else { continue };
            match columns(project, column).await {
                Ok(cards) => kernel::parts::keep(part, cards),
                Err(err) if err.kind == ErrorKind::NotFound => {}
                Err(err) => return Err(err),
            }
        }
        Ok(())
    }

    /// The actors `word` names, or why it names nobody that can be told.
    /// An agent kept from whoever opens `opens` is left out before the word
    /// is matched, so that it is a name nobody has, or the name of the
    /// person who shares it.
    fn named_by(
        &self,
        connection: &rusqlite::Connection,
        word: &str,
        applier: &str,
        opens: &Opens,
    ) -> rusqlite::Result<std::result::Result<Vec<String>, String>> {
        let word = word.trim();
        let kept = |actor: &str| match actor.split_once(':') {
            Some(("agent", name)) if actor != applier => self.hidden_in(connection, name, opens),
            _ => Ok(false),
        };
        if word == APPLIER {
            return Ok(match kind_of(applier) {
                "user" | "agent" => Ok(vec![applier.to_string()]),
                _ => Err(format!(
                    "whoever applied this is `{applier}`, which has no inbox: a box is a person's or an agent's"
                )),
            });
        }
        if word.contains(':') {
            // An actor: somebody's, where they hold anything at all.
            let there = match self.inbox.holds_now(connection, word)? {
                Some(held) => !held.is_empty(),
                None => true,
            } && !kept(word)?;
            return Ok(match kind_of(word) {
                "user" | "agent" if there => Ok(vec![word.to_string()]),
                "bot" => {
                    Err(format!("`{word}` is a bot, which has no inbox: a box is a person's or an agent's"))
                }
                _ => Err(nobody(word)),
            });
        }
        let handle = word.strip_prefix('@').unwrap_or(word).to_string();
        if handle.is_empty() {
            return Ok(Err(nobody(word)));
        }
        let mut named: Vec<String> = match self.naming.get() {
            Some(naming) => {
                naming(connection, std::slice::from_ref(&handle))?.iter().map(Principal::actor).collect()
            }
            None => Vec::new(),
        };
        // An agent is called what it is: one of that name, where one
        // holds anything.
        let agent = format!("agent:{handle}");
        if self.inbox.holds_now(connection, &agent)?.is_some_and(|held| !held.is_empty()) && !kept(&agent)? {
            named.push(agent);
        }
        Ok(if named.is_empty() { Err(nobody(word)) } else { Ok(named) })
    }
}
