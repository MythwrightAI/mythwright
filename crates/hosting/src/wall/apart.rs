//! A wall made by three holders, one inside another, out of the plan of one.
//!
//! What holds a wall runs as whoever runs the daemon, and has the whole device
//! at a path of its own while it lays one thing on another. To lay something in
//! a folder it makes the name there where it is not, and it follows a link. So
//! a program that may change such a folder, at work as the wall is made, could
//! put a link there and have the holder empty a file of the person's, or make
//! one, or show it. No look beforehand ends that: the folder can be moved aside
//! after any of them.
//!
//! So the holder that lays something in a folder has nothing else within its
//! reach ([`Plan::threefold`]):
//!
//! - **The first** shows the system and each thing this wall gives, every one at
//!   a private place, and nothing else of the device. What it shows it is handed
//!   held open (`super::opens`), and lays in folders of its own making.
//! - **The second** sees that and no more. In it each folder that something is
//!   laid in is put together by itself, under a name made for this one start. A
//!   link in one leads to nothing: not to the device, which is not there, and
//!   not to what else is given, whose name nobody can know.
//! - **The third** makes the wall of those: the view there was planned.
//!
//! **What is put together apart is said by one function** ([`Plan::apart`]), from
//! the plan itself: each folder that has anything laid inside it, whether this
//! wall gives it to be changed or only to be read, since another program may be
//! allowed to change what this one only reads; and each folder that is given to
//! be changed. No list of folders is kept, so a new way to give one is not
//! missed. A word of the plan that is not known here stops the start.
//!
//! The third lays one such folder in another where one is in the other, and
//! there a link still leads to what is laid already. No file is made by that,
//! since each is a folder. An empty folder could be: so the homes, and what of
//! the person's may be written, are laid after all that has nothing to do with
//! them ([`Places::in_order`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{SYSTEM, refused};

/// Where the first holder shows what it was handed, and the second puts folders
/// together: under a name of this one start's, in each.
const GIVEN: &str = "/given";
const PUT: &str = "/put";
/// Where a holder that is not one of the system's programs is shown to itself.
const HOLDER: &str = "/holds";
/// A file that is empty, laid over one that is not to be seen.
const NOTHING: &str = "/dev/null";

/// How one thing is laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum How {
    /// What is at another place, to be changed.
    Change,
    /// The same, to be read.
    Read,
    /// A device, given whole.
    Device,
    /// An empty folder of this wall's own; `shut`, nothing can be put in it.
    Empty { shut: bool },
    /// The system's processes, or its devices, as the holder makes them.
    Made(&'static str),
}

/// One thing the plan lays, and where.
#[derive(Clone, Debug)]
struct Layer {
    how: How,
    from: PathBuf,
    at: PathBuf,
}

/// The plan of one wall, read back from the words a holder is told.
#[derive(Debug)]
pub struct Plan {
    holder: PathBuf,
    /// What its view has of its own (`--unshare-…`).
    views: Vec<OsString>,
    layers: Vec<Layer>,
    /// The folder on this device that it leaves its mark in.
    mark: Option<PathBuf>,
    work: PathBuf,
}

/// Something that was opened to be handed to the first holder: the number it has
/// there, and whether it is a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handed {
    pub number: String,
    pub folder: bool,
}

impl Layer {
    /// Whether what is laid is the system's own, which every holder here shows at
    /// its own place: named, and not handed. No agent may put another there.
    fn is_the_systems(&self) -> bool {
        let systems = || SYSTEM.iter().any(|system| self.from == Path::new(system));
        self.from == Path::new(NOTHING) || (self.how == How::Read && systems())
    }

    /// Whether it is something of the device's that has to be handed.
    fn is_handed(&self) -> bool {
        matches!(self.how, How::Change | How::Read) && !self.is_the_systems()
    }

    /// Whether other things can be laid in it that a program outside could reach.
    fn can_hold(&self) -> bool {
        matches!(self.how, How::Change | How::Read) && self.from != Path::new(NOTHING)
    }
}

