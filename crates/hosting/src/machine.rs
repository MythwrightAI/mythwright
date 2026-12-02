//! Files of this machine outside every project, opened from a table whose
//! column says its words name a file (`typed::Field::opens_file`): a run's
//! log, written by a program the factory never started.
//!
//! The daemon reads any file its user can, so what a request may read is
//! said by the factory and never by the request: a list of folders, each
//! with who reads its files ([`Folder`]), kept in the factory's journal and
//! changed by whoever manages the factory, adding or widening one only
//! while elevated (it shows a place of the machine to people who did not
//! see it). A path is read only where it is inside a folder of the list,
//! said whole with no `..`, where it still is once every link on the way is
//! followed, by somebody that folder's reader takes ([`found`]); never the
//! factory's own data or where the command line keeps its sessions. What
//! is sent is a window of it ([`window`]): its last part, or a range, a
//! megabyte at most, as words, and a file that is no text is said to be
//! one. While it is open somewhere its size is followed with the system's
//! own notifications ([`Followed`]): nothing looks at it on a timer.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{Changes, Watch};

/// Where the list is kept, in the factory's journal.
const KV: (&str, &str) = ("machine", "folders");
/// What a folder's reader is written as where it is a group's members:
/// `group:<id>`. Anything else is a scope.
pub const GROUP: &str = "group:";
/// Who reads a folder's files where nobody said: whoever manages the
/// factory, who reads every one of them anyway.
pub const MANAGERS: &str = "admin";
/// How much of a file is sent first: its last 64 KB.
pub const TAIL: u64 = 64 * 1024;
/// The most that is sent at once, whatever was asked.
pub const MOST: u64 = 1024 * 1024;

/// A folder whose files are read, and who reads them: a scope, or the
/// members of a group (`group:<id>`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub folder: String,
    pub reader: String,
}

/// Every folder whose files are read, in the order they were added.
pub async fn folders(journal: &Journal) -> Vec<Folder> {
    let kept = journal.kv_get(KV.0, KV.1).await.ok().flatten();
    kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default()
}

/// Whoever asks to read, as far as a folder's reader goes: what they hold,
/// and the groups they are in, by id.
pub struct Reader<'a> {
    pub who: &'a Principal,
    pub groups: Vec<String>,
}

impl Reader<'_> {
    fn reads(&self, reader: &str) -> bool {
        self.who.can(MANAGERS)
            || match reader.strip_prefix(GROUP) {
                Some(group) => self.groups.iter().any(|one| one == group),
                None => self.who.can(reader),
            }
    }
}

/// Refuses a folder that holds the factory's own data (`data`) or where
/// the command line keeps its sessions, or is inside either: their files
/// are every credential the factory and its terminals have.
fn kept_apart(folder: &Path, data: &Path) -> Result<()> {
    let real = |path: &Path| kernel::whole::whole(path).unwrap_or_else(|_| path.to_path_buf());
    for (own, what) in
        [(real(data), "this factory's own data"), (real(&brand::config_dir()), "the command line's sessions")]
    {
        if kernel::whole::within(&own, folder) || kernel::whole::within(folder, &own) {
            return Err(Error::denied(format!(
                "{} holds, or is inside, {what} ({}), whose files are credentials and are never read from a table: \
                 choose a folder that holds only what is to be read",
                folder.display(),
                own.display()
            )));
        }
    }
    Ok(())
}

