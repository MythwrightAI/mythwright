//! Where a project's captured exports are kept (card 1120, O6; `docs/design/otel.md` §11): a folder of the data
//! folder's archive, `archive/otlp/<project>/`, beside its archive of runs (`archive/runs/<project>/`), holding a file
//! a day and signal, `<day>.<signal>.jsonl.gz`, the day of UTC a request came in.
//!
//! A file is a series of gzip members, one a request, each one line: the request as it is captured
//! (`crate::captured`), OTLP's JSON, ending in a newline. So `zcat` of a file is a file of requests in the order they
//! came, one a line, as a tool that replays OTLP's JSON reads them; and the time each came is its member's own
//! (the gzip header's `MTIME`, to the second), never a field added to the request. A member is written whole with one
//! write after the request's events are kept; one cut short by a stop is the file's last, and reading stops there.
//!
//! What is kept is bounded twice: by the bytes a day the project allows (counted as kept, compressed, over its three
//! signals' files of the day), past which a request is not captured, and by its days, past which the project's night
//! deletes a day's files whole ([`Captures::trim`]).

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use flate2::{Compression, GzBuilder};

use crate::setting::Capture;
use crate::way::Signal;

/// The folder of a data folder's archive the captures are kept in, and that archive's folder.
pub const FOLDER: &str = "otlp";
pub const ARCHIVE: &str = "archive";
/// What a day's file of a signal is called after its day and signal.
const ENDING: &str = ".jsonl.gz";
/// The most one member is read to: more than one request may be, written out.
const MOST_LINE: u64 = 256 * 1024 * 1024;
const DAY_MS: i64 = 86_400_000;

/// Every write, trim and removal of captures, one at a time: a member is appended whole, and a day's file is never
/// removed while one is being written to it.
static WRITING: Mutex<()> = Mutex::new(());

/// A factory's captures.
#[derive(Clone, Debug)]
pub struct Captures {
    root: PathBuf,
}

/// What a capture came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Kept, in so many bytes.
    Written(u64),
    /// Not kept: the day's bytes are spent.
    Full,
}

/// What a project's captures hold now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Their bytes, compressed as kept.
    pub bytes: u64,
    /// Their files.
    pub files: u64,
    /// When the first request kept came, in milliseconds (to the second).
    pub from: Option<i64>,
    /// The bytes kept today, which the day's limit counts.
    pub today: u64,
}

impl Held {
    /// As a project's Telemetry says it, beside what its captures are held to: whether it captures, its days and its
    /// bytes a day, what is kept, from when, and whether today's bytes are spent.
    pub fn said(&self, capture: &Capture) -> serde_json::Value {
        serde_json::json!({
            "on": capture.on, "days": capture.days, "bytes_per_day": capture.per_day,
            "bytes": self.bytes, "files": self.files, "from": self.from, "today": self.today,
            "full": self.today >= capture.per_day,
        })
    }
}

/// What a trim took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trimmed {
    pub files: u64,
    pub bytes: u64,
}

/// What a reading of a window came to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// The requests handed on.
    pub requests: u64,
    /// The files whose last member was cut short, read to there.
    pub cut: u64,
}

impl Captures {
    /// The captures of the factory whose data folder is `data`.
    pub fn under(data: &Path) -> Captures {
        Captures { root: data.join(ARCHIVE).join(FOLDER) }
    }

    /// A project's folder: none for an id that is not one plain name.
    fn folder(&self, project: &str) -> Option<PathBuf> {
        let plain = !project.is_empty()
            && !project.starts_with('.')
            && project.chars().all(|letter| letter.is_ascii_alphanumeric() || "-_.".contains(letter));
        plain.then(|| self.root.join(project))
    }

    /// Appends `line`, a request of `signal` captured at `at`, to its day's file, where the project's captures of the
    /// day with it come to no more than `per_day` bytes.
    pub fn keep(
        &self,
        project: &str,
        signal: Signal,
        at: i64,
        line: &[u8],
        per_day: u64,
    ) -> io::Result<Kept> {
        let Some(folder) = self.folder(project) else { return Ok(Kept::Full) };
        let mut member =
            GzBuilder::new().mtime((at.max(0) / 1000) as u32).write(Vec::new(), Compression::default());
        member.write_all(line)?;
        let member = member.finish()?;
        let _writing = WRITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let day = day_of(at);
        if today(&folder, &day) + member.len() as u64 > per_day {
            return Ok(Kept::Full);
        }
        private_dir(&folder)?;
        let mut file = append(&folder.join(format!("{day}.{}{ENDING}", signal.word())))?;
        file.write_all(&member)?;
        Ok(Kept::Written(member.len() as u64))
    }

    /// What `project`'s captures hold, on the day `now` is in.
    pub fn held(&self, project: &str, now: i64) -> io::Result<Held> {
        let mut held = Held::default();
        let Some(folder) = self.folder(project) else { return Ok(held) };
        let mut files = files(&folder)?;
        files.sort();
        let day = day_of(now);
        for (on, _, path) in &files {
            let bytes = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
            held.bytes += bytes;
            held.files += 1;
            if *on == day {
                held.today += bytes;
            }
        }
        held.from = files.iter().filter_map(|(.., path)| first_at(path)).min();
        Ok(held)
    }

