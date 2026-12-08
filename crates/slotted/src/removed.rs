//! What taking an agent away came to (`Removed`), what brings one up of what is running (`Brought`), and where what
//! its program remembers of each conversation is kept (`SESSIONS`).

use runner::ProcessInfo;
use serde::Serialize;
use serde_json::Value;

/// Where what an agent's program remembers of each conversation is kept
/// (`agents::turns`), under the agent's name, a `/` and the conversation.
pub const SESSIONS: &str = "agent.session";

/// What brings an agent up, of what is running (`Agents::bringing`).
#[derive(Clone, Debug)]
pub enum Brought {
    /// Nothing running holds it.
    Nobody,
    /// Its own text, applied for it by hand, with nothing above it.
    Own(ProcessInfo),
    /// Something that counts it and would bring it up again.
    By(ProcessInfo),
}

/// What taking an agent away came to, or would come to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Removed {
    pub name: String,
    /// The project it worked in, where it worked in one.
    pub project: Option<String>,
    /// Whether it is gone: not where this was only asked about.
    pub removed: bool,
    /// Why it cannot be taken away as things stand, where it was only
    /// asked about: taken away, that is an error and nothing is answered.
    pub refused: Option<String>,
    /// Whether it was taking work.
    pub active: bool,
    /// The channels it was in, by name: it is in none.
    pub channels: Vec<String>,
    /// How many pieces of work it was asked, which stay as they are.
    pub turns: i64,
    /// The cards given to it that whoever asks may read: they stay given
    /// to that name.
    pub cards: Vec<String>,
    /// Why the folder that was its own is still there, where it could
    /// not be taken away.
    pub folder_left: Option<String>,
    /// How many changes it had asked for and were waiting, which are
    /// withdrawn: nothing is made as an agent that is gone.
    pub withdrawn: usize,
    /// What keeps it up, where something running counts it, beside the
    /// sentence of why it cannot be taken away: a fleet's row (`project`,
    /// `table`, `row`, `title`), where it is changed; or the instance that
    /// brought it up (`instance`, `key`, `behaviour`), stopped in Activity.
    /// Each with its address (`record:<project>/<table>/<id>`, `process:<id>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keeps: Option<Value>,
}
