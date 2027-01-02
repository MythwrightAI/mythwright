//! `desktop` and `install`: the window opened by one word, and the package
//! for Windows put in place so that the word is found (card 1309).
//!
//! What the window is told is a table of cases (`kernel::desktop`), played
//! here for every system, Windows among them, as plain values. Finding the
//! window beside the program and starting it is played with the real
//! program, copied into a folder of its own with a stand-in for the window
//! beside it: a script of Unix's shell, so those are Unix's alone.

use std::path::{Path, PathBuf};

use kernel::desktop::{
    Asked, Onto, Opening, Refused, Seen, opening, registry_value, window_program, with_folder,
};

use crate::{run_in, scratch, soon};

const WINDOWS: Seen = Seen { windows: true, wsl: true, data: false, env_url: false };
const LINUX: Seen = Seen { windows: false, wsl: false, data: false, env_url: false };

fn args(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

/// What the window is told and what it opens onto, or why nothing is opened.
type Opened = Result<(Vec<String>, Onto), Refused>;

fn opened(asked: Asked, seen: Seen) -> Opened {
    opening(&asked, &seen).map(|Opening { args, onto }| (args, onto))
}

#[test]
fn on_windows_told_nothing_the_window_opens_onto_wsl_only_where_wsl_is_there_and_no_factory_is_set_up() {
    let link = "http://127.0.0.1:7700/#once=abc".to_string();
    let url = "http://127.0.0.1:7701".to_string();
    let cases: Vec<(&str, Asked, Seen, Opened)> = vec![
        (
            "told nothing, WSL there, nothing set up",
            Asked::default(),
            WINDOWS,
            Ok((args(&["--wsl"]), Onto::Wsl)),
        ),
        (
            "told nothing, a factory set up on Windows",
            Asked::default(),
            Seen { data: true, ..WINDOWS },
            Ok((vec![], Onto::Address(None))),
        ),
        (
            "told nothing, no WSL",
            Asked::default(),
            Seen { wsl: false, ..WINDOWS },
            Ok((vec![], Onto::Address(None))),
        ),
        (
            "told nothing, an address in the environment",
            Asked::default(),
            Seen { env_url: true, ..WINDOWS },
            Ok((vec![], Onto::Address(None))),
        ),
        ("--here", Asked { here: true, ..Asked::default() }, WINDOWS, Ok((vec![], Onto::Address(None)))),
        (
            "--wsl over a factory set up on Windows",
            Asked { wsl: true, ..Asked::default() },
            Seen { data: true, ..WINDOWS },
            Ok((args(&["--wsl"]), Onto::Wsl)),
        ),
        (
            "--wsl with no WSL",
            Asked { wsl: true, ..Asked::default() },
            Seen { wsl: false, ..WINDOWS },
            Err(Refused::NoWsl),
        ),
        (
            "--url",
            Asked { url: Some(url.clone()), ..Asked::default() },
            WINDOWS,
            Ok((args(&["--url", &url]), Onto::Address(Some(url.clone())))),
        ),
        (
            "--wsl --url",
            Asked { url: Some(url.clone()), wsl: true, ..Asked::default() },
            WINDOWS,
            Ok((args(&["--url", &url, "--wsl"]), Onto::Wsl)),
        ),
        (
            "--link",
            Asked { link: Some(link.clone()), ..Asked::default() },
            WINDOWS,
            Ok((args(&["--link", &link]), Onto::Link)),
        ),
        (
            "--link --url",
            Asked { link: Some(link.clone()), url: Some(url.clone()), ..Asked::default() },
            WINDOWS,
            Err(Refused::LinkAndMore),
        ),
        (
            "--link --wsl",
            Asked { link: Some(link.clone()), wsl: true, ..Asked::default() },
            WINDOWS,
            Err(Refused::LinkAndMore),
        ),
        (
            "--here --wsl",
            Asked { here: true, wsl: true, ..Asked::default() },
            WINDOWS,
            Err(Refused::HereAndWsl),
        ),
        (
            "the frame and no start passed on",
            Asked { system_frame: true, no_start: true, ..Asked::default() },
            WINDOWS,
            Ok((args(&["--wsl", "--system-frame", "--no-start"]), Onto::Wsl)),
        ),
        ("Linux, told nothing", Asked::default(), LINUX, Ok((vec![], Onto::Address(None)))),
        ("Linux, --here", Asked { here: true, ..Asked::default() }, LINUX, Ok((vec![], Onto::Address(None)))),
        (
            "Linux, --wsl as given",
            Asked { wsl: true, ..Asked::default() },
            LINUX,
            Ok((args(&["--wsl"]), Onto::Wsl)),
        ),
        (
            "Linux, --url and the frame",
            Asked { url: Some(url.clone()), system_frame: true, ..Asked::default() },
            LINUX,
            Ok((args(&["--url", &url, "--system-frame"]), Onto::Address(Some(url.clone())))),
        ),
    ];
    for (case, asked, seen, expected) in cases {
        assert_eq!(opened(asked, seen), expected, "{case}");
    }
}

#[test]
fn the_window_is_found_beside_the_program_first_then_in_the_installed_copy_by_either_of_its_names() {
    let (beside, copy) = (PathBuf::from("/pkg"), PathBuf::from("/copy"));
    let places = [beside.clone(), copy.clone()];
    let names = ["app", "desktop"];
    let there =
        |files: &'static [&'static str]| move |path: &Path| files.iter().any(|file| Path::new(file) == path);
    assert_eq!(
        window_program(&places, &names, ".exe", there(&["/pkg/app.exe"])),
        Some(beside.join("app.exe"))
    );
    assert_eq!(
        window_program(&places, &names, "", there(&["/pkg/desktop", "/copy/app"])),
        Some(beside.join("desktop"))
    );
    assert_eq!(window_program(&places, &names, "", there(&["/copy/app"])), Some(copy.join("app")));
    assert_eq!(window_program(&places, &names, "", there(&["/pkg/app.exe"])), None);
    assert_eq!(window_program(&places, &names, "", there(&[])), None);
}

