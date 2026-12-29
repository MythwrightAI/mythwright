//! Who is acting, and what they may do.
//!
//! Every request, command and behaviour run carries a principal. Identity
//! never comes from the network a request arrived on: reachability says who
//! *can* talk to the daemon, a credential says who *is* talking.

use serde::{Deserialize, Serialize};

use crate::Opens;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrincipalKind {
    User,
    Agent,
    Device,
    /// An authenticated command on a linked device. Its id is the hub actor in full.
    Hub,
    System,
    /// A program of the factory's own that is neither the factory itself
    /// nor anybody's: a conductor (`conductor:@`, `conductor:<project>`).
    /// Its actor is its id, whole, and it holds only what it is given.
    Bot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    pub kind: PrincipalKind,
    pub id: String,
    pub name: String,
    /// What this principal may do. A scope is `area` or `area:verb`; holding
    /// `area` grants every verb in it, and `*` grants everything.
    pub scopes: Vec<String>,
    /// Which key somebody made this is, by the key's id, when it is one:
    /// a key holds what it was given and may be withdrawn by itself, so
    /// what was done with one says which. What an instance was applied
    /// with is kept as its principal, and so says which key applied it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What this person holds only while elevated ([`ELEVATED`]) and is
    /// not elevated for now: so that what is refused for want of it says
    /// to confirm who they are, and not that they do not hold it. Nothing
    /// for a program, which never holds it at all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_back: Vec<String>,
    /// Which projects, and which workspaces' own channels and pages, it opens (decision 0012, [`Opens`]): said
    /// wherever one is made, and read as every one only of a principal kept from before.
    #[serde(default = "Opens::kept_from_before")]
    pub opens: Opens,
}

