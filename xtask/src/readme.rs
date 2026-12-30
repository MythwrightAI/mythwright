//! The page that goes in a package, its `README.md`: what someone who has
//! unpacked the folder reads first.
//!
//! It says what is in that folder and nothing else. The product ships no
//! client (decision 0050), so the usual package holds no client and no
//! window: of the two its page says one sentence, where a client comes from.
//! What opens a client, what a window needs and what files it in a
//! desktop's menu are said only where the package holds them. What a package
//! is otherwise, and what its page is written from, is in `package.rs`.

use crate::package::{About, NIGHTLY, NOTES, System, named};

/// The page that goes in a package: how to start it, what it needs of the
/// system, where it keeps things, how to be rid of it, and what it was
/// built on. Every command, path and thing needed that it names is the
/// system's the package is for, and it says of each system only what has
/// been run there.
pub fn readme(about: &About) -> String {
    match about.system {
        System::Linux => linux(about),
        System::Macos => macos(about),
        System::Windows => windows(about),
    }
}

/// What a package says of itself where it is not what a release holds:
/// built on another system than it is for. Nothing, for any other: one
/// made without a window is what is released.
fn aside(about: &About) -> String {
    let About { display, system, elsewhere, .. } = about;
    elsewhere.map_or_else(String::new, |on| {
        format!(
            "**This one is not a release.** It was built on {} for {}, by a compiler made to build for another system: it is for trying {display} on {}, and is never what is released.\n\n",
            on.called(),
            system.called(),
            system.called()
        )
    })
}

/// The sentence that says which revision a package is, or nothing; and
/// for a nightly, what a nightly is.
fn revision_said(about: &About) -> String {
    let revision = about.revision.map(|revision| format!(" This is {revision}.")).unwrap_or_default();
    if !about.nightly {
        return revision;
    }
    format!(
        "{revision} It is a nightly: built from the main line on the day its version says, once the gate passed on that commit. It changes only when you replace it, and a pinned release is the other line; the README of the repository says how to move from one to the other, and what moving back takes."
    )
}

/// What a page says of a client: what opens the one the package holds, or, where it holds none (the product ships
/// none, decision 0050), where one comes from and the commands that do the same first things.
fn of_a_client(about: &About, command: &str) -> String {
    if about.client {
        format!(
            "The client is the folder `ui` here: `{command} open` opens it signed in, and its **Setup Guide** \
             walks through the rest. `{command} help` lists every command."
        )
    } else {
        format!(
            "A client is a program of its own, put beside the factory (`{command} help client`). The \
             command does everything: `{command} project create shop`, `{command} board add shop \"A first \
             card\"`, `{command} board shop`. `{command} help` lists every command."
        )
    }
}

/// The line that opens the client, among the commands a terminal starts with on Linux and macOS: nothing, for a
/// package with none.
fn open_line(about: &About) -> String {
    let About { cli, address, client, .. } = about;
    if *client {
        format!("./{cli} open      # the client, in your browser, at {address}\n")
    } else {
        String::new()
    }
}

/// What a page says of the notes beside it: what is walked through there, which is another page of the source in a
/// package with no client (`package::walk`), and how the commands in it are typed here.
fn longer_walk(about: &About, command: &str) -> String {
    let cli = about.cli;
    let walked = if about.client {
        "the first hour, a card taken\nby an agent, two ways of doing something counted side by side, and a second\ndevice. It writes"
    } else {
        "a card taken by an agent,\nwhat a project starts with, its fleet, and two ways of doing something\ncounted side by side, all of it as commands. It writes"
    };
    format!(
        "`{NOTES}`, in this folder, is the longer walk: {walked} each command as `{cli} ...`, which here is `{command} ...`."
    )
}

