//! A page's visuals, as plain values: a short moving picture an agent made
//! of a passage of a topic's page, or a simulation of a section's ideas at
//! work, each an `.html` file of the page's project kept with the page in
//! its `visuals` (which visual is of which words, or of which heading, how
//! it stands, who made it and what it cost). What a page holds of them and
//! what a change of one comes to are decided here, with cases in the
//! kernel's suite; the keeper of topics does what it is told, and the
//! blueprint that asks an agent (`std/visualise`) says how each went.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The field of a topic its visuals are kept in, in the order they were asked for.
pub const VISUALS: &str = "visuals";

/// The folder of a project its visuals are files of.
pub const FOLDER: &str = "visuals";

/// What a visual is of: a passage of the page, or a section's ideas put to work in a simulation.
pub const KINDS: &[&str] = &["passage", "simulation"];

/// How a visual stands: being made, made, or not made (and why).
pub const MAKING: &str = "making";
pub const MADE: &str = "made";
pub const FAILED: &str = "failed";

/// The longest passage kept with a visual, in characters: what is longer is cut, with `…`.
pub const MOST_PASSAGE: usize = 2000;

/// One visual of a page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Visual {
    /// `v1`, `v2`, … in the order they were asked for on the page.
    pub id: String,
    /// `passage` or `simulation`.
    pub kind: String,
    /// The words it is of, as a comment on words keeps them (quoted, with a few either side), where it is of a passage.
    pub on: Option<Value>,
    /// The heading of the section it is of, where it is of one.
    pub heading: String,
    /// The words of the passage or section, as they were.
    pub passage: String,
    /// Its file, from the top of its project.
    pub file: String,
    /// The project it is a file of, and whose agent made it: the page's, or that of the page it is under.
    pub project: String,
    /// The agent asked, by its name; nothing for the project's tutor.
    pub agent: String,
    /// Who asked for it, as an actor.
    pub by: String,
    /// When it was asked for, in milliseconds.
    pub at: i64,
    /// `making`, `made` or `failed`.
    pub status: String,
    /// Why it was not made, where it was not.
    pub why: String,
    /// The agent that made it.
    pub made_by: String,
    /// What its turn cost, where the agent's program says.
    pub cost: Option<f64>,
    /// The changes asked for, where it was made again with some.
    pub asked: String,
    /// What it is to show and why that helps, as the page's writer said in naming its passage, where it did.
    pub shows: String,
}

/// The visuals a topic's `visuals` holds: a record keeps each item of a list as text, so each is a visual as JSON (an
/// object said is read too); anything that is no visual is passed over.
pub fn visuals_of(said: Option<&Value>) -> Vec<Visual> {
    let Some(Value::Array(all)) = said else { return Vec::new() };
    all.iter()
        .filter_map(|one| match one {
            Value::String(text) => serde_json::from_str::<Visual>(text).ok(),
            other => serde_json::from_value::<Visual>(other.clone()).ok(),
        })
        .filter(|one| !one.id.is_empty())
        .collect()
}

/// The visuals of a page as its `visuals` keeps them: each as JSON, in order.
pub fn kept(visuals: &[Visual]) -> Value {
    Value::Array(
        visuals.iter().map(|one| Value::String(serde_json::to_string(one).unwrap_or_default())).collect(),
    )
}

/// The id the next visual of a page is given: one past the greatest it holds. One taken away may be named again; what
/// its turn answers late is not taken for the new one's ([`came_out`] goes by when each was asked for).
pub fn next_id(visuals: &[Visual]) -> String {
    let most =
        visuals.iter().filter_map(|one| one.id.strip_prefix('v')?.parse::<u64>().ok()).max().unwrap_or(0);
    format!("v{}", most + 1)
}

/// A page's title as a file's name: small letters and digits, a `-` between words, at most 40; `page` where nothing is left.
pub fn slug(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= 40 {
            break;
        }
    }
    let slug = slug.trim_end_matches('-').to_string();
    if slug.is_empty() { "page".to_string() } else { slug }
}