/// What a plan lays, by where: a project with some hundred worktrees has many
/// hundreds of things laid, and each is asked what it is in.
struct Places<'a> {
    layers: &'a [Layer],
    /// The last that is laid at each place.
    at: HashMap<&'a Path, usize>,
    /// The layers that are seen: not those that a later one at the very same
    /// place covers, with which nothing of them is left.
    seen: Vec<usize>,
    /// Those of them that something is laid inside.
    holding: HashSet<usize>,
}

impl Places<'_> {
    fn apart(&self, is_folder: &dyn Fn(&Path) -> bool) -> Vec<usize> {
        let changed = |layer: &Layer| layer.how == How::Change && is_folder(&layer.from);
        let is_apart = |nth: &usize| self.holding.contains(nth) || changed(&self.layers[*nth]);
        self.seen.iter().copied().filter(is_apart).collect()
    }

    /// Of `folders`, each that `nth` is laid inside, the nearest first.
    fn all_around<'b>(&'b self, nth: usize, folders: &'b HashSet<usize>) -> impl Iterator<Item = usize> + 'b {
        let around = self.layers[nth].at.ancestors().skip(1);
        around.filter_map(|around| self.at.get(around).copied()).filter(|around| folders.contains(around))
    }

    fn around(&self, nth: usize, folders: &HashSet<usize>) -> Option<usize> {
        self.all_around(nth, folders).next()
    }

    /// The order those of `apart` are laid in, one that is in another after that
    /// one. First what is in a folder that is not a home's, where somebody else
    /// may have a link in the way, with what has to be there for it: as little
    /// as can be is laid by then. After those what nobody else can be in the way
    /// of; and `last` (the homes, and what of the person's may be written) as
    /// late as all that lets them be.
    fn in_order(&self, apart: &[usize], last: &[PathBuf]) -> Vec<usize> {
        let all: HashSet<usize> = apart.iter().copied().collect();
        let is_last = |nth: usize| last.contains(&self.layers[nth].at);
        let in_others = |nth: usize| self.around(nth, &all).is_some_and(|around| !is_last(around));
        // Those that hold one of the first kind, and one of the second.
        let holds = |wanted: &dyn Fn(usize) -> bool| -> HashSet<usize> {
            let wanted = apart.iter().filter(|nth| wanted(**nth));
            wanted.flat_map(|nth| self.all_around(*nth, &all)).collect()
        };
        let (holds_others, holds_more) = (holds(&in_others), holds(&|nth| !is_last(nth)));
        let rank = |nth: usize| match nth {
            nth if in_others(nth) || holds_others.contains(&nth) => 0,
            nth if !is_last(nth) || holds_more.contains(&nth) => 1,
            _ => 2,
        };
        // By that, and in the order of the plan, which says the outer before the
        // inner. What holds another is never of a later kind than it.
        let mut order = apart.to_vec();
        order.sort_by_key(|nth| (rank(*nth), *nth));
        order
    }
}

/// What a holder is told, said a few words at a time.
#[derive(Default)]
struct Told(Vec<OsString>);

impl Told {
    fn say(&mut self, words: &[&dyn AsRef<std::ffi::OsStr>]) {
        self.0.extend(words.iter().map(|word| word.as_ref().to_os_string()));
    }

    /// Lays `how` at `at`, taking what is shown from `from` in the view around.
    fn lays(&mut self, how: How, from: &Path, at: &Path) {
        match how {
            How::Change => self.say(&[&"--bind", &from, &at]),
            How::Read => self.say(&[&"--ro-bind", &from, &at]),
            How::Device => self.say(&[&"--dev-bind", &from, &at]),
            How::Empty { shut } => {
                self.say(&[&"--tmpfs", &at]);
                if shut {
                    self.say(&[&"--remount-ro", &at]);
                }
            }
            How::Made(word) => self.say(&[&word, &at]),
        }
    }
}

