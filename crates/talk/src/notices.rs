//! What reaches somebody's inbox as news, and who says so: the kinds of
//! notice, and each person's and each project's choice of them.
//!
//! **A notice** is a line of a box ([`crate::inbox`]) said from an event:
//! news, one short line, which asks nothing of whoever reads it ("Ada
//! added “Write the README” to the shop board"). It is in the inbox beside
//! what waits on its owner (an approval, a review asked of them, a
//! question put to them), read, put away and saved as any line, and
//! counted with them (card 1307, the owner: "just ditch notifications,
//! just make the inbox be the primary notification center"). Before that
//! a person's news was a shelf of its own, the bell (card 741); what it
//! kept was carried into the inbox by a step of its own ([`INBOXED`]). An
//! agent is told no notice: what is addressed to it waits on it.
//!
//! **A kind** of notice is a row of `notice_kinds`, the factory's own: the
//! event it is said from (its topic), which of those it is said of (`fits`:
//! `field=value|value`, each of what the event carries), whom it is told
//! (`whom`: [`WHOM`]), its words (`says`: what the event carries, as
//! `{field}`, with `{who}` for whoever did it and `{project}` for what the
//! project is called; nothing, the event's own description), what it opens
//! (`opens`: [`OPENS`], each `what:field`, the first the event carries) and
//! whether whoever did it is told too (`own`: of what comes out of
//! something, a deployment, a train, not of what somebody does). Each is
//! checked against the event's description as it is said
//! ([`checked`]), so a new event is given a notice by a row alone: nothing
//! is written for it in code. The kinds that ship are written as the
//! factory opens, and again as they change, until somebody changes one
//! (`by` is then who did); one of them is turned off, never taken away.
//! So a factory whose kinds were written as they shipped before is
//! carried to what ships now as it opens (the work's news off until
//! chosen, since card 760), and a kind a person changed, and every
//! person's and project's choice, stays as they said. A
//! kind with no event is whether a person is told the inbox's own lines
//! of news at all (`named`, `replied`, `followed`, `following`), whose
//! choices are kept here too.
//!
//! **The factory's own lines** ([`OWN`]) are kinds with no event too: what
//! the daemon tells somebody by itself, in words of its own (a program
//! ended for lack of memory, the factory's conductor failed, runs deleted
//! in the night). Each such telling names its kind
//! (`crate::telling::Telling::kind`), and is told whoever it is told as it
//! ships (the factory's owner, mostly) or, where its `whom` names
//! somebody, a person or an agent, them in their place; a person, or the
//! kind, turned off, it is told nobody. So nothing the daemon says by
//! itself is without a switch (the API suite's `ownlines.rs` reads the
//! sources for every line there is).
//!
//! **A choice** is a row of `notice_choices`: of a kind, told or not, for
//! one person (`who`, everywhere or in one project), or for everybody of a
//! project (`who` empty), said by whoever manages it. What stands for
//! somebody is their own for the project, else their own, else the
//! project's, else the kind's ([`chosen`]). Every change of a kind or a
//! choice is one write with what is said of it (`inbox.kind`,
//! `inbox.chosen`), heard as the box is, a person's own choice by them
//! alone.

use behaviour::EventSpec;
use journal::{Writing, optional};
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::channels::Channels;

/// The step of the inbox's tables that made notices: a line on the bell,
/// with the project it is of and what reading it takes, and the kinds and
/// choices. Fifth of `crate::inbox::SCHEMA`.
pub(crate) const STEP: &str = "
    ALTER TABLE inbox ADD COLUMN bell INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE inbox ADD COLUMN project TEXT;
    ALTER TABLE inbox ADD COLUMN takes TEXT;
    ALTER TABLE inbox ADD COLUMN hears TEXT;
    CREATE INDEX inbox_bell ON inbox (owner, bell, raised) WHERE away IS NULL;
    CREATE TABLE notice_kinds (
        kind TEXT PRIMARY KEY,
        label TEXT NOT NULL,
        topic TEXT NOT NULL,
        fits TEXT NOT NULL,
        whom TEXT NOT NULL,
        says TEXT NOT NULL,
        opens TEXT NOT NULL,
        own INTEGER NOT NULL,
        told INTEGER NOT NULL,
        shipped INTEGER NOT NULL,
        by TEXT NOT NULL,
        changed INTEGER NOT NULL
    ) WITHOUT ROWID;
    CREATE TABLE notice_choices (
        who TEXT NOT NULL,
        project TEXT NOT NULL,
        kind TEXT NOT NULL,
        told INTEGER NOT NULL,
        by TEXT NOT NULL,
        changed INTEGER NOT NULL,
        PRIMARY KEY (who, project, kind)
    ) WITHOUT ROWID;
