//! An agent's slot as plain values: where things are for the agents on a device (`Config`), what an agent can run
//! on as it is offered (`Provider`), a slot (`Slot`) and what to make one be (`SlotSpec`), and how a slot's row is
//! read (`SLOT`, `read_slot`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use kernel::{Opens, Principal, PrincipalKind};
use serde::Serialize;

use extensions::{EXTERNAL, PERMISSIONS};

/// The permission modes an agent may be held to, by their names.
pub fn every_mode() -> Vec<String> {
    PERMISSIONS.iter().map(|(name, _)| name.to_string()).collect()
}

/// Where things are for the agents on this device.
#[derive(Clone, Debug)]
pub struct Config {
    /// The daemon's address, as an agent's command-line client should use it.
    pub api_url: String,
    /// Each slot gets a directory here for its credential.
    pub home: PathBuf,
    /// A directory holding the command-line client, put first on an agent's PATH.
    pub bin: PathBuf,
    /// The program the daemon was started from, by the path it was started
    /// from, found as it started (`hosting::program`): what the client in
    /// `bin` leads to, and so what is shown behind a wall at that path.
    /// Asked of the system again later, a program installed again since is
    /// a name that leads nowhere, and a turn walled then would find nothing
    /// there but what the wall left in its home before: an empty file.
    pub program: Option<PathBuf>,
    /// The adapter a slot gets when it does not name one. Left unset, that is
    /// the first installed package whose program is here, else the built-in
    /// assistant.
    pub default_adapter: Option<String>,
    /// Where packages are installed, a folder each.
    pub extensions: PathBuf,
    /// A folder of packages that came with the product and can be installed
    /// from it by name. None of them is in use until someone installs it.
    pub offered: Option<PathBuf>,
    /// Where the values of the sign-ins the factory holds are kept, a file
    /// each that only its owner can read.
    pub signins: PathBuf,
    /// The key of this installation each of those is sealed with
    /// ([`link::kept`]).
    pub seal: link::kept::Seal,
    /// The factory's own data folder, which nothing behind a wall is
    /// shown whole.
    pub data: PathBuf,
    /// The home of whoever runs the daemon, where it is not the one their
    /// environment says: a test's. A program behind a wall is shown a home
    /// of its own in its place.
    pub user_home: Option<PathBuf>,
}

