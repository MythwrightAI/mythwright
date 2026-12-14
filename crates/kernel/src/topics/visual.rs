//! A page's visuals, as plain values: a short moving picture an agent made
//! of a passage of a topic's page, or a simulation of a section's ideas at
//! work, each an `.html` file of the page's project kept with the page in
//! its `visuals` (which visual is of which words, or of which heading, how
//! it stands, who made it and what it cost). What a page holds of them and
//! what a change of one comes to are decided here, with cases in the
//! kernel's suite; the keeper of topics does what it is told, and the
//! blueprint that asks an agent (`std/visualise`) says how each went.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::tabs::Seen;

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
    /// The reply of its page an agent asked for it in answer to, under which how it came out is said; nothing else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<u64>,
    /// The attachment of its page it is kept as, where the page is of no project and has no folder to keep a file
    /// in (card 870, A2): its id once made. Nothing for one that is a file of a project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached: Option<String>,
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

/// The name a visual of a page of no project is attached to its page under for the asking made at `asked_at`:
/// its file's name with that time, `<page>-<n>@<at>.html` (an attachment keeps a name and no folder), so that each
/// asking has a name of its own and a step asked again after a stop finds what it attached before.
pub fn attached_name(file: &str, asked_at: i64) -> String {
    let file = file.rsplit('/').next().unwrap_or(file);
    match file.strip_suffix(".html") {
        Some(bare) => format!("{bare}@{asked_at}.html"),
        None => format!("{file}@{asked_at}"),
    }
}

/// Whether `name` is what a visual kept as `file` was attached as for an asking before `asked_at`
/// ([`attached_name`]): one made before, which goes to the Trash as it is made again.
pub fn attached_before(file: &str, asked_at: i64, name: &str) -> bool {
    let named = attached_name(file, 0);
    let Some((stem, suffix)) = named.rsplit_once("@0") else { return false };
    let at = name
        .strip_prefix(stem)
        .and_then(|rest| rest.strip_prefix('@'))
        .and_then(|rest| rest.strip_suffix(suffix));
    at.and_then(|at| at.parse::<i64>().ok()).is_some_and(|at| at < asked_at)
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
    /// The attachment it was kept as, where it was made for a page of no project.
    pub attached: Option<String>,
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
    one.why = if outcome.status == FAILED { why_of(&outcome.why) } else { String::new() };
    one.made_by = outcome.made_by.clone();
    one.cost = outcome.cost;
    if outcome.attached.is_some() {
        one.attached = outcome.attached.clone();
    }
    Ok(Some(now))
}

/// Why a visual was not made, as its page says it: the sentence at the bottom of what failed (a run's error says the
/// steps it came up through first, `kernel::why`), its first line alone. What an agent's program says of itself may
/// run on for lines, and the drawer has room for one.
pub fn why_of(failed: &str) -> String {
    let said = crate::why::reason(failed.trim());
    said.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default().to_string()
}

/// What a visual's page says of one whose making was stopped, by whom not known: an instance stopped by its id
/// (`mw stop`), or one that is over with nothing said of why.
pub const STOPPED: &str = "Stopped.";

/// How the instance that was making a visual stands, as the daemon starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker<'a> {
    /// There is none: the daemon stopped between the visual being kept and its blueprint being started.
    None,
    /// It is still doing something, and will say how the visual came out.
    Live,
    /// It is over (failed, stopped or done), with the error it ended with, where it said one.
    Over(Option<&'a str>),
}

/// Why a visual still said to be made is not, as the daemon starts: `None` where its maker is live and will say,
/// otherwise the first line of why its maker ended ([`why_of`]), or [`STOPPED`] where it said nothing.
pub fn left(visual: &Visual, maker: Maker<'_>) -> Option<String> {
    if visual.status != MAKING {
        return None;
    }
    match maker {
        Maker::Live => None,
        Maker::None | Maker::Over(None) => Some(STOPPED.to_string()),
        Maker::Over(Some(error)) => {
            let why = why_of(error);
            Some(if why.is_empty() { STOPPED.to_string() } else { why })
        }
    }
}

