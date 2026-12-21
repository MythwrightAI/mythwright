//! A forum's topics, as plain values: what a topic
//! says of itself, how its title is told from another's, what a change of
//! it comes to, and where a reply goes among the others.
//!
//! A topic is a row of the factory's own table of topics (at
//! `kernel::place::FACTORY`), its body a document kept in the row, and
//! its replies the row's comments, each of which may answer another
//! (`parent`). What is decided of a topic is decided here, with its cases
//! in the kernel's suite, and the keeper of topics (the `topics` crate)
//! does what it is told. What a page's visuals are stays in `kernel`
//! (`kernel::topics::visual`), which says them in the words of a failure
//! and of a comment's anchor that are kernel's.

use serde_json::{Map, Value};

pub mod address;
pub mod branch;
pub mod cover;
pub mod decide;
pub mod held;
pub mod laid;
pub mod libraries;
pub mod linked;
pub mod page;
pub mod styled;
pub mod tabled;
pub mod tabs;
pub mod tree;

pub use cover::{COVER, COVER_POSITION, Cover, cover_of, cover_said};
pub use linked::{LINKED, Link, Linking, PLAIN, address_of, link_of, linking_of, links_in, links_to};
pub use tree::{Landing, Line, PARENT, Refused, Tree, between, landing};

/// The table every topic is a row of, at the factory's own place.
pub const TOPICS: &str = "topics";
/// The table of the categories a topic is filed under.
pub const CATEGORIES: &str = "categories";
/// The model a topic's table is, which the daemon reads by name.
pub const MODEL: &str = "topic";

/// Where a topic stands, in the order they are offered: `open` until it
/// is answered or closed, and `standing` for one that is never answered
/// but kept up to date. A topic may stand nowhere: one that is no question
/// (a wiki's page, a thread that gathers what is known) has no status, and
/// is made so where nothing is said.
pub const STATUSES: &[&str] = &["open", "answered", "closed", "standing"];
/// Where a topic stands once it is a question again: what taking its
/// answer back leaves it.
pub const OPEN: &str = "open";
/// What a topic may be made as, beside no status: what needs nothing
/// done to it first.
pub const MADE_AS: &[&str] = &["open", "standing"];

/// The fields whose change is a revision of a topic: what it says.
pub const REVISED: &[&str] = &["title", "body", "summary"];

/// How the keeper of topics' own tables are made, a step at a time (its
/// list, migrated as `topics`): steps are only ever added at the end. Here,
/// as plain values, so that what a copy of the factory knows of them
/// (`folders::studio_copy::KNOWS`) is said below the keeper.
pub const STEPS: &[&str] = &[
    "
    -- Each revision of a topic, whole: what it said, who said it and
    -- through what. The first is the topic as it was made.
    CREATE TABLE topic_revisions (
        topic TEXT NOT NULL,
        nth INTEGER NOT NULL,
        title TEXT NOT NULL,
        body TEXT NOT NULL,
        summary TEXT NOT NULL,
        by TEXT,
        through TEXT,
        at INTEGER NOT NULL,
        PRIMARY KEY (topic, nth)
    ) WITHOUT ROWID;
",
    "
    -- The sitting a revision was written in, where its page said one: what
    -- is saved again in the same sitting is kept in the same revision.
    ALTER TABLE topic_revisions ADD COLUMN sitting TEXT;
",
    "
    -- A project's design, written by several (D8, `design::history`), kept
    -- beside a page's revisions as they are: each change of a design file
    -- saved through the factory, whole (nothing where it was taken away),
    -- who saved it and through what; one person's run of saves of a file
    -- close together is one.
    CREATE TABLE design_revisions (
        project TEXT NOT NULL,
        nth INTEGER NOT NULL,
        path TEXT NOT NULL,
        text TEXT,
        by TEXT,
        through TEXT,
        at INTEGER NOT NULL,
        began INTEGER NOT NULL,
        PRIMARY KEY (project, nth)
    ) WITHOUT ROWID;
    -- A design named as a version: every file of it, whole, as it was then.
    CREATE TABLE design_versions (
        project TEXT NOT NULL,
        name TEXT NOT NULL,
        nth INTEGER NOT NULL,
        files TEXT NOT NULL,
        by TEXT,
        at INTEGER NOT NULL,
        restored TEXT,
        PRIMARY KEY (project, name)
    ) WITHOUT ROWID;
",
    "
    -- Topics became pages (card 733), whose discussion (replies, an answer,
    -- a status, followers) is a part a page has or is without: every topic
    -- there was had one, and its row says so.
    UPDATE records SET data = json_set(data, '$.discussion', json('true'))
     WHERE project = '@' AND collection = 'topics' AND json_extract(data, '$.discussion') IS NULL;
",
    "
    -- Each answer to a page's `decide` block (card 1237, `topics::decided`):
    -- a choice, a comment or both, who gave it and when, by the block's id.
    -- The last choice of a block is its answer, and every row its history;
    -- nothing of it is written into the page.
    CREATE TABLE topic_decided (
        topic TEXT NOT NULL,
        block TEXT NOT NULL,
        nth INTEGER NOT NULL,
        question TEXT NOT NULL,
        choice TEXT,
        comment TEXT,
        by TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (topic, block, nth)
    ) WITHOUT ROWID;
",
    "
    -- The branch a revision of a page was chosen from (card 1221, P7:
    -- `branch`): its id, and its name as it was then, so that the page's
    -- history names it after the branch is gone.
    ALTER TABLE topic_revisions ADD COLUMN branch TEXT;
    ALTER TABLE topic_revisions ADD COLUMN branch_name TEXT;
",
];