/// Says that the files of `folder` are read by `reader` (`admin` where it
/// is nothing), as `by`; a folder on the list already is given that reader.
/// It shows a place of the machine to people who did not see it, so it
/// takes managing the factory and confirming it is them
/// (`elevated:grant`); `group` finds a group by its id or name, and says
/// its id. One write, saying `system.folders`.
pub async fn allow(
    journal: &Journal,
    folder: &str,
    reader: Option<&str>,
    group: impl Fn(&str) -> Option<String>,
    data: &Path,
    by: &Principal,
) -> Result<Vec<Folder>> {
    by.require(MANAGERS)?;
    by.require("elevated:grant")?;
    let mut reader =
        reader.map(str::trim).filter(|reader| !reader.is_empty()).unwrap_or(MANAGERS).to_string();
    let grouped = reader.strip_prefix(GROUP).map(|word| (word.to_string(), group(word)));
    match grouped {
        Some((word, None)) => {
            return Err(Error::invalid(format!(
                "there is no group `{word}`: `{} groups` lists them",
                brand::CLI
            )));
        }
        // Kept by its id, which stays as the group is called something else.
        Some((_, Some(id))) => reader = format!("{GROUP}{id}"),
        None if !kernel::principal::named(&reader) => {
            return Err(Error::invalid(format!(
                "`{reader}` is no scope the factory checks: say a scope (`records:read`), or a group's members as \
                 `{GROUP}<id>`"
            )));
        }
        None => {}
    }
    let asked = Path::new(folder.trim());
    if !asked.is_absolute() {
        return Err(Error::invalid(format!(
            "`{folder}` is not a whole path: say the folder from the top (`/…`)"
        )));
    }
    let real = kernel::whole::whole(asked)
        .map_err(|err| Error::invalid(format!("`{folder}` cannot be read as a folder here: {err}")))?;
    if !real.is_dir() {
        return Err(Error::invalid(format!("`{folder}` is a file, not a folder: say the folder it is in")));
    }
    kept_apart(&real, data)?;
    let folder = real.to_string_lossy().to_string();
    changed(journal, by, move |all| {
        match all.iter_mut().find(|one| one.folder == folder) {
            Some(one) => one.reader = reader,
            None => all.push(Folder { folder, reader }),
        }
        Ok(())
    })
    .await
}

/// Takes `folder` off the list, as `by`, who manages the factory: reading
/// less takes nothing more. One write, saying `system.folders`.
pub async fn forget(journal: &Journal, folder: &str, by: &Principal) -> Result<Vec<Folder>> {
    by.require(MANAGERS)?;
    let said = folder.trim().to_string();
    let real = kernel::whole::whole(Path::new(&said)).ok().map(|real| real.to_string_lossy().to_string());
    changed(journal, by, move |all| {
        let before = all.len();
        all.retain(|one| one.folder != said && Some(&one.folder) != real.as_ref());
        match all.len() == before {
            true => Err(Error::not_found(format!("`{said}` is not among the folders whose files are read"))),
            false => Ok(()),
        }
    })
    .await
}

/// Changes the list as it is found in the write that keeps it, with what
/// is said of it: two changes side by side are both kept.
async fn changed(
    journal: &Journal,
    by: &Principal,
    change: impl FnOnce(&mut Vec<Folder>) -> Result<()> + Send + 'static,
) -> Result<Vec<Folder>> {
    let actor = by.actor();
    let (done, _) = journal
        .write(move |writing| {
            let kept = writing.kept(KV.0, KV.1)?;
            let mut all: Vec<Folder> =
                kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default();
            if let Err(refused) = change(&mut all) {
                return Ok(Err(refused));
            }
            writing.keep(KV.0, KV.1, &json!(all))?;
            writing.say("system.folders", Source::actor(&actor), json!({ "folders": all }))?;
            Ok(Ok(all))
        })
        .await?;
    done
}

/// Where the file `asked` names really is, for `reader`, or why it is not
/// read. What is refused before the disk is asked anything (a path that is
/// not whole, goes up by `..`, is in no folder of the list, or in none
/// `reader` reads) is said the same whether or not anything is there.
pub fn found(folders: &[Folder], asked: &str, reader: &Reader<'_>, data: &Path) -> Result<PathBuf> {
    let path = Path::new(asked.trim());
    if !path.is_absolute() {
        return Err(Error::invalid(format!(
            "`{asked}` is not a whole path: a file of this machine is said from the top (`/…`)"
        )));
    }
    if path.components().any(|part| part == Component::ParentDir) {
        return Err(Error::denied(format!(
            "`{asked}` goes up a folder by `..`, and a file of this machine is read only where it is said whole: \
             write the path with no `..`"
        )));
    }
    let within: Vec<&Folder> =
        folders.iter().filter(|one| kernel::whole::within(path, Path::new(&one.folder))).collect();
    let Some(first) = within.first() else {
        return Err(Error::denied(format!(
            "`{asked}` is in no folder whose files this factory reads: whoever manages the factory adds its folder \
             in Settings, under Files of this machine, or with `{} folders add <folder>`",
            brand::CLI
        )));
    };
    let readable: Vec<&&Folder> = within.iter().filter(|one| reader.reads(&one.reader)).collect();
    if readable.is_empty() {
        let who = match first.reader.strip_prefix(GROUP) {
            Some(group) => format!("the members of the group `{group}`"),
            None => format!("whoever holds `{}`", first.reader),
        };
        return Err(Error::denied(format!(
            "the files of {} are read by {who}, and {} is not among them: ask whoever manages the factory",
            first.folder, reader.who.name
        )));
    }
    let real =
        kernel::whole::whole(path).map_err(|_| Error::not_found(format!("there is no file at `{asked}`")))?;
    // A link on the way is followed, and where it leads is held to the
    // folder it was read by: a link in a log's folder is no way out of it.
    let led = |one: &&&Folder| {
        let folder =
            kernel::whole::whole(Path::new(&one.folder)).unwrap_or_else(|_| PathBuf::from(&one.folder));
        kernel::whole::within(&real, &folder)
    };
    if !readable.iter().any(led) {
        // Where it leads is not said: that is a place nobody said may be read.
        return Err(Error::denied(format!(
            "`{asked}` is a link that leads out of {}, and a file is read only inside a folder whose files are read: \
             open it where it is, if its folder is one of those",
            first.folder
        )));
    }
    kept_apart(&real, data).map(|()| real)
}