#[test]
fn a_folder_is_added_to_a_windows_path_once_whatever_its_case_or_closing_backslash() {
    let bin = r"C:\Users\ada\.local\bin";
    let cases = [
        ("", Some(bin.to_string())),
        (";", Some(bin.to_string())),
        (r"C:\a", Some(format!(r"C:\a;{bin}"))),
        (r"C:\a;", Some(format!(r"C:\a;{bin}"))),
        (
            r"%USERPROFILE%\AppData\Local\Microsoft\WindowsApps",
            Some(format!(r"%USERPROFILE%\AppData\Local\Microsoft\WindowsApps;{bin}")),
        ),
        (r"C:\a;c:\users\ADA\.local\bin\", None),
        (r#"C:\a;"C:\Users\ada\.local\bin";C:\b"#, None),
        (r"C:\Users\ada\.local\bin", None),
        (r"C:\Users\ada\.local\binaries", Some(format!(r"C:\Users\ada\.local\binaries;{bin}"))),
    ];
    for (path, expected) in cases {
        assert_eq!(with_folder(path, bin), expected, "{path:?}");
    }
}

#[test]
fn what_reg_query_says_of_a_value_is_read_as_its_kind_and_its_text() {
    let said = "\r\nHKEY_CURRENT_USER\\Environment\r\n    Path    REG_EXPAND_SZ    %USERPROFILE%\\a;C:\\Program Files\\b\r\n\r\n";
    assert_eq!(registry_value(said, "Path"), Some(("REG_EXPAND_SZ", r"%USERPROFILE%\a;C:\Program Files\b")));
    assert_eq!(registry_value("    PATH    REG_SZ    C:\\a\n", "Path"), Some(("REG_SZ", r"C:\a")));
    assert_eq!(registry_value("    Path    REG_SZ    \n", "Path"), Some(("REG_SZ", "")));
    assert_eq!(registry_value("    TEMP    REG_SZ    C:\\t\n", "Path"), None);
    assert_eq!(
        registry_value("ERROR: The system was unable to find the specified registry key or value.\n", "Path"),
        None
    );
}

#[test]
fn the_installed_copy_and_its_command_go_where_the_tooling_puts_them_on_each_system() {
    use std::ffi::OsString;
    let os = |text: &str| Some(OsString::from(text));
    let local = PathBuf::from(r"C:\Users\ada\AppData\Local");
    assert_eq!(
        kernel::installed::copy_folder(true, os(local.to_str().unwrap()), os("/home/ada"), brand::ID),
        Some(local.join("Programs").join(brand::ID))
    );
    assert_eq!(
        kernel::installed::copy_folder(false, os(r"C:\x"), os("/home/ada"), brand::ID),
        Some(PathBuf::from("/home/ada/.local/lib").join(brand::ID))
    );
    assert_eq!(kernel::installed::copy_folder(true, None, os("/home/ada"), brand::ID), None);
    assert_eq!(kernel::installed::bin_folder(os("/home/ada")), Some(PathBuf::from("/home/ada/.local/bin")));
    let home = |vars: &'static [(&'static str, &'static str)]| {
        kernel::installed::home(|name| {
            vars.iter().find(|(var, _)| *var == name).map(|(_, value)| OsString::from(value))
        })
    };
    assert_eq!(home(&[("HOME", "/h"), ("USERPROFILE", "u")]), os("/h"));
    assert_eq!(home(&[("HOME", ""), ("USERPROFILE", "u")]), os("u"));
    assert_eq!(home(&[]), None);
    // The tooling reads the very file the application does, by its path:
    // the place is written once.
    let install =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../xtask/src/install.rs"))
            .unwrap();
    assert!(install.contains("#[path = \"../../crates/kernel/src/installed.rs\"]"));
    assert!(install.contains("installed::copy_folder(") && install.contains("installed::bin_folder("));
}

#[tokio::test]
async fn install_on_a_system_other_than_windows_says_how_a_copy_is_installed_there() {
    let dir = scratch("install-elsewhere");
    let ran = run_in(&dir, "http://127.0.0.1:1", &[], &["install"]).await;
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    if !cfg!(windows) {
        assert!(ran.err.contains("cargo xtask install"), "{}", ran.err);
        assert!(ran.err.contains("run where it was unpacked"), "{}", ran.err);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The program copied into a folder of its own, as a package or a copy has
/// it, where nothing of cargo's is beside it: linked where the system
/// lets it (the same disk as the build), else copied.
#[cfg(unix)]
fn program_in(dir: &Path) -> PathBuf {
    let program = dir.join(brand::CLI);
    if std::fs::hard_link(crate::BINARY, &program).is_err() {
        std::fs::copy(crate::BINARY, &program).unwrap();
    }
    program
}

/// What `desktop` said and how it ended, run as `program` with a home of
/// its own, where no copy is installed.
#[cfg(unix)]
async fn desktop(program: &Path, home: &Path, said: &[&str]) -> crate::Ran {
    let mut command = tokio::process::Command::new(program);
    command
        .arg("desktop")
        .args(said)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("share"))
        .stdin(std::process::Stdio::null());
    let output = soon("`desktop` to return", command.output()).await.unwrap();
    crate::Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn desktop_starts_the_window_beside_it_with_the_flags_it_was_given_and_returns() {
    let dir = scratch("desktop-beside");
    let _ended = crate::Ended(&dir);
    let (package, home) = (dir.join("package"), dir.join("home"));
    std::fs::create_dir_all(&package).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let program = program_in(&package);
    // The stand-in window writes what it was told, whole, once it has all of it.
    let said = dir.join("said");
    let window = package.join(brand::ID);
    std::fs::write(
        &window,
        format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"{0}.part\"\nmv \"{0}.part\" \"{0}\"\n", said.display()),
    )
    .unwrap();
    assert!(std::process::Command::new("chmod").arg("+x").arg(&window).status().unwrap().success());

    let url = "http://127.0.0.1:7701";
    let ran = desktop(&program, &home, &["--url", url, "--system-frame", "--no-start"]).await;
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert_eq!(ran.out.lines().count(), 1, "{}", ran.out);
    assert!(ran.out.starts_with(&format!("Opened the window onto {url}: ")), "{}", ran.out);
    assert!(ran.out.contains(&window.display().to_string()), "{}", ran.out);
    soon("the stand-in window to say what it was told", async {
        while !said.is_file() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(
        std::fs::read_to_string(&said).unwrap(),
        format!("--url\n{url}\n--system-frame\n--no-start\n")
    );

    // A link is passed on, however it is spelled, and never printed.
    let link = format!("{url}/#once=secret-of-the-test");
    let equals = format!("--link={link}");
    for spelled in [&["--link", link.as_str()][..], &[equals.as_str()]] {
        std::fs::remove_file(&said).unwrap();
        let ran = desktop(&program, &home, spelled).await;
        assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
        assert!(!ran.out.contains("secret-of-the-test"), "{}", ran.out);
        soon("the stand-in window to be told the link", async {
            while !said.is_file() {
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert_eq!(std::fs::read_to_string(&said).unwrap(), format!("--link\n{link}\n"));
    }

    // What it refuses, it refuses before anything is started.
    std::fs::remove_file(&said).unwrap();
    let ran = desktop(&program, &home, &["--here", "--wsl"]).await;
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    assert!(ran.err.contains("`--here` and `--wsl`"), "{}", ran.err);
    let ran = desktop(&program, &home, &["--frame"]).await;
    assert_eq!(ran.code, 2, "{}{}", ran.out, ran.err);
    assert!(ran.err.contains("takes no `--frame`"), "{}", ran.err);
    assert!(!said.exists(), "a refused `desktop` started the window");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn desktop_with_no_window_beside_it_or_in_the_copy_says_where_it_looked_and_what_to_do() {
    let dir = scratch("desktop-none");
    let (package, home) = (dir.join("package"), dir.join("home"));
    std::fs::create_dir_all(&package).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let program = program_in(&package);
    let ran = desktop(&program, &home, &[]).await;
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    assert_eq!(ran.err.lines().count(), 1, "{}", ran.err);
    assert!(ran.err.contains("No window program"), "{}", ran.err);
    assert!(ran.err.contains(&package.display().to_string()), "{}", ran.err);
    assert!(ran.err.contains(&home.join(".local/lib").join(brand::ID).display().to_string()), "{}", ran.err);
    assert!(ran.err.contains("cargo xtask install --desktop"), "{}", ran.err);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn help_client_names_the_client_beside_the_repository_and_no_other() {
    let dir = scratch("help-client");
    let said = run_in(&dir, "http://127.0.0.1:1", &[], &["help", "client"]).await.ok();
    // The words are wrapped at a line's end: read as one line.
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let client = format!("`{}-client`", brand::ID);
    assert!(said.contains(&format!("in a folder called {client} beside")), "{said}");
    assert!(said.contains("the client built beside that checkout"), "{said}");
    assert!(said.contains("`--client DIR` names another folder"), "{said}");
    assert!(!said.contains("classic"), "the one client is the one beside the repository: {said}");
    let _ = std::fs::remove_dir_all(&dir);
}