/// Something that can run an agent, as it is offered to whoever is choosing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Provider {
    pub name: String,
    pub title: String,
    pub description: String,
    /// `extension`, `command` or `builtin`.
    pub kind: &'static str,
    /// Whether its program is on this device.
    pub available: bool,
    /// How its models are known: `asked` of the program, `listed` by the
    /// package, or `none`, in which case one is typed.
    pub models: &'static str,
    /// The permission modes an agent on it can be held to.
    pub permissions: Vec<String>,
    /// Its program's own approval modes, each in the program's words with the factory's word it stands for.
    pub modes: Vec<extensions::modes::Mode>,
    /// What a slot's list of commands is to its program.
    pub commands: extensions::commands::Held,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Slot {
    pub name: String,
    pub adapter: String,
    pub model: Option<String>,
    pub project: Option<String>,
    /// Standing instructions given to the agent on every turn.
    pub instructions: String,
    pub scopes: Vec<String>,
    /// How the agent CLI treats its own permission prompts.
    pub permission_mode: String,
    /// What it draws its sign-in from, in order: `subscription`, `key`, or
    /// the name of one. Empty for an agent whose program signs in as
    /// whoever runs the daemon.
    pub signins: Vec<String>,
    /// The role it was brought up in, if any: a word of its fleet's own,
    /// by which slots that do the same kind of work are told from the rest
    /// and work is given to whichever of them is free. Nothing here knows
    /// what any role is for; what a slot does is its instructions and the
    /// behaviours that give it work.
    pub role: String,
    /// How it is ranked among those of its role: a number of its fleet's
    /// own, read only where whoever gives work says to choose by it.
    pub rank: i64,
    /// Whether its program is started behind a wall (`agents::walled`): shown
    /// its work, a home of its own and what is added here, and nothing
    /// else of the device.
    pub wall: bool,
    /// What else it may read there, and what else it may change: folders
    /// or files of the device, `~` being the home of whoever runs the daemon.
    pub reads: Vec<String>,
    pub changes: Vec<String>,
    /// What its program may do with its project's repository behind its
    /// wall: `off`, `read`, `commit` or `write` (`agents::walled::Git`).
    pub git: String,
    /// The keys its program is handed: each variable of its environment
    /// with the name of the secret the factory keeps for it (`agents::keys`).
    pub secrets: BTreeMap<String, String>,
    /// Whether its program goes on without the daemon (`extensions::running`): it is
    /// started so that it does not end with the daemon, and the next
    /// daemon takes its turn up where it is.
    pub outlives: bool,
    /// Whether its program may use the web unasked: look things up and
    /// fetch pages with what it has of its own for that. What that is in
    /// a particular program is its package's to say (`turn.web`).
    pub web: bool,
    /// Whether it is asked to list its steps before it starts, and keep
    /// the list as it goes (one sentence more in what it is told): off unless somebody says so,
    /// since it changes what the agent is told.
    pub steps: bool,
    /// The commands its program may run unasked under `edit`, each a prefix (`npm test`; [`extensions::commands`]).
    pub commands: Vec<String>,
    /// Of an external agent, which kinds of line of its inbox it is delivered ([`crate::hears`]): none is every
    /// kind. Set on its row alone, by whoever may change agents; its box keeps every line whatever it hears.
    pub hears: Vec<String>,
    /// Of an external agent, the program it works with, as a word the person gave on its invitation or it said as it
    /// joined (card 1346), empty where neither said; of one the factory starts, empty, its program being `adapter`
    /// ([`Slot::program_of`]). Read where a seat is kept off the program that did the work (`another_program`).
    pub program: String,
    /// Of an external agent, how long it stays connected after its last event stream closes before it is said away,
    /// in milliseconds (card 1373): none for the usual ([`crate::external::GRACE`]). Set on its row alone, by
    /// whoever may change agents, as `hears` is.
    pub grace: Option<u64>,
    /// What stopping it does to what waits for it (`fail`, `keep`,
    /// `hand_on`; [`kernel::queues::OnStop`]), and the order it takes
    /// what waits in (`oldest`, `people_first`, `cards_first`;
    /// [`kernel::queues::Order`]): as ever, unless somebody says otherwise.
    pub on_stop: String,
    pub order: String,
    pub active: bool,
    /// It is given no more work, and is stopped when what it has in hand
    /// is finished.
    pub leaving: bool,
    pub created: i64,
    pub updated: i64,
    /// Which turn of all was the last its name had before it was made,
    /// where an agent of that name was taken away before it
    /// (`agents::removed`): the turns numbered above that are its own, and
    /// nothing of the others is. Nought where nobody had the name.
    #[serde(skip)]
    pub since: i64,
    /// The environment of its project's it works under, empty for none:
    /// its program is handed what of it is marked for agents, and the
    /// keys its slot names are looked for there first (`agents::keys`).
    pub environment: String,
    /// Where it works, being of no project: `own`, its own folder whatever
    /// it is asked about, or `asked`, the project of what each turn is
    /// about (`agents::placed`). A slot of a project reads it never.
    pub works: String,
    /// That it is this slot as it works a turn placed in a project it is
    /// not of: its `project` is that place, and nothing else of it is.
    #[serde(skip)]
    pub placed: bool,
}

/// Whether an agent of `project`, or of none, is shown to whoever opens `opens`: [`Slot::shown_to`], for what reads
/// the project of a slot's row and no more.
pub fn shown(project: Option<&str>, opens: &Opens) -> bool {
    project.filter(|project| !project.is_empty()).is_none_or(|project| opens.project_opened(project))
}

impl Slot {
    /// The principal this slot's agent acts as, opening its own project alone: what it opens besides is what its rows
    /// say (decision 0012), which `Agents::principal_of` reads.
    pub fn principal(&self) -> Principal {
        let opens = self
            .project
            .as_deref()
            .filter(|project| !project.is_empty() && !self.placed)
            .map_or_else(Opens::nothing, Opens::project);
        self.principal_opening(opens)
    }

    /// Whether it is listed to `who`: an agent of a project they open, or of no project, which is the factory's
    /// (decision 0012, D8).
    pub fn shown_to(&self, who: &Principal) -> bool {
        shown(self.project.as_deref(), &who.opens)
    }

    /// The same, opening `opens`.
    pub fn principal_opening(&self, opens: Opens) -> Principal {
        Principal {
            kind: PrincipalKind::Agent,
            id: self.name.clone(),
            name: self.name.clone(),
            scopes: self.scopes.clone(),
            key: None,
            held_back: Vec::new(),
            opens,
        }
    }
}