/// Every scope the system checks, with what it allows.
pub const SCOPES: &[(&str, &str)] = &[
    ("admin", "manage accounts, credentials, devices and settings"),
    ("projects:read", "list projects and read their files"),
    ("projects:write", "create projects and change their files"),
    (
        "projects:begin",
        "begin a project from a brief and carry it through its first steps, and nothing else of a project: its \
         interview started, its team proposed and applied, its environments and pages set up and its first cards \
         made ready; each step does only what it says, as whoever asks",
    ),
    (
        "projects:remove",
        "remove a project whole: stop what runs for it, take its agents away, archive its channels and put it in the \
         Trash, from where it is given back as one. Held by this name alone: holding `projects` does not hold it",
    ),
    (
        "projects:stop",
        "stop the work of a project, or of every project, cutting what is at work or letting it finish, and change \
         nothing else of it. Held by this name alone: holding `projects` does not hold it",
    ),
    (
        "projects:start",
        "start the work of a project, or of every project, again from where it was stopped, and change nothing else of \
         it. Held by this name alone: holding `projects` does not hold it",
    ),
    (
        "projects:quiet",
        "turn a project's work down while an application is in use, and back on: fewer things at once, at a low \
         priority, and no heavy work begun. Held by this name alone: holding `projects` does not hold it",
    ),
    (
        "files:write",
        "write, make, move and remove a project's files and folders, and nothing else of it: never its settings \
         files, its own blueprints, nor the application project's files, which take `projects:write`",
    ),
    ("channels:read", "read channels and messages"),
    ("channels:write", "create channels and post messages"),
    ("inbox:read", "read one's own inbox: what was addressed to whoever holds this, and to nobody else"),
    (
        "inbox:write",
        "say that a line of one's own inbox was read, put one away, and have a blueprint tell somebody something",
    ),
    (
        "themes:read",
        "read one's own themes and which one is chosen, and how what one reads looks (its text, its width, light \
         or dark), which follow one to any browser, and the themes offered to everybody",
    ),
    (
        "themes:write",
        "make, change and take away one's own themes and choose one, and change how what one reads looks; \
         offering a theme to everybody, and withdrawing one, takes `admin` too",
    ),
    (
        "arranged:read",
        "read how one arranged the side panel for oneself (one's groups of channels, the channels pinned to the \
         top, what is pinned in Resources), which follows one to any browser",
    ),
    ("arranged:write", "change how one arranged the side panel for oneself"),
    (
        "clock:read",
        "read how a time is written for oneself (the zone, and a clock of twelve hours or twenty-four), which \
         follows one to any browser",
    ),
    ("clock:write", "change how a time is written for oneself"),
    (
        "notes:read",
        "read one's own private notes on members (people and agents), which nobody else reads, the member included",
    ),
    ("notes:write", "keep, change and clear one's own private notes on members"),
    (
        "gates:write",
        "have fewer people asked: take a project's mode off Guided or let its agent decide, switch a step's gate off, \
         and clear what a step asks a person before. Asking more people takes no more than changing the row does",
    ),
    ("board:read", "read work items"),
    ("board:write", "create, change and move work items"),
    ("records:read", "read the records of the collections blueprints declared"),
    ("records:write", "add, change and take away records of those collections, other than a board's cards"),
    (
        "records:arrange",
        "reorder pages and move a page under another of its own project or workspace, without changing what any says",
    ),
    (
        "columns",
        "add a column to a table for everybody who opens it, change what kind of thing it holds and what can be \
         chosen in it, and take it away; what a blueprint declares of a table is not changed by it",
    ),
    ("blueprints:read", "read blueprints, their instances and their runs"),
    ("blueprints:run", "load blueprints of one's own, and start, apply and stop instances of blueprints"),
    (
        "run",
        "apply one blueprint, and apply it again, by its name: `run:<name>` is that blueprint's (`run:std/agent`), \
         held beside or without `blueprints:run`, which holds every one's; what the blueprint's steps take, and what \
         it says whoever applies it holds (`requires`), is held on top",
    ),
    ("agents:read", "see agent slots"),
    ("agents:write", "create, change and talk to agent slots"),
    ("fleet:read", "see devices, services and metrics"),
    ("fleet:write", "change devices, services and routing"),
    (
        "private",
        "read, and change, what a table says is kept private; `private:<word>` is what is kept under one word",
    ),
    ("search", "search the knowledge base"),
    (
        "react",
        "add and take back one's own reactions (an emoji) on messages and comments one may read, and nothing else; \
         whoever may write in a channel, or say something on a record, reacts there without it",
    ),
    (
        "emoji:read",
        "see the factory's own emoji, those people added beside the built-in ones, and their pictures",
    ),
    (
        "emoji:write",
        "add one of the factory's own emoji, and remove one added oneself; removing another's takes `admin` too",
    ),
    (
        "environments:secrets",
        "set, replace, take away and mark for agents the secrets of a project's environments, without ever being \
         shown one; the factory's owner holds it without being given it",
    ),
    (
        "secrets:use",
        "use what the factory keeps secret, without being shown it: tell an agent to draw its sign-in from those the \
         factory holds, and have a blueprint hand a secret to a program it runs",
    ),
    (
        "shell",
        "run commands on a device: a blueprint's `shell` step, a service, a pipeline's or a fleet's command. The \
         factory's owner holds it without being given it; nobody else does until given it, and what they run is \
         run behind a wall that shows none of the factory's own",
    ),
    (
        "http:send",
        "send a request to an address outside the factory, from the daemon: a saved request, or a blueprint's \
         `http.request`; nothing leaves the machine but by somebody holding this. The factory's owner holds it \
         without being given it; nobody else does until given it",
    ),
    (
        "emit",
        "say an event of a blueprint's own topics from outside; `emit:<topic>` is one topic's, which is all a key \
         written into an address may hold",
    ),
    (
        "extensions",
        "run the programs of installed packages, as each package says they are run; \
         `extensions:<package>` is one package's",
    ),
    (
        "elevated:read",
        "read what is kept from one: a kept channel one is not in. Held only while elevated, by a person",
    ),
    (
        "elevated:grant",
        "hand power on: give and take scopes, change groups and who is in them, trust a project's own files to \
         stand in for the blueprints that ship, let an agent's program past its wall, and say how long elevation \
         lasts. Held only while elevated, by a person",
    ),
    ("elevated:terminal", "open a terminal from a person’s own page while holding shell"),
    (
        "elevated:erase",
        "do what cannot be put back: delete from the Trash for good, have it keep things for fewer days, remove \
         a channel for good, start a profile over. Held only while elevated, by a person",
    ),
];

