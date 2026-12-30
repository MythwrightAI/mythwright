//! The origin of a local CLI launch. A wall mounts this at a fixed name,
//! including for another copy of the CLI. With walls switched off the
//! supplied executable has its own directory. No credential is copied.
//! A build of the CLI made in the agent's own work is not held here
//! ([`Origin::built_there`]): only a command the slot names starts one.
//! An agent on `full` has no origin, and the client everybody has.

use crate::{Agents, Slot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const MARK: &str = "/.factory-turn";
const BIN: &str = ".turn-bin";

#[derive(Serialize, Deserialize)]
pub struct Origin {
    pub url: String,
    pub token: PathBuf,
    pub slot: String,
    mode: String,
    commands: Vec<String>,
    /// The program the turn was given, and the folder it works in.
    program: PathBuf,
    work: PathBuf,
    /// Its home, where that is in the folder it works in: so it is for one of
    /// no project. One begun by a daemon from before does not say.
    #[serde(default)]
    home: Option<PathBuf>,
}

impl Origin {
    /// Whether `exe` is a program built where the agent works, and not the one
    /// its turn was given. `edit` lets the CLI run whole and every other file
    /// only by a command the slot names, so a build of this program that a
    /// named `cargo test` starts is that command's, as anything else it
    /// starts. Where either file cannot be looked at it is taken for the CLI.
    pub fn built_there(&self, exe: &Path) -> bool {
        self.mode == "edit" && exe.starts_with(&self.work) && another(exe, &self.program) == Some(true)
    }

    /// Whether the turn was begun on `read`, which runs no command, named or not.
    pub fn only_reads(&self) -> bool {
        self.mode == "read"
    }

    /// The folder the turn works in, as it is with no link on the way.
    pub fn works_in(&self) -> &Path {
        &self.work
    }

    /// The agent's own home, where that is in the folder it works in.
    pub fn home_within(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    pub fn permits(&self, argv: Option<&[String]>) -> bool {
        extensions::commands::permits(true, &self.mode, &self.commands, argv)
    }

    pub fn here() -> Result<Option<Self>, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let read = |path: &Path| {
            let bytes = fs::read(path).map_err(|e| e.to_string())?;
            let origin: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            Ok(Some(origin).filter(|origin| !origin.built_there(&exe)))
        };
        #[cfg(target_os = "linux")]
        if Path::new(MARK).try_exists().map_err(|e| e.to_string())? {
            return read(Path::new(MARK));
        }
        if let Some(dir) = exe.parent().filter(|dir| dir.ends_with(BIN)) {
            return read(&dir.join("origin"));
        }
        #[cfg(target_os = "linux")]
        if let Some(dir) = ancestor_bin() {
            return read(&dir.join("origin"));
        }
        Ok(None)
    }
}

impl Agents {
    pub fn permits_launch(&self, slot: &Slot, argv: Option<&[String]>) -> bool {
        extensions::commands::permits(self.holds_commands(slot), &slot.permission_mode, &slot.commands, argv)
    }

    fn holds_commands(&self, slot: &Slot) -> bool {
        self.extension(&slot.adapter).is_some_and(|package| package.commands().held)
    }

    pub(crate) fn turn_client(
        &self,
        slot: &Slot,
        workdir: &Path,
        env: &mut BTreeMap<String, String>,
        behind: Option<&mut crate::walled::Behind>,
    ) -> std::io::Result<PathBuf> {
        let client = self.client();
        // On `full` it may start anything, a stopped factory too, which could answer nobody that asks first.
        if slot.permission_mode == "full" || !self.holds_commands(slot) {
            return Ok(client);
        }
        let token = self.token_path(&slot.name);
        let dir = self.inner.config.home.join(".turns").join(&slot.name).join(BIN);
        fs::create_dir_all(&dir)?;
        let source = self.inner.config.program.as_ref().unwrap_or(&client);
        // Each is said by where it is: that is where a wall shows it, and a link on the way to it is not there.
        let whole = |path: &Path| kernel::whole::whole(path).unwrap_or_else(|_| path.to_path_buf());
        let origin = Origin {
            url: self.api_url().into(),
            // By its own name in its folder, as the wall shows it: the file may be in one the agent changes.
            token: token
                .parent()
                .zip(token.file_name())
                .map(|(at, name)| whole(at).join(name))
                .unwrap_or(token),
            slot: slot.name.clone(),
            mode: slot.permission_mode.clone(),
            commands: slot.commands.clone(),
            program: whole(source),
            work: whole(workdir),
            home: slot.project.is_none().then(|| whole(workdir).join("home")),
        };
        let file = dir.join("origin");
        fs::write(dir.join("next"), serde_json::to_vec(&origin)?)?;
        fs::rename(dir.join("next"), &file)?;
        if let Some(wall) = behind {
            wall.shown.read_at(&file, Path::new(MARK));
            return Ok(client);
        }
        // A symlink would resolve back to the person's executable.
        let target = dir.join(client.file_name().unwrap());
        let staging = dir.join("new");
        if staging.try_exists()? {
            fs::remove_file(&staging)?;
        }
        if fs::hard_link(source, &staging).is_err() {
            fs::copy(source, &staging)?;
        }
        fs::rename(&staging, &target)?;
        // rename leaves both names when they already name the same inode.
        let _ = fs::remove_file(staging);
        #[cfg(target_os = "linux")]
        env.insert(brand::env_var("TURN_BIN"), dir.to_string_lossy().into_owned());
        let separator = if cfg!(windows) { ';' } else { ':' };
        let path = env.entry("PATH".into()).or_default();
        *path = format!("{}{separator}{path}", dir.display());
        Ok(target)
    }
}

/// Whether these are two files, by the files and not by their names: a link
/// to one is that one. Nothing where either cannot be looked at.
fn another(one: &Path, other: &Path) -> Option<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let file = |path: &Path| fs::metadata(path).ok().map(|is| (is.dev(), is.ino()));
        Some(file(one)? != file(other)?)
    }
    #[cfg(not(unix))]
    Some(kernel::whole::whole(one).ok()? != kernel::whole::whole(other).ok()?)
}

/// With walls disabled a changed PATH may select the ordinary binary.
/// Look for the outermost program's initial environment, as the kernel
/// retained it at exec, never the environment supplied to this CLI.
#[cfg(target_os = "linux")]
fn ancestor_bin() -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let key = format!("{}=", brand::env_var("TURN_BIN"));
    let mut pid = std::process::id();
    let mut found = None;
    while let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) {
        let Some(parent) =
            status.lines().find_map(|line| line.strip_prefix("PPid:")?.trim().parse::<u32>().ok())
        else {
            break;
        };
        if parent <= 1 || parent == pid {
            break;
        }
        pid = parent;
        if let Ok(env) = fs::read(format!("/proc/{pid}/environ"))
            && let Some(path) = env.split(|b| *b == 0).find_map(|v| v.strip_prefix(key.as_bytes()))
        {
            found = Some(PathBuf::from(std::ffi::OsStr::from_bytes(path)));
        }
    }
    found
}
