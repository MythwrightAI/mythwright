# Mythwright: a guide for agents

This file is for any coding agent working with this repository. It has
two parts:

- **Part 1, installing and using it**: you were asked to install
  Mythwright, or set it up for somebody. Build it, start it, and get them
  to a first project with an agent working its board.
- **Part 2, working on the code**: you were asked to change Mythwright
  itself. Read Part 2 whole before you change anything, and the topic file
  under [docs/working/](docs/working/) for the area you touch.

# Part 1: installing and using it

Before anything else, read *Status* and *What it needs* in
[README.md](README.md), and *Known limitations* in
[docs/status.md](docs/status.md). Linux is the one system it is tested on: if the
person is on Windows or macOS, tell them what those say of their system
(no wall around an agent's program on either, and macOS never run)
before you install anything.

## What it is

Mythwright is a runtime for software factories, which a person runs on
their own machine: a daemon that keeps their projects, boards, channels and agents, its
API, and one command, `mw`, that does everything the API does. It ships
no client: a client is a program of its own put beside it (`mw help
client`), such as Mythwright client, a repository of its own kept
beside this one. It sends nothing anywhere by itself. The agents it runs
are command-line agents the person already has, run as them and signed
in as them. [README.md](README.md) says what it is and what it needs;
[docs/install.md](docs/install.md) says how it is installed from a
package, and [docs/first-run.md](docs/first-run.md) is the first hour.

Ask the person before you install anything on their system (Rust, Node,
an agent's program), before you start an agent's program, and before you
remove or forget anything in a factory.

## Build and install it

Only Linux has been built and run from source. The same steps are written
for macOS and Windows, which have not been run from source
([docs/status.md](docs/status.md), *Known limitations*, says what has
been tried where). You need Rust, which
`rustup` fetches at the version `rust-toolchain.toml` pins, and a C
compiler (`cc`), which two of the libraries it is built from are compiled
with. A fleet needs `git` to work cards. A client beside it needs what
that client needs (Mythwright client, Node and its `npm ci` done).

On Linux and macOS, from the top of the repository:

```sh
cargo xtask install
```

That builds everything as a release does and puts a copy of the program
in `~/.local/lib/mythwright` and the command `mw` in `~/.local/bin`; it
says so if that folder is not on the `PATH`. Its link takes about five
minutes after any change; `--fast` builds a program larger and slower to
start, for a machine that installs all day (`cargo xtask install --help`).
Where the client's repository is beside this one (`../mythwright-client`,
with its `npm ci` done), it is built and installed with it; `--client DIR`
names another folder, and with none the install says so and leaves whatever
client was installed before. `cargo xtask install --desktop` also builds
the window from the client's repository (on Linux it needs WebKitGTK 4.1
from the system).

On Windows, in PowerShell, from the top of the repository:

```powershell
cargo xtask install
```

The copy goes to `%LOCALAPPDATA%\Programs\mythwright`, and `mw.cmd`, a
command file that runs it, to `%USERPROFILE%\.local\bin`, which is to be
put on the `PATH`. A fleet there needs Git for Windows.

What is installed is a copy: a change made in the checkout reaches it
only once it is installed again and the daemon is started again. Both
may be done while agents are at work, with no need to wait for a quiet
factory: an agent mid-turn goes on with the program it was started
with, one started after the install is given the new one, and the
daemon started again takes up the runs it finds mid-way, and the turns:
one whose agent outlives the daemon goes on where it is, any other is
begun again or left as its stage says (`mw help outlives`). `cargo
xtask reinstall` plays it.

## Start it

```sh
mw up
```

`mw up` starts the daemon and keeps it running: it does not return. Run
it in the background or in a terminal of its own, and wait for the line
it prints, `Mythwright is running at http://127.0.0.1:7700`, with where
it keeps its data under it. Stop it with `mw down`, never by killing it.

The first start makes the factory's owner (called Unnamed until they say
their name) and signs this terminal in as them: nobody registers. Then:

```sh
mw status
mw whoami
mw open
mw open --link
```

`mw status` says what is running and whether it serves a client: with
none installed it says so, and everything is done with `mw`. `mw open`
opens the client in a browser, signed in, where one is installed. On a
machine with no browser, `mw open --link` prints a link that signs a
browser in once, within a minute: give it to the person, and treat it as
a password.

**If 7700 is taken**, or `mw status` shows a factory already running
there that the person uses, do not start another on their data. Start it
at another address:

```sh
mw up --listen 127.0.0.1:7701
mw --url http://127.0.0.1:7701 status
```