/// The area of what is held only while elevated: by a person who proved
/// again who they are a few minutes ago (`people::elevated`), and never by
/// a program, a key, an agent or what a blueprint runs with
/// ([`Principal::at_rest`], [`refuse_kept`]).
pub const ELEVATED: &str = "elevated";

/// Whether `scope` is held only while elevated: of the [`ELEVATED`] area.
pub fn elevated(scope: &str) -> bool {
    scope.split(':').next() == Some(ELEVATED)
}

/// Refuses a list of scopes that something will keep and act with later,
/// or that a program is given: a key, an agent, a group with an agent in
/// it, the bot's ceiling, a list a table gives to agents. Nothing kept for
/// later holds what is held only while elevated; `what` says what it is,
/// as a sentence's subject ("a key").
pub fn refuse_kept(scopes: &[String], what: &str) -> crate::Result<()> {
    match scopes.iter().find(|scope| elevated(scope)) {
        Some(scope) => Err(crate::Error::invalid(format!(
            "{what} never holds `{scope}`: it is held only by a person, for a few minutes after they confirm it \
             is them, and what it allows is done by them directly, in the client or from a terminal on this \
             machine (the command line's `elevate`)"
        ))),
        None => Ok(()),
    }
}

/// One area of what can be held, as it is shown to somebody: the area,
/// and either what may be done in it, each with what that allows, or,
/// for an area that is one thing, what holding it allows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Area {
    pub area: &'static str,
    /// What holding it allows, where the area has no parts.
    pub does: Option<&'static str>,
    /// What may be done there. Holding the area holds every one of them.
    pub verbs: Vec<Verb>,
    /// The scope the area is a part of beside itself ([`PART_OF`]: `run` of `blueprints:run`): whoever holds
    /// that holds every one of the area, and so may give it. Said, so that a client asks what the daemon asks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_of: Option<&'static str>,
}

impl Area {
    /// What holding `scopes` comes to in one area, in words: what may be
    /// done there, `write` said as changing; nothing where nothing is held.
    pub fn held(&self, scopes: &[String]) -> Option<String> {
        let only: Vec<String> = scopes
            .iter()
            .filter_map(|scope| scope.strip_prefix(&format!("{}:", self.area)))
            .filter(|word| !self.verbs.iter().any(|verb| verb.verb == *word))
            .map(|word| format!("only {word}"))
            .collect();
        let mut held: Vec<String> = match (self.does, self.verbs.is_empty()) {
            (Some(does), true) => covers(scopes, self.area).then(|| does.to_string()).into_iter().collect(),
            _ => self
                .verbs
                .iter()
                .filter(|verb| covers(scopes, &format!("{}:{}", self.area, verb.verb)))
                .map(|verb| if verb.verb == "write" { "change".to_string() } else { verb.verb.to_string() })
                .collect(),
        };
        held.extend(only);
        match held.as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            [first @ .., last] => Some(format!("{} and {last}", first.join(", "))),
        }
    }
}

/// One thing that may be done in an area (`read` of `board:read`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Verb {
    pub verb: &'static str,
    pub does: &'static str,
    /// Held by its own name alone, never by holding its area ([`BY_NAME_ONLY`]): said, so that a client asks what
    /// the daemon asks.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub by_name: bool,
}