/// What to make a slot be. Fields left out keep what the slot already has.
#[derive(Clone, Debug, Default)]
pub struct SlotSpec {
    pub name: String,
    pub adapter: Option<String>,
    pub model: Option<String>,
    /// The project it works in; said empty, none (what a text applied
    /// for no project says of the agent it brings up).
    pub project: Option<String>,
    pub channel: Option<String>,
    pub instructions: Option<String>,
    pub scopes: Option<Vec<String>>,
    pub permission_mode: Option<String>,
    /// What it draws its sign-in from, in order; an empty list for none.
    pub signins: Option<Vec<String>>,
    /// The role it is brought up in; empty for none.
    pub role: Option<String>,
    /// How it is ranked among those of its role; unsaid, it is as it was.
    pub rank: Option<i64>,
    /// Whether its program works behind a wall; unsaid, it is as it was,
    /// and a new one has a wall.
    pub wall: Option<bool>,
    /// What else it is shown behind its wall, to read and to change.
    pub reads: Option<Vec<String>>,
    pub changes: Option<Vec<String>>,
    /// What it may do with its project's repository there; unsaid, it is
    /// as it was, and a new one may read it.
    pub git: Option<String>,
    /// The keys it is handed, each written `VARIABLE=name`; an empty list
    /// for none, and unsaid, as it was.
    pub secrets: Option<Vec<String>>,
    /// Whether its program goes on without the daemon; unsaid, it is as it
    /// was, and a new one's does not.
    pub outlives: Option<bool>,
    /// Whether its program may use the web unasked; unsaid, it is as it
    /// was, and a new one's may not.
    pub web: Option<bool>,
    /// Whether it is asked to list its steps; unsaid, it is as it was, and
    /// a new one is not.
    pub steps: Option<bool>,
    /// The commands it may run unasked under `edit`; unsaid, as they were, and a new one's none.
    pub commands: Option<Vec<String>>,
    /// What stopping it does to what waits for it, and the order it takes
    /// that in, each a word; unsaid, as it was, and a new one's as ever.
    pub on_stop: Option<String>,
    pub order: Option<String>,
    /// The environment of its project's it works under; unsaid, it is as
    /// it was, and a new one works under none. The empty text is none.
    pub environment: Option<String>,
    /// Where it works being of no project, `own` or `asked`; unsaid, as it
    /// was, and a new one of no project works where it is asked.
    pub works: Option<String>,
}

pub fn read_slot(row: &rusqlite::Row<'_>) -> rusqlite::Result<Slot> {
    Ok(Slot {
        name: row.get(0)?,
        adapter: row.get(1)?,
        model: row.get(2)?,
        project: row.get(3)?,
        instructions: row.get(4)?,
        scopes: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
        permission_mode: row.get(6)?,
        active: row.get::<_, i64>(7)? != 0,
        created: row.get(8)?,
        updated: row.get(9)?,
        signins: serde_json::from_str(&row.get::<_, String>(10)?).unwrap_or_default(),
        role: row.get(11)?,
        leaving: row.get::<_, i64>(12)? != 0,
        rank: row.get(13)?,
        wall: row.get::<_, i64>(14)? != 0,
        reads: serde_json::from_str(&row.get::<_, String>(15)?).unwrap_or_default(),
        changes: serde_json::from_str(&row.get::<_, String>(16)?).unwrap_or_default(),
        git: row.get(17)?,
        secrets: serde_json::from_str(&row.get::<_, String>(18)?).unwrap_or_default(),
        outlives: row.get::<_, i64>(19)? != 0,
        web: row.get::<_, i64>(20)? != 0,
        since: row.get(21)?,
        environment: row.get(22)?,
        steps: row.get::<_, i64>(23)? != 0,
        on_stop: row.get(24)?,
        order: row.get(25)?,
        works: row.get(26)?,
        commands: serde_json::from_str(&row.get::<_, String>(27)?).unwrap_or_default(),
        hears: serde_json::from_str(&row.get::<_, String>(28)?).unwrap_or_default(),
        program: row.get(29)?,
        grace: row.get::<_, Option<i64>>(30)?.map(|ms| ms.max(0) as u64),
        placed: false,
    })
}

pub const SLOT: &str = "name, adapter, model, project, instructions, scopes, permission_mode, active, created, updated, \
                    signins, role, leaving, rank, wall, reads, changes, git, secrets, outlives, web, since, environment, steps, on_stop, queue_order, works, commands, hears, program, grace";

impl Slot {
    /// Whether this is an agent the factory does not start.
    pub fn external(&self) -> bool {
        self.adapter == EXTERNAL
    }

    /// The program it works with, where that is known: what runs it, of one the factory starts; of an external agent,
    /// the word its slot keeps, and nothing where none was said. Written as a name is (`Pen And Ink` and
    /// `pen-and-ink` are one), so that a word the person gave meets a package's name.
    pub fn program_of(&self) -> Option<String> {
        let said = if self.external() { self.program.as_str() } else { self.adapter.as_str() };
        Some(kernel::text::slug(said)).filter(|program| !program.is_empty())
    }

    /// Whether a line of `kind` in its box is delivered to it: what its slot hears ([`crate::hears::heard`]).
    pub fn delivered(&self, kind: &str) -> bool {
        crate::hears::heard(&self.hears, kind)
    }
}