/// How long a sitting at a topic's page lasts with nothing saved in it:
/// what is saved after so long is a revision of its own.
pub const SITTING_MS: i64 = 10 * 60 * 1000;
/// The most characters the name a page gives its sitting holds.
pub const MOST_SITTING: usize = 64;

/// The sitting a save of a topic's page says it is part of: nothing where
/// it says none, or why what it says is none. A page names each sitting
/// itself, afresh each time it is opened or left (the classic client's `src/topicsaving.ts`).
pub fn sitting_said(value: Option<&Value>) -> Result<Option<String>, String> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(name))
            if !name.is_empty()
                && name.len() <= MOST_SITTING
                && name.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-') =>
        {
            Ok(Some(name.clone()))
        }
        Some(other) => Err(format!(
            "`sitting` names the sitting a save is part of, in letters, digits and dashes, {MOST_SITTING} at most; \
             it is {other}"
        )),
    }
}

/// A topic's latest revision, as a save asks of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Latest {
    pub nth: i64,
    pub by: Option<String>,
    pub sitting: Option<String>,
    pub at: i64,
}

/// Whether what `by` saves at `at` in `sitting` is kept in the topic's
/// latest revision rather than a new one: that revision was written in the
/// same sitting by the same somebody, no more than [`SITTING_MS`] before,
/// and is not the topic as it was made, which stays as it was.
pub fn folds(latest: Option<&Latest>, sitting: Option<&str>, by: Option<&str>, at: i64) -> bool {
    let (Some(latest), Some(sitting), Some(by)) = (latest, sitting, by) else { return false };
    latest.nth > 1
        && latest.sitting.as_deref() == Some(sitting)
        && latest.by.as_deref() == Some(by)
        && (0..=SITTING_MS).contains(&(at - latest.at))
}

/// How deep replies nest: a reply to one this deep is put beside it.
pub const DEPTH: usize = 8;

/// The most characters a topic's body or summary holds.
pub const MOST_DOCUMENT: usize = 512 * 1024;
/// The most characters a topic's title holds.
pub const MOST_TITLE: usize = 200;

/// The field of a topic that holds its icon: what stands before its title
/// wherever it is named.
pub const ICON: &str = "icon";
/// The most characters an icon written as emoji holds: a few joined
/// together (a family, a flag with its marks) and no more.
pub const MOST_EMOJI: usize = 16;
/// The most characters the name of an icon of the client's set holds.
pub const MOST_ICON_NAME: usize = 64;

/// The colours an icon of the client's set may be drawn in, by name: the
/// theme's, as a board's kinds are drawn in them. Without one it is drawn
/// in the colour of the text.
pub const ICON_COLOURS: &[&str] =
    &["grey", "accent", "amber", "green", "blue", "red", "purple", "rose", "olive"];

