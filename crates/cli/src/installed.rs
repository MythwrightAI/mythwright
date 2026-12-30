//! Check with the installed program, then let the verified program install itself.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use kernel::desktop::{on_path_said, registry_value, window_program, with_folder};

use crate::args::Args;

/// Where the user's own environment is kept.
const ENVIRONMENT: &str = r"HKCU\Environment";

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<usize> {
    std::fs::create_dir(to)?;
    let mut count = 0;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            count += copy_tree(&entry.path(), &target)?
        } else if kind.is_file() {
            std::fs::copy(entry.path(), target)?;
            count += 1
        } else {
            return Err(std::io::Error::other("Only plain files and folders can be installed."));
        }
    }
    Ok(count)
}

/// A program of the copy that something is running: on Windows a program
/// that is running cannot be opened to be written.
fn running_in(copy: &Path, updating: bool) -> Option<PathBuf> {
    let programs = std::fs::read_dir(copy).ok()?.flatten().map(|entry| entry.path());
    programs.filter(|path| path.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("exe"))).find(
        |program| {
            if updating
                && program.file_name().is_some_and(|n| {
                    n.eq_ignore_ascii_case(std::ffi::OsStr::new(&format!("{}.exe", brand::CLI)))
                })
            {
                return false;
            }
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
fn copy_whole(from: &Path, to: &Path, publish: impl FnOnce() -> Result<(), String>) -> Result<usize, String> {
    let token = kernel::id::secret();
    let new = to.with_file_name(format!(".new-{token}"));
    let old = to.with_file_name(format!(".old-{token}"));
    let _staged = Scratch(new.clone());
    let files = copy_tree(from, &new).map_err(|e| could_not("copy", &new, &e))?;
    if to.exists() {
        std::fs::rename(to, &old).map_err(|err| could_not("move aside", to, &err))?;
    }
    if let Err(err) = std::fs::rename(&new, to) {
        let _ = std::fs::rename(&old, to);
        return Err(could_not("put in place", to, &err));
    }
    if let Err(error) = publish() {
        std::fs::rename(to, &new).map_err(|e| could_not("move aside", to, &e))?;
        if old.exists() {
            std::fs::rename(&old, to).map_err(|e| could_not("restore", to, &e))?
        }
        return Err(error);
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(files)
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

fn destination() -> Result<PathBuf, String> {
    kernel::installed::copy_folder(
        cfg!(windows),
        std::env::var_os("LOCALAPPDATA"),
        std::env::var_os("HOME"),
        brand::ID,
    )
    .ok_or_else(|| "No folder of your programs to install into.".into())
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn install(args: &Args) -> Result<(), String> {
    run(args).map_err(|e| format!("{e} Nothing was installed."))
}

fn run(args: &Args) -> Result<(), String> {
    let check = args.has("check");
    let older = args.has("older");
    let typed = args.value("sha256");
    if args.value("older").is_some() || args.value("check").is_some() || args.values("sha256").len() > 1 {
        return Err("Give each option once, and give no value to `--older` or `--check`.".into());
    }
    args.heed().check()?;
    let Some(file) = args.word(1) else {
        if check || older || typed.is_some() {
            return Err("Give the archive to check.".into());
        }
        return place();
    };
    if args.word(2).is_some() {
        return Err("Give one archive.".into());
    }
    let file = Path::new(file);
    let expected =
        crate::checked::expected(file, include_bytes!("../../../release-keys/current"), typed, older)?;
    let to = destination()?;
    let parent = to.parent().ok_or("No installation folder.")?;
    std::fs::create_dir_all(parent).map_err(|e| could_not("make", parent, &e))?;
    let dir = parent.join(format!(".install-{}", kernel::id::secret()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).map_err(|e| could_not("make", &dir, &e))?;
    let scratch = Scratch(dir);
    let (copy, said) = expected.copy(file, &scratch.0)?;
    println!("{said}");
    if check {
        return Ok(());
    }
    let program = crate::unpack::program(copy, &scratch.0, cfg!(windows))
        .map_err(|e| format!("Could not unpack the archive ({e})."))?;
    let status = Command::new(program)
        .arg("install")
        .env(brand::env_var("UPDATING"), env!("CARGO_PKG_VERSION"))
        .status()
        .map_err(|e| format!("Could not start the new program ({e})."))?;
    if !status.success() {
        return Err("The new program could not install itself.".into());
    }
    Ok(())
}

fn place() -> Result<(), String> {
    let cli = brand::CLI;
    let previous = std::env::var(brand::env_var("UPDATING")).ok();
    let program =
        std::env::current_exe().map_err(|err| format!("This program could not say where it is ({err})."))?;
    let from = api::place::program_dir().ok_or("This program could not say which folder it is in.")?;
    if from.join(".fingerprint").is_dir() || !from.join("README.md").is_file() {
        return Err(format!(
            "{} is a folder cargo builds into: install from source with `cargo xtask install`, or the package can be run where it was unpacked.",
            from.display()
        ));
    }
    let to = destination()?;
    let parent = to.parent().ok_or("No installation folder.")?;
    std::fs::create_dir_all(parent).map_err(|e| could_not("make", parent, &e))?;
    let bin = kernel::installed::bin_folder(kernel::installed::home(|name| std::env::var_os(name)))
        .ok_or("Neither HOME nor USERPROFILE is set, so there is no folder of your own for the command.")?;
    let name = program.file_name().ok_or("This program could not say its own name.")?;
    let same = kernel::whole::whole(&to).is_ok_and(|to| kernel::whole::same(&to, &from));
    if same {
        println!("{} is the installed copy already.", from.display());
        publish(&bin, &to, name)?;
    } else {
        if cfg!(windows)
            && let Some(running) = running_in(&to, previous.is_some())
        {
            return Err(format!(
                "{} is running (a factory or its window, started from the copy there), and is not written over: stop it (`{cli} down`, and close the window), then run `{cli} install` again.",
                running.display()
            ));
        }
        let files = copy_whole(&from, &to, || publish(&bin, &to, name))?;
        let replaced = previous.map(|v| format!(", in place of {v}")).unwrap_or_default();
        println!("Installed {} in {}{replaced} ({files} files).", api::place::version(), to.display());
    }
    Ok(())
}

fn publish(bin: &Path, to: &Path, name: &std::ffi::OsStr) -> Result<(), String> {
    let cli = brand::CLI;
    std::fs::create_dir_all(bin).map_err(|err| could_not("make", bin, &err))?;
    #[cfg(unix)]
    {
        let command = bin.join(cli);
        let tmp = bin.join(format!(".command-{}", kernel::id::secret()));
        std::os::unix::fs::symlink(to.join(name), &tmp)
            .and_then(|()| std::fs::rename(&tmp, &command))
            .map_err(|e| could_not("link", &command, &e))?;
    }
    if !cfg!(windows) {
        return Ok(());
    }
    let command = bin.join(format!("{cli}.cmd"));
    let runs = to.join(name);
    let tmp = bin.join(format!(".command-{}", kernel::id::secret()));
    std::fs::write(&tmp, format!("@\"{}\" %*\r\n", runs.display()))
        .and_then(|()| std::fs::rename(&tmp, &command))
        .map_err(|err| could_not("write", &command, &err))?;
    println!("  {} runs {}", command.display(), runs.display());
    match onto_path(bin) {
        Err(why) => eprintln!("{why}"),
        Ok(added) => {
            let names = crate::launched::names();
            let window =
                window_program(&[to.to_path_buf()], &names, std::env::consts::EXE_SUFFIX, Path::is_file);
            println!("{}", on_path_said(&bin.display().to_string(), added, cli, window.is_some()));
        }
    }
    Ok(())
}
