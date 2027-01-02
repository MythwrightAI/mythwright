//! What a package says its program needs behind a wall, and what a turn
//! behind one is started with.
//!
//! What an agent's wall is made of, and what it is shown there, is the
//! agents' (`agents::walled`, where these are offered under the names
//! they always had); [`hosting::wall`] holds a wall and knows nothing of
//! agents. This is the part of it that is a package's word or a turn's
//! plain values: what a manifest says under `agent.wall` ([`Needs`]),
//! what a turn is started with ([`Behind`]), how a slot's folders and its
//! `wall` are said, and what is added to the sentence of a turn that
//! failed behind one.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use hosting::repository::{Git, Unheld};
use hosting::{Shown, Walls};
use kernel::remembered::Home;
pub use kernel::walled::folders;
use kernel::{Error, Result};
use serde_json::Value;

use crate::extension::Check;

/// What a package says its program needs behind a wall (`agent.wall`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// Folders of the program's own, for one that is a file among several:
    /// written from where its file is, links followed (`../..`).
    pub beside: Vec<String>,
    /// What it keeps in the home of whoever runs it, written from there:
    /// its sign-in and its conversations. Shown whole only to an agent
    /// whose sign-in cannot be told from the rest (`signin` says none);
    /// an agent that draws a sign-in the factory holds is shown none of
    /// it.
    pub keeps: Vec<String>,
    /// Of what it keeps, what is its sign-in and nothing it was asked or
    /// answered, written the same way: one of `keeps`, or a folder or a
    /// file within one. In every home of an agent's own (its ordinary
    /// one, and each kept channel's) this is shown where it is, the one
    /// place for every home, and the rest of what it keeps is that home's
    /// own. A package that says none has a program whose sign-in cannot
    /// be told from its conversations, and an agent on it that signs in
    /// as whoever runs the daemon has no home of its own and is in no
    /// kept channel (`agents::kept::Theirs`).
    pub signin: Vec<String>,
    /// Of what it keeps, what it needs to read and is never to change: its
    /// settings above all, written and held to `keeps` as `signin` is. The
    /// person's own starts of the program go by the same files with no
    /// wall, and such a file can name commands to run. Shown where it is,
    /// to be read, in every home of an agent's own, and in a folder of its
    /// own that is shown in place of one its program is pointed at
    /// ([`Needs::folder`]). Said only beside a sign-in: with none said the
    /// whole of what the program keeps is shown to be changed.
    pub reads: Vec<String>,
    /// Of `reads`, what is no settings and names nothing to run (an id): an
    /// agent that is shown none of the person's has one of its own, where in
    /// place of anything else an empty one is laid ([`Needs::laid_empty`]).
    pub its_own: Vec<String>,
    /// What its program goes by in a home and an agent held to `read` or
    /// `edit` is not to have written itself, nor to be shown of the person's:
    /// a list of folders it trusts, the hooks of other programs that it reads
    /// too. An empty one is laid there, always.
    pub empties: Vec<Empty>,
    /// What an empty one of a file says, by the file, where a file with
    /// nothing in it is not one its program can read (`{}`).
    pub empty: BTreeMap<String, String>,
    /// The file its program reads as its own standing instructions,
    /// written from its home (`.tool/INSTRUCTIONS.md`): where the factory
    /// writes what the agent is and how it stands before each turn, in a
    /// home that is the program's own (`Behind::instructions`), so that
    /// what it is asked is all a message carries. A package that says
    /// none has agents told all of it ahead of every prompt.
    pub instructions: Option<String>,
    /// Characters the program cannot take literally in a path rule.
    pub rule_excludes: String,
}

const FIELDS: &[&str] =
    &["beside", "keeps", "signin", "reads", "its_own", "empties", "empty", "instructions", "rule_excludes"];

/// The most an empty file may say: it is empty.
const LONGEST_EMPTY: usize = 60;

/// Something that is always empty in a home of a held agent's.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Empty {
    /// Written from the home, as `keeps` is, and not held to it: another
    /// program's files may be read too.
    pub path: String,
    pub folder: bool,
}