/// The key the blueprint making a visual is applied with (`topics::visuals`): one of its own for each asking.
pub fn key_of(topic: &str, visual: &Visual) -> String {
    format!("visual-{topic}-{}-{}", visual.id, visual.at)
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

/// The kind of what a page keeps among its visuals to say, once, why none were picked as it was written ([`unpicked`]):
/// no visual, never made again, and taken away as one is.
pub const PICK: &str = "pick";

/// Why no visuals were picked as a page was written, where its project has the environments `names`, several, and
/// nothing named one: what is applied for it runs under one of them, which only whoever asks can choose.
pub fn unpicked_why(project: &str, names: &[String], page: &str, cli: &str) -> String {
    let first = names.first().map(String::as_str).unwrap_or("dev");
    format!(
        "No visuals were picked as this page was written: {project} runs everything under one of its environments \
         ({}), and none could be chosen by itself. Ask for them under one with `{cli} page visualise {page} --pick \
         --environment {first}`, or turn picking off with `{cli} page visuals {project} off`",
        names.join(", ")
    )
}

/// The visuals of a page with [`unpicked_why`]'s `why` said among them, failed, as of `at` by `by` (the writer `agent`
/// had been asked): `None` where the page says it already, so that a page written again and again says it once.
pub fn unpicked(
    visuals: &[Visual],
    why: &str,
    (by, agent): (&str, &str),
    project: &str,
    at: i64,
) -> Option<Vec<Visual>> {
    if visuals.iter().any(|one| one.kind == PICK && one.status == FAILED && one.why == why) {
        return None;
    }
    let mut now = visuals.to_vec();
    now.push(Visual {
        id: next_id(visuals),
        kind: PICK.to_string(),
        heading: ROW.to_string(),
        project: project.to_string(),
        agent: agent.to_string(),
        by: by.to_string(),
        at,
        status: FAILED.to_string(),
        why: why.to_string(),
        ..Visual::default()
    });
    Some(now)
}

/// Where whether a project's pages are given visuals as they are written was kept before it was a row of the project's
/// settings ([`TABLE`]): the factory's journal, by project. Read once, as the row is first given, and never written.
pub const WRITTEN: &str = "visuals.written";

/// The table of a project's settings that says it, beside its board: one row ([`ROW`]) of whether a page's writer picks
/// passages for visuals as it writes or revises a page (`on`) and how many at most a page (`most`), mirrored in the
/// project's `pages` settings file. A model of its own ([`MODEL`]), so that every door that writes a row checks it.
pub const TABLE: &str = "page-visuals";

/// The model its rows are, by which a value of one is checked ([`fits`]) wherever it is written.
pub const MODEL: &str = "page-visuals";

/// What the setting is called, its table and its one row: what a person finds it by.
pub const ROW: &str = "Visuals picked as a page is written";

/// What is said beneath it wherever it is shown: the most is of what a writer picks by itself, never of what is asked.
pub const NEVER_LIMITED: &str = "Asking for a visual at will is never limited: Visualise, Ask for a simulation, Make \
                                 again and Ask for changes each make one whatever this says.";

/// The most visuals a page is given as it is written, whatever is asked: each is an agent's turn.
pub const MOST_WRITTEN: u32 = 10;

/// Whether a page's writer picks the passages a moving picture would help most as it writes or revises the page, each
/// made a visual, and how many at most a page. On, and three, where it was never set.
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

/// What the journal kept of it before it was a row, read: as it was never set where it kept nothing it reads.
pub fn written_of(kept: Option<&Value>) -> Written {
    kept.and_then(|kept| serde_json::from_value(kept.clone()).ok()).unwrap_or_default()
}

/// A whole number a value says, where it says one: a number written as `3.0` is three.
fn whole(said: &Value) -> Option<u64> {
    said.as_u64().or_else(|| said.as_f64().filter(|n| *n >= 0.0 && n.fract() == 0.0).map(|n| n as u64))
}

/// Its row as the project's settings keep it, read: a cell that says nothing is as it is where it was never set, and
/// a most past what is allowed (written before it was checked) is the most allowed.
pub fn written_of_row(row: &Map<String, Value>) -> Written {
    let usual = Written::default();
    let on = row.get("on").and_then(Value::as_bool).unwrap_or(usual.on);
    let most =
        row.get("most").and_then(whole).map_or(usual.most, |most| most.min(u64::from(MOST_WRITTEN)) as u32);
    Written { on, most }
}

/// The row a project is first given: as the journal kept it for the project before (`kept`), else on and three.
pub fn first_row(kept: Option<&Value>) -> Map<String, Value> {
    let written = written_of(kept);
    let mut row = Map::new();
    row.insert("title".into(), Value::from(ROW));
    row.insert("on".into(), Value::from(written.on));
    row.insert("most".into(), Value::from(written.most));
    row
}

/// The table as a project is given it ([`TABLE`]): declared by the program, changed by whoever may change the project.
pub fn table() -> Value {
    serde_json::json!({
        "name": TABLE,
        "title": ROW,
        "description": "Whether a page's writer picks passages for visuals as it writes or revises it, and how many at \
                        most a page. Asking for a visual at will is never limited.",
        "model": MODEL,
        "takes": "projects:write",
        "beside": "board",
        "fields": {
            "title": { "type": "text", "required": true },
            "on": { "type": "flag" },
            "most": { "type": "number" },
        },
        "views": { TABLE: { "kind": "table" } },
    })
}

/// Whether a cell of its row (`name`), as the row holds it once changed, is what the setting allows: a sentence of
/// what it may be where it is not. Asked at every door that writes a row (`typed::models::PAGE_VISUALS`).
pub fn fits(row: &Map<String, Value>, name: &str) -> Result<(), String> {
    match (name, row.get(name)) {
        (_, None | Some(Value::Null)) => Ok(()),
        ("on", Some(Value::Bool(_))) => Ok(()),
        ("on", Some(other)) => Err(format!(
            "`on` of {ROW:?} is true or false, whether a page's writer picks visuals as it writes; not {other}"
        )),
        ("most", Some(said)) if whole(said).is_some_and(|most| most <= u64::from(MOST_WRITTEN)) => Ok(()),
        ("most", Some(said)) => Err(format!(
            "`most` of {ROW:?} is how many visuals a page's writer picks at most as it writes, from 0 to \
             {MOST_WRITTEN}; not {said}"
        )),
        _ => Ok(()),
    }
}

/// The setting once `on` and `most` are said of it, each where it is said, checked.
pub fn written_set(now: Written, on: Option<&Value>, most: Option<&Value>) -> Result<Written, String> {
    let on = match on {
        None | Some(Value::Null) => now.on,
        Some(Value::Bool(on)) => *on,
        Some(other) => {
            return Err(format!(
                "`on` is true or false, whether a page's writer picks visuals as it writes; not {other}"
            ));
        }
    };
    let most = match most {
        None | Some(Value::Null) => now.most,
        Some(said) => match whole(said).filter(|most| *most <= u64::from(MOST_WRITTEN)) {
            Some(most) => most as u32,
            None => {
                return Err(format!(
                    "`most` is how many visuals a page's writer picks at most as it writes, from 0 to {MOST_WRITTEN}; not {said}"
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

/// The headings of a page's Markdown, each with how great it is (1 to 6) and its words as the page reads them, in
/// order: a line of a block of code that begins with `#` is code, and no heading; a line of a tabs block is the page's
/// words, and a tab's heading is a heading of the page (`paged::topics::tabs`).
pub fn headings(body: &str) -> Vec<(usize, String)> {
    super::tabs::seen(body, usize::MAX)
        .into_iter()
        .filter(|(_, seen)| *seen == Seen::Words)
        .filter_map(|(line, _)| heading_of(line))
        .collect()
}

/// A line of Markdown as the heading it is: how great, and its words as the page reads them.
fn heading_of(line: &str) -> Option<(usize, String)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    let said = line.get(level..)?;
    let words = read_as_shown(said.trim().trim_end_matches('#'));
    ((1..=6).contains(&level) && said.starts_with(' ') && !words.is_empty()).then_some((level, words))
}

/// The section of a page's Markdown under the heading `asked`, whatever its capitals and marks: the heading as the page
/// reads it, and the words under it to the next heading as great, as Simulate on a heading hands a section (the
/// client's `partOf`). A heading in a tabs block (a tab's, or one under it) ends with the block too, at the latest.
/// Nothing where the page has no such heading.
pub fn section(body: &str, asked: &str) -> Option<(String, String)> {
    let wanted = read_as_shown(asked).to_lowercase();
    let mut in_tabs = false;
    // The heading found: how great, its words, whether it is in a tabs block, and the lines under it.
    let mut under: Option<(usize, String, bool, Vec<&str>)> = None;
    for (line, seen) in super::tabs::seen(body, usize::MAX) {
        match seen {
            Seen::TabsOpen => in_tabs = true,
            Seen::TabsClose => {
                in_tabs = false;
                if under.as_ref().is_some_and(|(_, _, tabbed, _)| *tabbed) {
                    break;
                }
            }
            _ => {}
        }
        let heading = heading_of(line).filter(|_| seen == Seen::Words);
        match (&mut under, heading) {
            (Some((level, ..)), Some((next, _))) if next <= *level => break,
            (Some((.., words)), _) => words.push(line),
            (None, Some((level, said))) if said.to_lowercase() == wanted => {
                under = Some((level, said, in_tabs, Vec::new()))
            }
            (None, _) => {}
        }
    }
    under.map(|(_, said, _, words)| (said, words.join("\n").trim().to_string()))
}