/// Every scope the system checks, by area and in the order they are
/// written above: what a page that says what somebody may do is drawn
/// from, so that no list of areas is written anywhere else.
pub fn areas() -> Vec<Area> {
    let mut all: Vec<Area> = Vec::new();
    for (scope, does) in SCOPES {
        let (area, verb) = match scope.split_once(':') {
            Some((area, verb)) => (area, Some(verb)),
            None => (*scope, None),
        };
        let at = match all.iter().position(|one| one.area == area) {
            Some(at) => at,
            None => {
                let part_of = PART_OF.iter().find(|(part, _)| *part == area).map(|(_, whole)| *whole);
                all.push(Area { area, does: None, verbs: Vec::new(), part_of });
                all.len() - 1
            }
        };
        match verb {
            Some(verb) => all[at].verbs.push(Verb { verb, does, by_name: BY_NAME_ONLY.contains(scope) }),
            None => all[at].does = Some(does),
        }
    }
    all
}

/// The scopes whose last part is a word of somebody's own: what is kept
/// under one word, one topic, one package, one blueprint.
const NARROWED: &[&str] = &["private", "emit", "extensions", RUN];

/// The area of applying one blueprint by its name (`run:<name>`), which is a part of applying any
/// ([`APPLIES`]): so whoever may apply every blueprint holds it of each, makes a key of it and gives it.
pub const RUN: &str = "run";

/// What applying any blueprint takes, of which each `run:<name>` is a part.
pub const APPLIES: &str = "blueprints:run";

/// What applying the blueprint `name` takes beside [`APPLIES`]: `run:` and its name without the version it
/// may be named with (`std/agent@12` is `run:std/agent`), since a scope names a blueprint, not one meaning of it.
pub fn run_scope(name: &str) -> String {
    format!("{RUN}:{}", crate::text::unversioned(name))
}

/// The area of writing a project's files and nothing else of it (card 1379, decision 0040), which is a part
/// of changing projects ([`PROJECTS_WRITE`]): so whoever may change them holds it, makes keys of it and gives it.
pub const FILES: &str = "files";

/// What changing projects takes, of which writing their files ([`FILES`]) is a part.
pub const PROJECTS_WRITE: &str = "projects:write";

/// What carrying a new project through its first steps takes, and nothing else of a project (card 1422): its holder
/// begins one from a brief, starts its interview, proposes and applies its team, sets its workspace up and makes its
/// first cards ready, each as whoever asks.
pub const PROJECTS_BEGIN: &str = "projects:begin";

/// The scopes one of an area is a part of beside its area, as `run:<name>` is of `blueprints:run`: holding
/// that scope holds every one of the area.
const PART_OF: &[(&str, &str)] = &[(RUN, APPLIES), (FILES, PROJECTS_WRITE)];

/// Whether `scope` is one the system checks, as it may be written down to
/// be held: a line of [`SCOPES`], an area of them, or one of those that
/// take a word of somebody's own after them (`private:<word>`,
/// `emit:<topic>`, `extensions:<package>`). Never `*`, which is the
/// system's alone.
pub fn named(scope: &str) -> bool {
    let area = |area: &str| SCOPES.iter().any(|(one, _)| *one == area || one.split(':').next() == Some(area));
    match scope.split_once(':') {
        None => area(scope),
        Some((first, rest)) => {
            // A blueprint is named whole: `run:` matches one name, so a `*` in it would say a pattern it is not.
            let star = first != RUN;
            SCOPES.iter().any(|(one, _)| *one == scope)
                || (NARROWED.contains(&first)
                    && !rest.is_empty()
                    && rest.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/') || (star && c == '*')
                    }))
        }
    }
}

/// What a signed-in person gets by default.
///
/// Not `shell`: a command a member could have run, or could say for a
/// fleet the owner runs (a segment's `command`, which takes `shell`), is
/// run on the owner's machine, and was a road to the owner's own (the
/// data folder signs in as them). The owner holds it by their role and
/// gives it to whom they choose (`mw give`); what anybody but the owner
/// runs is run behind a wall (`hosting::fenced`).
pub const MEMBER_SCOPES: &[&str] = &[
    "projects",
    "channels",
    "inbox",
    "themes",
    "arranged",
    "clock",
    "notes",
    "board",
    "records",
    "columns",
    "blueprints",
    "agents",
    "fleet",
    "search",
    "emoji",
    "secrets:use",
    "emit",
    "extensions",
    GATES_WRITE,
];