";

/// The step that carried the bell's lines into the inbox (card 1307): each
/// is a line of the inbox from then, read or unread, put away or not, as it
/// was, and nothing else of it changes; the index the bell was read by goes.
/// The column stays, 0 for every line: nothing reads it. Last of
/// `crate::inbox::SCHEMA`.
pub(crate) const INBOXED: &str = "
    UPDATE inbox SET bell = 0 WHERE bell <> 0;
    DROP INDEX inbox_bell;
";

/// Whom a kind may be told to: `members`, whoever is in a channel of the
/// project the event is of (a person; whoever works there); `followers`,
/// whoever follows that project; `named`, whoever what the event carries
/// as `body` names with `@`; `everybody`, every person of the factory
/// (each, as with every kind, only where they may hear the event).
pub const WHOM: &[&str] = &["members", "followers", "named", "everybody"];
/// What a notice may open, by what the event carries: a card, a row of a
/// table, a page, a run, a project, a project's environment, a channel,
/// the notes of the releases.
pub const OPENS: &[&str] = &[
    "card",
    "record",
    "page",
    "run",
    "project",
    "environment",
    "channel",
    "releases",
    "part",
    "package",
    "turn",
    "agent",
    "process",
];
/// The words a notice may say beside what the event carries.
pub const GIVEN: &[&str] = &["who", "project"];
/// The kinds with no event: the inbox's own lines that are news, which a
/// person may choose not to be told.
pub const LINES: &[&str] = &["named", REPLIED, "followed", "following"];
/// The kind of a line of something said that replies to what its owner
/// said, naming them not (card 1169): told unless they turn it off.
pub const REPLIED: &str = crate::inbox::REPLIED;
/// The kinds with no event that are the factory's own lines: what the
/// daemon tells somebody by itself, each telling naming its kind
/// (`crate::telling::Telling::kind`). One is told or not, called what it
/// is called, and told to whom its `whom` names (each `user:<id>` or
/// `agent:<name>`) in place of whoever it is told as it ships.
pub const OWN: &[&str] = &[
    "memory.ended",
    "conductor.failed",
    "process.failed",
    "runs.deleting",
    "runs.deleted",
    "runs.packed",
    "workspace.offered",
    "blueprint.refused",
    "agents.waiting",
    "fleet.mended",
    "update.left",
];
/// What changing the kinds takes, and a project's choices.
pub const KINDS: &str = "admin";
pub const PROJECT: &str = "projects:write";

/// One kind of notice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NoticeKind {
    pub kind: String,
    /// What Settings calls it: "A card is added to a board".
    pub label: String,
    /// The event it is said from; nothing for a kind of the inbox's own lines.
    pub topic: String,
    pub fits: String,
    pub whom: Vec<String>,
    pub says: String,
    pub opens: String,
    pub own: bool,
    /// Whether it is told where nobody chose otherwise.
    pub told: bool,
    pub shipped: bool,
    /// Who changed it last; nothing for one as it ships.
    pub by: String,
    pub changed: i64,
}

/// A kind as somebody asks for it to be: what they leave out is as it is.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct KindAsked {
    pub label: Option<String>,
    pub topic: Option<String>,
    pub fits: Option<String>,
    pub whom: Option<Vec<String>>,
    pub says: Option<String>,
    pub opens: Option<String>,
    pub own: Option<bool>,
    pub told: Option<bool>,
}