/// What a topic's icon is to be, of what was said (`page icon`): nothing
/// for `none` or nothing said, the plain page's; the name of an icon of
/// the client's set, in small letters and dashes (`book-open`), with one
/// of [`ICON_COLOURS`] after a colon where it is drawn in that
/// (`book-open:blue`, the colour said in any capitals); or an emoji, which
/// has no letter, digit or space of plain text in it, and is drawn in its
/// own colours. The daemon keeps a name without knowing the set: the
/// client draws one it has no drawing of as the plain page's, as it does
/// anything else.
pub fn icon_said(said: &str) -> Result<Option<String>, String> {
    let said = said.trim();
    if said.is_empty() || said.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    let (name, colour) = match said.split_once(':') {
        Some((name, colour)) => (name, Some(colour.to_ascii_lowercase())),
        None => (said, None),
    };
    let named = name.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-');
    if let Some(colour) = &colour
        && named
        && !ICON_COLOURS.contains(&colour.as_str())
    {
        return Err(format!(
            "an icon is drawn in the colour of the text, or in one of the theme's: {}; not `{colour}`",
            ICON_COLOURS.join(", ")
        ));
    }
    if named {
        let name = name.to_ascii_lowercase();
        let parts_said = name.split('-').all(|part| !part.is_empty());
        if parts_said && name.len() <= MOST_ICON_NAME {
            return Ok(Some(match colour {
                Some(colour) => format!("{name}:{colour}"),
                None => name,
            }));
        }
    } else if colour.is_none()
        && !said.chars().any(|letter| letter.is_ascii() || letter.is_whitespace())
        && said.chars().count() <= MOST_EMOJI
    {
        return Ok(Some(said.to_string()));
    }
    Err(format!(
        "an icon is one emoji, or the name of an icon of the client's set in small letters and dashes \
         (`book-open`, or `book-open:blue` in a colour of the theme's), or `none` for the plain page's; \
         `{said}` is neither"
    ))
}

/// A title as it is told from another: its words with the spaces between
/// them folded and their capitals taken away, so that two topics are not
/// called the same by a capital or a space.
pub fn title_key(title: &str) -> String {
    title.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// A title as it is written, or why it cannot be one.
pub fn titled(title: &str) -> Result<String, String> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        return Err("a topic is called something: its title is words".to_string());
    }
    if title.chars().count() > MOST_TITLE {
        return Err(format!("a topic's title is {MOST_TITLE} characters at most"));
    }
    Ok(title)
}

/// Whether a topic's change is a revision: its title, body or summary
/// is another than it was. A topic made is its first revision.
pub fn revised(before: Option<&Map<String, Value>>, after: &Map<String, Value>) -> bool {
    let Some(before) = before else { return true };
    REVISED.iter().any(|field| said(before.get(*field)) != said(after.get(*field)))
}

/// What a field says, nothing and empty words being the same.
fn said(value: Option<&Value>) -> &str {
    value.and_then(Value::as_str).unwrap_or_default()
}

/// Where a page stands as its row says: nothing where it says nothing, a
/// page that is not tracked as a question, and nothing where its
/// discussion is off, since how a question stands is its discussion's.
pub fn status_of(data: &Map<String, Value>) -> Option<&str> {
    stated(data).filter(|_| discussion_of(data))
}

/// The status a page's row keeps, whether its discussion is on or not.
fn stated(data: &Map<String, Value>) -> Option<&str> {
    Some(said(data.get("status"))).filter(|status| !status.is_empty())
}

/// The field of a page that says whether it has a discussion: replies,
/// an answer, a status and followers.
pub const DISCUSSION: &str = "discussion";

/// Whether a page's discussion is on, as its row says: on unless it says
/// `false`, so that a topic of a program from before, or one given back
/// from the Trash as it was then, has the discussion it always had. A cell
/// read by the database alone says `false` as 0 (`Collections::cells`).
pub fn discussion_of(data: &Map<String, Value>) -> bool {
    !matches!(data.get(DISCUSSION), Some(Value::Bool(false)))
        && data.get(DISCUSSION).and_then(Value::as_i64) != Some(0)
}

/// What is said where something of a page's discussion (a reply, its
/// answer, following it) is asked of a page whose discussion is off.
pub fn no_discussion(cli: &str, title: &str, id: &str) -> String {
    format!(
        "`{title}` has no discussion, so nothing is said, answered or followed there: switch it on in the page's \
         Details, or with `{cli} page discussion {id} on`"
    )
}

/// What is said of a page whose discussion was switched on or off: the
/// event's topic, or nothing where it is as it was.
pub fn discussion_said(
    before: Option<&Map<String, Value>>,
    after: &Map<String, Value>,
) -> Option<&'static str> {
    let now = discussion_of(after);
    let switched = before.map(discussion_of).is_some_and(|was| was != now);
    switched.then_some(if now { "topic.discussion.on" } else { "topic.discussion.off" })
}