    /// Hands `each` the requests of `signal` captured from `from` until before `to` (milliseconds, to the second), in
    /// the order they came, each with when; `each` says whether to go on.
    pub fn read(
        &self,
        project: &str,
        signal: Signal,
        (from, to): (i64, i64),
        mut each: impl FnMut(i64, Vec<u8>) -> bool,
    ) -> io::Result<Reading> {
        let mut read = Reading::default();
        let Some(folder) = self.folder(project) else { return Ok(read) };
        let mut files: Vec<_> =
            files(&folder)?.into_iter().filter(|(_, of, _)| *of == signal.word()).collect();
        files.sort();
        for (day, _, path) in files {
            let start = start_of(&day).unwrap_or(0);
            if start >= to || start + DAY_MS <= from {
                continue;
            }
            let mut reader = BufReader::new(File::open(&path)?);
            loop {
                if reader.fill_buf()?.is_empty() {
                    break;
                }
                let mut member = flate2::bufread::GzDecoder::new(reader);
                let mut line = Vec::new();
                if member.by_ref().take(MOST_LINE).read_to_end(&mut line).is_err() {
                    read.cut += 1;
                    break;
                }
                let at = member.header().map_or(0, |header| i64::from(header.mtime()) * 1000);
                reader = member.into_inner();
                if at < from || at >= to {
                    continue;
                }
                read.requests += 1;
                if !each(at, line) {
                    return Ok(read);
                }
            }
        }
        Ok(read)
    }

    /// Deletes the files of `project`'s days whose every request is older than `days` days at `now`.
    pub fn trim(&self, project: &str, days: u32, now: i64) -> io::Result<Trimmed> {
        let mut trimmed = Trimmed::default();
        let Some(folder) = self.folder(project) else { return Ok(trimmed) };
        let _writing = WRITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        for (day, _, path) in files(&folder)? {
            let Some(start) = start_of(&day) else { continue };
            if start + DAY_MS + i64::from(days) * DAY_MS <= now {
                trimmed.bytes += fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
                fs::remove_file(&path)?;
                trimmed.files += 1;
            }
        }
        Ok(trimmed)
    }

    /// Removes `project`'s captures whole, as it is deleted for good.
    pub fn forget(&self, project: &str) -> io::Result<()> {
        let Some(folder) = self.folder(project) else { return Ok(()) };
        let _writing = WRITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match fs::remove_dir_all(&folder) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }
}

/// Each day's file of a project's folder: its day, its signal's word and its path.
fn files(folder: &Path) -> io::Result<Vec<(String, String, PathBuf)>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err),
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some((day, signal)) = name.strip_suffix(ENDING).and_then(|stem| stem.split_once('.')) else {
            continue;
        };
        if start_of(day).is_some() && Signal::ALL.iter().any(|one| one.word() == signal) {
            found.push((day.to_string(), signal.to_string(), entry.path()));
        }
    }
    Ok(found)
}

/// The bytes of a project's files of `day`.
fn today(folder: &Path, day: &str) -> u64 {
    let file = |signal: &Signal| folder.join(format!("{day}.{}{ENDING}", signal.word()));
    Signal::ALL.iter().filter_map(|signal| fs::metadata(file(signal)).ok()).map(|meta| meta.len()).sum()
}

/// When a file's first request came: its first member's `MTIME`, read from its header alone.
fn first_at(path: &Path) -> Option<i64> {
    let mut head = [0u8; 8];
    File::open(path).ok()?.read_exact(&mut head).ok()?;
    let seconds = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    (head[..2] == [0x1f, 0x8b]).then_some(i64::from(seconds) * 1000)
}

fn append(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// A folder only its owner reads, where the system says so.
fn private_dir(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    #[cfg(unix)]
    fs::set_permissions(folder, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
}

/// The day of UTC `ms` is in, as `YYYY-MM-DD`.
pub fn day_of(ms: i64) -> String {
    let days = ms.div_euclid(DAY_MS);
    // Howard Hinnant's `civil_from_days`.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// When `day` (`YYYY-MM-DD`) began, in milliseconds; none where it is not a day.
pub fn start_of(day: &str) -> Option<i64> {
    let mut parts = day.splitn(3, '-');
    let (year, month, date) = (parts.next()?, parts.next()?, parts.next()?);
    if day.len() != 10 {
        return None;
    }
    let (year, month, date): (i64, i64, i64) = (year.parse().ok()?, month.parse().ok()?, date.parse().ok()?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&date) {
        return None;
    }
    // Howard Hinnant's `days_from_civil`.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + date - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let start = (era * 146_097 + doe - 719_468) * DAY_MS;
    (day_of(start) == day).then_some(start)
}