fn ships(kind: &str, label: &str, topic: &str, fits: &str, says: &str, opens: &str, own: bool) -> NoticeKind {
    NoticeKind {
        kind: kind.into(),
        label: label.into(),
        topic: topic.into(),
        fits: fits.into(),
        whom: if topic.is_empty() { Vec::new() } else { vec!["members".into()] },
        says: says.into(),
        opens: opens.into(),
        own,
        told: true,
        shipped: true,
        by: String::new(),
        changed: 0,
    }
}

/// A kind of the work's news, told only to whoever turns it on:
/// told of every card that moved, an inbox fills past reading (the
/// owner's word, card 760: 26 overnight was too many).
fn chosen_only(kind: NoticeKind) -> NoticeKind {
    NoticeKind { told: false, ..kind }
}

/// A kind of the factory's own news, told to every person who may hear
/// its event: there is no project to be a member of.
fn to_everybody(kind: NoticeKind) -> NoticeKind {
    NoticeKind { whom: vec!["everybody".into()], ..kind }
}

/// A kind of the factory's own lines ([`OWN`]): no event, and nobody named
/// in place of whoever it is told as it ships.
fn said_alone(kind: &str, label: &str) -> NoticeKind {
    ships(kind, label, "", "", "", "", false)
}

/// The kinds that ship. What is told unless somebody says otherwise is the
/// factory's own news (a new version running, a part of its own that
/// waits on a word or could not be used, a package that could not be
/// read), a deployment that failed, what the daemon tells by itself
/// ([`OWN`]), and a message that names you; the work's news (cards,
/// trains, deployments ready, what one follows) is told whoever turns it
/// on.
pub fn shipped() -> Vec<NoticeKind> {
    vec![
        chosen_only(ships(
            "card.added",
            "A card is added to a board",
            "board.item.created",
            "",
            "{who} added “{title}” to the {project} board",
            "card:id",
            false,
        )),
        chosen_only(ships(
            "card.review",
            "A card comes to Review",
            "board.item.moved",
            "to=review",
            "{who} moved “{title}” to Review",
            "card:id",
            false,
        )),
        chosen_only(ships(
            "card.done",
            "A card is done",
            "board.item.moved",
            "to=done",
            "{who} moved “{title}” to Done",
            "card:id",
            false,
        )),
        chosen_only(ships(
            "deploy.ready",
            "A deployment is ready",
            "project.environment.ready",
            "",
            "{environment} of {project} is ready, from {branch}",
            "run:run|environment:environment",
            true,
        )),
        ships(
            "deploy.failed",
            "A deployment failed",
            "project.environment.failed",
            "",
            "Deploying {environment} of {project} failed",
            "run:run|environment:environment",
            true,
        ),
        chosen_only(ships(
            "train.landed",
            "A merge train lands a card",
            "train.landed",
            "",
            "{card} landed on {into} in {project}",
            "card:card",
            true,
        )),
        to_everybody(ships(
            "factory.upgraded",
            "A new version of the program is running",
            "system.upgraded",
            "",
            "This factory runs {version} now, after {was}: see what is new",
            "releases:version",
            true,
        )),
        to_everybody(ships(
            "parts.waiting",
            "A new version of a part you changed waits on your word",
            "part.waiting",
            "",
            "A new version of {path} ships, and it was changed here: it waits on your word",
            "card:card",
            true,
        )),
        to_everybody(ships(
            "parts.refused",
            "A part of the factory’s own could not be used",
            "part.refused",
            "",
            "{path} could not be used as it is, and what ran before runs still: {why}",
            "part:path",
            true,
        )),
        to_everybody(ships(
            "package.broken",
            "A package could not be read",
            "package.broken",
            "",
            "A package could not be read: {problem}",
            "package:package",
            true,
        )),
        // Of who opens what (decision 0012, PM8): told to whoever manages the factory, who alone hears it, once they
        // turn it on, as the work's news is.
        chosen_only(to_everybody(ships(
            "process.unopened",
            "A process’s applier no longer opens its project",
            "instance.unopened",
            "",
            "A process of {project} acts there no more as {applier}, who no longer opens it: apply it again as somebody who does",
            "project:project",
            true,
        ))),
        // The factory's own lines ([`OWN`]): told unless somebody turns one off.
        said_alone("memory.ended", "A program was ended for lack of memory"),
        said_alone("conductor.failed", "The factory’s conductor failed"),
        said_alone("process.failed", "A process you applied failed"),
        said_alone("runs.deleting", "Runs past the days they are kept will be deleted"),
        said_alone("runs.deleted", "Runs past the days they are kept were deleted in the night"),
        said_alone("runs.packed", "The factory’s runs were packed for the first time"),
        said_alone("workspace.offered", "The factory’s own workspace is offered"),
        said_alone("blueprint.refused", "A project’s own blueprint could not be loaded"),
        said_alone("agents.waiting", "Agents answering each other wait for a person"),
        said_alone("fleet.mended", "A fleet that lost a part of its own was set up again"),
        said_alone("update.left", "An update left something for the factory’s owner to look at"),
        ships("named", "Somebody names you in a channel", "", "", "", "", false),
        ships(REPLIED, "Somebody replies to what you said", "", "", "", "", false),
        chosen_only(ships("followed", "A page you follow changes", "", "", "", "", false)),
        chosen_only(ships("following", "Something else you follow changes", "", "", "", "", false)),
    ]
}