/// The file a visual of the page titled so is, by its id: `visuals/<page>-<n>.html`.
pub fn file_of(title: &str, id: &str) -> String {
    format!("{FOLDER}/{}-{}.html", slug(title), id.trim_start_matches('v'))
}

/// A passage held to what is kept of one.
pub fn passage_kept(said: &str) -> String {
    let said = said.trim();
    if said.chars().count() <= MOST_PASSAGE {
        return said.to_string();
    }
    let mut kept: String = said.chars().take(MOST_PASSAGE - 1).collect();
    kept.push('…');
    kept
}

/// What asking for a visual says, checked: its kind, and that it is of some words or some heading.
pub fn asked(kind: &str, passage: &str, heading: &str) -> Result<(), String> {
    if !KINDS.contains(&kind) {
        return Err(format!(
            "a visual is of a `passage` or a `simulation` of a section's ideas, not `{kind}`"
        ));
    }
    if passage.trim().is_empty() && heading.trim().is_empty() {
        return Err("a visual is of some words of the page, or of a section by its heading: say which".into());
    }
    Ok(())
}

/// How a visual being made came out, said by the blueprint that asked the agent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// When the visual it answers was asked for (its `at` then): an answer to an asking since replaced changes nothing.
    pub asked_at: Option<i64>,
    pub status: String,
    pub why: String,
    pub made_by: String,
    pub cost: Option<f64>,
}

/// The visuals of a page once the one `id` came out so: nothing changes where there is no such visual, it is not
/// being made, or it was asked for again since the asking this answers (taken away and another named so, or made
/// again). `None` where nothing changed.
pub fn came_out(visuals: &[Visual], id: &str, outcome: &Outcome) -> Result<Option<Vec<Visual>>, String> {
    if ![MADE, FAILED].contains(&outcome.status.as_str()) {
        return Err(format!("a visual comes out `{MADE}` or `{FAILED}`, not `{}`", outcome.status));
    }
    let Some(at) = visuals.iter().position(|one| one.id == id) else { return Ok(None) };
    if visuals[at].status != MAKING || outcome.asked_at.is_some_and(|asked| asked != visuals[at].at) {
        return Ok(None);
    }
    let mut now = visuals.to_vec();
    let one = &mut now[at];
    one.status = outcome.status.clone();
    one.why = if outcome.status == FAILED { outcome.why.clone() } else { String::new() };
    one.made_by = outcome.made_by.clone();
    one.cost = outcome.cost;
    Ok(Some(now))
}

/// The visuals of a page with the one `id` asked for again (made again, or with the changes `asked`, by `agent`
/// where one is named): being made, as asked now. `None` where there is no such visual, or it is being made already.
pub fn again(
    visuals: &[Visual],
    id: &str,
    asked: &str,
    agent: Option<&str>,
    by: &str,
    at: i64,
) -> Option<Vec<Visual>> {
    let place = visuals.iter().position(|one| one.id == id)?;
    if visuals[place].status == MAKING {
        return None;
    }
    let mut now = visuals.to_vec();
    let one = &mut now[place];
    one.status = MAKING.to_string();
    one.why = String::new();
    one.asked = asked.trim().to_string();
    if let Some(agent) = agent {
        one.agent = agent.to_string();
    }
    one.by = by.to_string();
    one.at = at;
    Some(now)
}

/// Where whether a project's pages are given visuals as they are written is kept: the factory's journal, by project.
pub const WRITTEN: &str = "visuals.written";

/// The most visuals a page is given as it is written, whatever is asked: each is an agent's turn.
pub const MOST_WRITTEN: u32 = 10;

/// Whether a project's pages are given visuals as they are written (an agent that writes one names the passages a
/// moving picture would help most, and each is made), and how many at most a page. On, and three, where it was never
/// set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    pub on: bool,
    pub most: u32,
}

impl Default for Written {
    fn default() -> Self {
        Written { on: true, most: 3 }
    }
}

