<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lockup-light.svg">
    <img src="docs/brand/lockup.svg" alt="Mythwright" width="280">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/mythwrightai/mythwright/actions/workflows/nightly.yml"><img src="https://github.com/mythwrightai/mythwright/actions/workflows/nightly.yml/badge.svg?branch=main" alt="Nightly"></a>
</p>

# Mythwright

Mythwright is a runtime for software factories, which you run on your own
machine. A daemon keeps projects, boards, channels and agents, and one
command, `mw`, does everything its API does. The agents are command-line
agents you already have, run as you; their work is handed out, reviewed,
measured and kept here.

It is not a client, a model or a hosted service, and it sends nothing
anywhere by itself. A client is a program of its own put beside it
([decision 0050](docs/decisions/0050-mythwright-ships-no-client.md)).

## Status

Version 0.5.3, a preview, checked against commit `c59d89093` of the
`release` branch on Linux x86_64, on 2026-12-17.
[docs/status.md](docs/status.md) names the test behind each claim and
lists every known limit.

- **Tested on every change, on Linux x86_64:** a card taken by a fleet,
  worked on its own branch, reviewed and merged, with stand-in agents.
- **Tried by hand:** Windows, on one machine. **Never run:** macOS.
- **Not yet:** operating system signatures, a wall around an agent's
  program off Linux, or data promised to carry over between versions.
- **No client.** Releases up to 0.5.3 carried one; what this commit
  builds is used through `mw` and the API.

## What it needs

- Rust 1.98.0 (`rustup` fetches what `rust-toolchain.toml` pins), a C
  compiler (`cc`), `git`, and about 4 GB of free memory while it builds.
- On Linux, bubblewrap (`bwrap`), which holds the wall an agent's
  program works behind. Ubuntu 24.04 needs a step of yours first
  ([The wall, on Linux](docs/install.md#the-wall-on-linux)).
- For real work on a card, a command-line agent of your own, signed in
  ([docs/extensions.md](docs/extensions.md)).

It builds from this repository alone. The client is a repository of its
own, `mythwright-client`. Put beside this one, with its `npm ci` done,
the install builds it and the daemon serves it
([docs/install.md](docs/install.md)).

## Build, check, run

This route is for a fresh factory, with port 7700 free. Never paste it
into a factory in use: `cargo xtask install` replaces the copy in
`~/.local/lib/mythwright`, and the lines after it add a project to
whichever factory answers there ([AGENTS.md](AGENTS.md), *Start it*,
says how to run one beside it).

Put `~/.local/bin` on your `PATH` before the first `mw`. `mw up` does not
return, so it is put in the background: wait for the line it prints
before you type the next command.

From the top of the repository, each line with what shows it worked:

```sh
cargo xtask install        # installed Mythwright in ~/.local/lib/mythwright
cargo xtask check --fast   # all gates passed
mw up &                    # Mythwright is running at http://127.0.0.1:7700
mw status                  # Mythwright 0.5.3 on <your machine>
mw project create shop     # project `shop` created at <its folder>
mw board add shop "Write a README for the shop" --body "What it sells, and how to run it."   # added shop-1 to backlog
mw board move shop-1 ready # shop-1 is now in ready
mw board shop              # shop-1 under doing, given to shop-worker-1
mw read shop               # the worker says it cannot do the work, and what would
mw down                    # the daemon has stopped
```

The worker takes the card a moment after it is made ready: ask the board
and the channel again if they do not show it yet. It says it cannot do
the work because no agent package is installed, so it runs on a built-in
assistant with no model.

The data is kept in `~/.local/share/mythwright`. `cargo xtask check` runs
every gate and takes much longer ([CONTRIBUTING.md](CONTRIBUTING.md)).

## Where next

- [docs/first-ten-minutes.md](docs/first-ten-minutes.md): a real agent on
  a card, the fleet's tables, and two ways of working compared.
- [docs/blueprints-by-example.md](docs/blueprints-by-example.md): what
  decides what happens next, as short JavaScript you can load live.
- [docs/install.md](docs/install.md): release packages, Windows and
  macOS, a client, and which build to take.
- [docs/protected.md](docs/protected.md): what is protected and what is
  not. Read it before running Mythwright anywhere that matters.
- [AGENTS.md](AGENTS.md): for an agent asked to install it or change it.
  [CONTRIBUTING.md](CONTRIBUTING.md) says how a change is proposed.
- [docs/decisions/](docs/decisions/README.md): each architectural
  decision, with its reasons. [docs/vision.md](docs/vision.md) says
  where the product is going.
- [docs/README.md](docs/README.md): every other document.

Report a problem at <https://github.com/mythwrightai/mythwright/issues>,
and a security problem privately, as [SECURITY.md](SECURITY.md) says.

## Licence

MIT or Apache 2.0, at your choice: [LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE). The libraries it is built from are
listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The name is
not part of either licence ([TRADEMARKS.md](TRADEMARKS.md)).