const KIND: &str = "kind, label, topic, fits, whom, says, opens, own, told, shipped, by, changed";

fn read_kind(row: &rusqlite::Row<'_>) -> rusqlite::Result<NoticeKind> {
    let whom: String = row.get(4)?;
    Ok(NoticeKind {
        kind: row.get(0)?,
        label: row.get(1)?,
        topic: row.get(2)?,
        fits: row.get(3)?,
        whom: whom.split(',').filter(|one| !one.is_empty()).map(str::to_string).collect(),
        says: row.get(5)?,
        opens: row.get(6)?,
        own: row.get(7)?,
        told: row.get(8)?,
        shipped: row.get(9)?,
        by: row.get(10)?,
        changed: row.get(11)?,
    })
}

fn write_kind(connection: &rusqlite::Connection, kind: &NoticeKind) -> rusqlite::Result<()> {
    connection.execute(
        &format!("INSERT OR REPLACE INTO notice_kinds ({KIND}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)"),
        params![
            kind.kind,
            kind.label,
            kind.topic,
            kind.fits,
            kind.whom.join(","),
            kind.says,
            kind.opens,
            kind.own,
            kind.told,
            kind.shipped,
            kind.by,
            kind.changed
        ],
    )?;
    Ok(())
}

/// Writes the kinds that ship as they ship now, but for one somebody
/// changed, which is theirs: as the factory opens.
pub(crate) fn seed(connection: &rusqlite::Connection) -> rusqlite::Result<()> {
    for kind in shipped() {
        let changed: Option<String> = optional(connection.query_row(
            "SELECT by FROM notice_kinds WHERE kind = ?1",
            [&kind.kind],
            |row| row.get(0),
        ))?;
        if changed.is_none_or(|by| by.is_empty()) {
            write_kind(connection, &kind)?;
        }
    }
    Ok(())
}

/// Every kind, by name.
pub(crate) fn kinds(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<NoticeKind>> {
    let mut statement =
        connection.prepare(&format!("SELECT {KIND} FROM notice_kinds ORDER BY shipped DESC, kind"))?;
    statement.query_map([], read_kind)?.collect()
}

fn kind_of(connection: &rusqlite::Connection, kind: &str) -> rusqlite::Result<Option<NoticeKind>> {
    optional(connection.query_row(
        &format!("SELECT {KIND} FROM notice_kinds WHERE kind = ?1"),
        [kind],
        read_kind,
    ))
}

/// Whether `who` (a person, as an actor) is told notices of `kind` of
/// `project` (nothing for no project), as the write under way finds it:
/// their own choice for the project, else their own, else the project's,
/// else the kind's. A kind there is no row of is told.
pub(crate) fn chosen(
    connection: &rusqlite::Connection,
    who: &str,
    project: &str,
    kind: &str,
) -> rusqlite::Result<bool> {
    let choice: Option<bool> = optional(connection.query_row(
        "SELECT told FROM notice_choices
         WHERE kind = ?3 AND ((who = ?1 AND (project = ?2 OR project = '')) OR (who = '' AND project = ?2 AND ?2 <> ''))
         ORDER BY who = '', project = '' LIMIT 1",
        params![who, project, kind],
        |row| row.get(0),
    ))?;
    match choice {
        Some(told) => Ok(told),
        None => Ok(kind_of(connection, kind)?.is_none_or(|kind| kind.told)),
    }
}

/// Whether `data` is of what `fits` says: each `field=value|value`,
/// separated by commas, holding.
pub fn fits(fits: &str, data: &Value) -> bool {
    fits.split(',').map(str::trim).filter(|one| !one.is_empty()).all(|one| {
        let (field, values) = one.split_once('=').unwrap_or((one, ""));
        let held = said(data.get(field.trim()));
        values.split('|').any(|value| value.trim() == held)
    })
}

/// What a value an event carries is in words: a list said with commas.
fn said(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(all)) => all.iter().map(|one| said(Some(one))).collect::<Vec<_>>().join(", "),
        Some(other) => other.to_string(),
    }
}