/// What a key is never given unless it is asked for by name: running
/// commands. A key is a bearer token that leaves its maker's hands (a
/// script, a log, another machine), so one made with no scopes said
/// holds what its maker holds at rest without these ([`Principal::unasked`]).
pub const ASKED_BY_NAME: &[&str] = &["shell"];

/// What an agent gets unless its slot says otherwise: what its work is
/// done with. It reads what is running and starts and stops none of it:
/// whoever may apply may stop any instance, a fleet among them, and that
/// is given to an agent by saying so.
pub const AGENT_SCOPES: &[&str] =
    &["projects", "channels", "board", "records", "blueprints:read", "agents:read", "fleet:read", "search"];

/// How what an event takes begins where the thing it is of is kept to
/// those who are of it (`member:<what>`: a channel kept to its members).
/// It is no scope: nobody holds it, and who is of a thing is asked where
/// an event is handed to somebody, of whoever keeps that
/// (`journal::Journal::may_tell`).
pub const MEMBER: &str = "member:";

/// What `takes` says a thing is kept to the members of, where it says so.
pub fn kept_to(takes: &str) -> Option<&str> {
    takes.strip_prefix(MEMBER)
}

/// How what follows `member:` begins where a thing is one actor's alone
/// (`member:own:<actor>`: somebody's own themes). Nobody but that actor
/// is of it, and nothing has to be installed to say so: it is answered
/// where `member:` is read (`journal::Journal::may_tell`).
pub const OWN: &str = "own:";

/// What an event of something that is `actor`'s alone takes.
pub fn own(actor: &str) -> String {
    format!("{MEMBER}{OWN}{actor}")
}

/// What an event of something that is several actors' takes, heard too by
/// whoever holds `scope` (a grant: its giver, its agent, and `admin`):
/// `member:own:` and each actor, then the scope after a `+`, apart by
/// spaces. Answered where `member:` is read, by [`owns`].
pub fn own_by(actors: &[&str], scope: Option<&str>) -> String {
    let scope = scope.map(|scope| format!("+{scope}"));
    let all: Vec<&str> = actors.iter().copied().chain(scope.as_deref()).collect();
    format!("{MEMBER}{OWN}{}", all.join(" "))
}

/// Whether `actor`, holding `held`, is of what follows `member:own:`
/// ([`own`], [`own_by`]): one of its actors, or holding a scope it names.
pub fn owns(of: &str, actor: &str, held: &[String]) -> bool {
    of.split(' ').any(|one| match one.strip_prefix('+') {
        Some(scope) => covers(held, scope),
        None => one == actor,
    })
}

/// Whether whoever holds `held` holds `scope`: the scope itself, the area
/// it is of, everything, or what the area is a part of ([`PART_OF`]:
/// `blueprints:run` holds `run:<name>`). The one rule, for a credential
/// and for a list of scopes written down anywhere that is held against one.
///
/// Nothing held is being a member of something ([`MEMBER`]), everything
/// included: so whatever only knows that an event takes a scope keeps
/// such an event from everybody.
pub fn covers(held: &[String], scope: &str) -> bool {
    if kept_to(scope).is_some() {
        return false;
    }
    let area = scope.split(':').next().unwrap_or(scope);
    let part_of = PART_OF.iter().find(|(part, _)| *part == area).map(|(_, whole)| *whole);
    // One held only by its name is not held by holding its area, which every agent holds of projects.
    let by_area = !BY_NAME_ONLY.contains(&scope);
    held.iter().any(|held| held == "*" || held == scope || (by_area && held == area))
        || part_of.is_some_and(|whole| covers(held, whole))
}

/// What removing a project whole takes (card 1463): its processes stopped, its agents taken away, its channels
/// archived. Held by its name alone ([`BY_NAME_ONLY`]).
pub const PROJECTS_REMOVE: &str = "projects:remove";

/// Stopping a project's work (decision 0048).
pub const PROJECTS_STOP: &str = "projects:stop";

/// Starting a project's work again once it was stopped (decision 0048).
pub const PROJECTS_START: &str = "projects:start";