/// The status a topic is made with, of what was said: none where nothing
/// was, or why it cannot be made so.
pub fn made_status(said: Option<&str>) -> Result<Option<&'static str>, String> {
    let said = said.map(str::trim).unwrap_or_default();
    if said.is_empty() {
        return Ok(None);
    }
    if let Some(status) = MADE_AS.iter().find(|status| **status == said) {
        return Ok(Some(*status));
    }
    let answered = if said == "answered" {
        " A topic is answered by marking one of its replies as the answer, once it has one."
    } else {
        ""
    };
    Err(format!(
        "a topic is made `open` or `standing`, or with no status where nothing is said, and not `{said}`.{answered}"
    ))
}

/// What is said where a topic that is not tracked as a question is to be
/// answered, or its answer taken back: what makes it one, with the
/// command line called `cli`.
pub fn not_a_question(cli: &str, title: &str, id: &str) -> String {
    format!(
        "`{title}` is not tracked as a question, so no reply answers it: give it a status first, with \
         `{cli} record set {id} status=open` or the status at the head of its page"
    )
}

/// What is said of a topic whose status came to another: the event's
/// topic, or nothing where it stands where it stood. A topic made with no
/// status says nothing of it; one made with a status, or given one, says
/// what it came to; one whose status is taken away is `topic.untracked`.
pub fn status_said(before: Option<&Map<String, Value>>, after: &Map<String, Value>) -> Option<&'static str> {
    let now = stated(after);
    let was = before.map(stated);
    if was == Some(now) || (was.is_none() && now.is_none()) {
        return None;
    }
    Some(match now {
        None => "topic.untracked",
        Some("answered") => "topic.answered",
        Some("closed") => "topic.closed",
        Some("standing") => "topic.standing",
        Some(_) => "topic.opened",
    })
}

/// Whether whoever follows a page is told of an event of it (`topic` and
/// what it carries, `data`), where the page is `under` another now: a
/// reply on it, a change of what it says or of how it stands, and its
/// being put somewhere else, under another page or at the top
/// (`topic.moved` with another page above it than before), or, for a
/// wiki, in another workspace or project (`topic.placed` of a page that
/// is under none). A page put in another order among the pages beside
/// it, and one carried along with the page above it, is where it was in
/// its wiki, and tells nobody; nor does anything else of it. A page cut
/// loose from the page above it as it is put with another owner says both
/// in one write, its `topic.moved` with `placed`: that one tells nobody,
/// so that its followers are told once, by its `topic.placed` (card 905).
pub fn tells_followers(topic: &str, data: &Value, under: bool) -> bool {
    fn parent(data: Option<&Value>) -> Option<&str> {
        data.and_then(|data| data.get(PARENT)).and_then(Value::as_str).filter(|said| !said.is_empty())
    }
    match topic {
        "record.commented"
        | "topic.revised"
        | "topic.answered"
        | "topic.closed"
        | "topic.opened"
        | "topic.standing"
        | "topic.untracked"
        | "topic.discussion.on"
        | "topic.discussion.off" => true,
        "topic.moved" => {
            parent(Some(data)) != parent(data.get("was")) && data.get("placed") != Some(&Value::Bool(true))
        }
        "topic.placed" => !under,
        // A sub-page's block taken out of the body above it, or put back: the page's own arranging (card 905, B1).
        "topic.unplaced" => false,
        _ => false,
    }
}

/// Who of those who follow a page now (`now`) followed it as one of its
/// changes was made, of whoever began or stopped following it since, each
/// as it was said, in the order it was (`since`: who, and whether they
/// follow it from then on): somebody whose first word since was that they
/// began did not follow it then. Who stopped is not among `now`, and is
/// told nothing more of it.
pub fn followed_then(now: &[String], since: &[(String, bool)]) -> Vec<String> {
    let began = |who: &String| since.iter().find(|(one, _)| one == who).is_some_and(|(_, follows)| *follows);
    now.iter().filter(|who| !began(who)).cloned().collect()
}

/// What a change of a page a follower is told of did, in a few words, as
/// their line of the page says it: nothing for a reply, whose own words
/// say it, nor for anything a follower is not told of.
pub fn change_said(topic: &str) -> Option<&'static str> {
    Some(match topic {
        "topic.revised" => "Revised the page",
        "topic.answered" => "Marked it answered",
        "topic.closed" => "Closed it",
        // Said both of a topic opened again and of one first tracked as a question.
        "topic.opened" => "Marked it open",
        "topic.standing" => "Marked it standing",
        "topic.untracked" => "Removed its status",
        "topic.discussion.on" => "Switched its discussion on",
        "topic.discussion.off" => "Switched its discussion off",
        "topic.moved" | "topic.placed" => "Moved it",
        _ => return None,
    })
}