impl Plan {
    /// Reads what one holder would be told ([`super::Walls::behind`]), up to the
    /// `--` the program follows. The sentence says which word is not known: what
    /// it would show, and where, cannot then be seen to.
    pub fn read(words: &[OsString]) -> Result<Plan, String> {
        let unknown = |word: &OsString| {
            format!(
                "the plan of the wall says `{}`, which this program does not know",
                word.to_string_lossy()
            )
        };
        let (holder, mut rest) = words.split_first().ok_or("the plan of the wall is empty")?;
        let mut plan = Plan {
            holder: holder.into(),
            views: Vec::new(),
            layers: Vec::new(),
            mark: None,
            work: PathBuf::from("/"),
        };
        while let Some(word) = rest.first() {
            let said = word.to_str().ok_or_else(|| unknown(word))?;
            let place = |nth: usize| rest.get(nth).map(PathBuf::from).ok_or_else(|| unknown(word));
            let mut lays = |how, from: PathBuf, at: PathBuf| plan.layers.push(Layer { how, from, at });
            let takes = match said {
                "--" => return Ok(plan),
                view if view.starts_with("--unshare-") => {
                    plan.views.push(word.clone());
                    1
                }
                "--proc" => (lays(How::Made("--proc"), PathBuf::new(), place(1)?), 2).1,
                "--dev" => (lays(How::Made("--dev"), PathBuf::new(), place(1)?), 2).1,
                "--tmpfs" => (lays(How::Empty { shut: false }, PathBuf::new(), place(1)?), 2).1,
                "--bind" if place(2)? == Path::new(refused::AT) => {
                    // Its last step, whole: nothing of it is laid in anything.
                    let step = refused::told(&place(1)?);
                    if rest.get(..step.len()) != Some(&step[..]) {
                        return Err(unknown(word));
                    }
                    plan.mark = Some(place(1)?);
                    step.len()
                }
                "--bind" => (lays(How::Change, place(1)?, place(2)?), 3).1,
                "--ro-bind" => (lays(How::Read, place(1)?, place(2)?), 3).1,
                "--dev-bind" => (lays(How::Device, place(1)?, place(2)?), 3).1,
                "--remount-ro" => {
                    let at = place(1)?;
                    match plan.layers.last_mut() {
                        Some(last) if last.at == at && matches!(last.how, How::Empty { .. }) => {
                            last.how = How::Empty { shut: true };
                        }
                        _ => return Err(unknown(word)),
                    }
                    2
                }
                "--chdir" => {
                    plan.work = place(1)?;
                    2
                }
                _ => return Err(unknown(word)),
            };
            rest = &rest[takes..];
        }
        Err("the plan of the wall does not end".into())
    }

    /// Everything of the device that the first holder is to be handed, each once
    /// and in the order of [`Plan::handed`]: what is to be opened, by no link.
    pub fn opens(&self) -> Vec<&Path> {
        self.handed().into_iter().map(|(_, from)| from).collect()
    }

    fn handed(&self) -> Vec<(How, &Path)> {
        let mark = self.mark.iter().map(|folder| (How::Change, folder.as_path()));
        let laid = self.places().seen.into_iter().map(|nth| &self.layers[nth]);
        let laid = laid.filter(|layer| layer.is_handed()).map(|layer| (layer.how, layer.from.as_path()));
        let own = (!self.holder_is_the_systems()).then_some((How::Read, self.holder.as_path()));
        let mut known = HashSet::new();
        own.into_iter().chain(laid).chain(mark).filter(|one| known.insert(*one)).collect()
    }

    fn holder_is_the_systems(&self) -> bool {
        SYSTEM.iter().any(|system| self.holder.starts_with(system))
    }