/// The words of a notice: `says` with each `{field}` what the event
/// carries, `{who}` and `{project}` as given; with no `says`, `summary`.
pub fn words(says: &str, summary: &str, data: &Value, who: &str, project: &str) -> String {
    if says.trim().is_empty() {
        return summary.to_string();
    }
    let mut out = String::new();
    let mut rest = says;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let word = &after[..close];
        out.push_str(&match word {
            "who" => who.to_string(),
            "project" => project.to_string(),
            field => said(data.get(field)),
        });
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// What a notice of `data` opens, by `opens`: `<what>:<id>`, the first
/// the event carries; an environment as `environment:<project>/<name>`.
pub fn opened(opens: &str, data: &Value) -> Option<String> {
    opens.split('|').find_map(|one| {
        let (what, field) = one.trim().split_once(':')?;
        let id = data.get(field).and_then(Value::as_str).filter(|id| !id.is_empty())?;
        Some(match what {
            "environment" => format!("environment:{}/{id}", data.get("project").and_then(Value::as_str)?),
            _ => format!("{what}:{id}"),
        })
    })
}

/// The `{words}` of `says`.
fn words_in(says: &str) -> Vec<&str> {
    says.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(word, _)| word)).collect()
}

/// `asked` made a kind of `name`, on what there is of it (`was`), as
/// whoever changes it, checked against what its event carries (`spec`):
/// each `{word}`, each field `fits` asks of and each field it opens by is
/// one of those, `whom` is said in [`WHOM`] and it opens one of [`OPENS`].
pub fn checked(
    name: &str,
    asked: &KindAsked,
    was: Option<&NoticeKind>,
    spec: Option<&EventSpec>,
    by: &str,
    now: i64,
) -> Result<NoticeKind> {
    let fresh = || NoticeKind {
        kind: name.to_string(),
        label: String::new(),
        topic: String::new(),
        fits: String::new(),
        whom: vec!["members".into()],
        says: String::new(),
        opens: String::new(),
        own: false,
        told: true,
        shipped: false,
        by: String::new(),
        changed: 0,
    };
    let mut kind = was.cloned().unwrap_or_else(fresh);
    let word = name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
    if name.is_empty() || !word || name.len() > 64 {
        return Err(Error::invalid(format!(
            "`{name}` is no name for a kind of notice: lowercase letters, digits, dots and dashes"
        )));
    }
    let lines = LINES.contains(&name);
    if lines
        && (asked.topic.is_some()
            || asked.fits.is_some()
            || asked.whom.is_some()
            || asked.says.is_some()
            || asked.opens.is_some()
            || asked.own.is_some())
    {
        return Err(Error::invalid(format!(
            "`{name}` is the inbox's own lines of news: it is told or not, and called what it is called, and nothing else of it changes"
        )));
    }
    let own = OWN.contains(&name);
    if own
        && (asked.topic.is_some()
            || asked.fits.is_some()
            || asked.says.is_some()
            || asked.opens.is_some()
            || asked.own.is_some())
    {
        return Err(Error::invalid(format!(
            "`{name}` is a line the factory tells by itself: it is told or not, called what it is called, and told \
             whom you say in place of whoever it is told as it ships (`--whom agent:<name>`, `user:<id>`), and \
             nothing else of it changes"
        )));
    }
    if let Some(topic) = &asked.topic {
        kind.topic = topic.trim().to_string();
    }
    for (to, from) in [
        (&mut kind.label, &asked.label),
        (&mut kind.fits, &asked.fits),
        (&mut kind.says, &asked.says),
        (&mut kind.opens, &asked.opens),
    ] {
        if let Some(from) = from {
            *to = from.trim().to_string();
        }
    }
    if let Some(whom) = &asked.whom {
        kind.whom = whom.iter().map(|one| one.trim().to_string()).filter(|one| !one.is_empty()).collect();
    }
    kind.own = asked.own.unwrap_or(kind.own);
    kind.told = asked.told.unwrap_or(kind.told);
    if kind.label.is_empty() {
        kind.label = name.to_string();
    }
    if own {
        // One that was never written names nobody, as it ships.
        if was.is_none() && asked.whom.is_none() {
            kind.whom.clear();
        }
        if let Some(one) = kind.whom.iter().find(|one| !actor(one)) {
            return Err(Error::invalid(format!(
                "`{one}` is nobody `{name}` can be told in place of whoever it is told as it ships: say each as \
                 `user:<id>` or `agent:<name>`, or nobody (`--whom ''`) for whoever that is"
            )));
        }
    } else if !lines {
        let Some(spec) = spec.filter(|spec| spec.topic == kind.topic) else {
            return Err(Error::invalid(format!(
                "`{}` is no event this factory describes: a notice is said from an event and in what its description says it carries (`mw help events`)",
                kind.topic
            )));
        };
        let fields = || spec.fields.iter().map(|field| field.name.as_str()).collect::<Vec<_>>().join(", ");
        let carried = |field: &str| spec.has(field);
        for word in words_in(&kind.says) {
            if !GIVEN.contains(&word) && !carried(word) {
                return Err(Error::invalid(format!(
                    "`{{{word}}}` is nothing `{}` carries: it carries {}, and a notice may say {{who}} and {{project}} besides",
                    spec.topic,
                    fields()
                )));
            }
        }
        for one in kind.fits.split(',').map(str::trim).filter(|one| !one.is_empty()) {
            let field = one.split_once('=').map_or(one, |(field, _)| field).trim();
            if !one.contains('=') || !carried(field) {
                return Err(Error::invalid(format!(
                    "`{one}` is no `field=value`, or of nothing `{}` carries: it carries {}",
                    spec.topic,
                    fields()
                )));
            }
        }
        if kind.whom.is_empty() || kind.whom.iter().any(|one| !WHOM.contains(&one.as_str())) {
            return Err(Error::invalid(format!("a notice is told to {}: one or more", WHOM.join(", "))));
        }
        for one in kind.opens.split('|').map(str::trim).filter(|one| !one.is_empty()) {
            let fine =
                one.split_once(':').is_some_and(|(what, field)| OPENS.contains(&what) && carried(field));
            if !fine {
                return Err(Error::invalid(format!(
                    "`{one}` opens nothing: a notice opens {}, each as `what:field` of what `{}` carries ({})",
                    OPENS.join(", "),
                    spec.topic,
                    fields()
                )));
            }
        }
    }
    kind.by = by.to_string();
    kind.changed = now;
    Ok(kind)
}