/// Turning a project's work down, and back on (decision 0048).
pub const PROJECTS_QUIET: &str = "projects:quiet";

/// Having fewer people asked: a project's mode away from Guided or to the agent deciding, a step's gate off, what it
/// asks before cleared (decision 0047).
pub const GATES_WRITE: &str = "gates:write";

/// The scopes held only by their own name (or everything, `*`), never by holding their area: what an agent, which
/// holds the area of projects unless its slot says otherwise ([`AGENT_SCOPES`]), is not to hold without being given
/// it by name.
pub const BY_NAME_ONLY: &[&str] = &[PROJECTS_REMOVE, PROJECTS_STOP, PROJECTS_START, PROJECTS_QUIET];

/// What whoever reads what is published holds ([`Principal::public`]): nothing kept private.
pub const PUBLIC_SCOPES: &[&str] = &["projects:read", "records:read", "board:read"];
/// What a conductor holds ([`Principal::conductor`]): and reading channels, to hear what an agent asks there and
/// answer it under its message (card 1480), never to write in one but through its own action (`conductor.reply`).
pub const CONDUCTOR_SCOPES: &[&str] =
    &["blueprints:run", "blueprints:read", "projects:read", "channels:read"];

/// What the process a project's conductor runs to check a card that went past a gate holds beside a conductor's own
/// ([`Principal::conductor_checking`]): reading the project's board and tables, and moving and commenting on a card,
/// and saying a card is left for a person, never a command, a secret or a write of a table. Safety: it is the least
/// the fallback needs to put a card back.
pub const CHECKING_SCOPES: &[&str] = &["board:read", "board:write", "records:read", "emit:card.left"];

impl Principal {
    pub fn system() -> Self {
        Self {
            kind: PrincipalKind::System,
            id: "system".into(),
            name: "system".into(),
            scopes: vec!["*".into()],
            key: None,
            held_back: Vec::new(),
            opens: Opens::Every,
        }
    }

    /// The conductor of `project` (None: the factory's), as it runs: a
    /// [`PrincipalKind::Bot`] holding no more than running and reading
    /// blueprints and reading projects, so that nothing it begins can
    /// need more. The factory's is `conductor:@`, at the factory's own
    /// place, which no project's id can be.
    pub fn conductor(project: Option<&str>) -> Self {
        let place = project.unwrap_or(crate::place::FACTORY);
        Self {
            kind: PrincipalKind::Bot,
            id: format!("conductor:{place}"),
            name: match project {
                Some(project) => format!("the conductor of {project}"),
                None => "the factory's conductor".to_string(),
            },
            scopes: CONDUCTOR_SCOPES.iter().map(|scope| scope.to_string()).collect(),
            key: None,
            held_back: Vec::new(),
            // A project's opens its own project; the factory's, every one.
            opens: project.map_or(Opens::Every, Opens::project),
        }
    }

    /// A project's conductor as it checks a card that went past a gate of the project (`std/ready`, applied by the
    /// conductor): the conductor, holding beside its own [`CHECKING_SCOPES`] and opening its project alone.
    pub fn conductor_checking(project: &str) -> Self {
        let mut it = Self::conductor(Some(project));
        it.scopes.extend(CHECKING_SCOPES.iter().map(|scope| scope.to_string()));
        it
    }

    /// Nobody in particular: whoever reads what is published (card 911), which only the publisher may read never reaches.
    pub fn public() -> Self {
        let scopes = PUBLIC_SCOPES.iter().map(|scope| scope.to_string()).collect();
        let name = "whoever reads what is published".into();
        // What is published is read by whoever reads it, of whatever project it is.
        Self {
            kind: PrincipalKind::Bot,
            id: "public".into(),
            name,
            scopes,
            key: None,
            held_back: Vec::new(),
            opens: Opens::Every,
        }
    }