    fn places(&self) -> Places<'_> {
        let at: HashMap<&Path, usize> =
            self.layers.iter().enumerate().map(|(nth, layer)| (layer.at.as_path(), nth)).collect();
        let seen: Vec<usize> =
            (0..self.layers.len()).filter(|nth| at[self.layers[*nth].at.as_path()] == *nth).collect();
        let around = seen.iter().flat_map(|nth| self.layers[*nth].at.ancestors().skip(1));
        let holding = around.filter_map(|around| at.get(around).copied());
        let holding = holding.filter(|nth| self.layers[*nth].can_hold()).collect();
        Places { layers: &self.layers, at, seen, holding }
    }

    /// Which of the layers are put together apart: every folder that something is
    /// laid inside, however this wall gives it, and every one that is given to be
    /// changed, which `is_folder` tells from a file.
    pub fn apart(&self, is_folder: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
        self.places().apart(is_folder).into_iter().map(|nth| self.layers[nth].at.clone()).collect()
    }

    /// What the first holder is told, with the other two after it, up to the `--`
    /// the program follows. `handed` is what was opened of [`Plan::opens`], in its
    /// order, and `name` one that nobody can know before this start.
    pub fn threefold(&self, handed: &[Handed], last: &[PathBuf], name: &str) -> Vec<OsString> {
        let given = self.handed();
        let place = |under: &str, nth: usize| PathBuf::from(format!("{under}/{name}/{nth}"));
        let numbers: HashMap<(How, &Path), usize> =
            given.iter().enumerate().map(|(nth, one)| (*one, nth)).collect();
        let number = |how: How, from: &Path| numbers.get(&(how, from)).copied();
        // Where the view of the holder before shows what a layer takes.
        let source = |layer: &Layer| match number(layer.how, &layer.from) {
            Some(nth) if layer.is_handed() => place(GIVEN, nth),
            _ => layer.from.clone(),
        };
        // Asked only of what is given to be changed.
        let is_folder = |from: &Path| {
            number(How::Change, from).and_then(|nth| handed.get(nth)).is_some_and(|one| one.folder)
        };
        let places = self.places();
        let order = places.in_order(&places.apart(&is_folder), last);
        let apart: HashSet<usize> = order.iter().copied().collect();
        // Those that something is laid in, each with what is, but for what is apart itself.
        let mut together: BTreeMap<usize, Vec<usize>> =
            order.iter().filter(|nth| places.holding.contains(nth)).map(|nth| (*nth, Vec::new())).collect();
        // What is in no folder; and where the whole device is shown, the devices and
        // the processes in it, which the last holder has to make: a device does not
        // open where it is shown from a view around.
        let (mut at_the_top, mut on_the_device) = (Vec::new(), Vec::new());
        for nth in places.seen.iter().copied().filter(|nth| !apart.contains(nth)) {
            let around = places.around(nth, &places.holding);
            let whole = around.is_some_and(|around| self.layers[around].at == Path::new("/"));
            match around.and_then(|around| together.get_mut(&around)) {
                Some(_) if whole && matches!(self.layers[nth].how, How::Made(_) | How::Device) => {
                    on_the_device.push(nth)
                }
                Some(inside) => inside.push(nth),
                None => at_the_top.push(nth),
            }
        }
        let holder = match self.holder_is_the_systems() {
            true => self.holder.clone(),
            false => Path::new(HOLDER).join(self.holder.file_name().unwrap_or_default()),
        };

        let (mut first, mut second, mut third) = (Told::default(), Told::default(), Told::default());
        first.say(&[&self.holder]);
        second.say(&[&holder]);
        third.say(&[&holder]);
        for told in [&mut first, &mut second] {
            told.say(&[&"--unshare-user"]);
            for system in SYSTEM.iter().filter(|system| Path::new(system).exists()) {
                told.say(&[&"--ro-bind", system, system]);
            }
            // A holder begins by laying a view of its own on `/tmp`.
            told.say(&[&"--proc", &"/proc", &"--dev", &"/dev", &"--dir", &"/tmp"]);
            for device in self.layers.iter().filter(|layer| layer.how == How::Device) {
                told.lays(How::Device, &device.from, &device.at);
            }
        }
        for (nth, (how, from)) in given.iter().enumerate() {
            let Some(one) = handed.get(nth) else { continue };
            let how = if *how == How::Change { "--bind-fd" } else { "--ro-bind-fd" };
            let own = nth == 0 && !self.holder_is_the_systems() && *from == self.holder;
            first.say(&[&how, &one.number, &if own { holder.clone() } else { place(GIVEN, nth) }]);
        }
        if !self.holder_is_the_systems() {
            second.lays(How::Read, &holder, &holder);
        }

        third.0.extend(self.views.iter().cloned());
        let mut passed = HashSet::new();
        // What the third takes as the first showed it, the second passes on.
        let mut passes = |second: &mut Told, how: How, from: &Path| {
            if let Some(nth) = number(how, from).filter(|nth| passed.insert(*nth)) {
                second.lays(how, &place(GIVEN, nth), &place(GIVEN, nth));
            }
        };
        for nth in at_the_top {
            let layer = &self.layers[nth];
            if layer.is_handed() {
                passes(&mut second, layer.how, &layer.from);
            }
            third.lays(layer.how, &source(layer), &layer.at);
        }
        for (folder, inside) in &together {
            let (base, here) = (&self.layers[*folder], place(PUT, *folder));
            second.lays(base.how, &source(base), &here);
            // What may be written comes last: a link in the folder leads to what
            // is laid in it already.
            let (written, read): (Vec<&Layer>, Vec<&Layer>) =
                inside.iter().map(|nth| &self.layers[*nth]).partition(|layer| layer.how == How::Change);
            for layer in read.into_iter().chain(written) {
                let within = layer.at.strip_prefix(&base.at).unwrap_or(&layer.at);
                second.lays(layer.how, &source(layer), &here.join(within));
            }
        }
        for nth in order {
            let layer = &self.layers[nth];
            if together.contains_key(&nth) {
                // Each mount in it stays as it was laid, to be read or changed.
                third.lays(How::Change, &place(PUT, nth), &layer.at);
            } else {
                passes(&mut second, layer.how, &layer.from);
                third.lays(layer.how, &source(layer), &layer.at);
            }
            if layer.at == Path::new("/") {
                for nth in &on_the_device {
                    let layer = &self.layers[*nth];
                    third.lays(layer.how, &layer.from, &layer.at);
                }
            }
        }
        if let Some(mark) = &self.mark {
            passes(&mut second, How::Change, mark);
            let shown = number(How::Change, mark).map(|nth| place(GIVEN, nth));
            third.0.extend(shown.iter().flat_map(|shown| refused::told(shown)));
        }
        for told in [&mut first, &mut second] {
            told.say(&[&"--remount-ro", &"/", &"--chdir", &"/", &"--"]);
        }
        third.say(&[&"--chdir", &self.work, &"--"]);
        first.0.into_iter().chain(second.0).chain(third.0).collect()
    }
}