/// What it is offered under, and whose work is in it besides.
fn licences(about: &About) -> String {
    let made = if about.client { "Its programs and its\nclient are" } else { "What is in it is" };
    format!(
        "Offered under either of two licences, as whoever uses it chooses: MIT
(`LICENSE-MIT`) or Apache 2.0 (`LICENSE-APACHE`). {made} built from other people's libraries as well:
`THIRD-PARTY-NOTICES.md` names each, with the licence it is handed on under
and that licence's text.
"
    )
}

fn linux(about: &About) -> String {
    let About { display, cli, id, version, processor, built_on, window, .. } = about;
    let revision = revision_said(about);
    let aside = aside(about);
    let of_a_client = of_a_client(about, &format!("./{cli}"));
    let longer_walk = longer_walk(about, &format!("./{cli}"));
    let open_line = open_line(about);
    let licences = licences(about);
    let start = if *window {
        format!(
            r#"In a window of its own:

```sh
./{id}
```

The window starts the daemon if it is not running, and the daemon goes on
running when the window is closed. Or without the window, in a terminal:
"#
        )
    } else {
        "In a terminal, in this folder:\n".to_string()
    };
    let needs = if *window {
        format!(
            r#"## What the window needs

The system's own web view, WebKitGTK 4.1. Most desktops have it; where the
window does not start, it is one package:

| System | Package |
|---|---|
| Debian, Ubuntu | `libwebkit2gtk-4.1-0` |
| Fedora | `webkit2gtk4.1` |
| Arch | `webkit2gtk-4.1` |

The daemon and the command need nothing beyond the system's C library.

A fleet needs `git` to work cards. An agent's program is started behind a
wall, which the system's bubblewrap holds (`/usr/bin/bwrap`): until that is
installed, an agent that is to have a wall is not started, and says so.
Where it is installed and the system will not let it, `./{cli} help wall`
has the step.

## In the desktop's menu

```sh
./menu.sh           # an entry that starts the window, and its icon
./menu.sh remove    # take both away again
```

Both are files under `~/.local/share` (`$XDG_DATA_HOME`). An entry names
the program by where it is, so run it again after moving the folder.
"#
        )
    } else {
        format!(
            r#"## What it needs

The daemon and the command need nothing beyond the system's C library.

A fleet needs `git` to work cards. An agent's program is started behind a
wall, which the system's bubblewrap holds (`/usr/bin/bwrap`): until that is
installed, an agent that is to have a wall is not started, and says so.
Where it is installed and the system will not let it, `./{cli} help wall`
has the step.
"#
        )
    };
    let out_of_the_menu = if *window {
        "./menu.sh remove                              # the menu entry, if you added one\n"
    } else {
        ""
    };
    format!(
        r#"# {display} {version} for Linux ({processor})

**A preview.** It is tested on Linux, and it is early: what it keeps, and
the behaviours written for it, are not promised to carry over to the next
version unchanged.

{aside}Everything it needs is in this folder. Nothing is built, nothing is
installed, and nothing is fetched: it sends nothing anywhere by itself.

## Start it

{start}
```sh
./{cli} up &      # start the daemon and keep it running
./{cli} status    # what is running, and whether it serves a client
{open_line}./{cli} down      # stop it; what it runs keeps running
```

Nobody registers: the first start makes you the factory's owner and signs
this terminal in. {of_a_client}

{longer_walk}

{needs}
## The command on your path

Run this in the folder:

```sh
mkdir -p ~/.local/bin && ln -sf "$PWD/{cli}" ~/.local/bin/{cli}
```

`{cli}` is then a link to the program here, and the folder stays where it
is. To move the folder, move it and make the link again.

## Where it keeps things

| What | Where |
|---|---|
| Everything a factory holds: its journal, projects, agents | `~/.local/share/{id}` (`$XDG_DATA_HOME/{id}` where that is set) |
| A factory started with `--profile <name>` | the same with `-<name>` after it |
| Which daemon the command is signed in to | `~/.config/{id}` (`$XDG_CONFIG_HOME/{id}`) |

This folder holds no data: unpacking a newer package beside it and
starting that one is an upgrade, with the data where it was.

## Removing it

```sh
./{cli} down                                  # the daemon
rm -rf ~/.local/share/{id}* ~/.config/{id}    # what it kept (all of it)
rm -f ~/.local/bin/{cli}                      # the link, if you made one
{out_of_the_menu}```

and delete this folder. What the daemon was hosting keeps running when it
stops, by design: stop those first (`./{cli} processes`, `./{cli} stop <id>`).

## What this is

Built on {built_on}.{revision} A program starts on a system whose C library
is at least as new as the one it was built on; on an older one it says so
and does not start.

{licences}"#
    )
}

