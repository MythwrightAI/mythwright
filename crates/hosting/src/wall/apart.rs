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
//!   laid in is put together by itself. A link in one leads to nothing: not to
//!   the device, which is not there, and not to what else is given.
//! - **The third** makes the wall of those: the view there was planned.
//!
//! **Each private place has a name of its own, made for this one start.** One
//! name for them all with a number for each would not do: a link out of one, up
//! and down again (`../7`), says no name, and a number is soon guessed.
//!
//! **The system's folders, and the devices, are laid after all that is laid in a
//! folder others may change**, by the second and by the third. They are the only
//! places anybody knows the path of, and a link could have something lie over
//! one: the program behind the wall would then run what another put there. Laid
//! after, they cover it. They are taken from a private place too, since a link
//! could else cover where they are taken from. A link to the very top of the view,
//! or to where things are put together, is asked after each time by a word that
//! stops the holder where an empty folder laid before is gone.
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
//! them ([`Places::in_order`]). What is left is said in
//! `docs/working/security.md`: such a link can have the inner folder lie over
//! another that is laid already and is not the system's, in this one view.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{SYSTEM, refused};

/// Where the first holder shows what it was handed, and the second puts folders
/// together: under a name of this one start's, in each.
const GIVEN: &str = "/given";
const PUT: &str = "/put";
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

    /// Where on the device each place is that this wall lays nothing on, or an empty
    /// folder, in something that it shows. Nothing there is handed, so whether a link
    /// was put there since it was planned is to be asked. In a wall that shows the
    /// whole device a place that is a link is the system's.
    pub(super) fn covers(&self) -> Vec<PathBuf> {
        let places = self.places();
        let covered = places.seen.iter().filter_map(|nth| {
            let layer = &self.layers[*nth];
            let is_none = layer.from == Path::new(NOTHING) || matches!(layer.how, How::Empty { .. });
            let around = &self.layers[places.around(*nth, &places.holding).filter(|_| is_none)?];
            let within = layer.at.strip_prefix(&around.at).ok()?;
            (around.at != Path::new("/")).then(|| around.from.join(within))
        });
        covered.collect()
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
    /// order, and `name` says another each time, that nobody can know before.
    pub fn threefold(
        &self,
        handed: &[Handed],
        last: &[PathBuf],
        name: &mut dyn FnMut() -> String,
    ) -> Vec<OsString> {
        let given = self.handed();
        // Each has a name of its own right below, and no number beside another's:
        // a link out of one, up and down again, would have only that to guess.
        let mut place = |under: &str| Path::new(under).join(name());
        let shown: Vec<PathBuf> = given.iter().map(|_| place(GIVEN)).collect();
        // The system's folders and the devices are at their own places in every view,
        // where a link could have something lie over them. So the first shows them
        // here too, and whoever comes after takes them from here.
        let (systems, devices) = (place(GIVEN), place(GIVEN));
        let dev = Path::new("/dev");
        let there: Vec<&Path> = SYSTEM.iter().map(Path::new).filter(|system| system.exists()).collect();
        // One that is a link into another of them (`/bin`) is taken from there: each
        // thing that is laid has the holder read all that is mounted once more.
        let led: HashMap<&Path, PathBuf> = there
            .iter()
            .filter_map(|system| Some((*system, kernel::whole::whole(system).ok()?)))
            .filter(|(system, to)| to != system && there.iter().any(|one| to.starts_with(one)))
            .collect();
        let the_systems = |from: &Path| match from.strip_prefix(dev) {
            Ok(device) => devices.join(device),
            _ => {
                let from = led.get(from).map_or(from, PathBuf::as_path);
                systems.join(from.strip_prefix("/").unwrap_or(from))
            }
        };
        let numbers: HashMap<(How, &Path), usize> =
            given.iter().enumerate().map(|(nth, one)| (*one, nth)).collect();
        let number = |how: How, from: &Path| numbers.get(&(how, from)).copied();
        // Where the view of the holder before shows what a layer takes.
        let source = |layer: &Layer| match number(layer.how, &layer.from) {
            Some(nth) if layer.is_handed() => shown[nth].clone(),
            _ if layer.how == How::Device || layer.is_the_systems() => the_systems(&layer.from),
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
        let mut together: HashMap<usize, (PathBuf, Vec<usize>)> = order
            .iter()
            .filter(|nth| places.holding.contains(nth))
            .map(|nth| (*nth, (place(PUT), Vec::new())))
            .collect();
        // What is in no folder; and where the whole device is shown, the devices and
        // the processes in it, which the last holder lays: a device does not open
        // where it was laid as a file is.
        let (mut at_the_top, mut on_the_device) = (Vec::new(), Vec::new());
        for nth in places.seen.iter().copied().filter(|nth| !apart.contains(nth)) {
            let around = places.around(nth, &places.holding);
            let whole = around.is_some_and(|around| self.layers[around].at == Path::new("/"));
            match around.and_then(|around| together.get_mut(&around)) {
                Some(_) if whole && matches!(self.layers[nth].how, How::Made(_) | How::Device) => {
                    on_the_device.push(nth)
                }
                Some((_, inside)) => inside.push(nth),
                None => at_the_top.push(nth),
            }
        }
        // What is the holder's or the system's own at the top of the view is laid
        // after all that is laid in a folder another program may change: a link
        // there could have that lie over it. But for one that such a folder is in.
        let top = |nth: usize| self.layers[nth].at.parent() == Some(Path::new("/"));
        let holds_apart: HashSet<&Path> =
            order.iter().flat_map(|nth| self.layers[*nth].at.ancestors().skip(1)).collect();
        let covers = |nth: usize| top(nth) && !holds_apart.contains(self.layers[nth].at.as_path());
        let covering: HashSet<&Path> =
            at_the_top.iter().filter(|nth| covers(**nth)).map(|nth| self.layers[*nth].at.as_path()).collect();
        let (after, before): (Vec<usize>, Vec<usize>) = at_the_top
            .into_iter()
            .partition(|nth| self.layers[*nth].at.ancestors().any(|around| covering.contains(around)));
        // Where the whole device is shown the system's are in it, and laid again:
        // but for one that the plan lays, or lays something in, and one that is a link
        // there too, into another.
        let laid: HashSet<&Path> = self.layers.iter().flat_map(|layer| layer.at.ancestors()).collect();
        let whole = places.at.get(Path::new("/")).is_some_and(|nth| apart.contains(nth));
        let again = there.iter().filter(|at| whole && !laid.contains(*at) && !led.contains_key(*at));
        // One that is not the system's is the first thing handed.
        let holder = if self.holder_is_the_systems() { &self.holder } else { &shown[0] };

        let (mut first, mut second, mut third) = (Told::default(), Told::default(), Told::default());
        first.say(&[&self.holder, &"--unshare-user"]);
        second.say(&[holder, &"--unshare-user"]);
        third.say(&[holder]);
        // A holder begins by laying a view of its own on `/tmp`.
        first.say(&[&"--proc", &"/proc", &"--dev", &dev, &"--dir", &"/tmp", &"--dev", &devices]);
        there.iter().for_each(|system| first.lays(How::Read, system, system));
        for system in there.iter().filter(|system| !led.contains_key(*system)) {
            first.lays(How::Read, system, &the_systems(system));
        }
        // Nothing but a device under `/dev` is given (`Shown::device`).
        for device in self.layers.iter().filter(|layer| layer.how == How::Device) {
            first.lays(How::Device, &device.from, &the_systems(&device.from));
        }
        second.lays(How::Read, &systems, &systems);
        second.lays(How::Device, &devices, &devices);
        for ((how, _), (one, at)) in given.iter().zip(handed.iter().zip(&shown)) {
            let how = if *how == How::Change { "--bind-fd" } else { "--ro-bind-fd" };
            first.say(&[&how, &one.number, at]);
        }

        // A link can have something lie over the very top a holder lays all in, or
        // over where it puts things together. An empty folder laid before is asked
        // after each time: with that gone the holder stops, and starts nothing.
        let (stands, stands_last) = (place(PUT), place("/dev"));
        // Asked so, since any other word has the holder read all that is mounted.
        let asks = |told: &mut Told, at: &Path| told.say(&[&"--chmod", &"0755", &at]);
        // What the second passes on to the third, as the first showed it.
        let mut passing: Vec<usize> = if self.holder_is_the_systems() { Vec::new() } else { vec![0] };
        // The devices are laid as the first made them, and all else as it is planned.
        let laid_last = |told: &mut Told, layer: &Layer| match layer.how {
            How::Made("--dev") if layer.at == dev => told.lays(How::Device, &devices, dev),
            how => told.lays(how, &source(layer), &layer.at),
        };
        let mut putting = Told::default();
        putting.say(&[&"--dir", &stands]);

        third.0.extend(self.views.iter().cloned());
        for nth in before {
            let layer = &self.layers[nth];
            passing.extend(number(layer.how, &layer.from).filter(|_| layer.is_handed()));
            third.lays(layer.how, &source(layer), &layer.at);
        }
        if !whole {
            third.say(&[&"--dir", &stands_last]);
        }
        for nth in order {
            let layer = &self.layers[nth];
            if let Some((here, inside)) = together.get(&nth) {
                putting.lays(layer.how, &source(layer), here);
                // What may be written comes last: a link in the folder leads to what
                // is laid in it already.
                let (written, read): (Vec<&Layer>, Vec<&Layer>) =
                    inside.iter().map(|nth| &self.layers[*nth]).partition(|layer| layer.how == How::Change);
                for one in read.into_iter().chain(written) {
                    let within = one.at.strip_prefix(&layer.at).unwrap_or(&one.at);
                    putting.lays(one.how, &source(one), &here.join(within));
                }
                asks(&mut putting, &stands);
                // Each mount in it stays as it was laid, to be read or changed.
                third.lays(How::Change, here, &layer.at);
            } else {
                passing.extend(number(layer.how, &layer.from).filter(|_| layer.is_handed()));
                third.lays(layer.how, &source(layer), &layer.at);
            }
            if layer.at == Path::new("/") {
                // The device's own cannot have a folder made in it.
                third.say(&[&"--tmpfs", &dev, &"--dir", &stands_last]);
            } else if places.around(nth, &apart).is_some() {
                asks(&mut third, &stands_last);
            }
        }
        if whole && !laid.contains(dev) {
            third.lays(How::Device, &devices, dev);
        }
        again.for_each(|system| third.lays(How::Read, &the_systems(system), system));
        for nth in on_the_device.into_iter().chain(after) {
            let layer = &self.layers[nth];
            passing.extend(number(layer.how, &layer.from).filter(|_| layer.is_handed()));
            laid_last(&mut third, layer);
        }
        if let Some(nth) = self.mark.as_deref().and_then(|mark| number(How::Change, mark)) {
            passing.push(nth);
            third.0.extend(refused::told(&shown[nth]));
        }

        let mut passed = HashSet::new();
        for nth in passing.into_iter().filter(|nth| passed.insert(*nth)) {
            second.lays(given[nth].0, &shown[nth], &shown[nth]);
        }
        second.0.extend(putting.0);
        // After all of that, as in the last: the holder there is started from these.
        there.iter().for_each(|system| second.lays(How::Read, &the_systems(system), system));
        second.lays(How::Device, &devices, dev);
        second.say(&[&"--proc", &"/proc", &"--dir", &"/tmp"]);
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
    const PRIVATELY: [&str; 3] = [GIVEN, PUT, "/dev"];
    if !PRIVATELY.iter().any(|under| said.contains(&format!("{under}/"))) && !said.contains("/proc/self/fd/")
    {
        return said.into();
    }
    let mut text = said.to_string();
    for under in PRIVATELY {
        let mut from = 0;
        while let Some(at) = text[from..].find(&format!("{under}/")).map(|at| at + from) {
            let name = at + under.len() + 1;
            let ends = |start: usize, is: fn(char) -> bool| {
                text[start..].find(|c: char| !is(c)).map_or(text.len(), |len| start + len)
            };
            let after = ends(name, |c| c.is_ascii_lowercase() || c.is_ascii_digit());
            if after - name != NAME {
                from = name;
                continue;
            }
            let start = ["/oldroot", "/newroot"].iter().find(|root| text[..at].ends_with(**root));
            text.replace_range(at - start.map_or(0, |root| root.len())..after, PRIVATE);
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
pub(crate) const PRIVATE: &str = "<a folder it is shown>";