/// What a project keeps of it, read: as it was never set where it keeps nothing it reads.
pub fn written_of(kept: Option<&Value>) -> Written {
    kept.and_then(|kept| serde_json::from_value(kept.clone()).ok()).unwrap_or_default()
}

/// The setting once `on` and `most` are said of it, each where it is said, checked.
pub fn written_set(now: Written, on: Option<&Value>, most: Option<&Value>) -> Result<Written, String> {
    let on = match on {
        None | Some(Value::Null) => now.on,
        Some(Value::Bool(on)) => *on,
        Some(other) => {
            return Err(format!(
                "`on` is true or false, whether visuals are made as pages are written; not {other}"
            ));
        }
    };
    let most = match most {
        None | Some(Value::Null) => now.most,
        Some(said) => match said.as_u64().filter(|most| *most <= u64::from(MOST_WRITTEN)) {
            Some(most) => most as u32,
            None => {
                return Err(format!(
                    "`most` is how many visuals a page is given at most as it is written, from 0 to {MOST_WRITTEN}; not {said}"
                ));
            }
        },
    };
    Ok(Written { on, most })
}

/// How many passages the writer of a page that has `have` visuals is asked to name: none where it is off, and never
/// past the most.
pub fn to_pick(written: Written, have: usize) -> u32 {
    if !written.on {
        return 0;
    }
    written.most.saturating_sub(u32::try_from(have).unwrap_or(u32::MAX))
}

/// The words of a passage of a page's Markdown as the page reads them: a link its words, the marks of emphasis and of
/// code taken out, spaces made one.
pub fn read_as_shown(passage: &str) -> String {
    let mut shown = String::new();
    let mut rest = passage;
    while let Some(open) = rest.find('[') {
        let linked = rest[open..].find("](").and_then(|middle| {
            let after = open + middle + 2;
            rest[after..].find(')').map(|close| (open + middle, after + close))
        });
        let Some((middle, close)) = linked else { break };
        shown.push_str(&rest[..open]);
        shown.push_str(&rest[open + 1..middle]);
        rest = &rest[close + 1..];
    }
    shown.push_str(rest);
    let unmarked = shown.replace("**", "").replace("__", "").replace('`', "");
    unmarked.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a visual of a passage a page's writer named is about, as a comment on words keeps them: its words as the page
/// reads them, at most what a quote holds; nothing where nothing is left of them.
pub fn anchor_of(passage: &str) -> Option<Value> {
    let quote: String = read_as_shown(passage).chars().take(crate::anchor::MOST_QUOTED).collect();
    let quote = quote.trim().to_string();
    (!quote.is_empty()).then(|| serde_json::json!({ "quote": quote }))
}

/// The heading over the passage that says `words` in a page's Markdown, and the words around it for its agent to read it
/// in (as the client finds them for words chosen, `placeIn`): nothing of either where the page does not say them.
pub fn placed(body: &str, words: &str) -> (String, String) {
    let flat = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let start: String = flat.chars().take(40).collect();
    let Some(at) = body.find(&start).filter(|_| !start.is_empty()) else {
        return (String::new(), String::new());
    };
    let heading = body[..at]
        .lines()
        .rev()
        .find_map(|line| {
            let level = line.chars().take_while(|c| *c == '#').count();
            (1..=6)
                .contains(&level)
                .then(|| line[level..].trim())
                .filter(|said| !said.is_empty() && line[level..].starts_with(' '))
        })
        .unwrap_or_default()
        .to_string();
    let from = body[..at].char_indices().rev().nth(700).map_or(0, |(at, _)| at);
    let boundary = |at: usize| {
        (at.min(body.len())..=body.len()).find(|at| body.is_char_boundary(*at)).unwrap_or(body.len())
    };
    let end = boundary(at + flat.len());
    let to = body[end..].char_indices().nth(700).map_or(body.len(), |(after, _)| end + after);
    (heading, body[from..to].to_string())
}