/// Why an agent's program has to be let work in the open on a system that
/// holds no wall, in that system's own commands.
fn no_wall(system: System, command: &str) -> String {
    let fence = if system == System::Windows { "```" } else { "```sh" };
    format!(
        r#"## An agent's program has no wall here

On Linux an agent's program is started behind a wall, and of the machine it
is shown its work and little else. Nothing holds a wall on {called}, and an
agent that is to have one is not started, and says so. An agent's program
works here once it is let work in the open:

{fence}
{command} up --walls off
```

starts a factory that holds no walls, and `{command} agent add <name> --no-wall`
says it of one agent. Such a program sees this device as whoever runs the
daemon does: your files, your keys and your sign-ins. It is work you would
give a person with your login.
"#,
        called = system.called()
    )
}

fn macos(about: &About) -> String {
    let About { display, cli, id, version, processor, built_on, window, .. } = about;
    let revision = revision_said(about);
    let aside = aside(about);
    let no_wall = no_wall(System::Macos, &format!("./{cli}"));
    let of_a_client = of_a_client(about, &format!("./{cli}"));
    let longer_walk = longer_walk(about, &format!("./{cli}"));
    let open_line = open_line(about);
    let licences = licences(about);
    let nor_the_window = if *window { " not\nthe window, " } else { "\n" };
    let the_window = if *window {
        format!(
            r#"
`./{id}` is the window: written to open the client in a window of its own,
and to start the daemon if it is not running, with the system's own web
view and nothing more. It is a plain program started from a terminal and
not an application: there is no bundle for the Finder, the Dock or
Launchpad, and no icon of its own. It has not been run.
"#
        )
    } else {
        String::new()
    };
    let made_for = match *processor {
        "aarch64" => {
            " It is for a Mac with Apple silicon, and does not start on one with an Intel processor."
        }
        "x86_64" => " It is for a Mac with an Intel processor.",
        _ => "",
    };
    format!(
        r#"# {display} {version} for macOS ({processor})

**A preview, and on macOS one nobody has run.** Its tests are run on Linux.
On macOS nothing of it has been run: not the daemon, not the command,{nor_the_window}and no test. It is written to work there, and whoever starts it
is the first to find out. What it keeps, and the behaviours written for it,
are not promised to carry over to the next version unchanged.

{aside}Everything it needs is in this folder, and there is no installer and no
application to drag anywhere: nothing is built, nothing is installed, and
nothing is fetched. It sends nothing anywhere by itself.

## macOS will ask first

The programs here are not signed by a developer Apple knows, and are not
notarised. A file that came through a browser is marked by macOS as come
from elsewhere, and a program so marked is refused when it is started. In
Terminal, in this folder, this takes the mark off everything here:

```sh
xattr -dr com.apple.quarantine .
```

Or start a program, let macOS refuse it, and allow it under **System
Settings**, **Privacy & Security**, **Open Anyway**; each program is asked
about once. That is how macOS treats any download of the kind, and it has
not been tried with this one.

## Start it

In Terminal, in this folder:

```sh
./{cli} up &      # start the daemon and keep it running
./{cli} status    # what is running, and whether it serves a client
{open_line}./{cli} down      # stop it; what it runs keeps running
```

Nobody registers: the first start makes you the factory's owner and signs
this terminal in. {of_a_client}

{longer_walk}
{the_window}
## What it needs

`git`, for a fleet to work cards: Apple's command line tools bring it
(`xcode-select --install`). Nothing else.

{no_wall}
## The command on your path

Run this in the folder:

```sh
mkdir -p ~/.local/bin && ln -sf "$PWD/{cli}" ~/.local/bin/{cli}
```

`{cli}` is then a link to the program here, and the folder stays where it
is. macOS does not look in `~/.local/bin` for commands until it is told to:
the line `export PATH="$HOME/.local/bin:$PATH"` in `~/.zprofile` tells it,
for every terminal opened afterwards. To move the folder, move it and make
the link again.

## Where it keeps things

| What | Where |
|---|---|
| Everything a factory holds: its journal, projects, agents | `~/.local/share/{id}` (`$XDG_DATA_HOME/{id}` where that is set) |
| A factory started with `--profile <name>` | the same with `-<name>` after it |
| Which daemon the command is signed in to | `~/.config/{id}` (`$XDG_CONFIG_HOME/{id}`) |

This folder holds no data: unpacking a newer package beside it and
starting that one is an upgrade, with the data where it was.

## Removing it

```sh
./{cli} down                                  # the daemon
rm -rf ~/.local/share/{id}* ~/.config/{id}    # what it kept (all of it)
rm -f ~/.local/bin/{cli}                      # the link, if you made one
```

and delete this folder. What the daemon was hosting keeps running when it
stops, by design: stop those first (`./{cli} processes`, `./{cli} stop <id>`).

## What this is

Built on {built_on}.{revision}{made_for} Which older versions of macOS it
starts on has not been tried. Not signed, and not notarised.

{licences}"#
    )
}

fn windows(about: &About) -> String {
    let About {
        display,
        cli,
        id,
        version,
        processor,
        built_on,
        address,
        elsewhere,
        window,
        client,
        nightly,
        ..
    } = about;
    let revision = revision_said(about);
    // The folder the zip unpacks to, which this page is in.
    let folder = named(id, if *nightly { NIGHTLY } else { version }, System::Windows, processor);
    let aside = aside(about);
    let command = format!(".\\{}", System::Windows.program(cli));
    let program = System::Windows.program(id);
    let no_wall = no_wall(System::Windows, &command);
    let of_a_client = of_a_client(about, &command);
    let longer_walk = longer_walk(about, &command);
    let licences = licences(about);
    let the_window = if *window {
        format!(
            r#"
## The window

`{program}` is the window, and `{cli} desktop` opens it and returns (here,
before `install`, `{command} desktop`). Where WSL is there and no factory
has been set up on Windows, it opens onto the factory in WSL; otherwise onto
the one on Windows, starting its daemon if it is not running. `--wsl` and
`--here` say which outright (`{cli} help desktop`). It has been run on
Windows by the owner, once, on one machine with Windows 11, onto a factory
in WSL.

Onto a daemon in WSL, which passes the port it listens at through to
Windows, the window starts none on Windows and signs in by a link it asks
WSL's own `{cli}` for, as `{cli} open --link` makes one there (nothing of a
session is kept on Windows). Or it is given such a link, printed in WSL by
`{cli} open --link` and good once, within a minute: `{cli} desktop --link
<the link>`. `WebView2Loader.dll`, beside it, is how it finds the WebView2
runtime, and goes where it goes.
"#
        )
    } else {
        String::new()
    };
    let window_needs = if *window {
        "| The window | Microsoft's WebView2 runtime (Evergreen), which comes with Windows 11 and is kept up to date by it; on Windows 10, Microsoft's *Evergreen Bootstrapper* or *Standalone Installer* puts it there. `WebView2Loader.dll` beside the window's program is how it finds the runtime |\n"
    } else {
        ""
    };
    let window_run = if *window {
        " Its window has been run there by the\nowner, once, onto a factory in WSL."
    } else {
        ""
    };
    let window_opened =
        if *window { format!(" `{cli} desktop` opens the window, and\nevery") } else { " Every".to_string() };
    let running = if *window { "a factory or the window" } else { "a factory" };
    // What is asked first in a second terminal: the client, or where there is none, what is running.
    let (first, does) = if *client {
        ("open", format!("opens the client in your browser, at {address}."))
    } else {
        ("status", "says what is running.".to_string())
    };
    // A program built on Windows asks for the C runtime of the compiler
    // that built it; one built for Windows on another system asks only
    // for what Windows itself has.
    let programs_need = if elsewhere.is_none() {
        "| The programs themselves | Microsoft's Visual C++ runtime, which most machines have: where a program says `VCRUNTIME140.dll` was not found, the *Visual C++ Redistributable* brings it |\n"
    } else {
        ""
    };
    format!(
        r#"# {display} {version} for Windows ({processor})

**A preview, and on Windows an early one.** Its tests are run on Linux on
every change. On Windows they have been run by hand, on one machine, and by
nothing that runs on every change. There it has been started by hand, once, on
one machine: a daemon, a project, and a card worked through a fleet with
stand-ins for agents' programs.{window_run} What it keeps, and the behaviours written for
it, are not promised to carry over to the next version unchanged.

{aside}Everything it needs is in this folder, `{folder}`, the one the zip
unpacks to. Nothing is fetched, nothing is put in the Start menu, and
nothing is put anywhere else until you ask (`install`, below). It sends
nothing anywhere by itself.

## Windows will ask first

The programs here are not signed. The first time one is started, Windows
may say **Windows protected your PC**: choose **More info**, and then
**Run anyway**.

## Install it once

In PowerShell, in this folder (`cd {folder}` from where the zip was
unpacked):

```
{command} install
```

That copies this folder to `%LOCALAPPDATA%\Programs\{id}`, and puts `{cli}`
on your own Path (not the machine's). A PowerShell opened afterwards runs
`{cli}` by name from anywhere.{window_opened} `{command} ...` below is `{cli} ...` there. Run again from a newer package,
it puts that one in place; while {running} is running from
the copy, it says so and changes nothing.

## Start it

In a terminal (PowerShell or the Command Prompt), in this folder:

```
{command} up
```

That starts the daemon and keeps it running, and it stays in that terminal:
leave it open. In a second terminal, in this folder:

```
{command} {first}
```

{does} Nobody registers: the first start made you the factory's owner and
signed the first terminal in. {of_a_client} `{command} down`, from any
terminal, stops the daemon; what it hosts keeps running.

{longer_walk}
{the_window}
## What it needs

| For | What |
|---|---|
| A fleet to work cards | Git for Windows, with `git` on your path |
{window_needs}{programs_need}
{no_wall}
## Where it keeps things

| What | Where |
|---|---|
| Everything a factory holds: its journal, projects, agents | `%LOCALAPPDATA%\{id}` |
| A factory started with `--profile <name>` | the same with `-<name>` after it |
| Which daemon the command is signed in to | `%APPDATA%\{id}` |

Where `XDG_DATA_HOME` is set the first is a folder `{id}` there instead, and
where `XDG_CONFIG_HOME` is set the last is. This folder holds no data:
unpacking a newer package beside it and starting that one is an upgrade,
with the data where it was.

## The command on your path

`{command} install` puts it there (above): `{cli}.cmd`, which runs the copy,
in `%USERPROFILE%\.local\bin`, and that folder on your own `Path`. Without
it, run the programs by where they are, as above.

## Removing it

In PowerShell, in this folder:

```
{command} down
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\{id}*", "$env:APPDATA\{id}"
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\Programs\{id}", "$env:USERPROFILE\.local\bin\{cli}.cmd"
```

The second line takes away what it kept, all of it; the third, the copy
`install` made and its command. Then delete this folder, and take
`%USERPROFILE%\.local\bin` out of your `Path` if nothing else is in it. What the daemon was
hosting keeps running when it stops, by design: stop those first
(`{command} processes`, `{command} stop <id>`).

## What this is

Built on {built_on}.{revision} Not signed.

{licences}"#
    )
}