impl Needs {
    /// Reads `agent.wall`, saying what is wrong with it.
    pub fn read(check: &mut Check, wall: &Value) -> Needs {
        let Some(map) = wall.as_object() else {
            check.problem("agent.wall", format!("must be a map, which can have: {}", FIELDS.join(", ")));
            return Needs::default();
        };
        for key in map.keys().filter(|key| !FIELDS.contains(&key.as_str())) {
            check.problem("agent.wall", format!("has no `{key}`; there are: {}", FIELDS.join(", ")));
        }
        let mut list = |name: &str, fits: fn(&Path) -> bool, means: &str| -> Vec<String> {
            let at = format!("agent.wall.{name}");
            let Some(said) = map.get(name) else { return Vec::new() };
            let Some(items) = said.as_array() else {
                check.problem(&at, "must be a list");
                return Vec::new();
            };
            let mut found = Vec::new();
            for item in items {
                match item.as_str().filter(|path| !path.is_empty() && fits(Path::new(path))) {
                    Some(path) => found.push(path.to_string()),
                    None => check.problem(&at, format!("`{}` is not {means}", kernel::text::display(item))),
                }
            }
            found
        };
        let up_and_down = |path: &Path| {
            path.components().all(|part| matches!(part, Component::Normal(_) | Component::ParentDir))
        };
        let down = |path: &Path| path.components().all(|part| matches!(part, Component::Normal(_)));
        let from_home =
            "a folder or file written from the home of whoever runs the program, such as `.config/tool`";
        let beside =
            list("beside", up_and_down, "a folder written from where the program's file is, such as `../..`");
        let keeps = list("keeps", down, from_home);
        let signin = list("signin", down, from_home);
        let reads = list("reads", down, from_home);
        let its_own = list("its_own", down, from_home);
        let empties = Self::empties(check, map.get("empties"), down);
        let empty = Self::empty(check, map.get("empty"));
        let instructions = match map.get("instructions") {
            None | Some(Value::Null) => None,
            Some(said) => match said.as_str().filter(|path| !path.is_empty() && down(Path::new(path))) {
                Some(path) => Some(path.to_string()),
                None => {
                    check.problem(
                        "agent.wall.instructions",
                        format!(
                            "`{}` is not a file written from the home of whoever runs the program, such as \
                             `.tool/INSTRUCTIONS.md`",
                            kernel::text::display(said)
                        ),
                    );
                    None
                }
            },
        };
        let rule_excludes = check.text("agent.wall.rule_excludes", map.get("rule_excludes"), false);
        let needs =
            Needs { beside, keeps, signin, reads, its_own, empties, empty, instructions, rule_excludes };
        needs.holds_together(check);
        // A sign-in is of what the program keeps, and so is what it only
        // reads: shown where that is.
        let kept = |path: &str| needs.keeps.iter().any(|keeps| Path::new(path).starts_with(keeps));
        let lists = [
            ("signin", "the sign-in is", "is of the sign-in (`signin`)", &needs.signin),
            ("reads", "what it only reads is", "is of what is only read (`reads`)", &needs.reads),
        ];
        for (name, what, of, listed) in lists {
            for stray in listed.iter().filter(|path| !kept(path)) {
                check.problem(
                    &format!("agent.wall.{name}"),
                    format!(
                        "`{stray}` is not one of `keeps`, nor within one: {what} of what the program keeps"
                    ),
                );
            }
            // What is written for each turn is neither: one that was would
            // be shown from the home of whoever runs the daemon, where
            // nothing is written for an agent.
            if let Some(file) = &needs.instructions
                && listed.iter().any(|listed| Path::new(file).starts_with(listed))
            {
                check.problem(
                    "agent.wall.instructions",
                    format!("`{file}` {of}: what is written for each turn is the home's own"),
                );
            }
        }
        // With no sign-in said, all the program keeps is shown to be changed,
        // and a file in it that is not there yet could be made: only read
        // would be a promise that is not held.
        if needs.signin.is_empty() && !needs.reads.is_empty() {
            check.problem(
                "agent.wall.reads",
                "needs `signin` beside it: say too what of `keeps` is the program's sign-in. With none said, an \
                 agent is shown all the program keeps, to change, and nothing there can be held to being read",
            );
        }
        // A sign-in that could only be read could never be renewed; and in
        // one that is a folder, shown whole to be changed, a file that is not
        // there yet could be made.
        for read in &needs.reads {
            let Some(signin) = needs.signin.iter().find(|signin| Path::new(read).starts_with(signin)) else {
                continue;
            };
            let why = match Path::new(read) == Path::new(signin) {
                true => {
                    format!(
                        "`{read}` is under `signin` too, which the program may change: name it under one of them"
                    )
                }
                false => format!(
                    "`{read}` is in `{signin}`, which is under `signin` and is shown whole, to change: nothing in it \
                     can be held to being read. Name under `signin` only what the program renews its sign-in in"
                ),
            };
            check.problem("agent.wall.reads", why);
        }
        needs
    }