/// Which reply a new one is put under, of the chain from the top of its
/// chain down to the reply it answers (`chain`, the top first): that one
/// where the new reply is no deeper than [`DEPTH`], and otherwise the one
/// at the depth before the last, so that it stands beside the reply it
/// answers at the deepest there is. Nothing where it answers none.
pub fn placed_under(chain: &[u64]) -> Option<u64> {
    if chain.len() < DEPTH { chain.last().copied() } else { chain.get(DEPTH - 2).copied() }
}

/// The chain from the top down to `reply`, of the replies of one topic
/// (each its number and the reply it answers): the top first, `reply`
/// last; nothing where `reply` is none of them. A reply that answers one
/// that is not there is at the top of its chain.
pub fn chain(replies: &[(u64, Option<u64>)], reply: u64) -> Vec<u64> {
    let parent_of = |seq: u64| replies.iter().find(|(one, _)| *one == seq).map(|(_, parent)| *parent);
    let mut chain = Vec::new();
    let mut at = Some(reply);
    while let Some(seq) = at {
        if chain.contains(&seq) || chain.len() > replies.len() {
            break;
        }
        match parent_of(seq) {
            Some(parent) => {
                chain.push(seq);
                at = parent;
            }
            None => break,
        }
    }
    chain.reverse();
    chain
}

/// Where a topic is: a workspace's own, or a project's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Workspace(String),
    Project(String),
}

impl Place {
    /// The place a topic's row says: exactly one of `workspace` and
    /// `project`, and nothing where it says neither or both.
    pub fn of(data: &Map<String, Value>) -> Option<Place> {
        match (said(data.get("workspace")), said(data.get("project"))) {
            (workspace, "") if !workspace.is_empty() => Some(Place::Workspace(workspace.to_string())),
            ("", project) if !project.is_empty() => Some(Place::Project(project.to_string())),
            _ => None,
        }
    }

    /// The two cells of a row that say it, as they are written.
    pub fn cells(&self) -> (Value, Value) {
        match self {
            Place::Workspace(id) => (Value::String(id.clone()), Value::Null),
            Place::Project(id) => (Value::Null, Value::String(id.clone())),
        }
    }

    /// The project it is, where it is a project's.
    pub fn project(&self) -> Option<&str> {
        match self {
            Place::Project(id) => Some(id),
            Place::Workspace(_) => None,
        }
    }
}

/// Whether a field of a topic holds what it may beyond what its kind takes: its cover ([`cover::fits`]) and its page
/// settings ([`page::fits`]), asked by every door that writes a record.
pub fn fits(data: &serde_json::Map<String, serde_json::Value>, name: &str) -> Result<(), String> {
    cover::fits(data, name)?;
    page::fits(data, name)
}

/// The field of a topic that says it is a project's part's row, by the kind of part (card 905, B3; `typed::parts`):
/// set by the keeper alone, and holding the row.
pub const HOME: &str = "home";

/// Where which part each part's row is, is kept, in the factory's small state: one value per project, from each
/// part's key to its row's id. Read by the keeper alone, and handed out by no route.
pub const PARTS: &str = "pages.parts";

/// The kind of part a row of the topics table is, where it is one.
pub fn home_of(data: &Map<String, Value>) -> Option<&str> {
    data.get(HOME).and_then(Value::as_str).filter(|said| !said.is_empty())
}

/// What a change of a page's sub-pages leaves for the keeper of their places to do (card 905, B1), in the factory's
/// small state: one value per page, by its id, until the keeper has done it.
pub const PLACING: &str = "pages.placing";

/// That every page's sub-pages were given a block as B1 came, once, with the version of what did it: kept, so that it
/// is never done again, in a copy of the factory too.
pub const BLOCKED: &str = "pages.blocked";

/// The field of a page that says its block was taken out of the body of the page it is under, and by whom (an actor,
/// or [`UNPLACED_BY_NOBODY`]): written by the keeper alone, and cleared by the note's × or a block typed back.
pub const UNPLACED: &str = "unplaced";

/// What [`UNPLACED`] holds where who took the block out is not known (a stop in between).
pub const UNPLACED_BY_NOBODY: &str = "-";
