# Installing it

The README has the one route from source to a first card. This page has
the rest: release packages, each system, a client, and which build to take.

For a signed release, [check the first install](checking-a-release.md) before
unpacking. Use [mw install](upgrading.md) for every subsequent update.

**The package.** Each release has one for each system: a folder to
unpack and run, with nothing to build. Its own `README.md` says how to
start it, what it needs, where the data is kept and how to remove it all.
`FIRST-RUN.md` beside it is the longer walk: as commands
([first-ten-minutes.md](first-ten-minutes.md)), or in the client where the
package carries it ([first-run.md](first-run.md)).

A package made from main (`cargo xtask package`) carries the client and
the window only where Mythwright client is built beside the repository
([A client](#a-client)). The releases up to 0.5.3 carried the client the
product served before it shipped none; it is no longer kept.

The packages for Windows and macOS are made on those systems by the same
workflow, and have been tried little or not at all. If a release has no
package for your system, `cargo xtask package` there builds the same
folder from source.

For Linux, the system it is tested on, download
`mythwright-<version>-linux-x86_64.tar.gz`, then:

```sh
tar -xzf mythwright-*-linux-x86_64.tar.gz
cd mythwright-*-linux-x86_64
./mw up &                       # start the daemon and keep it running
./mw status                     # what is running, and whether it serves a client
```

`./mw` does everything. A package that carries the client opens it in a
browser with `./mw open`, or in its window with `./mythwright`, which
needs WebKitGTK 4.1 from the system.

## The wall, on Linux

An agent's program works behind a wall, which the system's own bubblewrap
holds (`/usr/bin/bwrap`, its package `bubblewrap`). `mw status` says whether
walls are held here, and what is missing where they are not. `mw help wall`
says all of this too.

**Which bubblewrap.** Have the newest your system offers, with its security
updates. `bwrap --version` says which is there.

- CVE-2026-87766 lets a link lead bubblewrap out to the device while it
  makes a wall, and version 0.12.0 mends that.
- A distribution may mend an older number, so a low number alone is no
  proof of the fault.
- Where your system has no mended one yet, the three walls that hold a
  program, one inside another, are what holds. They were played on 0.11.1,
  which has the fault, with programs that put such links in the way as others
  started: in 5,000 starts of each kind no file of the person's was emptied,
  made or shown.

**Where the system will not let it.** `mw status` then says that
`/usr/bin/bwrap` is here and the system would not let it. Ubuntu 24.04 is so
as it is installed, and the reason given is `setting up uid map: Permission
denied`.

That system lets a program make a namespace of its own only where an
AppArmor profile allows it, and has none for `bwrap`. This writes one and
loads it, as root:

```sh
sudo tee /etc/apparmor.d/bwrap > /dev/null <<'END'
abi <abi/4.0>,
include <tunables/global>
profile bwrap /usr/bin/bwrap flags=(unconfined) {
  userns,
}
END
sudo apparmor_parser -r /etc/apparmor.d/bwrap
```

Then start the factory again (`mw down`, then `mw up`): it looks once, as it
starts. `mw status` then says that walls are held here.

**Know what it gives away before you do it.** Ubuntu's restriction is there
to protect the system's kernel. With this profile any program on the machine
may get such a namespace through `bwrap`, as on Ubuntu 22.04.

That is yours to choose: the factory never does this step, and never asks
for root. Switching the restriction off for the whole machine gives away
more, and is not needed.

**Where Ubuntu's own profile for `bwrap` is loaded,** `mw status` says that
the system lets `bwrap` hold one wall and no wall within a wall. That profile
allows one, and a program here is held by three. Unload it and keep it from
being loaded again, then write and load the one above in its place:

```sh
sudo ln -sf /etc/apparmor.d/bwrap-userns-restrict /etc/apparmor.d/disable/
sudo apparmor_parser -R /etc/apparmor.d/bwrap-userns-restrict
```

**You need both blocks, in either order:** after this one alone, no wall holds
at all. Then start the factory again, as above.

## Windows

Download `mythwright-<version>-windows-x86_64.zip`, about 215 MB, in a
browser or with `curl.exe -L -o <file> <address>`. (Windows PowerShell
5.1's `Invoke-WebRequest` is very slow on a file this size.) It unpacks to
one folder. Once, in PowerShell, in the folder it unpacked to:

```powershell
cd mythwright-<version>-windows-x86_64
.\mw.exe install
```

That copies the folder to `%LOCALAPPDATA%\Programs\mythwright` and puts
`mw` on your own Path. Then, in any new PowerShell, `mw up` starts a
factory. Where the package carries the client, `mw open` opens it in a
browser and `mw desktop` in its window.

- **Not signed**: Windows asks before it starts a program (**More info**,
  then **Run anyway**).
- **A fleet needs Git for Windows.**
- **No wall is held**: an agent's program works only with `--walls off` or
  `--no-wall`, and then sees the machine as you do. A command a blueprint
  runs for anybody but you needs `--walls off`.

## The window on Windows, onto a factory in WSL

The window is Mythwright client's, and `mw desktop` starts it where it
is installed. A Windows browser draws the client faster than the window
does from inside WSL, which goes through WSLg's remoting. The window built
for Windows draws it as the browser does. With the factory running in WSL, in
any PowerShell:

```powershell
mw desktop
```

Where WSL is there and no factory is set up on Windows, that opens onto
the factory in WSL. `mw desktop --wsl` does so whatever is set up, and
`mw desktop --here` opens the factory on Windows.

It starts no daemon on Windows and opens `http://127.0.0.1:7700`, which
WSL passes through (`--url` says another). It signs in by a link it asks
WSL's own `mw` for, so no password or session is kept on Windows.

Or run `mw open --link` in WSL and give the window what it prints, within
a minute: `mw desktop --link <the link>` (`mw help desktop`). The window
shows its loading screen until the link comes, which can take seconds
while `wsl.exe` starts. Set `$env:MW_WINDOW_TIMES=1` to have it say where
the wait went.

What the window needs on Windows:

- **The WebView2 runtime** (Evergreen), which draws the client. Windows 11
  has it; on Windows 10, Microsoft's *Evergreen Bootstrapper* or
  *Standalone Installer* of the WebView2 Runtime puts it there.
- **`WebView2Loader.dll`** beside the window's program, to find that
  runtime. A package with the window carries it; a window built from
  source, in the client's repository, leaves it under its `target/` folder
  (its `AGENTS.md` says where).

## macOS

For a Mac with Apple silicon, download
`mythwright-<version>-macos-aarch64.tar.gz`, unpack it and start it from
Terminal (`./mw up &`; `./mw open` where it carries the client). None of
the product has been run on macOS. Its programs are not signed or
notarised (its `README.md` says how to let them run), the window, where
there is one, is a plain program, and no wall is held.

## From source

On any system (only Linux has been run), you need:

- Rust: the toolchain is pinned in `rust-toolchain.toml` and fetched by `rustup`.
- A C compiler (`cc`), which the database and the TLS library it is built
  from are compiled with.
- Git, for a fleet to work cards. On Linux, bubblewrap (`bwrap`) for the
  wall an agent's program works behind (`mw help wall`): one that knows
  `--bind-fd` (0.10.0, or an older one with your system's security updates),
  on a system that allows a wall within a wall. `mw status` says which is
  missing, and [The wall, on Linux](#the-wall-on-linux) what to do.
- For a client, the client's repository beside this one
  (`../mythwright-client`), with Node and `npm ci` done there once, and
  what its README asks beside it. Without it, `mw` does everything and
  the install says no client was installed.
- For the window, which is the client's too, the system's web view:
  WebKitGTK 4.1 on Linux, WebView2 on Windows, nothing extra on macOS.

```sh
cargo xtask install             # builds as a release does; puts a copy in ~/.local/lib/mythwright and `mw` in ~/.local/bin, with the client where it is built beside
mw up &                         # start the daemon and keep it running; it does not return, so here it is put in the background
mw status                       # what is running, and whether it serves a client
mw open                         # with a client: it, in your browser, signed in
```

`cargo xtask install --desktop` builds the window too and puts
`mythwright` beside `mw`. It needs the client's repository, and stops
saying so where that is not beside this one.

An install builds the `release` profile, as a package is built. Its
whole-program link takes about five minutes after any change.

`--fast` builds the `fast` profile instead, for a machine that installs
all day. It has no whole-program link, so its program is larger and slower
to start. `cargo xtask install --help` says each.

The installed program is a copy. Nothing you build or edit in the
checkout reaches it until you install again and restart it (`mw down`,
`mw up`). `cargo xtask package` makes the package for the system it runs on.

## A client

Mythwright ships no client ([decision 0050](decisions/0050-mythwright-ships-no-client.md)).
A client is a program of its own that speaks to the API and follows its
events. The daemon serves one put beside it, looked for in this order:

1. The folder `mw up --ui DIR` names.
2. A folder called `ui` beside its program, where an install puts one.
3. For a program run from its checkout, the client built beside that
   checkout (`../mythwright-client`).

With none, the daemon's address answers a page that says so, and `mw
status` says it too (`mw help client`).

The client is a repository of its own, kept in a folder called
`mythwright-client` beside this one, and the desktop window is part of
it. `cargo xtask install` and `cargo xtask package` build it there, where
its `npm ci` has been done, and take it with them; `--client DIR` names
another folder.

Mythwright client is the one client. The window, `mw desktop`, is built
from its `desktop/` folder by `cargo xtask install --desktop`.

Every route the API serves is sent by a named `mw` command, or listed
in [api/headless.md](api/headless.md) with why not. The few
still to be given a command are listed there too, and `mw api <METHOD>
<path>` reaches each of them meanwhile.

## Which build

There are two release lines, and you choose one. The program never looks
for a newer build or fetches one.

- **Pinned**: a tagged release (`v0.1.0`, `v0.1.1`, …). It changes only
  when you take another. A line's fixes are its patch versions, made on
  its own branch (`stable/0.1`) while main moves on.
- **Nightly**: the release called `nightly`, built from main each night
  if main changed and the gate passed. Its files keep the same names; its
  version says which night and commit you have (`mw version`, `mw status`,
  or System's Version: `0.1.0-nightly.20261124+abc1234`). It has the
  newest work, and is the least tried.

**Before you move to another build, stop the daemon (`mw down`) and copy
its data folder.** A newer program's first start changes how the journal
is kept, and an earlier program then refuses to open it. That copy is your
only way back.

[upgrading.md](upgrading.md) says how to move forward and back,
how to try a nightly beside the factory you use, and what becomes of what
an earlier program left.
