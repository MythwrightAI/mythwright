//! The origin of a local CLI launch. A wall mounts this at a fixed name,
//! including for another copy of the CLI. With walls switched off the
//! supplied executable has its own directory. No credential is copied.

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
}

impl Origin {
    pub fn restricted(&self) -> bool {
        self.mode != "full"
    }

    pub fn permits(&self, argv: Option<&[String]>) -> bool {
        extensions::commands::permits(true, &self.mode, &self.commands, argv)
    }

    pub fn here() -> Result<Option<Self>, String> {
        let read = |path: &Path| {
            let bytes = fs::read(path).map_err(|e| e.to_string())?;
            serde_json::from_slice(&bytes).map(Some).map_err(|e| e.to_string())
        };
        #[cfg(target_os = "linux")]
        if Path::new(MARK).try_exists().map_err(|e| e.to_string())? {
            return read(Path::new(MARK));
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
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
        env: &mut BTreeMap<String, String>,
        behind: Option<&mut crate::walled::Behind>,
    ) -> std::io::Result<PathBuf> {
        let client = self.client();
        if !self.holds_commands(slot) {
            return Ok(client);
        }
        let token = self.token_path(&slot.name);
        let dir = self.inner.config.home.join(".turns").join(&slot.name).join(BIN);
        fs::create_dir_all(&dir)?;
        let origin = Origin {
            url: self.api_url().into(),
            token,
            slot: slot.name.clone(),
            mode: slot.permission_mode.clone(),
            commands: slot.commands.clone(),
        };
        let file = dir.join("origin");
        fs::write(dir.join("next"), serde_json::to_vec(&origin)?)?;
        fs::rename(dir.join("next"), &file)?;
        if let Some(wall) = behind {
            wall.shown.read_at(&file, Path::new(MARK));
            return Ok(client);
        }
        // A symlink would resolve back to the person's executable.
        let source = self.inner.config.program.as_ref().unwrap_or(&client);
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
