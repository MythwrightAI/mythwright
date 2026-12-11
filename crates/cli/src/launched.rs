//! `desktop`: the window opened from the command line, with nothing to type
//! but the one word.
//!
//! The window is a program of its own, beside this one in a package and in
//! an installed copy. This finds it, tells it what it was told (and on
//! Windows, where nothing says which factory, whether it is the one in WSL:
//! `kernel::desktop`), starts it on its own and returns at once. What the
//! window then finds is the window's to say.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use kernel::desktop::{self, Asked, Onto, Refused, Seen};

use crate::args::Args;

/// What the window is called among the programs beside this one: its name
/// in a package (the brand's id), then in a copy `cargo xtask install`
/// made, where the programs keep the names cargo built them under.
fn names() -> [&'static str; 2] {
    [brand::ID, "desktop"]
}

/// Where the window is looked for: beside this program, with links
/// followed, then in the installed copy's folder.
fn places() -> Vec<PathBuf> {
    let copy = kernel::installed::copy_folder(
        cfg!(windows),
        std::env::var_os("LOCALAPPDATA"),
        std::env::var_os("HOME"),
        brand::ID,
    );
    api::place::program_dir().into_iter().chain(copy).collect()
}

/// Whether `wsl.exe` is there to be asked: on the `PATH`, or where Windows
/// keeps it.
fn wsl_found() -> bool {
    let on_path = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).map(|dir| dir.join("wsl.exe")).collect::<Vec<_>>())
        .unwrap_or_default();
    let system =
        std::env::var_os("SystemRoot").map(|root| PathBuf::from(root).join("System32").join("wsl.exe"));
    on_path.into_iter().chain(system).any(|path| path.is_file())
}

/// The sentence for what was refused.
fn refusal(refused: Refused) -> String {
    let cli = brand::CLI;
    match refused {
        Refused::HereAndWsl => {
            format!("`--here` and `--wsl` ask for two different factories: give `{cli} desktop` one of them.")
        }
        Refused::LinkAndMore => format!(
            "`--link` says the daemon's address itself: give it alone, without `--url`, `--wsl` or `--here` (`{cli} help desktop`)."
        ),
        Refused::NoWsl => format!(
            "`wsl.exe` is not found on this machine, so there is no WSL to open onto: install WSL, or open the window onto a factory on Windows with `{cli} desktop --here`."
        ),
    }
}

/// Reads what `desktop` was given: every flag before anything is started.
fn asked(args: &Args) -> Result<Asked, String> {
    let link_flag = args.has("link");
    let mut asked = Asked {
        url: args.value("url").map(str::to_string),
        link: None,
        wsl: args.has("wsl"),
        here: args.has("here"),
        system_frame: args.has("system-frame"),
        no_start: args.has("no-start"),
    };
    let mut words = args.words_from(1).into_iter();
    if link_flag {
        // `--link <link>` as the help writes it, or `--link=<link>`.
        let link = args.value("link").map(str::to_string).or_else(|| words.next());
        match link.filter(|link| link.contains("/#once=")) {
            Some(link) => asked.link = Some(link),
            None => {
                return Err(format!(
                    "`--link` needs a link `{cli} open --link` printed after it, such as `--link {}/#once=…`.",
                    brand::DEFAULT_URL,
                    cli = brand::CLI
                ));
            }
        }
    }
    if let Some(word) = words.next() {
        return Err(format!(
            "`{cli} desktop` takes no `{word}`: only flags (`{cli} help desktop`).",
            cli = brand::CLI
        ));
    }
    Ok(asked)
}

/// Starts the window on its own: in a group of its own, so that what is
/// typed at this terminal afterwards does not reach it, and with no console
/// of its own on Windows. Its errors are shown on Windows, where the one it
/// may say before it opens (nothing answering in WSL) is the only word of
/// why no window came; elsewhere the toolkit's own chatter would fill the
/// terminal for as long as the window is open.
fn start(program: &Path, args: &[String]) -> std::io::Result<()> {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::null()).stdout(Stdio::null());
    command.stderr(if cfg!(windows) { Stdio::inherit() } else { Stdio::null() });
    hosting::group::leads(&mut command);
    command.spawn().map(drop)
}

/// `desktop`: the window, opened onto the factory asked for, started on its own.
pub fn desktop(args: &Args) -> Result<(), String> {
    let asked = asked(args)?;
    args.heed().check()?;
    let seen = Seen {
        windows: cfg!(windows),
        wsl: cfg!(windows) && wsl_found(),
        data: api::profile::usual_data().is_dir(),
        env_url: std::env::var(brand::env_var("URL")).is_ok_and(|url| !url.trim().is_empty()),
    };
    let opening = desktop::opening(&asked, &seen).map_err(refusal)?;
    let places = places();
    let Some(program) =
        desktop::window_program(&places, &names(), std::env::consts::EXE_SUFFIX, Path::is_file)
    else {
        let looked: Vec<String> = places.iter().map(|place| place.display().to_string()).collect();
        return Err(format!(
            "No window program (`{}{suffix}`) is beside this `{cli}` or in the installed copy ({}): run `{cli} desktop` from the unpacked package, or install the window (`{cli} install` from the package for Windows, `cargo xtask install --desktop` from source).",
            brand::ID,
            looked.join(", "),
            suffix = std::env::consts::EXE_SUFFIX,
            cli = brand::CLI
        ));
    };
    start(&program, &opening.args)
        .map_err(|err| format!("{} could not be started ({err}).", program.display()))?;
    let onto = match &opening.onto {
        Onto::Wsl => "the factory in WSL".to_string(),
        Onto::Link => "the daemon of the link, signed in by it".to_string(),
        Onto::Address(Some(url)) => url.clone(),
        Onto::Address(None) => "the factory here, started where it is not running".to_string(),
    };
    let told = std::iter::once(program.display().to_string())
        .chain(
            opening
                .args
                .iter()
                .map(|arg| if arg.contains("/#once=") { "<the link>".into() } else { arg.clone() }),
        )
        .collect::<Vec<_>>()
        .join(" ");
    println!("Opened the window onto {onto}: {told}");
    Ok(())
}