    /// Reads `agent.wall.empties`: each a map that says `file` or `folder`.
    fn empties(check: &mut Check, said: Option<&Value>, down: fn(&Path) -> bool) -> Vec<Empty> {
        let at = "agent.wall.empties";
        let items = match said {
            None | Some(Value::Null) => return Vec::new(),
            Some(Value::Array(items)) => items,
            Some(_) => {
                check.problem(at, "must be a list");
                return Vec::new();
            }
        };
        let mut found = Vec::new();
        for item in items {
            let one = item.as_object().filter(|one| one.len() == 1).and_then(|one| one.iter().next());
            let one = one.and_then(|(is, path)| {
                let path = path.as_str().filter(|path| !path.is_empty() && down(Path::new(path)))?;
                matches!(is.as_str(), "file" | "folder")
                    .then(|| Empty { path: path.to_string(), folder: is == "folder" })
            });
            match one {
                Some(one) => found.push(one),
                None => check.problem(
                    at,
                    format!(
                        "`{}` is not `file:` or `folder:` and a path written from the home of whoever runs the \
                         program, such as `{{ file: .tool/trusted.toml }}`",
                        kernel::text::display(item)
                    ),
                ),
            }
        }
        found
    }

    /// Reads `agent.wall.empty`: what an empty one says, by the file.
    fn empty(check: &mut Check, said: Option<&Value>) -> BTreeMap<String, String> {
        let at = "agent.wall.empty";
        let map = match said {
            None | Some(Value::Null) => return BTreeMap::new(),
            Some(Value::Object(map)) => map,
            Some(_) => {
                check.problem(at, "must be a map of a file to what an empty one says, such as `\"{}\"`");
                return BTreeMap::new();
            }
        };
        let mut found = BTreeMap::new();
        for (file, says) in map {
            match says.as_str().filter(|says| says.len() <= LONGEST_EMPTY) {
                Some(says) => {
                    found.insert(file.clone(), says.to_string());
                }
                None => check.problem(
                    at,
                    format!("says of `{file}` what is not a text of {LONGEST_EMPTY} characters at most"),
                ),
            }
        }
        found
    }

    /// Says what of these lists cannot stand beside the others.
    fn holds_together(&self, check: &mut Check) {
        for stray in self.its_own.iter().filter(|path| !self.reads.contains(path)) {
            check.problem("agent.wall.its_own", format!("`{stray}` is not one of `reads`"));
        }
        let files = self.empties.iter().filter(|empty| !empty.folder).map(|empty| &empty.path);
        let files: Vec<&String> = files.chain(&self.reads).collect();
        for stray in self.empty.keys().filter(|file| !files.contains(file)) {
            check.problem(
                "agent.wall.empty",
                format!("`{stray}` is neither one of `reads` nor a file of `empties`"),
            );
        }
        let clashes =
            |one: &str, other: &str| Path::new(one).starts_with(other) || Path::new(other).starts_with(one);
        for Empty { path, .. } in &self.empties {
            let named = self.signin.iter().chain(&self.reads).chain(&self.instructions);
            if let Some(other) = named.into_iter().find(|other| clashes(path, other)) {
                check.problem(
                    "agent.wall.empties",
                    format!("`{path}` is always empty, and `{other}` is shown there: name one of them"),
                );
            }
            // Shown whole, the folder is the person's own, and an empty file would be made in it.
            let kept = self.keeps.iter().any(|keeps| clashes(path, keeps));
            if kept && self.signin.is_empty() {
                check.problem(
                    "agent.wall.empties",
                    format!(
                        "`{path}` is of what the program keeps, which is shown whole and is the person's own where \
                         no `signin` is said: say that beside it"
                    ),
                );
            }
        }
    }