    /// This principal with nothing held only while elevated: what a
    /// session holds until it is elevated, and all a key, an agent, an
    /// event's actor looked up again and an instance ever hold. A person's
    /// session keeps what it holds back in [`Principal::held_back`]; a
    /// program is told nothing of it. The factory itself (`*`) is left as
    /// it is.
    pub fn at_rest(&self) -> Principal {
        let (back, scopes): (Vec<String>, Vec<String>) =
            self.scopes.iter().cloned().partition(|scope| elevated(scope));
        let person = self.kind == PrincipalKind::User && self.key.is_none();
        let held_back = if person { back } else { Vec::new() };
        Principal { scopes, held_back, ..self.clone() }
    }

    /// What is kept of this principal to act with later, by itself: at
    /// rest, and with nothing held back, since nobody is there to confirm
    /// who they are (an instance, an actor looked up again).
    pub fn for_later(&self) -> Principal {
        Principal { held_back: Vec::new(), ..self.at_rest() }
    }

    /// What a key made by this principal with no scopes said holds: what
    /// it holds at rest, but for what a key holds only where it was asked
    /// for by name ([`ASKED_BY_NAME`]). Everything (`*`) is said as every
    /// area of [`SCOPES`] there is, so that leaving one out leaves it out.
    pub fn unasked(&self) -> Vec<String> {
        let held = self.for_later().scopes;
        let all = held.iter().any(|scope| scope == "*");
        let areas = areas().into_iter().map(|area| area.area.to_string()).filter(|area| !elevated(area));
        let held: Vec<String> = if all { areas.collect() } else { held };
        held.into_iter()
            .filter(|scope| !ASKED_BY_NAME.contains(&scope.split(':').next().unwrap_or(scope)))
            .collect()
    }

    /// Whether this principal holds `scope` once elevated, and does not now.
    pub fn holds_back(&self, scope: &str) -> bool {
        !self.can(scope) && covers(&self.held_back, scope)
    }

    /// How this principal appears as an event's actor.
    pub fn actor(&self) -> String {
        match self.kind {
            PrincipalKind::User => format!("user:{}", self.id),
            PrincipalKind::Agent => format!("agent:{}", self.id),
            PrincipalKind::Device => format!("device:{}", self.id),
            PrincipalKind::System => "system".to_string(),
            PrincipalKind::Bot | PrincipalKind::Hub => self.id.clone(),
        }
    }

    pub fn can(&self, scope: &str) -> bool {
        covers(&self.scopes, scope)
    }

    /// Whether it holds every scope there is now ([`SCOPES`]), those held only while elevated among them, and opens
    /// everything: for what cannot be asked about, as which places a run acted in whose steps cannot be read back.
    /// A table is kept private under a scope its declarer holds, whichever that is, so each is asked.
    pub fn holds_all(&self) -> bool {
        self.opens.every() && SCOPES.iter().all(|(scope, _)| self.can(scope))
    }

    /// Whether this principal may apply the blueprint `name`: it holds [`APPLIES`], which is every one's, or
    /// [`run_scope`] of it, which is that one's. What the blueprint's steps take and what it `requires` is asked
    /// beside this, of whatever applies it.
    pub fn may_apply(&self, name: &str) -> bool {
        self.can(&run_scope(name))
    }

    /// Whether this principal may apply some blueprint or other: what is asked of it before anything is read or
    /// said, where which blueprint is not yet known.
    pub fn may_apply_any(&self) -> bool {
        self.can(APPLIES) || self.scopes.iter().any(|scope| scope == RUN || scope.starts_with("run:"))
    }

    /// Errors unless this principal may apply some blueprint ([`Principal::may_apply_any`]), in the words every
    /// refusal for want of [`APPLIES`] says.
    pub fn require_applying(&self) -> crate::Result<()> {
        match self.may_apply_any() {
            true => Ok(()),
            false => self.require(APPLIES),
        }
    }

    /// Errors unless this principal may apply the blueprint `name` ([`Principal::may_apply`]). One that may
    /// apply none is told so as before; one that may apply others is told the scope this one takes.
    pub fn require_apply(&self, name: &str) -> crate::Result<()> {
        if self.may_apply(name) {
            return Ok(());
        }
        self.require_applying()?;
        let bare = crate::text::unversioned(name);
        Err(crate::Error::denied(format!(
            "{} is not allowed to apply `{bare}` (needs `{}`, or `{APPLIES}`, which is every blueprint's)",
            self.name,
            run_scope(name)
        )))
    }

