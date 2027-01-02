//! A turn as plain values: a piece of work asked of an agent (`TurnRequest`), a turn as its row keeps it and as it
//! is handed out (`TurnInfo`), and how its row is read (`TURN`, `read_turn`).

use behaviour::Labels;
use serde::Serialize;

/// A piece of work for an agent.
#[derive(Clone, Debug, Default)]
pub struct TurnRequest {
    pub slot: String,
    /// `message`, `task` or `consult`.
    pub kind: String,
    /// Which conversation this continues. Turns with the same thread share
    /// the agent's memory of what came before.
    pub thread: String,
    pub prompt: String,
    /// Post the reply to this channel when the turn ends.
    pub channel: Option<String>,
    pub reply_to: Option<String>,
    /// For a consult: the answers to choose between.
    pub options: Vec<String>,
    /// What the turn is also measured with: the labels of the step it is
    /// taken for, so that the same work by two agents can be told apart.
    pub labels: Labels,
    /// The directory the agent's program is run in, relative to its
    /// project: a lane's worktree. None for the project itself.
    pub cwd: Option<String>,
    /// Folders of its project its program is not shown, from the
    /// project's top: the places of other pieces of work on the same item.
    pub hidden: Vec<String>,
    /// What becomes of it when a daemon is started and finds it in hand,
    /// cut off: begun again (as when nothing is said), or left as it was
    /// for a person.
    pub again: Option<bool>,
    /// After how many such starts at most it is begun again, whatever was
    /// said: [`MOST_RESTARTS`] when nothing is.
    pub most: Option<u32>,
    /// When the time it is given runs out, in milliseconds since 1970,
    /// where it is given a time.
    pub until: Option<i64>,
    /// What this asking is, in a word of the asker's own, and who asks
    /// (`agents::asked`): with both, asked the same
    /// again, the turn that was asked for before is given, ended or not.
    pub asking: Option<String>,
    pub asked_by: Option<String>,
    /// The project of what it is about, as whoever asks reads it from that thing's row: where its agent of no
    /// project works where it is asked, it works there (`agents::placed`). Nothing a request hands in says it.
    pub place: Option<String>,
    /// A person themself asked for it: it answers what they said, to its agent, on a card or on a page. What an agent
    /// said, and what a step asks, is not (decision 0048).
    pub person: bool,
}

/// How many times a turn is begun again after a daemon was started and
/// found it in hand, unless whoever asked for it says another number. A
/// turn that brings the daemon down must not go round for ever.
pub const MOST_RESTARTS: u32 = 3;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TurnInfo {
    pub id: String,
    pub slot: String,
    pub kind: String,
    pub thread: String,
    pub prompt: String,
    pub channel: Option<String>,
    pub reply_to: Option<String>,
    pub options: Vec<String>,
    /// `queued`, `running`, `done` or `failed`; and for a moment
    /// `answered`, while what it answered is said where it was asked,
    /// before it is said to have ended.
    pub status: String,
    pub reply: String,
    pub error: Option<String>,
    /// For a consult: which option was chosen.
    pub decision: Option<String>,
    /// What its program said it cost, in dollars: nought where it said
    /// nothing of it, which `cost_said` tells apart.
    pub cost_usd: f64,
    /// Whether its program said what it cost; a turn from before that
    /// says more than nought did.
    pub cost_said: bool,
    /// What its program said it was refused, where it said (`Reply::refused`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<String>,
    /// The helpers its program said it started, where it said (`Reply::helpers`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub helpers: Vec<extensions::helped::Helper>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub created: i64,
    pub started: Option<i64>,
    pub finished: Option<i64>,
    /// What it is measured with besides its agent and kind.
    pub labels: Labels,
    /// The directory of its project it is taken in, where that is not the
    /// project's own.
    pub cwd: Option<String>,
    /// Folders of its project its program was not shown.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<String>,
    /// Whether its program goes on without the daemon.
    pub outlives: bool,
    /// How many times a daemon was started and found it in hand.
    pub restarts: u32,
    /// Cut off so, whether it is begun again, and after how many such
    /// starts at most.
    pub again: bool,
    pub most: u32,
    /// When the time it was given runs out, where it was given one.
    pub until: Option<i64>,
    /// Whose it is, as its row says: the project its agent was of when
    /// it was queued, the empty text for nobody's, and nothing for one
    /// kept before a turn said. Which says where it is kept
    /// (`agents::filed`), and is not what is handed out of it.
    #[serde(skip)]
    pub project: Option<String>,
    /// Which turn of all it is (`agents::filed`).
    #[serde(skip)]
    pub nth: i64,
    /// The channel kept to its members that it is of (`agents::kept`).
    #[serde(skip)]
    pub kept: Option<String>,
    /// Which asking it was taken for, in its asker's word, and who asked
    /// (`agents::asked`): what places it among a card's rounds
    /// (`deciding::spent::begun_by`). Nothing for one asked in no word.
    /// Handed to nobody: who asked names whoever applied it.
    #[serde(skip)]
    pub asking: Option<String>,
    #[serde(skip)]
    pub asked_by: Option<String>,
    /// Whether a person themself asked for it ([`TurnRequest::person`]); not, for one from before that was kept.
    #[serde(skip)]
    pub person: bool,
    /// That its words were left out of this, for somebody who does not
    /// read the kept channel it is of.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub kept_from: bool,
    /// The words that asked for it, apart from everything its prompt
    /// puts round them: what was said in the message it answers. It is
    /// no part of the row: it is read from the message the row names
    /// where a turn is handed to somebody who reads that message's
    /// channel (`Agents::turns_for`), and is nothing anywhere else, for
    /// a turn no message asked for, and where the message is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
    /// Last list for this turn. Presented with its age only where its words may be read.
    #[serde(skip)]
    pub plan: Option<serde_json::Value>,
}