/// What is asked of a file: from a place to a place (`from`, `upto`), or
/// its last part (`tail` bytes, before `upto` where it says, else before
/// its end). Never more than [`MOST`].
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub from: Option<u64>,
    pub upto: Option<u64>,
    pub tail: Option<u64>,
}

/// A part of a file, as it is sent: where it begins and ends, of how much
/// there is, and its words; none for a file that is no text (`binary`).
#[derive(Clone, Debug, Serialize)]
pub struct Window {
    pub size: u64,
    pub from: u64,
    pub upto: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub binary: bool,
}

/// The part of the file at `real` that `asked` says. A last part begins
/// with a whole line where one begins in it, and every part ends where a
/// letter does: what follows on from `upto` begins with a whole letter.
pub async fn window(real: PathBuf, asked: Asked) -> Result<Window> {
    tokio::task::spawn_blocking(move || read(&real, &asked))
        .await
        .map_err(|err| Error::internal(format!("reading a file of this machine stopped: {err}")))?
}

fn read(real: &Path, asked: &Asked) -> Result<Window> {
    let unread = |err: std::io::Error| Error::not_found(format!("{} cannot be read: {err}", real.display()));
    let mut file = std::fs::File::open(real).map_err(unread)?;
    let meta = file.metadata().map_err(unread)?;
    // A folder, a pipe or a device: reading one would wait or never end.
    if !meta.is_file() {
        return Err(Error::invalid(format!("{} is no file, and only a file is read", real.display())));
    }
    let size = meta.len();
    let upto = asked.upto.unwrap_or(size).min(size);
    let (from, whole_lines) = match asked.from {
        Some(from) => (from.min(upto), false),
        None => (upto.saturating_sub(asked.tail.unwrap_or(TAIL).min(MOST)), true),
    };
    let upto = upto.min(from + MOST);
    // A byte before, to know whether the part begins a line.
    let before = u64::from(whole_lines && from > 0);
    file.seek(SeekFrom::Start(from - before)).map_err(unread)?;
    let mut bytes = Vec::new();
    file.take(upto - from + before).read_to_end(&mut bytes).map_err(unread)?;
    let (skip, keep) = kernel::text::whole_part(&bytes, before == 1);
    let (from, upto) = (from - before + skip as u64, from - before + keep as u64);
    let part = &bytes[skip..keep];
    // Words hold no nought; nearly everything else does.
    let binary = part.contains(&0);
    let text = (!binary).then(|| String::from_utf8_lossy(part).into_owned());
    Ok(Window { size, from, upto, text, binary })
}

/// The size of a file of this machine as it changes, told by the system.
pub struct Followed {
    changes: Changes,
    path: PathBuf,
    last: Option<u64>,
}

impl Followed {
    /// Follows `real`, which [`found`] gave.
    pub fn new(watch: &Watch, real: PathBuf) -> Followed {
        // Where the system will not say, or says late of a file kept open
        // (Windows), it is looked at a few times a second while followed.
        Followed { changes: watch.files(&[&real]).or_looking(), path: real, last: None }
    }

    /// Its size now, the first time; then each time it is other than it
    /// was. Nothing once it is not there.
    pub async fn next(&mut self) -> Option<u64> {
        loop {
            if self.last.is_some() {
                self.changes.next().await;
            }
            let size = tokio::fs::metadata(&self.path).await.ok()?.len();
            if Some(size) != self.last {
                self.last = Some(size);
                return Some(size);
            }
        }
    }
}