    /// What an agent holding `scopes` holds that this principal does not, so that it may not give that agent work:
    /// the first such scope, or `shell` where the agent's program may do anything unasked (`full`) and this one may
    /// not run commands. Nothing where it may: an agent is no way round what whoever asks holds.
    pub fn lacks_for(&self, scopes: &[String], full: bool) -> Option<String> {
        let beyond = scopes.iter().find(|scope| !self.can(scope)).cloned();
        beyond.or_else(|| (full && !self.can("shell")).then(|| "shell".to_string()))
    }

    /// Whether it opens `project` (decision 0012): nothing of a project it does not open is handed to it.
    pub fn opens(&self, project: &str) -> bool {
        self.opens.project_opened(project)
    }

    /// The same, opening `project` alone, or nothing where none is said: whom a name is asked for where nobody can say
    /// who wrote it but that they could write in that project (a step of a text somebody loaded, a followed file).
    pub fn opening_alone(&self, project: Option<&str>) -> Principal {
        let project = project.filter(|project| !project.is_empty());
        Principal { opens: project.map_or_else(Opens::nothing, Opens::project), ..self.clone() }
    }

    /// This principal held to no more than `allow`: what both hold, a
    /// scope at a time, and the narrower of the two where one names a
    /// whole area and the other a part of it, as a hub's command is
    /// narrowed on a device. Who it is, and which key, stay as they were:
    /// what is done is still theirs, with less.
    pub fn within(&self, allow: &[String]) -> Principal {
        let mut scopes = Vec::new();
        for scope in &self.scopes {
            if scope == "*" {
                scopes.extend(allow.iter().cloned());
            } else if covers(allow, scope) {
                scopes.push(scope.clone());
            }
        }
        scopes.extend(allow.iter().filter(|scope| *scope != "*" && self.can(scope)).cloned());
        scopes.sort();
        scopes.dedup();
        Principal { scopes, ..self.clone() }
    }

    /// Errors unless the principal holds `scope`. Where it is held only
    /// while elevated and this person is not elevated now, the refusal is
    /// of its own kind ([`crate::ErrorKind::Elevate`]) and says how to be.
    pub fn require(&self, scope: &str) -> crate::Result<()> {
        if self.can(scope) {
            Ok(())
        } else if self.holds_back(scope) {
            Err(crate::Error::elevate(format!(
                "this takes elevated access (`{scope}`), which you hold but have not confirmed in the last few \
                 minutes. Confirm it's you (your password in the client, or the command line's `elevate` in a \
                 terminal on this machine) and ask again"
            )))
        } else if elevated(scope) && (self.kind != PrincipalKind::User || self.key.is_some()) {
            Err(crate::Error::denied(format!(
                "{} is not allowed to do this (needs `{scope}`): a key or an agent never holds it, since it is \
                 held only by a person for a few minutes after they confirm it is them. Do it signed in, in the \
                 client, or from a terminal on this machine",
                self.name
            )))
        } else {
            Err(crate::Error::denied(format!("{} is not allowed to do this (needs `{scope}`)", self.name)))
        }
    }
}

/// A factory-wide rule can direct even a future agent, including one
/// whose program may run commands. Every writer must cover this ceiling.
/// Agents above it cannot receive work through such a rule.
pub fn watcher_scopes() -> Vec<String> {
    MEMBER_SCOPES
        .iter()
        .copied()
        .chain([
            "admin",
            "private",
            "environments:secrets",
            "http:send",
            "shell",
            "react",
            PROJECTS_REMOVE,
            PROJECTS_STOP,
            PROJECTS_START,
            PROJECTS_QUIET,
        ])
        .map(String::from)
        .collect()
}

pub fn may_direct_watcher(by: &Principal) -> crate::Result<()> {
    for scope in watcher_scopes() {
        by.require(&scope)?;
    }
    Ok(())
}