impl TurnInfo {
    /// Which turn of all it is, in the order turns were written.
    pub fn nth(&self) -> i64 {
        self.nth
    }

    pub fn is_finished(&self) -> bool {
        self.status == "done" || self.status == "failed"
    }
}

pub const TURN: &str = "id, slot, kind, thread, prompt, channel, reply_to, options, status, reply, error, decision, \
                    cost_usd, input_tokens, output_tokens, created, started, finished, labels, cwd, outlives, \
                    restarts, again, most, until, project, coalesce(nth, rowid), kept, asking, asked_by, refused, hidden, \
                    coalesce(cost_said, cost_usd > 0), helpers, person, plan";

pub fn read_turn(row: &rusqlite::Row<'_>) -> rusqlite::Result<TurnInfo> {
    Ok(TurnInfo {
        id: row.get(0)?,
        slot: row.get(1)?,
        kind: row.get(2)?,
        thread: row.get(3)?,
        prompt: row.get(4)?,
        channel: row.get(5)?,
        reply_to: row.get(6)?,
        options: serde_json::from_str(&row.get::<_, String>(7)?).unwrap_or_default(),
        status: row.get(8)?,
        reply: row.get(9)?,
        error: row.get(10)?,
        decision: row.get(11)?,
        cost_usd: row.get(12)?,
        input_tokens: row.get::<_, i64>(13)? as u64,
        output_tokens: row.get::<_, i64>(14)? as u64,
        created: row.get(15)?,
        started: row.get(16)?,
        finished: row.get(17)?,
        labels: serde_json::from_str(&row.get::<_, String>(18)?).unwrap_or_default(),
        cwd: row.get(19)?,
        outlives: row.get::<_, i64>(20)? != 0,
        restarts: row.get::<_, i64>(21)? as u32,
        again: row.get::<_, i64>(22)? != 0,
        most: row.get::<_, i64>(23)? as u32,
        until: row.get(24)?,
        project: row.get(25)?,
        nth: row.get(26)?,
        kept: row.get(27)?,
        asking: row.get(28)?,
        asked_by: row.get(29)?,
        refused: row
            .get::<_, Option<String>>(30)?
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default(),
        hidden: row
            .get::<_, Option<String>>(31)?
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default(),
        cost_said: row.get::<_, i64>(32)? != 0,
        helpers: row
            .get::<_, Option<String>>(33)?
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default(),
        person: row.get(34)?,
        plan: row.get::<_, Option<String>>(35)?.and_then(|s| serde_json::from_str(&s).ok()),
        kept_from: false,
        asked: None,
    })
}

impl TurnInfo {
    /// What hearing something said of it takes: nothing, or being a
    /// member of the kept channel it is of.
    pub fn takes(&self) -> Option<String> {
        self.kept.as_deref().map(studio::Channels::kept_takes)
    }

    /// The same turn with its words left out: what somebody who does
    /// not read the kept channel it is of is shown of it. When it was,
    /// how long it took, how it ended and what it cost stay.
    pub fn without_its_words(self) -> TurnInfo {
        TurnInfo {
            thread: String::new(),
            prompt: String::new(),
            channel: None,
            reply_to: None,
            options: Vec::new(),
            reply: String::new(),
            error: None,
            decision: None,
            refused: Vec::new(),
            // How many it started, and what they took, stay; what each was given to do is its words.
            helpers: self
                .helpers
                .into_iter()
                .map(|helper| extensions::helped::Helper { words: String::new(), ..helper })
                .collect(),
            labels: Default::default(),
            cwd: None,
            hidden: Vec::new(),
            plan: None,
            kept_from: true,
            asked: None,
            ..self
        }
    }
}