/// What a holder said of one of its private places, without the name of it: that
/// is of the one start, and tells whoever reads it nothing.
pub fn plain(said: &str) -> std::borrow::Cow<'_, str> {
    if ![GIVEN, PUT].iter().any(|under| said.contains(&format!("{under}/")))
        && !said.contains("/proc/self/fd/")
    {
        return said.into();
    }
    let mut text = said.to_string();
    for under in [GIVEN, PUT] {
        let mut from = 0;
        while let Some(at) = text[from..].find(&format!("{under}/")).map(|at| at + from) {
            let name = at + under.len() + 1;
            let ends = |start: usize, is: fn(char) -> bool| {
                text[start..].find(|c: char| !is(c)).map_or(text.len(), |len| start + len)
            };
            let after = ends(name, |c| c.is_ascii_lowercase() || c.is_ascii_digit());
            if after - name != NAME || !text[after..].starts_with('/') {
                from = name;
                continue;
            }
            let number = ends(after + 1, |c| c.is_ascii_digit());
            let start = ["/oldroot", "/newroot"].iter().find(|root| text[..at].ends_with(**root));
            text.replace_range(at - start.map_or(0, |root| root.len())..number, PRIVATE);
            from = at.saturating_sub(start.map_or(0, |root| root.len())) + PRIVATE.len();
        }
    }
    let mut from = 0;
    while let Some(at) = text[from..].find("bwrap: ").and_then(|_| text[from..].find("/proc/self/fd/")) {
        let at = from + at;
        let digits =
            text[at + 14..].find(|c: char| !c.is_ascii_digit()).map_or(text.len(), |len| at + 14 + len);
        text.replace_range(at..digits, PRIVATE);
        from = at + PRIVATE.len();
    }
    text.into()
}

/// How long the name of one start is (`kernel::id::secret`).
const NAME: usize = 52;
/// What is said in the place of a private one.
const PRIVATE: &str = "<a folder it is shown>";