/// Whether `word` says a person or an agent as an actor: `user:<id>`, `agent:<name>`.
fn actor(word: &str) -> bool {
    ["user:", "agent:"].iter().any(|kind| word.strip_prefix(kind).is_some_and(|rest| !rest.is_empty()))
}

/// Whom the factory's own line of `kind` is told in place of whoever it is
/// told as it ships, as the write under way finds it: each actor its
/// `whom` names. Nobody, where it names none, or is no kind there is.
pub(crate) fn named(connection: &rusqlite::Connection, kind: &str) -> rusqlite::Result<Vec<String>> {
    let whom = kind_of(connection, kind)?.map(|kind| kind.whom).unwrap_or_default();
    Ok(whom.into_iter().filter(|one| actor(one)).collect())
}

/// What is said of a kind, or a choice, as it changes.
fn say(
    writing: &mut Writing<'_>,
    topic: &str,
    by: &str,
    takes: Option<String>,
    data: Value,
) -> rusqlite::Result<()> {
    writing.say_here(topic, Source::actor(by).taking(takes.as_deref()), data).map(|_| ())
}

/// A kind as somebody is shown it in Settings: with what stands for them
/// (`told`), what they chose themselves (`mine`) and, of a project, what it
/// chose (`project`), and what its event is described as (`summary`).
#[derive(Clone, Debug, Serialize)]
pub struct Shown {
    #[serde(flatten)]
    pub kind: NoticeKind,
    pub told_now: bool,
    pub mine: Option<bool>,
    pub project: Option<bool>,
}