    /// What is laid empty in a home of an agent held to `read` or `edit`, each
    /// with whether it is a folder: all of `empties`, and of `reads` those that
    /// `shown` says the person's is not shown of.
    pub fn laid_empty<'a>(
        &'a self,
        shown: impl Fn(&Path) -> bool + 'a,
    ) -> impl Iterator<Item = (&'a Path, bool)> + 'a {
        let settings = self.reads.iter().filter(|read| !self.its_own.contains(read)).map(Path::new);
        let settings = settings.filter(move |read| !shown(read)).map(|read| (read, false));
        settings.chain(self.empties.iter().map(|empty| (Path::new(&empty.path), empty.folder)))
    }

    /// The same path from the top of a folder its program is pointed at in
    /// place of one it keeps; nothing for one that is in none.
    pub fn from_its_folder<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        let within = self.keeps.iter().find_map(|keeps| path.strip_prefix(keeps).ok())?;
        (!within.as_os_str().is_empty()).then_some(within)
    }

    /// The folder its program keeps its sign-in in, written from the home:
    /// what a folder a variable or a sign-in of the factory's points it at
    /// is in place of, with in it what this one has. `None` where the
    /// package says no sign-in, or that the whole folder is one: what is in
    /// such a folder cannot then be told from the sign-in.
    pub fn folder(&self) -> Option<&Path> {
        let held = |signin: &str| {
            let keeps = self.keeps.iter().map(Path::new).find(|keeps| Path::new(signin).starts_with(keeps));
            keeps.filter(|keeps| *keeps != Path::new(signin))
        };
        let folder = self.signin.iter().find_map(|signin| held(signin))?;
        (!self.signin.iter().any(|signin| Path::new(signin) == folder)).then_some(folder)
    }

    /// Its sign-in, from the top of such a folder.
    pub fn signin_within(&self) -> impl Iterator<Item = &Path> {
        self.within(&self.signin)
    }

    /// And what is only read, from there.
    pub fn reads_within(&self) -> impl Iterator<Item = &Path> {
        self.within(&self.reads)
    }

    fn within<'a>(&'a self, listed: &'a [String]) -> impl Iterator<Item = &'a Path> {
        listed.iter().filter_map(|path| self.from_its_folder(Path::new(path)))
    }
}

/// What a turn behind a wall is started with: how walls are held here,
/// what the program is shown, and what its package says it needs.
#[derive(Clone)]
pub struct Behind {
    pub walls: Walls,
    /// What the slot itself adds, apart from the program's own needs.
    pub reads: Vec<PathBuf>,
    pub changes: Vec<PathBuf>,
    pub shown: Shown,
    /// Folders of the program's own, from where its file is.
    pub beside: Vec<String>,
    /// Variables of the daemon's own environment the program keeps besides
    /// those every program behind a wall does: the ones its package says it
    /// would sign in by, for one that signs in as whoever runs the daemon.
    pub inherits: Vec<String>,
    /// Where its home is, as it is told: where the home of whoever runs
    /// the daemon is.
    pub home: Option<PathBuf>,
    /// What it may do with its project's repository ([`hosting::repository`]).
    pub git: Git,
    /// What it may only read against what its slot says, and why: what git
    /// goes by there could not be held.
    pub unheld: Option<Unheld>,
    /// Variables it is started with besides: who its commits are by,
    /// where it may make any.
    pub sets: Vec<(String, String)>,
    /// Where the file its program reads as its own standing instructions
    /// is, in the home of its own it is shown, for a turn where that file
    /// is the home's own: what it is and how it stands is written there
    /// before the turn (`Agents::briefed`). `None` where its package names
    /// no such file, or where what is there is not the factory's to write
    /// (the home of whoever runs the daemon is shown there, or a folder
    /// its program is pointed at in place of its home).
    pub instructions: Option<PathBuf>,
    /// Where its program keeps what it is asked: what it remembers of a
    /// conversation is carried on only in a home of the same kind.
    pub held_in: Home,
    /// Whether it is shown a folder of its own in place of one its program
    /// is pointed at ([`Needs::folder`]). A program from before showed that
    /// one whole, so what a turn it began keeps is there and not here.
    pub in_place: bool,
    /// The `PATH` its program itself is found along, where that is not the one
    /// it is told: folders were left out of that for the sake of what it runs.
    pub finds: Option<String>,
    /// Why its program is not to be started behind this wall after all, where
    /// something in the way of planning it could not be put right.
    pub cannot: Option<String>,
    /// What is done right before what holds the wall is started, told all it
    /// will show.
    pub readies: Option<Readies>,
}

/// Readies a home for a wall that shows this, or says why that cannot be.
type Readying = dyn Fn(&Shown) -> std::result::Result<(), String> + Send + Sync;

/// What readies a home for a wall that is about to be made over it. Where it
/// says why that cannot be, nothing is started.
#[derive(Clone)]
pub struct Readies(pub Arc<Readying>);

impl Behind {
    /// What `program` is started as behind this wall, told `path`: its name, or
    /// the file it was found as where another or none has that name along `path`.
    pub fn starts(&self, program: &str, path: &str) -> OsString {
        let first = |path: &str| {
            let folders: Vec<PathBuf> = std::env::split_paths(path).collect();
            let files = hosting::named::along(program, &folders, &hosting::named::runs_at);
            files.into_iter().next().map(|file| kernel::whole::whole(&file).unwrap_or(file))
        };
        match self.finds.as_deref().and_then(first) {
            Some(file) if first(path).as_ref() != Some(&file) => file.into(),
            _ => program.into(),
        }
    }

