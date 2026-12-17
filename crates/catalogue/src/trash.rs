//! `trash restore <id>`: something given back from the Trash where it was. The command line gives back anything
//! whoever asks could have deleted (`mw trash restore <id> [--beside]`); a channel of a workspace gives back only a
//! project of that workspace, which the daemon confirms in the same restore (`only` in the request), held to
//! `projects:read` and `projects:write`. The list of the Trash is not said in a channel: it is each reader's own.

use serde_json::{Value, json};

use crate::{Channel, Command, Place, Refused, Request, Verb, Words};

/// What a channel may ask in giving a project back: reading projects, to find it, and writing them, as removing one
/// took; nothing of what went with it (its channels, what was applied for it), which the answer says did not come.
pub const REACHES: &[&str] = &["projects:read", "projects:write"];

pub const RESTORE: Command = Command {
    key: "trash restore",
    written: "trash restore <id>",
    does: "give back a project of this workspace from the Trash, by its id as `trash` lists it",
    channel: Some(Channel { reaches: REACHES, request: said, answered, refused }),
};

/// The request that gives `id` back: beside whatever is at its place now where `beside` says (a file), and, said
/// in a channel, held to a project of that channel's workspace.
pub fn restore(id: &str, beside: bool, held: Option<&Place<'_>>) -> Request {
    let mut body = json!({ "beside": beside });
    if let Some(place) = held {
        body["only"] = json!({ "kind": "project", "channel": place.channel });
    }
    Request::asking(Verb::Post, format!("/api/trash/{}/restore", crate::segment(id)), Some(body))
}

/// What a restore answered, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restored {
    /// What it was: `project`, `channel`, `record`, ...
    pub kind: String,
    /// What it is called.
    pub called: String,
    /// Where it is now.
    pub at: String,
    /// How many records went with it, where any did.
    pub with: Option<u64>,
    /// Where it is not back where it was, a sentence saying so.
    pub said: Option<String>,
    /// What went with a project that did not come back with it, a sentence each.
    pub left: Vec<String>,
}

impl Restored {
    /// What a restore answered, or why it cannot be read: an answer that is not whole is no answer, and whether
    /// it was given back is then for the Trash to say.
    pub fn read(answer: &Value) -> Result<Restored, String> {
        let restored = &answer["restored"];
        let (Some(kind), Some(at)) = (restored["kind"].as_str(), answer["at"].as_str()) else {
            return Err("what came back is not what a restore answers".into());
        };
        let left = match &answer["left"] {
            Value::Null => Vec::new(),
            Value::Array(all) => all
                .iter()
                .map(|one| one.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
                .ok_or("what did not come back is not said as sentences")?,
            _ => return Err("what did not come back is not said as sentences".into()),
        };
        Ok(Restored {
            kind: kind.to_string(),
            called: restored["called"].as_str().unwrap_or_default().to_string(),
            at: at.to_string(),
            with: restored["with"].as_u64(),
            said: answer["said"].as_str().map(str::to_string),
            left,
        })
    }

    /// As the command line says it, to whoever gave it back.
    pub fn line(&self) -> String {
        let with = match self.with {
            Some(1) => ", with the record that went with it".to_string(),
            Some(with) => format!(", with the {with} records that went with it"),
            None => String::new(),
        };
        let said = self.said.as_deref().map(|said| format!(". {said}")).unwrap_or_default();
        let mut line =
            format!("gave back {} `{}`{with}: it is at `{}`{said}", self.kind, self.called, self.at);
        if !self.left.is_empty() {
            line.push_str("\nnot all that went with it came back:");
            for one in &self.left {
                line.push_str(&format!("\n  {one}"));
            }
        }
        line
    }
}

/// Its request said in a channel: never in a project's own, which gives back no sibling, and with the id held to
/// what an id is made of.
fn said(words: &dyn Words, place: &Place<'_>) -> Result<Request, String> {
    if let Some(project) = place.project {
        return Err(format!(
            "This is the channel of `{project}`, and a project is given back only in a channel of its workspace's \
             own: here I give back no other project."
        ));
    }
    let id = crate::plain(words.word("id"), "an id in the Trash")?;
    Ok(restore(id, false, Some(place)))
}

/// What is said back in the channel: the id that was said and that it was a project, never what the project is
/// called, which not every reader of the channel may read.
fn answered(words: &dyn Words, answer: &Value) -> String {
    let (id, cli) = (words.word("id"), brand::CLI);
    match Restored::read(answer) {
        Ok(back) if back.kind == "project" && back.left.is_empty() => {
            format!("`{id}` is given back: a project of this workspace.")
        }
        Ok(back) if back.kind == "project" => format!(
            "`{id}` is given back, a project of this workspace, but incomplete: {} of what went with it did not \
             come back, as here I give back the project alone. Whoever may unarchives its channels (`{cli} channel \
             unarchive`) and applies what ran for it again (`{cli} apply`).",
            back.left.len()
        ),
        _ => format!(
            "`{id}` was asked back, and what came back could not be read: `{cli} trash` says whether it is there."
        ),
    }
}

/// What is said of a refusal: the route's own words where they say only what whoever asked may not do or cannot
/// see; anything else said for every reader, with where its reason is read.
fn refused(words: &dyn Words, refused: &Refused) -> String {
    let (id, cli) = (words.word("id"), brand::CLI);
    match refused.status {
        400 | 401 | 403 | 404 => refused.said(),
        _ => format!(
            "`{id}` was not given back as things stand: `{cli} trash restore {id}` in a terminal says why."
        ),
    }
}