impl Channels {
    /// Every kind of notice, as `by` is told them, of `project` where one is said.
    pub async fn notice_kinds(&self, by: &Principal, project: Option<&str>) -> Result<Vec<Shown>> {
        by.require(crate::inbox::READ)?;
        let (who, project) = (by.actor(), project.unwrap_or_default().to_string());
        let shown = self.journal.db().call(move |connection| {
            let mut all = Vec::new();
            for kind in kinds(connection)? {
                let choice = |who: &str, project: &str| -> rusqlite::Result<Option<bool>> {
                    optional(connection.query_row(
                        "SELECT told FROM notice_choices WHERE who = ?1 AND project = ?2 AND kind = ?3",
                        params![who, project, kind.kind],
                        |row| row.get(0),
                    ))
                };
                // Hers for the project, else hers everywhere.
                let mine = match choice(&who, &project)? {
                    None if !project.is_empty() => choice(&who, "")?,
                    mine => mine,
                };
                let of_project = if project.is_empty() { None } else { choice("", &project)? };
                let told_now = chosen(connection, &who, &project, &kind.kind)?;
                all.push(Shown { kind, told_now, mine, project: of_project });
            }
            Ok(all)
        });
        shown.await
    }

    /// Makes or changes the kind `name` as `asked`, checked against what its
    /// event is described as (`spec`, of the topic it will have): by
    /// whoever holds [`KINDS`].
    pub async fn set_notice_kind(
        &self,
        by: &Principal,
        name: &str,
        asked: KindAsked,
        spec: Option<EventSpec>,
    ) -> Result<NoticeKind> {
        by.require(KINDS)?;
        let was = {
            let name = name.to_string();
            self.journal.db().call(move |connection| kind_of(connection, &name)).await?
        };
        let kind = checked(name, &asked, was.as_ref(), spec.as_ref(), &by.actor(), self.journal.now_ms())?;
        if OWN.contains(&name) && asked.whom.is_some() {
            // Somebody who cannot be told would be told nothing: said now, not as the line is lost.
            // Among everybody: a kind is the factory's, and takes `admin`.
            let found = self.whom_of_all(by, &kind.whom).await?;
            if let Some(one) = found.passed.first() {
                return Err(Error::invalid(format!(
                    "`{one}` has no inbox to be told `{name}` in: an agent the factory starts has none, one that \
                     comes in from outside has"
                )));
            }
        }
        let (written, actor) = (kind.clone(), by.actor());
        self.journal
            .write(move |writing| {
                write_kind(writing.transaction(), &written)?;
                say(writing, "inbox.kind", &actor, None, json!({ "kind": written.kind, "topic": written.topic, "told": written.told, "gone": false }))
            })
            .await?;
        self.inbox.noticed.notify_one();
        Ok(kind)
    }

