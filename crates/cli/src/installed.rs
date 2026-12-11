//! `install`: the package for Windows put where a copy `cargo xtask
//! install` makes would be, and its command on the person's `PATH`, so that
//! any PowerShell afterwards runs `mw desktop` and the rest by name.
//!
//! The folder this program was unpacked in is copied whole (the programs,
//! the window's `WebView2Loader.dll`, the client, the packages) to
//! `%LOCALAPPDATA%\Programs\<id>` (`kernel::installed`, the place the
//! tooling uses too), and a command file that runs the copy is put in
//! `%USERPROFILE%\.local\bin`, as the tooling puts one: a copy of the program
//! itself there would find no client and no window beside it. That folder
//! is added to the user's own `Path` (never the machine's) through `reg.exe`,
//! which keeps the value's kind, so that what is written as `%USERPROFILE%`
//! in it still means it. Nothing new is depended on; everything is the
//! system's own.
//!
//! Elsewhere a copy is made from source (`cargo xtask install`), or the
//! package is run where it was unpacked, and this says so.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use kernel::desktop::{registry_value, with_folder};

use crate::args::Args;

/// Where the user's own environment is kept.
const ENVIRONMENT: &str = r"HKCU\Environment";

/// Every file under `dir`, relative to it.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, prefix: &Path, found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = prefix.join(entry.file_name());
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                walk(&entry.path(), &path, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    walk(dir, Path::new(""), &mut found);
    found
}

/// A program of the copy that something is running: on Windows a program
/// that is running cannot be opened to be written.
fn running_in(copy: &Path) -> Option<PathBuf> {
    let programs = std::fs::read_dir(copy).ok()?.flatten().map(|entry| entry.path());
    programs.filter(|path| path.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("exe"))).find(
        |program| {
            std::fs::OpenOptions::new()
                .write(true)
                .open(program)
                .is_err_and(|err| err.kind() != std::io::ErrorKind::NotFound)
        },
    )
}

fn could_not(what: &str, path: &Path, err: &std::io::Error) -> String {
    format!("Could not {what} {} ({err}).", path.display())
}

/// `from` copied whole to `to`: made beside it first and swapped in, so that
/// a copy cut short is never what is there.
fn copy_whole(from: &Path, to: &Path) -> Result<usize, String> {
    let name = to.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let (new, old) = (to.with_file_name(format!(".{name}.new")), to.with_file_name(format!(".{name}.old")));
    let _ = std::fs::remove_dir_all(&new);
    let files = files_under(from);
    for file in &files {
        let target = new.join(file);
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(|err| could_not("make", dir, &err))?;
        }
        std::fs::copy(from.join(file), &target).map_err(|err| could_not("write", &target, &err))?;
    }
    let _ = std::fs::remove_dir_all(&old);
    if to.exists() {
        std::fs::rename(to, &old).map_err(|err| could_not("move aside", to, &err))?;
    }
    if let Err(err) = std::fs::rename(&new, to) {
        let _ = std::fs::rename(&old, to);
        return Err(could_not("put in place", to, &err));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(files.len())
}

/// The user's own `Path` as it is kept: its kind and its text, unexpanded.
/// None kept is an empty one, of the kind Windows gives a new one.
fn user_path() -> (String, String) {
    let said = Command::new("reg").args(["query", ENVIRONMENT, "/v", "Path"]).stdin(Stdio::null()).output();
    let said = said.map(|said| String::from_utf8_lossy(&said.stdout).into_owned()).unwrap_or_default();
    match registry_value(&said, "Path") {
        Some((kind, value)) => (kind.to_string(), value.to_string()),
        None => ("REG_EXPAND_SZ".to_string(), String::new()),
    }
}

/// `bin` added to the user's own `Path` where it is not there, and whether
/// it was added. Windows tells the programs that are open that the
/// environment changed only when asked to: a PowerShell asked to set a
/// variable nobody has to nothing tells them, so that a terminal opened
/// from the Start menu afterwards has the new `Path`.
fn onto_path(bin: &Path) -> Result<bool, String> {
    let (kind, path) = user_path();
    let Some(added) = with_folder(&path, &bin.display().to_string()) else { return Ok(false) };
    let written = Command::new("reg")
        .args(["add", ENVIRONMENT, "/v", "Path", "/t", &kind, "/d", &added, "/f"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|err| {
            format!("`reg.exe` could not be started to add {} to your Path ({err}).", bin.display())
        })?;
    if !written.status.success() {
        return Err(format!(
            "`reg.exe` could not add {} to your Path ({}): add it yourself under **Edit environment variables for your account**.",
            bin.display(),
            String::from_utf8_lossy(&written.stderr).trim()
        ));
    }
    let told =
        format!("[Environment]::SetEnvironmentVariable('{}', $null, 'User')", brand::env_var("PATH_TOLD"));
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &told])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    Ok(true)
}

/// `install`: on Windows, the unpacked package as an installed copy with its
/// command on the user's `PATH`; elsewhere, the sentence that says how.
pub fn install(args: &Args) -> Result<(), String> {
    args.heed().check()?;
    let cli = brand::CLI;
    if !cfg!(windows) {
        return Err(format!(
            "`{cli} install` puts the package for Windows in place; on this system a copy is installed from source with `cargo xtask install`, or the package is run where it was unpacked."
        ));
    }
    let program =
        std::env::current_exe().map_err(|err| format!("This program could not say where it is ({err})."))?;
    let from = api::place::program_dir().ok_or("This program could not say which folder it is in.")?;
    if from.join(".fingerprint").is_dir() {
        return Err(format!(
            "{} is a folder cargo builds into: install from source with `cargo xtask install`, or run `{cli} install` from the unpacked package.",
            from.display()
        ));
    }
    let to = kernel::installed::copy_folder(true, std::env::var_os("LOCALAPPDATA"), None, brand::ID)
        .ok_or("LOCALAPPDATA is not set, so there is no folder of your programs to install into.")?;
    let bin = kernel::installed::bin_folder(kernel::installed::home(|name| std::env::var_os(name)))
        .ok_or("Neither HOME nor USERPROFILE is set, so there is no folder of your own for the command.")?;
    let name = program.file_name().ok_or("This program could not say its own name.")?;
    let same = kernel::whole::whole(&to).is_ok_and(|to| kernel::whole::same(&to, &from));
    if same {
        println!("{} is the installed copy already.", from.display());
    } else {
        if let Some(running) = running_in(&to) {
            return Err(format!(
                "{} is running (a factory or its window, started from the copy there), and is not written over: stop it (`{cli} down`, and close the window), then run `{cli} install` again.",
                running.display()
            ));
        }
        let files = copy_whole(&from, &to)?;
        println!("Installed {} in {} ({files} files).", brand::DISPLAY, to.display());
    }
    std::fs::create_dir_all(&bin).map_err(|err| could_not("make", &bin, &err))?;
    let command = bin.join(format!("{cli}.cmd"));
    let runs = to.join(name);
    std::fs::write(&command, format!("@\"{}\" %*\r\n", runs.display()))
        .map_err(|err| could_not("write", &command, &err))?;
    println!("  {} runs {}", command.display(), runs.display());
    match onto_path(&bin)? {
        true => println!(
            "  {} is added to your Path. A PowerShell opened from now on finds `{cli}`: `{cli} desktop` opens the window.",
            bin.display()
        ),
        false => println!("  {} is on your Path already: `{cli} desktop` opens the window.", bin.display()),
    }
    Ok(())
}