and give every command after it `--url http://127.0.0.1:7701` (or set
`MW_URL` to that address once). For a factory of its own to try things in,
with its data apart from theirs, give it a profile:

```sh
mw up --profile try
mw --profile try status
```

## Give it an agent that can work

Out of the box an agent runs on a small built-in assistant that needs no
model and cannot do the work on a card. A real agent is a command-line
agent with a package here. The person installs that program and signs it
in themselves; you do not sign in for them.

```sh
mw package list
mw package add claude
mw agent list
```

`claude`, `codex`, `kimi`, `cursor-agent` (Cursor's command line) and
`grok` (xAI's Grok Build) come with the program; the last two are written
from their documentation and have not yet been run against their
programs. Install the package before the first project is made: a new
project's agents run on the first package installed whose program is on
the machine. A program that has no
package here is brought in as [docs/own-agent.md](docs/own-agent.md) says.

An agent's program is started behind a wall, which on Linux is held by
the system's bubblewrap (`/usr/bin/bwrap`): where it is not installed, an
agent is not started until it is, or until that agent is told to work
with no wall (`mw agent add <name> --no-wall`). Where it is installed and
the system will not let it work, as on Ubuntu 24.04, there is a step to take
as root before anybody thinks of `--no-wall`: show the person
[The wall, on Linux](docs/install.md#the-wall-on-linux) with what it gives
away, and leave it to them to run. Nothing holds a wall on
Windows or macOS: there the daemon is started with `mw up --walls off`,
or each agent is told `--no-wall`. An agent with no wall sees the machine
as the person does; say so to them before you choose it (`mw help wall`).

## A first project and a first card

```sh
mw project create shop
mw board add shop "Write a README for the shop" --body "What it sells, and how to run it."
mw board move shop-1 ready
mw board shop
mw read shop
```

A project is made with a board, a fleet (a channel named after the
project, an architect to talk to there, and a worker) and a library of
its documents. A card moved to `ready` is taken by the fleet's worker
when its turn comes, worked on a branch of its own, and put in `review`
for the person. A card with no details is not let into `ready`: a row
of the project's `segments` asks for them, and can be changed.
`mw read shop` shows what the worker said in the project's channel. On
the built-in assistant the worker says it cannot do the work, and what
would.

## Use mw before writing a script

Before you write a script to time, record, schedule, check, publish or
automate anything for a project, see whether `mw` already does it, and use
it: `mw measure` times a command and says how it went; `mw emit` with a key
that may say one topic, and a pipeline that fills a table, records what
happened; a project's own blueprints and its triggers automate; `mw page`
writes what people read; `mw api` reaches anything else (`mw help`). A
script only where `mw` has no way, and then say so where your work is
reviewed: that gap is worth a card for Mythwright itself.

## Recording what happens outside it

When the person asks you to track builds, deploys, releases or anything
else that happens outside the factory, do not write rows from a script.
Have the script say what happened (`mw emit <topic> --data '<json>'
--from <script>`, with a key made with `--scope emit:<topic>` and nothing
else), and let a pipeline that fills a table hear it and write the row
(`mw pipeline set <project> <contract.toml>`, `mw help pipeline`).
[docs/recording.md](docs/recording.md) says why and how, and
[examples/insights](examples/insights/README.md) keeps builds,
deployments and merge trains so.

## When something fails

- **Read the error.** Each one is a sentence that says what to do next
  when there is something to do.
- `mw status`: whether a daemon answers where the command looks, which
  program it is and what it has.
- `mw help`, and `mw help <command>`: every command, and one in full.
- The terminal running `mw up`: what the daemon itself says.
- `mw runs`, then `mw run <id>` and `mw logs <id>`: what a blueprint
  decided, step by step, and what each step printed.
- `mw events --limit 20`: the last things that happened.
- `mw agent list` and `mw agent try <name>`: whether an agent's program
  is found, starts and is signed in, without asking it anything.
- `mw down` and then `mw up` start the daemon again; it takes up what it
  was doing.

## What not to do

- **Do not edit the data folder by hand** (the folder `mw up` said it
  keeps its data in; `~/.local/share/mythwright` on Linux). Everything in
  it is changed through `mw` or the client. Do not copy it while the
  daemon runs either: stop it first, or have the factory copy itself
  (`mw help profile` says how).
- **Do not commit secrets, or put them in a command.** A value a program
  needs is kept by the factory and read from standard input:
  `mw secret set <name> < file`. An invitation, a link from `mw open
  --link`, a key from `mw key` and the files under `~/.config/mythwright`
  (on Linux; the user's settings elsewhere) are passwords: never commit
  them, paste them into a channel or print them in a log. Nothing of the
  data folder belongs in a repository either.
- Do not run an agent's program yourself to see whether it works:
  `mw agent try` is the way to check, which starts it and asks it which
  models it offers and nothing more. It still runs the person's program
  as them, so ask first.
- Do not take anything away (`mw agent remove`, `mw project forget`,
  `mw channel remove`) unless the person asked for it.

# Part 2: working on the code

Read [README.md](README.md) for what Mythwright is, and
[docs/architecture.md](docs/architecture.md) before you propose new
structure: most "why is it like this" questions are answered there.
Read [docs/decisions/](docs/decisions/README.md) too: the ledger of the
architectural decisions made, each with its reasons and the alternatives
that lost. A proposal that goes against an accepted decision says so,
names it, and argues for a new decision that supersedes it; it never
reverses one quietly. Read [docs/philosophy/](docs/philosophy/README.md)
first of all: the ideas every design is held to (first, behaviour is
configured, never hardcoded; anything can be changed by the person who
runs it; everything can be observed, past, present and future; the
factory's behaviour is flexible, a change holding near instantly). [CONTRIBUTING.md](CONTRIBUTING.md) says how a change is proposed.

## What it is made of

A Rust workspace (`crates/`), the behaviours that ship as JavaScript (`behaviours/std/`; those
in Rust are the `behaviours` crate) and the words they ask agents in
(`behaviours/std/prompts/`), packages for agent programs
(`extensions/`), examples (`examples/`) and the build tooling (`xtask/`, standard library only).

The daemon keeps everything in a journal of events and tables (SQLite,
one thread per database). How work goes is **settings** and
**behaviours**. Settings are rows of a project's tables, mirrored by TOML
files of its folder (`mw settings`), for what exists and who does what.
A behaviour is what decides what happens next: one pure function,
`next(view)`, asked by the runner (the `runner` crate) what is to be
done, answering with decisions, each an *action* written in Rust, which
the runner does and records. Behaviours are Rust for the core everyone
uses (the card's round, merging, reviews, the stages) and JavaScript for
the rest and for anything people make their own, run by the WebAssembly
host (`modules`) in a sandbox and loaded while the daemon runs.
Wherever a person, a script or the API sees one, a behaviour is called a
**blueprint** (`mw blueprint`, `/api/blueprints`, the client's
Blueprints, `blueprint` in what the API says and in a `call`), and one of
one's own is a JavaScript file; the code keeps `behaviour` (`trait
Behaviour`, the crates `behaviour` and `behaviours`, columns and
internal names). In 0.1.0 a blueprint was a YAML-like text in a language
of our own: every one that shipped was replaced by a behaviour and
settings, and the language is gone from the daemon
([docs/working/behaviours.md](docs/working/behaviours.md)). A package's
manifest is still written in that syntax, and is read by
`extensions::reading`. The client and the command line `mw` are two
doors to the same HTTP API.

Dependencies point one way. A crate may use the crates before it in this
list, never those after it (the `layers` gate):

`brand`, `link`, `work`, `received`, `paged` → `kernel`, `catalogue` → `journal`, `behaviour`, `sifted` → `runs`, `people`, `emojis`,
`manual`, `windowed` → `environments` → `runner`, `projects` →
`blocks`, `talk`, `pages`, `design` → `workspaces`, `search`, `typed` → `stored` →
`comparisons`, `hosting`, `studio` → `acting`, `forms`, `deciding`, `trash`, `places`,
`told`, `requested`, `outline`, `topics`, `extensions`, `settings`, `analytics`, `sources` →
`slotted` → `agents`, `behaviours`, `ran` → `gateway` → `folders`, `precompiled`, `storage` →
`setup`, `served`, `modules`, `requests`, `automations`, `conducting` → `shaped` → `resources` → `channelled`, `deployed` → `paging` → `api`, `mcp` → `commanded` → `cli`.

One line each (more in [docs/working/crates.md](docs/working/crates.md)):

- `brand`: the product's name, read from `brand.toml`.
- `link`: the installation's secret, its keys, the Noise handshake, sealed frames.
- `work`: how work is given out and taken up, as plain values: cards, presses, tickets, pools, an agent's queue, a discussion's turns, who a step's work is named for, what an agent's program remembered of a conversation; `kernel` offers each under its old name.
- `received`: what the factory makes of OpenTelemetry it receives: spans, metric points and log records, in protobuf or JSON, decoded by hand against the pinned `.proto` files kept under its `proto/`, made into items with what was left out counted.
- `paged`: a page as plain values: what it says of itself, its tree, cover, settings, links and tables; `kernel` offers it as `kernel::topics`.
- `kernel`: plain values and pure functions with tables of cases (durations, what a value is as text); uses nothing here but `work` and `paged`, whose modules it offers under their old names.
- `catalogue`: the command line's commands defined once for both doors that say them: each form's words, the request it makes, how its answer is read, and whether a channel may say it, with the most it reaches there.
- `journal`: events, databases, migrations, event numbers, one journal per project.
- `behaviour`: what a behaviour is: the interface, what it is shown and says of itself, how its answer is read, what finds and loads one; the catalog of actions, events, labels, kinds of value, times of day; nothing of WebAssembly (that is `modules`).
- `sifted`: search's engine, with nothing of the factory: the index's interface and SQLite's FTS5 as functions of a connection, the query, ranking, settings, passages, words typed wrong, finding a page at a time, what is found by its name; driven alone with seeded entries in milliseconds.
- `runs`: the runner's tables, the definition an instance runs, what fills a hole, and the machinery that needs no engine (delivery, turns, held writes).
- `people`: accounts, sessions, keys, invitations, groups, themes and arrangements kept per account, and the private notes kept on members.
- `emojis`: the factory's own emoji, a name and a small picture each, kept for everybody in the factory's own database, removed into the Trash.
- `manual`: the command line's help, the public guides, pages written from them.
- `windowed`: a table's rows read a window at a time.
- `environments`: the factory's profile variables and a project's environments.
- `runner`: the runner: instances, runs a behaviour decides, steps, handlers, applying, restarts, where words are found.
- `projects`: a project's row, folder, the factory's place for its own files, and Trash files.
- `blocks`: built-in actions (`pool.turn`, `text.put`, `profile.set`, `environment.ensure`, `flag.set`) and what parts put together come to.
- `talk`: channels, members, messages, attachments, the factory's bot, the inbox.
- `pages`: a document or library made into pages; documents and mockups as files.
- `design`: a project's design library as files: tokens, components, screens and the canvas they are laid out on, checked; how a design is played; a website made of its screens, drawn and written out; the library that ships and `design.init`.
- `workspaces`: what groups projects and channels.
- `search`: the factory's side of search: the sources fed from events, the index's database and its thread, who may read what is found, its settings kept, each search measured; the engine (`sifted`) offered under its old names.
- `typed`: a table as plain values: what it is, its fields and whether a value fits, what giving one a value takes, its views, the models.
- `stored`: records kept by a store service: the client of the protocol a store speaks; `studio` offers it under its old name.
- `comparisons`: one behaviour started several ways and counted.
- `hosting`: programs, services, ports, the wrapper, walls, file watching, secrets on disk.
- `studio`: a project's tables, records, board and files.
- `acting`: the studio's actions: what a behaviour can do with the board, records, tables and a project's files, registered for the runner.
- `forms`: a form's send and who may send it: one row added as a person in a session the form lets in, writing only what it asks, every miss one sentence.
- `deciding`: the blocks the fleet's behaviours call to decide things, each with a table of cases.
- `trash`: reading, restoring and emptying the Trash.
- `places`: a piece of work's git worktree and branch; a repository as the Git page reads it.
- `told`: what a told inbox line shows and does; approvals.
- `requested`: the factory's Agent requests: a row for each ask of an agent, and each name that asked nobody, kept from the events that say so as they come, and trimmed to the days the factory keeps them.
- `outline`: how a project's things are arranged in the side panel.
- `topics`: the factory's pages (the code's topics) and their discussions, a project's library as pages, and a workspace's graph of its pages, documents, cards and records.
- `sources`: where a table's rows come from beside an event: a file of a project read as rows, and smart connect, which makes one a table from a contract an agent proposes and a person approves, once or kept in sync (a round by its key each Sync now, and by itself on a timer, at a time of day or as the file changes).
- `analytics`: a table's Analytics: its whole history a window at a time, who looked at it, who did what.
- `extensions`: a package's manifest (read in the syntax blueprints were written in: `reading`) and one turn of its program; the words the agents tell an agent, declared (`prompts`).
- `slotted`: the agents' slots and turns as plain values and as their rows: what each is, how its row is read, whose it is, what a copy or a move carries of them; `agents` offers each under its old name.
- `agents`: agents (slots), turns, walls, dispatch, councils.
- `ran`: a page's blocks of code run behind the wall with no network, held to limits; the last run of each kept with its page.
- `behaviours`: the behaviours that ship: in Rust (`std/review`, the card's round, the stages, the board, the fleet, an agent's slot, a new project, the conductor, merging), and the texts of those written as JavaScript (`behaviours/std/`, run by `modules`).
- `gateway`: devices and hubs.
- `folders`: a factory's data folder worked on as files: copies, moves, repack, the lock.
- `precompiled`: the JavaScript engine as the build compiled it, and the workspace's one `unsafe`, which loads it.
- `storage`: what a factory takes on disk, counted when somebody asks: every project's folder and its data folder walked once, each byte in one of five parts; the last count kept with its age.
- `setup`: what a new project or agent is set up with.
- `settings`: a project's team, board, pipelines, pages, commands' wall, automations, how long its runs are kept and hosting, as rows and TOML files.
- `served`: what the daemon serves beside the API (a client put beside it, attachments, a library's pages, mockups, a project's site served live), and what every request is checked against first.
- `requests`: a project's saved requests of the API, sent through the daemon's own routes, and each answer kept.
- `automations`: a table's automations: what each may do, checked as it is made and as it acts, and each acting done once by the factory's bot.
- `conducting`: the conductors (`std/conductor`), one for each project and the factory's: what the runner asks looks after what it makes, the actions only an installed conductor may call, and what a start takes up for them.
- `modules`: the WebAssembly host: a behaviour loaded as a script or a module, held to fuel, memory and time; the versions kept.
- `shaped`: a factory's own parts as files of its application project, read first, and carried across upgrades by a three-way merge offered as a card; among them its start screen, its loading screen and its own stylesheet.
- `resources`: what a resource is wherever it is kept: an address that names it whole (`table:shop/notes`), what it resolves to and who may follow it, kept things answered as nothing there; a workspace's tree; resource types, kept, mirrored as files of the application project and used in a group; a project's telemetry switch and keys for one service, and what the client measured of its frames; its routes are merged by `api`.
- `channelled`: the routes of channels, conversations, the inbox, follows and asks, merged by `api`.
- `deployed`: the routes of a project's environments, secrets, feature flags and comparisons, merged by `api`.
- `paging`: the routes of pages, their designs, outlines and workspaces, the page about the program, and what the factory fetches of the web for pages; merged by `api`.
- `api`: the HTTP routes and the node.
- `mcp`: the command line as one MCP tool over standard input and output, for an app with no terminal; it knows nothing of the workspace but `brand`.
- `commanded`: half the command line's families of commands (channels, the inbox, packages, sign-ins, devices, environments, blueprints, runs, pages), the client they ask through and what they print with; `cli` offers each under its old name.
- `cli`: the one program (`factory`, installed as `mw`): the command line and the daemon.

## Commands

From the top of the repository:

- `cargo xtask check`: every gate. It must pass before work is called done.
- `cargo xtask check --changed`: only what local changes affect.
- `cargo xtask check --changed-since <rev>`: only what changed since where
  this checkout left `<rev>`, committed or not, as a committed candidate
  is measured. Nothing changed is said and passes; a base that cannot be
  found is an error.
- `cargo xtask check --fast`: the static gates, in under a second.
- `cargo xtask check --only <gate>`: one gate alone, as `offline`; never in
  place of the whole check.
- `cargo xtask crowd <crate> <module::test>`: run one test many times at
  once on few processors, to find a test that fails now and then. Name the
  test whole; failing runs' output is kept under `target/xtask/crowd/`.
- `cargo xtask ways [one|own|gathered|ungathered]`: run every test program
  under each way the journal can be set up (one journal or one per
  project; commits gathered or not). Run it before changing where
  anything is stored or how the journal commits.
- `cargo xtask rate [--steps 0.35x100,3x1000] [--span 10m]`: the built
  program carrying cards through work, review, merge and a command after
  it at a sustained rate, so many in flight, with stand-in agents; what
  each step cost the daemon (*A day at 30,000 merges* in
  [docs/build-times.md](docs/build-times.md)). About an hour as it is;
  Linux only.
- `cargo xtask reinstall`: a factory of its own (under
  `target/xtask/reinstall/`) installed again and started again while
  stand-in agents work behind walls and a card's round is mid-way; it
  fails unless every turn is taken up and every agent's `mw` answers
  throughout. A few minutes; Linux only. Run it after changing how the
  program is installed, started or shown behind a wall. `--from PROGRAM`
  begins with an older build, as an upgrade does.
- `cargo xtask timings`: the slowest tests. `cargo xtask build-times`:
  measure the build and add a line to `docs/build-history.csv`.
- `cargo xtask left`: list processes of this checkout that nobody waits for.
- `cargo xtask notices`: rewrite `THIRD-PARTY-NOTICES.md` after any
  dependency (Rust or client) is added, updated or removed; commit it.
- `cargo xtask install`, `cargo xtask package`: install a copy, make a release package.
- The client is checked in its own repository (`./check` there),
  against a daemon built here; its browser checks are run from there.

Before pushing, run the gate on four processors, which is what the hosted
machines have: `CARGO_BUILD_JOBS=4 taskset -c 0-3 cargo xtask check`.

A program run from where cargo built it (`target/debug/factory`) reads
this checkout's packages, and the client built beside the checkout
(`../mythwright-client`) where there is one. An installed copy uses
what is built into it. To try a change, run a second factory from the
checkout with its own profile and data (`target/debug/factory up
--profile dev1`), and never against somebody's factory in use.

## The rules, and the gate for each

When a gate fails it says why it exists.

- **The name is written once** (`brand`). Only `brand.toml` and Markdown
  spell the product's name. Code uses `brand::DISPLAY`, `brand::CLI`,
  `brand::env_var(..)`; the client reads it from `/api/meta`.
- **No machine's own folders** (`homes`). No tracked file, a database or
  a built file included, says a path into somebody's home folder
  (`/home/`, `/Users/`, `C:\Users\`, `/mnt/c/Users/`, `/root/`) or a
  scratch folder. An example writes a placeholder (`/home/you/...`); a
  fixture is made from a neutral place. The placeholders, the files kept
  as built and the canaries the pattern is held to are in `xtask/src/homes.rs`.
- **No agent is known by name** (`providers`). Everything about one
  agent program is in its package under `extensions/`
  ([docs/extensions.md](docs/extensions.md)). A package's name, or its
  program's, appears nowhere else but Markdown; hosting services' names
  are in `extensions/reserved`. The exceptions are written in
  `xtask/src/gates.rs`, and another project's files kept whole as they
  came in `xtask/src/brought.rs`.
- **The runner and the blocks know no process** (`general`). `runner`,
  `runs`, `comparisons` and `blocks` name no card, board, stage, lane or
  fleet. What a piece of work is lives in behaviours and table rows. Exceptions are listed with reasons in `xtask/src/general.rs`.
- **Dependencies point one way** (`layers`), as listed above, dev-dependencies included.
- **Every dependency is declared once**, with its features, in the root
  `Cargo.toml`; members say `{ workspace = true }`. The licence is set
  once; members say `license.workspace = true`. **One test binary per
  crate**: `tests/suite/main.rs` plus modules; libraries set `test = false`;
  no `#[cfg(test)]` in `src/` (`manifests`).
- **Files stay under 1,000 lines, crates under 25,000** (`size`). Split
  before you add. Something new that is a pure function goes down to
  `kernel`, `behaviour` or `runs` first; see crates.md.
- **Nothing leaves the machine unasked** (`offline`). No telemetry, no
  update checks, no addresses of ours in the code. The gate runs the
  API and CLI suites with the network cut off and fails on any packet
  sent outside.
- **No sleeping in tests** (`sleeps`). Time is a `kernel::Clock`; tests
  use `ManualClock` and wait on events.
- **Every HTTP client is built by `link::tls`** (`tls`). The client has
  TLS with no provider of its own, and one built before the provider is
  installed stops the process; `link::tls::client()` and `builder()`
  install it first, and no other Rust names how a client is made.
- **Formatting and lints** (`fmt`, `clippy`): `cargo fmt` and
  `clippy -D warnings`, no exceptions and no `#[allow]`, but the one
  `#[expect(unsafe_code)]` said next.
- **No `unsafe`, but in one crate** (`unsafe`). The workspace forbids
  `unsafe_code`. The one exception is `crates/precompiled`, which denies
  it instead: one `unsafe` block, with an `#[expect(unsafe_code)]` on it,
  that loads the JavaScript engine as the build compiled it
  (`Module::deserialize`); compiling it at every start was nearly two
  seconds of every daemon's start. Its `// SAFETY:` comment says what
  makes it sound. The gate reads that every other crate takes the
  workspace's lints and says none of its own, that the word is on no line
  of Rust outside that crate but in a comment (or as `unsafe-`, in a
  page's policy), and that that crate is its build script, which says it
  on no line, and one short file, which says it on one. It keeps `unsafe`
  from coming in unnoticed, by accident or by an agent that did not know
  the rule; it is not a wall against somebody who sets out to hide one,
  whom review is for. What it does not stop is listed in
  `xtask/src/unsafety.rs`.
- **Build time, test time and what one card costs are measured and held
  to `build-budget.toml`** (`budget`; the card cost in
  `crates/api/tests/suite/costed.rs`). A figure is raised only for
  something worth having, with the reason. See
  [docs/build-times.md](docs/build-times.md).
- **The contract is written down** under `contract/`, each file by a
  test that fails when it is not what the program makes, and written
  again by the command beside it:
  - `docs.txt`: every page `docs export` writes, by its path, and the head
    each says. A page added: `WRITE_DOCS=1 cargo test -p api the_docs`.
    One taken away, which somebody may link to, only with a reason:
    `BREAK_DOCS="why" cargo test -p api the_docs`, kept in `docs-broken.txt`.
  - `texts.txt`, and `texts.txt` in a package's folder: what each version
    of a blueprint that ships under a version comes to. A factory keeps
    each version as one text, so a changed text gets its next version:
    `WRITE_TEXTS=1 cargo test -p api the_texts`.
  - `steps.txt` and `steps-changed.txt`: *Migration steps only grow at
    the end*, below.
  - Kept beside the tests the same way: the words agents are told
    (`tests/suite/told/`, `WRITE_TOLD=1 cargo test -p agents`, and
    `-p deciding`, `-p work`, `-p api`), and the plays each scenario makes
    (`WRITE_PLAYED=1 cargo test -p runner`). xtask's `written.rs` holds
    every such command here and in `docs/working/` to the suites.
- **Every event is described where it is emitted**, in its crate's
  `events.rs`, with who may hear it. A test reads the source for every emit.
- **Migration steps only grow at the end.** Each list of table steps
  (`Db::migrate`, `Journal::makes`) gets new steps after the last, never
  in between, and an existing step never changes. `contract/steps.txt`
  holds them (`WRITE_STEPS=1 cargo test -p api the_steps`). One changed
  where it stands only with a reason, kept in `contract/steps-changed.txt`
  and built into the program: `BREAK_STEPS="why" cargo test -p api the_steps`.
- **Running factories keep working across an upgrade.** An instance of
  a text a program from before ran is carried, as the daemon starts, to
  the behaviour of its name, from what its rows hold
  (`crates/runner/src/upgraded.rs`; the API suite's `upgraded.rs`
  plays a factory the installed build left). A behaviour's earlier
  versions stay registered for as long as instances may be on them: a
  change of meaning is a new version beside the old, never the old one
  changed.
- **A device has no credential but the key it proves**: a Noise
  handshake and sealed frames (`link`, the `snow` crate); no cipher of our own.
- **Guides read without walls** (`prose`). A paragraph or list item of
  150 words or more in a public guide or `docs/README.md` fails, as a new
  one. What each file had when the gate began is its room
  (`PROSE_ROOM` in `xtask/src/gates.rs`), and the room only goes down.
- **A decision is reversed in the open** (`decisions`). Every entry of
  `docs/decisions/` has the sections of its template and a status of
  `accepted`, `proposed` or `superseded by` a later entry that exists; the
  README's index lists every entry with its status and date. A decision
  that no longer holds is marked superseded and linked, never rewritten
  or deleted.
- **What people read and what the code says are written down side by
  side** (`glossary`). `docs/glossary.md` is one table, a row a word people
  read (in `mw` and the guides), with the code's word where
  it differs, where each lives, what it means, and `on purpose` for a pair
  kept apart by a decision (a process is an `instance`, a blueprint a
  `Behaviour`, a page a `topic`, a pipeline that fills a table a `fill`).
  Every conversation about such a pair goes through that translation, so
  the gate holds each row to what is so: the word people read is in
  `mw`'s help or a guide, each code word is in the sources, each place is
  there. A rename on either side that misses the glossary fails, naming the
  row: change the row with the rename.
- **What the API serves, `mw` does by a named command** (`headless`).
  The product ships no client ([decision 0050](docs/decisions/0050-mythwright-ships-no-client.md)).
  Every route `docs/api/routes.md` writes down is sent by a command of
  `crates/cli` or `crates/commanded`, or listed in `docs/api/headless.md`
  under why not: a client's own plumbing, served to a browser only, sent
  by other programs, reached another way, or still to close. What is still
  to close only shrinks (its room, `HEADLESS_ROOM` in
  `xtask/src/gates.rs`, only goes down), so a new route is given its command.

## How the code is written

- Tests are the specification. A test name is a sentence that says what
  is true (`a_failed_update_keeps_the_previous_version_running`). Tests
  drive the public surface: the API suite talks HTTP to a real node, the
  CLI suite runs the real binary.
- Comments say why, not what. Module docs say what the module is for.
- Errors are sentences for the person reading them, and say what to do
  next where there is something to do.
- New capability is usually a new **action** (`Registry::add_fn` in a
  crate's `actions.rs`), not a change to the runner. New behaviour is a
  **behaviour**: in Rust in the `behaviours` crate
  for the core everyone uses (the card's round, merging, reviews, the
  stages), in JavaScript under `behaviours/std/` (listed in
  `behaviours::SCRIPTS`) for the rest and for anything people are likely
  to change, each with its cases in its meta. What exists and who does
  what is a **setting**: a row with its default and checks in Rust.
- A new version of a behaviour that changes what a running instance
  does is raced against the one before on the same work through a
  comparison before it is the default ([behaviours.md](docs/working/behaviours.md)).
- A record field the daemon reads is a model field in
  `crates/typed/src/models.rs`; nothing else reads a record's field by name.
- A client never polls: it reads once and follows `/api/events`. The
  daemon does not poll for what the system can tell it; every remaining
  timer has a row in `docs/architecture.md`, *Being told, not looking*.
- Everything that happens is an event; anything slow or fallible is also
  measured.
- A row and the event that says it was written are one write
  (`Journal::write`). Never write and then emit.
- Something new that changes a record holds its turn
  (`Collections::changing`); something new that deletes goes through the
  Trash; something new that hands out data asks who may read it.
- A process a test starts is ended by the test however it ends; a
  port a test hands to a program comes from `free()` of the stand-in's
  `ports.rs`, never from the system and let go. See testing.md.
- Client checks go by what the page shows and by element boxes, never
  by a longer wait. A check that fails now and then is a fault: crowd it.
- Docs say what is true now, in plain sentences of 15 to 25 words,
  paragraphs of four lines at most and table cells of two lines. History
  (what changed, when, the card behind it) goes to `docs/archive/`, never
  deleted: git keeps it too.

## Topic files

Each file under [docs/working/](docs/working/) is readable on its own.
Read the one for the area you change.

- [philosophy/](docs/philosophy/README.md): the application's philosophy, the ideas every design is held to, in the owner's words.
- [decisions/](docs/decisions/README.md): the ledger of architectural decisions, with their reasons, what each lost to and what supersedes it (`decisions` gate).
- [glossary.md](docs/glossary.md): each word people read beside the code's, where each lives and what it means; the pairs split on purpose (`glossary` gate).

- [crates.md](docs/working/crates.md): each crate, and where new code goes.
- [runner.md](docs/working/runner.md): instances, runs, handlers, words, comparisons.
- [restarts.md](docs/working/restarts.md): what happens when the daemon stops anywhere and starts again.
- [journal.md](docs/working/journal.md): events, journals per project, copies, moves, the database thread.
- [data.md](docs/working/data.md): tables, records, fields, migrations, windows, the Trash.
- [security.md](docs/working/security.md): scopes, keys, sessions, secrets, private tables, devices.
- [testing.md](docs/working/testing.md): rigs, ports, stand-ins, processes, Windows, flakes, the gate.
- [behaviours.md](docs/working/behaviours.md): settings and behaviours, which replaced the blueprint language: the interface, naming, loading, racing, the order of replacement, and what each step built.
- [blueprints.md](docs/working/blueprints.md): a short history of the language the runner ran before behaviours.
- [board.md](docs/working/board.md): cards, presses, sending back, cost, features, pools.
- [fleet.md](docs/working/fleet.md): the fleet's tables, stages, rounds, reviews, segments.
- [projects.md](docs/working/projects.md): project setup, pipelines, environments, feature flags.
- [agents.md](docs/working/agents.md): agents, turns, walls, programs, git, external agents.
- [channels.md](docs/working/channels.md): workspaces, channels, private channels, the bot, attachments.
- [inbox.md](docs/working/inbox.md): pages (the code's topics), the inbox, conversations, mentions, told lines.
- [visuals.md](docs/working/visuals.md): how a page's visuals and simulations are played by keys, and the protocol a page in a frame follows for it.
- [design.md](docs/working/design.md): a project's design library: tokens, components, the tree of nodes, the renderer, the Design page.
- [storage.md](docs/working/storage.md): what a factory takes on disk, counted when somebody asks, each byte once in one of five parts; freeing space, held.