    /// What to start in place of the program so that it runs behind this wall,
    /// which shows `shown`: said last, with the home readied and everything
    /// that is shown looked up once more. The sentence says why not.
    pub fn held(&self, shown: &Shown) -> std::result::Result<Vec<OsString>, String> {
        if let Some(why) = &self.cannot {
            return Err(why.clone());
        }
        self.walls.can()?;
        if let Some(Readies(readies)) = &self.readies {
            readies(shown)?;
        }
        self.walls.held(shown)
    }
}

/// Where something a slot was told of is: written from the top, or from
/// the home of whoever runs the daemon (`~`).
pub fn place(written: &str, home: Option<&Path>) -> Option<PathBuf> {
    match written.strip_prefix('~') {
        Some(rest) => Some(home?.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(written)),
    }
}

/// Whether a wall was asked for, as it is said in a behaviour, a row or a
/// request: `on` or `off`, true or false. Nothing, or the empty text, says
/// nothing of it.
pub fn said(wall: Option<&Value>) -> Result<Option<bool>> {
    match wall {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(wall)) => Ok(Some(*wall)),
        Some(Value::String(wall)) if wall.is_empty() => Ok(None),
        Some(Value::String(wall)) if wall == "on" => Ok(Some(true)),
        Some(Value::String(wall)) if wall == "off" => Ok(Some(false)),
        Some(other) => Err(Error::invalid(format!(
            "an agent's `wall` is `on` or `off`, and not `{}`",
            kernel::text::display(other)
        ))),
    }
}

/// Words a program's failure says that tell why it failed, which no wall
/// is: what its account may spend or ask for is used up, or it is not
/// signed in. Lower case, looked for in what it said lower cased.
const NOT_THE_WALLS: &[&str] = &[
    "limit",
    "quota",
    "credit",
    "billing",
    "spend",
    "sign in",
    "sign-in",
    "signed in",
    "signed out",
    "log in",
    "logged in",
    "logged out",
    "login",
    "authenticat",
    "unauthori",
    "api key",
    "subscription",
];

/// Whether a wall may be why a program failed, by what it said: not where
/// it said a reason a wall cannot be, which is then said alone.
pub fn may_be_the_walls(message: &str) -> bool {
    let said = message.to_lowercase();
    !NOT_THE_WALLS.iter().any(|words| said.contains(words))
}

/// What is added to a failed turn's sentence when its program ran behind
/// a wall and ended by itself, and said nothing that a wall cannot be: the
/// wall may be why, and whoever reads the failure cannot see that from
/// what the program said.
pub fn hint(message: String, walled: bool, code: Option<i32>) -> String {
    if !walled || code.is_none() || !may_be_the_walls(&message) {
        return message;
    }
    format!(
        "{message} (Its program works behind a wall: it is shown its work, a home of its own, and what its \
         agent was told it may read and change. If something it needs was not there, `{} help wall` says how \
         to show it.)",
        brand::CLI
    )
}

/// What an agent's program sees of this device, as it is held while the
/// daemon runs, in the words every place that says it uses (`mw agent
/// list` and `add`, the card about an agent): what it sees, and how.
/// A slot says whether it asks for a wall; a factory started holding none
/// (`--walls off`) gives it none whatever it says, and is said so, since
/// its program then sees the device as whoever runs the daemon does.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Seen {
    /// Its work, or the whole device.
    pub what: String,
    /// How that is: behind a wall (and shown how many more places), or no
    /// wall and why.
    pub how: String,
    /// Whether its program is behind a wall now, for what is said only of
    /// one that is (what it may do with the repository).
    pub walled: bool,
}

/// What a slot that asks for a wall (`wall`) and is shown `more` places
/// besides its work sees, where the factory holds walls (`held`) or not.
pub fn seen(wall: bool, held: bool, more: usize) -> Seen {
    let device = |how: &str| Seen { what: "this device".into(), how: how.into(), walled: false };
    match (wall, held, more) {
        (false, ..) => device("no wall, as whoever runs the daemon"),
        (true, false, _) => device("no wall, since this factory holds none"),
        (true, true, 0) => Seen { what: "its work".into(), how: "behind a wall".into(), walled: true },
        (true, true, more) => Seen {
            what: "its work".into(),
            how: format!("behind a wall, and shown {more} more"),
            walled: true,
        },
    }
}