    /// Takes away the kind `name`, and every choice of it: one that ships
    /// is turned off instead, and is refused here.
    pub async fn remove_notice_kind(&self, by: &Principal, name: &str) -> Result<()> {
        by.require(KINDS)?;
        let (name, actor) = (name.to_string(), by.actor());
        let gone = self.journal.write(move |writing| {
            let Some(kind) = kind_of(writing.transaction(), &name)? else { return Ok(Err(no_kind(&name))) };
            if kind.shipped {
                return Ok(Err(Error::conflict(format!(
                    "`{name}` ships with the factory: turn it off instead (`mw inbox kind {name} --off`)"
                ))));
            }
            writing.transaction().execute("DELETE FROM notice_kinds WHERE kind = ?1", [&name])?;
            writing.transaction().execute("DELETE FROM notice_choices WHERE kind = ?1", [&name])?;
            say(
                writing,
                "inbox.kind",
                &actor,
                None,
                json!({ "kind": name, "topic": kind.topic, "told": false, "gone": true }),
            )?;
            Ok(Ok(()))
        });
        gone.await?.0?;
        self.inbox.noticed.notify_one();
        Ok(())
    }

    /// Says whether notices of `kind` are told: to `by` themselves (of
    /// `project`, or everywhere), or with `whole` to everybody of
    /// `project`, by whoever holds [`PROJECT`]. Nothing (`told` none)
    /// takes the choice back, to what stands without it.
    pub async fn choose_notice(
        &self,
        by: &Principal,
        kind: &str,
        project: Option<&str>,
        whole: bool,
        told: Option<bool>,
    ) -> Result<Option<bool>> {
        by.require(crate::inbox::WRITE)?;
        let project = project.unwrap_or_default().to_string();
        if whole {
            by.require(PROJECT)?;
            if project.is_empty() {
                return Err(Error::invalid("a choice for everybody of a project says which project"));
            }
        }
        let who = if whole { String::new() } else { by.actor() };
        let (kind, actor, now) = (kind.to_string(), by.actor(), self.journal.now_ms());
        let takes = (!whole).then(|| crate::inbox::takes(&actor));
        let wrote = self.journal.write(move |writing| {
            if kind_of(writing.transaction(), &kind)?.is_none() {
                return Ok(Err(no_kind(&kind)));
            }
            let transaction = writing.transaction();
            match told {
                Some(told) => transaction.execute(
                    "INSERT OR REPLACE INTO notice_choices (who, project, kind, told, by, changed) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![who, project, kind, told, actor, now],
                )?,
                None => transaction.execute(
                    "DELETE FROM notice_choices WHERE who = ?1 AND project = ?2 AND kind = ?3",
                    params![who, project, kind],
                )?,
            };
            let data = json!({ "kind": kind, "owner": if whole { Value::Null } else { json!(actor) }, "project": project, "told": told });
            say(writing, "inbox.chosen", &actor, takes, data)?;
            Ok(Ok(told))
        });
        wrote.await?.0
    }
}

fn no_kind(name: &str) -> Error {
    Error::not_found(format!("there is no kind of notice `{name}` (`mw inbox kinds` lists them)"))
}

/// Whether `tell` is told its owner at all, as the write under way finds
/// it: not where it is news a person chose not to be told. A notice is
/// news; so, for a person, is a line of something said that names them or
/// replies to them, of a page they follow and of anything else they
/// follow. Everything else (what is said to an agent, a conversation, a
/// told line) is always told.
pub(crate) fn told_of(
    connection: &rusqlite::Connection,
    tell: &crate::inbox::Tell,
) -> rusqlite::Result<bool> {
    use crate::inbox::Kind;
    let person = crate::channels::kind_of(&tell.owner) == "user";
    let (kind, project) = match tell.kind {
        Kind::Notice => (tell.why.clone(), tell.noticed.as_ref().and_then(|noticed| noticed.project.clone())),
        Kind::Named if person => {
            let of =
                connection
                    .query_row("SELECT project FROM channels WHERE id = ?1", [&tell.place], |row| row.get(0));
            // A reply that names them not is of a kind of its own, which they may turn off.
            let kind = if tell.why == crate::inbox::REPLIED { REPLIED } else { "named" };
            (kind.to_string(), optional(of)?.flatten())
        }
        Kind::Commented if person && tell.why == crate::inbox::REPLIED => (REPLIED.to_string(), None),
        Kind::Followed if person => ("followed".to_string(), None),
        Kind::Following if person => ("following".to_string(), None),
        _ => return Ok(true),
    };
    chosen(connection, &tell.owner, project.as_deref().unwrap_or_default(), &kind)
}
