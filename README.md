<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lockup-light.svg">
    <img src="docs/brand/lockup.svg" alt="Mythwright" width="280">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/mythwrightai/mythwright/actions/workflows/nightly.yml"><img src="https://github.com/mythwrightai/mythwright/actions/workflows/nightly.yml/badge.svg?branch=main" alt="Nightly"></a>
  <a href="https://x.com/MythwrightAI"><img src="https://img.shields.io/badge/%40MythwrightAI-black?logo=x" alt="@MythwrightAI on X"></a>
  <a href="https://github.com/sponsors/adamGrgic"><img src="https://img.shields.io/badge/Sponsor-ea4aaa?logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"></a>
</p>

# Mythwright

**Build your most ambitious software with confidence.**

Run agents as a team on your own machine, arranged the way you choose.
A/B anything about how they work (a model, a prompt, a whole way of doing
a card) on your real backlog, and read the counts side by side. Canary
what they ship.

Mythwright is a software factory you run yourself, for small teams to
build and maintain large projects with agents. People and agents talk in
channels and work from a board. What exists and who does what are
**settings**: rows of a project's tables, which are also plain TOML files
in its folder. What decides what happens next is **blueprints**: the core
of how a card is worked and reviewed is built in, and the rest is short
JavaScript you can read, replace with your own while the factory runs,
and race against the one that ships on real work.

It runs on your machine and sends nothing anywhere by itself: no telemetry
and no update checks. The agents are the ones you
already use: Mythwright runs their own programs, signed in as you, and adds
the place where their work is handed out, reviewed, measured and kept.

Setting it up with an agent? Point it at [AGENTS.md](AGENTS.md).

What you can do with it today, each covered in more detail below:

- Start it and it is yours: the first start makes you its owner, and `mw open` opens it in a browser, signed in.
- Have agents work your board: each card is taken, worked on a branch of its own, reviewed (by you, an agent or a council) and merged.
- Arrange the agents by editing rows in two tables (who is in the fleet, and what is done in each column), even while work is under way.
- Try two ways of working (a model, a prompt, a whole way of doing a card) on real work, and compare the counts side by side ([one real run, two models on five of our own cards](docs/ab-run-opus-sol.md)).
- Change how work goes while it runs: a setting (a row, or a line of a TOML file), or a blueprint of your own in JavaScript, loaded live and raced against the one that ships ([docs/blueprints.md](docs/blueprints.md)).
- Talk in channels, threads, private channels, conversations and pages with a discussion; anything that mentions you waits in your inbox.
- Keep a project's tables, documents and mockups, with comments, attachments, history and a Trash.
- Run a project's own pipelines by hand, or when a branch moves, a card reaches a column or a set time comes, under environments with feature flags and approvals.
- Read a project's repository on its Git page; with the GitHub package, open pull requests and keep issues in sync with cards (tried against one GitHub repository so far).
- Keep a board's cards in sync with a Jira project's issues or a Notion database's pages, with the packages for them, or with a tracker of your own through a package written from [an example](examples/tracker).
- Use it in a browser or in its own window, with a theme of your own and nothing sent anywhere.

A whole blueprint can be this short:

```js
var meta = {
  name: "greeter",
  hears: [{ on: "board.item.moved", where: { to: "done" } }],
  does: ["channel.ensure", "channel.post"],
  ends: ["done"],
};

function next(view) {
  var done = view.done || [];
  var todo = [];
  if (!view.heard) {
    // As it starts: the channel it says things in, kept for what it hears.
    todo.push({ key: "room", do: "channel.ensure", with: { name: "general" } });
    if (done[0] && done[0].status === "ended") todo.push({ key: "kept", do: "set", with: { room: done[0].output.id } });
  } else {
    var card = view.heard.data;
    todo.push({ key: "said", do: "channel.post", with: { channel: view.kept.room, body: card.title + " is done." } });
  }
  var settled = done.filter(function (one) { return one.status !== "in hand"; });
  return settled.length < todo.length ? { do: todo } : { end: "done" };
}
```

Load it (`mw blueprint load greeter.js`) and start it for a project
(`mw apply greeter --project shop`): it makes sure of a `#general`
channel, and each time a card of that project reaches *done* it says so
there. It is checked as it is loaded, every action it may decide against
those the program has. Change the sentence, load it again and apply it
again, and it says the new one from then on; nothing is restarted. What it decided
each time is kept, a step a decision (`mw runs`, `mw run <id>`).

## Before you start

- **Linux on x86_64 is the only system it is tested on.** Windows has
  been tried lightly; macOS is supported in the code but has never been run.
- **Copy your data before you upgrade.** There is no promise yet that data,
  or blueprints you write, will carry over from one version to the next
  ([Which build](#which-build)).
- **Agents run on your own accounts with their providers**, and what they
  use is billed to you. Each card shows what it cost, round by round and
  answering what was said on it, to the extent the agent's program reports
  it (`mw board cost <card>`).
- **Mythwright sends nothing anywhere on its own**: no telemetry, no update
  checks.

[Known limitations](#known-limitations) lists the rest, and [Product
vision](#product-vision) describes where it is going.

## Blueprints, by example

Everything the factory does is a blueprint (what decides what happens
next) or a setting (a row of a project's tables, also a line of a TOML
file of its folder). A blueprint is JavaScript: one function, `next(view)`,
that answers what is to be done next ([docs/blueprints.md](docs/blueprints.md)).

A blueprint of your own is a JavaScript file, loaded while the daemon
runs. The blueprints that ship are written the same way as yours, and
yours can call them. A test (`api`: `readme.rs`) loads every blueprint in
this README, runs its cases, and plays it as described here. Five longer
use cases each follow one piece of work from start to finish:
[A/B testing a change to a service](docs/example-ab-service.md),
[choosing a model or a prompt on your real work](docs/example-choosing-models.md),
[a repository that looks after itself overnight](docs/example-self-maintaining.md),
[a team wiki kept current by agents](docs/example-team-wiki.md)
and [every branch tried before it lands](docs/example-preview-pipeline.md).

### A board in your own columns

A project's board is itself a blueprint, `std/board`. To get a board with
the columns your team works in, call it with them:

```js
var meta = {
  name: "writing",
  holds: ["projects", "board", "blueprints"],
  ends: ["done"],
};

function next(view) {
  var board = { key: "board", do: "call", with: { blueprint: "std/board", with: {
    columns: ["ideas", "drafting", "editing", "published"],
  } }, must: true };
  var done = (view.done || [])[0];
  return done && done.status === "ended" ? { end: "done" } : { do: [board] };
}
```

```sh
mw project create blog --bare                # a project with nothing in it yet
mw blueprint load writing.js
mw apply writing --project blog
mw board add blog "A post about the launch"  # added to ideas, the first column
mw board move blog-1 drafting
```

The board's page shows the four columns. Underneath, a board is a table,
so the same cards can also be laid out as a table, a calendar or a gallery.
(The project is created bare because the default fleet works the default
columns. `mw apply std/board --project blog --param
'columns=["ideas","drafting","editing","published"]'` does the same with
no blueprint of your own.)

![A board with the columns ideas, drafting, editing and published, a card in each](docs/readme/board.png)

### An event of your own

Anything can be sent as an event under a topic of your own, and a
blueprint can hear it. Here, a shop's payments, which happen outside the
factory, become cards to pack. The project is made as in [The first ten
minutes](#the-first-ten-minutes), with its board and its channel:

```js
var meta = {
  name: "orders",
  hears: [{ name: "paid", on: "shop.paid", outside: true }],
  does: ["board.add", "channel.post"],
  holds: ["board", "channels"],
  ends: ["done"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function next(view) {
  if (!view.heard) return { end: "done" };
  var project = view.instance.project, order = view.heard.data.order;
  var decided = [{ key: "card", do: "board.add", with: { project: project, title: "Pack order " + order }, must: true }];
  var card = found(view, "card");
  if (!card || card.status === "in hand") return { do: decided };
  decided.push({ key: "said", do: "channel.post", with: {
    channel: project, body: "Order " + order + " is paid: " + card.output.id + " is to pack it.",
  } });
  var said = found(view, "said");
  return said && said.status !== "in hand" ? { end: "done" } : { do: decided };
}
```

```sh
mw blueprint load orders.js
mw apply orders --project shop
mw emit shop.paid order=o-17                 # said as you
mw key payments --scope emit:shop.paid       # a key that may say that one topic, and nothing else
curl -X POST -H "Authorization: Bearer <key>" -d '{"order": "o-18"}' http://127.0.0.1:7700/api/emit/shop.paid
```

Each time the event is sent, a card (*Pack order o-17*) is added to the
board and a message in the channel says which card it is. `outside: true`
means that something outside the factory sends the event (a payment
provider, a script); another blueprint would send one with an `emit`
decision. The key can send `shop.paid` and nothing else, and nobody can
send the system's own topics. Everything the client and `mw` do is the
daemon's HTTP API, which a service of your own can use as far as its key
allows: [the API guide](docs/api.md) says how, and lists every route with
the scope it takes.

![The shop's board with a card to pack each order that was paid](docs/readme/event.png)

### The bot in a channel

Everything blueprints post in a channel is posted by one bot,
`conductor`. It has no model behind it: a message to it is one of the
command line's commands, run as whoever sent it and limited to what they
are allowed to do. In a project's channel, the project is assumed.

```text
@conductor board add Order more tape --label supplies
@conductor board move shop-1 doing
@conductor board
@conductor help
```

The bot answers each one in the channel: the card added, the card moved,
the board column by column, and for `help`, the full list of commands it
accepts (`api`: `commanded.rs`). The client suggests its commands as you
type.

![The shop's channel: the orders said by the bot, and the bot asked to add a card, move one and show the board](docs/readme/conductor.png)

### A rule that keeps time

A blueprint can wait for something, and stop waiting after a while. This
one says in the channel when a card has sat in review for a day without
moving, each card in a turn of its own (`turn`), so that one waiting card
holds up no other:

```js
var meta = {
  name: "nudge",
  hears: [{ name: "in_review", on: "board.item.moved", where: { to: "review" }, turn: "${event.data.id}" }],
  does: ["channel.post"],
  holds: ["channels"],
  ends: ["done"],
};

function next(view) {
  if (!view.heard) return { end: "done" };
  var card = view.heard.data;
  var decided = [{ key: "left", do: "wait", with: {
    event: "board.item.moved", where: "event.data.id == '" + card.id + "'", timeout: "1d",
  } }];
  var left = (view.done || [])[0];
  if (!left || left.status === "in hand") return { do: decided };
  if (!left.output.timed_out) return { end: "done" };
  decided.push({ key: "say", do: "channel.post", with: {
    channel: view.instance.project, body: card.title + " has waited a day in review.",
  } });
  var said = (view.done || [])[1];
  return said && said.status !== "in hand" ? { end: "done" } : { do: decided };
}
```

```sh
mw blueprint load nudge.js
mw apply nudge --project shop
```

A wait survives a restart of the daemon and still ends when it was due
to. A blueprint can also be begun at a time of day (`hears: [{ at: "09:30
Europe/London" }]`), and a project's pipelines run when a branch moves, a
card reaches a column or a set time comes
([docs/settings.md](docs/settings.md)).

### Reading it before it runs

```sh
mw blueprint show nudge                      # what it takes, hears, may do and ends with
mw blueprint try nudge --view view.json      # what it would decide for that view, with nothing done
```

In the client, what runs in a project, each blueprint with its version,
its settings and its runs, is its **Blueprints** page, under the project
in the side panel; **Compare…** there splits real work between ways of
one and counts what each comes to.

### Changed while it runs

Most changes need no restart:

- **A blueprint of your own**: load it again and what begins after uses
  the new version. What is already running keeps the version it began
  with.
- **Extensions, agents, a fleet's rows, environments, secrets and
  settings** take effect immediately, and an open page picks up a new build
  of the client.
- **A new version of the program** needs a restart, and so does a new
  version of the blueprints that ship, which are built into it.

## Known limitations

This is a preview, and these are the limits most likely to matter first.
[docs/status.md](docs/status.md) gives the evidence behind each claim, and
its section *What is not held yet* has the full list.

- **Linux on x86_64 is the only system it is tested on**, and it is tested
  on every change.
- **Windows** has been tried lightly, by hand, on one machine: the
  product started, a fleet worked a card with stand-ins for the agents'
  programs, and its test suites were built and run there. No gate runs
  anything on Windows, and no wall is held there. The desktop program's
  window has been run there once, by the owner, onto a factory in WSL.
- **macOS** is supported in the code but has never been run. A check from
  Linux confirms that it compiles, which says nothing about how it behaves
  there.
- **The desktop window** has been looked at by a person on Linux only.
- **There is no installer and nothing is signed**: a package is a folder
  to unpack, and Windows and macOS each ask before they start a program
  from it.
- **Real agents at volume are actively being tested.** The test suites
  play the whole loop (a card planned, worked, reviewed, sent back and
  merged; several agents; councils; a restart in the middle of work;
  comparisons) end to end on every change, with stand-in programs in place
  of the agents' own, and the daemon stopped and started at every step.
  The project's own work is tracked and done through a factory every day:
  an agent from outside works cards on its board, and a person reviews
  them. What has not been shown yet is agents' real programs left to run
  many cards unattended over a long stretch, and many agents at once at
  volume.
- **The GitHub package is tested with a stand-in for its program.**
  Keeping issues in sync with cards has also been tried against GitHub
  itself, but not tested extensively.
- **The Jira and Notion packages are tested with stand-ins only**,
  written from those services' documentation: neither has been run
  against the service itself yet.
- **Walls are held on Linux only.** There an agent's program runs behind
  one, and so does every command run for a project, yours too: a fleet's
  `command`, `after` and `gates`, a pipeline's steps, a deploy's build,
  and a service with its health check. Such a command is shown the
  system, the toolchains found as the factory starts, its project's
  folder to change and a home of its own, and nothing of the data folder
  or your home; the project's `command-wall` setting shows it more, or
  says `wall = "off"` for your own (`mw help wall`). Where no wall can
  be held (Windows, macOS, a Linux without bubblewrap), your commands
  and services run as you, the step that starts each saying so in its
  log, and anybody else's is not run unless the factory is started with
  `mw up --walls off`, which runs everybody's as you. The factory's own
  upkeep, its git, a package's own program and an agent told `--no-wall`
  run as you everywhere. Whatever is walled can still reach the network.
- **The daemon does not encrypt** what the client and the command line
  send it: on an address other machines can reach, put it behind
  something that does.
- **Whoever holds the machine holds the factory.** What can be done that
  cannot be undone, or that hands power on, asks its owner to confirm
  it's them first and is held only for a few minutes, and a key or an
  agent never holds it; but whoever can read the data folder can read
  everything in it, and so can anything that runs as you. Encrypting
  what each person keeps private is for hosted teams, later.
- **What each person and agent may do is set for the whole factory.**
  Which projects each of them opens is said by project and by workspace
  (`mw help member`), but within the projects they open, a scope holds
  everywhere.
- **Nothing is promised yet about carrying data**, or blueprints you
  write, from one version to the next.
- **Pages, the newest part, will change the most**, with many updates to come soon.

**Reporting a problem.** Open an issue at
<https://github.com/mythwrightai/mythwright/issues> with what you did,
what happened, what you expected, the version (`mw version`) and your
operating system. Report a security problem privately instead, as
[SECURITY.md](SECURITY.md) says.

**Sharing feedback.** Questions, ideas and things you have made with it
belong in the project's discussions,
<https://github.com/mythwrightai/mythwright/discussions>. News and
updates are on X, at [@MythwrightAI](https://x.com/MythwrightAI), which is
happy to hear from you too.
If Mythwright is useful to you, you can support its work through
[GitHub Sponsors](https://github.com/sponsors/adamGrgic).

## Product vision

Here is where Mythwright is headed, and what will not change. More
detailed plans, and what is still being designed, are in
[docs/roadmap.md](docs/roadmap.md).

**Paid services, and a product that stays free to run yourself.** Working
as a team across machines, and publishing to the web (a wiki made from
pages and kept current by agents, for example), will be offered as paid,
hosted services. They are the cloud parts, and they are a convenience:
most of what makes Mythwright better for a team can be built and run on
your own. Everything in this repository stays free to run yourself, and
the design makes sure of it:

- A free installation never contacts our services. The `offline` gate
  runs the whole product with the network cut off and fails if a single
  packet is sent outside, so a test checks this on every change.
- Nothing in the application depends on our services.
- Two machines of yours can be linked directly: one is the hub, the other
  joins it with an invitation, and what passes between them is encrypted
  ([docs/architecture.md](docs/architecture.md), *More than one device*).
  The application's side of every link is in this repository, so what
  carries the traffic can be something you run yourself. The relay we
  host, for machines that cannot reach each other, is not open source.

**Working with git inside Mythwright is a high priority.** Most of what people go to
platforms such as GitHub or Azure DevOps for should be done well inside
Mythwright, on your own machine and beside the agents doing the work:
reading a change, its history and its diffs, reviewing and merging it,
the checks and pipelines that run on it, and the board it belongs to.
The hosting service stays where code is shared; Mythwright is where the
work on it happens. Along with that comes more weight on what can be done
locally: standing up the infrastructure a change needs on your own
hardware to test it, and using it for research (one architecture against
another, one thread against many) before anything reaches a cloud.

**Settings, and blueprints in JavaScript.** Blueprints were first a
language of our own, founded on the idea that the hard parts go in Rust,
behind a few plain keywords and common actions, so that what a factory
does reads as a short text a person and an agent can both change. They
grew long and intricate, and a language of our own needed its own editor,
checker, formatter and tools to stay usable, while what was worth
changing was mostly configuration. So what exists and who does what is
settings (rows, mirrored by TOML files anyone can diff), and a blueprint,
what decides what happens next, is JavaScript: one function, Rust for the
core everyone uses and JavaScript for the rest and for anything a team
makes its own, loaded live, held in a sandbox, and raced against what
ships before it is trusted. Every blueprint that shipped in the old
language was written again this way, each once a race showed it held,
and the language is gone from the program.

**Agents kept within their bounds, as safely as we can make it.** The
point of a factory is that you can let agents work in it without watching
them. That depends on an agent's permissions being narrow, plain and
enforced: each agent holds only the permissions it was given and never
widens them itself, its program works behind a wall, anything it asks for
beyond them waits for a person's go-ahead, and everything it does is
recorded and credited to it. Making those boundaries stronger, easier to
read and easier to set is ongoing work that will never be finished.

**A person at review is the default, and you can change it.** It ships
with people reviewing cards and approving what waits for a go-ahead,
because that is the safe place to start. A line with no person in it can
be put together from what already exists: a review stage can be a council of agents (a row of
`segments` lays one in), a review that passes merges the card, and a
project's pipeline can run when a branch moves, to deploy it. Two things
stay with a person by design: an agent never widens what it may do or
changes its own settings, and the go-ahead a run waits for
(`approval.ask`) is given by a person.

**Bring your own agent.** If the agent you use has no package yet, have
your agent write one: point it at [docs/own-agent.md](docs/own-agent.md).
Your package can live anywhere (a `local/` folder of the checkout is
ignored by git), and `mw package add <folder>` checks it and copies it
into the factory.

**Extensions and connectors** will come from us and from other people. A
package runs its program as you, so install only packages you trust.

**Sharing blueprints and settings** with other people is coming.

**The blueprints that ship as JavaScript** will be versioned and released
separately from the program, always free, so that they can change faster
than it does. They will be installed and updated the way an extension is,
with no restart, and a version you have will keep working.

**The interface in more languages** is on the roadmap.

**What to expect.** This is a preview made by a small team. Issues are
read, but there are no promised response times or release dates.

## Status

This is version 0.5.0, a preview. Every change passes the gate
(`cargo xtask check`): the static rules, every test suite, and a run of
the whole product with the network cut off. The suites play whole
journeys through the real daemon (a card planned, worked, reviewed and
merged by a fleet, with the daemon stopped and started at every step),
with stand-in programs in place of the agents' own.
[docs/status.md](docs/status.md) lists what is tested on every change,
what is tried outside the gate, what is supported in the code but never
run, and what is not built. It names the test behind each claim and ends
with *What is not held yet*, the full list of what is known not to hold.

## Install

**The package.** Each release has one for each system: a folder to
unpack and run, with nothing to build and no installer. Its own
`README.md` says how to start it on that system, what it needs, where the
data is kept and how to remove it all; `FIRST-RUN.md` beside it is a
longer walkthrough ([docs/first-run.md](docs/first-run.md)). The packages
for Windows and macOS are made on those systems by the same workflow, and
have been tried little or not at all there: if a release has no package
for your system, `cargo xtask package` on that system builds the same
folder from source.

For Linux, the system it is tested on, download
`mythwright-<version>-linux-x86_64.tar.gz`, then:

```sh
tar -xzf mythwright-*-linux-x86_64.tar.gz
cd mythwright-*-linux-x86_64
./mythwright                    # the window; or `./mw up &` and `./mw open` for a browser
```

The window needs WebKitGTK 4.1 from the system.

For Windows, `mythwright-<version>-windows-x86_64.zip`, about 215 MB:
download it in a browser, or in PowerShell with `curl.exe -L -o <file>
<address>` (Windows PowerShell 5.1's `Invoke-WebRequest` is very slow on a
file this size). It unpacks to one folder,
`mythwright-<version>-windows-x86_64`, with the programs inside it. Once, in
PowerShell, in the folder it unpacked to:

```powershell
cd mythwright-<version>-windows-x86_64
.\mw.exe install
```

That copies the folder to `%LOCALAPPDATA%\Programs\mythwright` and puts
`mw` on your own Path. Then, in any PowerShell opened afterwards,
`mw desktop` opens the window, and `mw up` and `mw open` start a factory on
Windows and open it in a browser. On Windows the product has been started
by hand, once, on one machine, and its tests have been run there by hand,
never by a gate ([docs/status.md](docs/status.md)). Its programs are not
signed, so Windows asks before it starts one (**More info**, then **Run
anyway**). A fleet needs Git for Windows. No wall is held on Windows: an
agent's program works there only with `--walls off` or `--no-wall`, and
then sees the machine as you do, and a command a blueprint runs for
anybody but you only with `--walls off`.

**The window on Windows, onto a factory in WSL.** A Windows browser draws
the client faster than the window does from inside WSL, which reaches the
screen through WSLg's remoting; the window built for Windows draws it as
the browser does. With the factory running in WSL, in any PowerShell:

```powershell
mw desktop
```

Where WSL is there and no factory has been set up on Windows, that opens
onto the factory in WSL (`mw desktop --wsl` says so whatever is set up,
`mw desktop --here` the factory on Windows). It starts no daemon on
Windows, opens `http://127.0.0.1:7700` (WSL passes that port through to
Windows; `--url` says another), and signs in by a link it asks WSL's own
`mw` for, as `mw open --link` makes one there: no password and no session
is kept on Windows. Or run `mw open --link` in WSL yourself and give the
window what it prints, within a minute: `mw desktop --link <the link>`
(`mw help desktop`). The window opens at once on the loading screen and
goes to the client once WSL's `mw` has given the link (a `wsl.exe` that is
not yet running can take seconds). To see where the wait goes, start it
with `$env:MW_WINDOW_TIMES=1` set: it says, in the terminal, how long it
took until the window was shown, the link came and the client's page
loaded. What the window needs on Windows:

- **The WebView2 runtime** (Evergreen), which draws the client. It is part
  of Windows 11 and kept up to date by Windows; on Windows 10, Microsoft's
  *Evergreen Bootstrapper* or *Standalone Installer* of the WebView2
  Runtime puts it there.
- **`WebView2Loader.dll`** beside the window's program, which is how it
  finds that runtime. The package carries it; a window built from source
  for Windows finds it in its build folder (`build/webview2-com-sys-*/out/x64/`).

The window has been run on Windows by the owner, once, on 2026-12-11: version
0.5.0's, started as `mythwright.exe --wsl` on one machine with Windows 11,
onto their factory in WSL, where it opened and signed in.

For a Mac with Apple silicon, download
`mythwright-<version>-macos-aarch64.tar.gz`, unpack it and start it from
Terminal (`./mw up &`, `./mw open`). None of the product has been run on
macOS. Its programs are not signed or
notarised (its `README.md` says how to let them run), the window is a
plain program and not an application, and no wall is held there.

**From source**, on any system (only Linux has been run). You need Rust
(the toolchain is pinned in `rust-toolchain.toml` and fetched by
`rustup`), Node 22.18 or newer as built by nodejs.org (a system's own
package may lack what the client's tests need, and the gate tells you so),
and for the window the system's web view (WebKitGTK 4.1 on Linux,
WebView2 on Windows, nothing extra on macOS).

```sh
(cd ui && npm install)          # once
cargo xtask install --desktop   # builds; puts a copy in ~/.local/lib/mythwright, and `mw` and `mythwright` in ~/.local/bin
mw up                           # start the daemon; it keeps itself running
mw open                         # the client, in your browser, signed in
```

The installed program is a copy: nothing you build or edit in the checkout
reaches it until you install again and restart it (`mw down`, `mw up`).
`cargo xtask package` makes the package for the system it runs on.

### Which build

There are two release lines, and you choose one. The program never looks
for a newer build or fetches one: there is no update check, ever.

- **Pinned**: a tagged release (`v0.1.0`, `v0.1.1`, …). It changes only
  when you take another. Fixes for a line are released as its patch
  versions, made on that line's own branch (`stable/0.1`) while main
  moves on.
- **Nightly**: the release called `nightly`, built from main each night if
  main has changed and the gate passes on that commit, and replaced by the
  next night's build. Its files have the same names every night; its
  version says which night and which commit you have (`mw version`,
  `mw status`, and System's Version in the client:
  `0.1.0-nightly.20261124+abc1234`). It has the newest work and is the
  least tried.

**Before you move to another build, stop the daemon (`mw down`) and copy
its data folder.** The first start of a newer program changes how the
factory's journal is kept, and an earlier program will then refuse to
open it, so that copy is your only way back.
[docs/upgrading.md](docs/upgrading.md) explains how to move forward and
back, how to try a nightly beside the factory you use, and what happens to
a factory, its packages and its fleet when they were left by an earlier
program.

## The first ten minutes

This is the shortest way to get an agent working on something. The client
does all of this with buttons, and its **Setup Guide** walks you through
it. Here are the same steps as commands, with the daemon running:

```sh
mw open                                      # the client, signed in: the first start made you its owner, so nobody registers
mw package add claude                      # an agent that can do work: Claude Code, installed and signed in (or codex, kimi, cursor-agent, grok)
mw project create shop                       # with a board, a fleet (the project's channel, an architect to talk to in it, and a worker) and a library of its docs
mw board add shop "Write a README for the shop"
mw board move shop-1 ready                   # the fleet takes the card when its turn comes, and gives it to the worker
mw board shop                                # in doing while the worker has it, then in review, for you
mw read shop                                 # what the worker said it did, in the project's channel
mw post shop "@conductor board"              # the board, asked for in the channel
```

The command line's tests (`cli`: `usage.rs`, `fleets.rs`; `api`:
`commanded.rs`) run each of those commands except
`mw package add claude`, which needs that program installed and signed
in. The experiment further down is also run exactly as written here.

**What a project starts with.** A board, a fleet and a library of its
documents, each one a blueprint started by whoever added the project.
`mw project create shop --without docs` leaves one out (leaving out
`board` also leaves out the fleet, which works a board), and `--bare` adds
the project alone. Environments (`dev` and `prod`), feature flags and
pipelines are off unless you ask for them (`--with environments`).
A/B testing is turned on with `--with ab`, or in the board's Settings
(the gear at the end of its head). How long each card took needs nothing
turned on: it is on every card, in its Stages tab, and every card's is
on the board's Analytics (`mw board activity <project> --times`). Work
bigger than a card is a card others are part of: each card has a kind of
the board's own (Feature, Task, Bug and Issue to begin with) and may be
part of another card (`mw help kinds`). The
factory makes a folder for each project unless the factory's owner names
one (`--path`, or **Folder** in the dialog).

**Workspaces.** Every project is in exactly one workspace, which lists
the projects that belong together and has channels of its own. It does
not decide who may read anything (`mw help workspace`). The first one,
made along with the factory's owner, is called *Unnamed workspace* until
they give their name.

**The bot.** Everything the fleet's blueprints post in a channel comes
from one bot, `conductor`, a member of the channel like any other. It has
no model: a message that mentions it is one of the command line's
commands, run as whoever asked and limited to what their key allows
(`mw help channel`). In a project's channel, it acts on that project.

**The fleet** belongs to the project and is two of its tables: `agents`,
who is in it, and `stages`, what they do with a card. As first created,
they make close to the smallest fleet there can be: an architect to talk a
change over with in the project's channel, one worker, and you to review.
Change a row and the fleet follows, whether or not work is under way,
either in the client (under **Tables** in the board's Settings, the gear
at the end of its head, or **Team** under the project in the side panel)
or from the terminal:

```sh
mw record list shop agents                   # a row for each kind of agent, and how many
mw record set shop-agents-2 count=3          # three who work: three cards at once
mw record set shop-agents-3 count=1          # one who reviews: work is looked over, sent back or merged
```

Any table in the client can be sorted, filtered, grouped and frozen from
a column's header, can take columns of your own, and can be exported to a
CSV file and imported back from its Settings (the gear at the end of its
head).

### Example fleet configurations

A fleet is nothing more than the rows of its two tables, `agents` and
`stages`, so each of these runs the same blueprints with different rows in
those tables (or the same lines of `mythwright/teams/shop.toml` and
`mythwright/boards/shop.toml`, `mw help settings`):

| What you want | In `agents` | In `stages` |
|---|---|---|
| One agent works and you review | an architect to plan with, and one worker (what a project starts with) | cards are worked, then wait for you |
| Three cards worked at once | the worker's row with `count=3` | as it was |
| Work looked over before you see it | the reviewer's row with `count=1` | a card is passed or sent back with what is wrong; what passes is merged |
| A council on three models | three rows of the reviewer's role, each on its own model | a card passes when two approve |
| Tested after review | a row for a role that tests | another column and its row, and review told to send cards on there |

When you pass a card yourself by moving it to done, its branch is merged
as one an agent approves is, where the stage's row says `merge` (as the
review stage's does); a row that says `by_hand: leave` leaves it on its
branch for you. Anything more done with a card is a row in a third
table, `segments`. For example, the project's tests can run before anybody
looks at a card (`mw record add shop segments title=Tests stage=review order=5
does=std/run command='cargo test'`), and a card that fails them goes back
with what they printed. If the daemon is stopped while agents have cards,
the work goes on once it is started again. All of it is done by what
ships: the fleet, the stages that look after each column, a card's round
and its review are blueprints, and a blueprint of your own can stand in
for any of them ([docs/fleet.md](docs/fleet.md),
[docs/blueprints.md](docs/blueprints.md)).

Without a real agent you can still walk through everything except the
work itself: the built-in assistant needs no model and no network, and
when given a card it says what could do that work. A fleet set up before
an agent package was installed keeps using the assistant until its rows
say otherwise (`mw record set shop-agents-2 adapter=claude`).

Next, try something two ways. The program comes with an example,
`research`: two blueprints that put questions to one of the project's
agents, with how the agent is asked a setting (`words`) that has two
ways, `brief` and `careful`. Once it is loaded, each question goes one of
the two ways, and the results are counted side by side:

```sh
mw example add research                      # its blueprints, loaded into the factory
mw compare start prompts --project shop --of research-answer --per question \
    --count question=research.answered:question:came \
    --way brief \
    --way careful --with careful.words=careful
mw apply research --project shop --param project=shop --param channel=shop \
    --param 'questions=["What should a small shop measure first?","When is a queue too long?","Which shelf sells most?","How many tills does a shop need?"]'
mw compare show prompts                      # a column for each way: what came of its questions, what its agent chose
mw compare end prompts --goes careful        # yours to say: from now on, the careful way
```

A comparison only counts; which way did better depends on what you
wanted to find out. To have agents judge the work itself, scoring each
entry against what you tell them to look for, give the card an A/B test
with judges ([docs/ab-testing.md](docs/ab-testing.md)). On the built-in
assistant the comparison runs but counts every question as unanswered,
since that assistant answers none ([docs/first-run.md](docs/first-run.md),
step 9). The board's own cards are compared the same way, with two rows of
agents each given every other card
(`mw compare start workers --project shop --of std/lane-round --per item
--way usual --way careful --with careful.role=careful`); the same step
walks through it, under *Two ways of working a card*.

For what a test on real work looks like, see
[a real A/B run, Claude Opus 5.5 against GPT-5.6 Sol](docs/ab-run-opus-sol.md):
five cards from Mythwright's own board, each worked by both and judged
blind, with every figure read back from the factory that ran it, and what
the run did and did not show.

Open the client (`mw open`) at any point to watch it happen: the channel,
the board, and under **Activity** every process and run.
[docs/first-run.md](docs/first-run.md) is the longer walkthrough in the
client. It explains what each thing is and what to try next: a canary
rollout, a second factory beside the first, a second device.

## What is protected, and what is not

Read [docs/protected.md](docs/protected.md) before running it anywhere
that matters. In short:

- **Every request needs a credential**, and a credential can do only
  what it grants. The daemon listens on this machine only unless told
  otherwise, and answers only requests addressed to it.
- **Something outside can send an event only with a key for that
  topic**, or with a signature you have described (`mw caller set`).
- **An agent has no key of yours.** It is handed only the secrets you
  give it, and a secret is kept out of every event, log and copy of the
  factory.
- **Part of a project can be kept private**, and so can a channel.
- **A project made from an existing folder is not trusted** until you
  say so.
- **An agent's program works behind a wall, on Linux**, and so does every
  command a blueprint runs for a project and every service it hosts.
- **The daemon does not encrypt**: on an address other machines can
  reach, put it behind something that does.
- **A device and its hub are sealed to each other**, on any network.

## Where things are

- [docs/about.md](docs/about.md): what it is for and what it is not; the mark at the foot of the client's rail opens it.
- [docs/first-run.md](docs/first-run.md): the first run step by step, in the client, and things to try after it.
- [docs/status.md](docs/status.md): what is tested, what is tried outside the gate, and what is known not to hold.
- [docs/protected.md](docs/protected.md): what is protected, and what is not.
- [docs/upgrading.md](docs/upgrading.md): moving to another build, and back.
- [docs/api.md](docs/api.md): the daemon's HTTP API, for a program or a service that connects to it (`mw help api`): keys and scopes, errors, following events and saying them from outside, a worked example, and every route with the scope it takes.
- [docs/blueprints.md](docs/blueprints.md): what decides what happens next, how to see what one did, how to load your own in JavaScript and race it against the one that ships, and the settings files (`mw help blueprint`, `mw help settings`).
- [docs/settings.md](docs/settings.md): a project's settings as TOML files of its folder, applied and kept with its rows.
- [docs/fleet.md](docs/fleet.md): a project's fleet, who is in it and what is done with each card in each column, all of it rows.
- [docs/ab-run-opus-sol.md](docs/ab-run-opus-sol.md): a real A/B run, Claude Opus 5.5 against GPT-5.6 Sol on five cards of this project's own board: the setup, every turn's time and cost, the judges' scores, and what it showed.
- [docs/example-ab-service.md](docs/example-ab-service.md): an example use case, A/B testing a change to a service from the change to the decision.
- [docs/example-choosing-models.md](docs/example-choosing-models.md): an example use case, two models or two prompts for the agents compared on the project's own cards, counted and decided.
- [docs/example-self-maintaining.md](docs/example-self-maintaining.md): an example use case, a nightly check of the project's own turned into cards that agents work, a council reviews and the factory merges.
- [docs/example-team-wiki.md](docs/example-team-wiki.md): an example use case, a wiki of pages an agent brings up to date after each merge, with readers' requests turned into cards.
- [docs/example-preview-pipeline.md](docs/example-preview-pipeline.md): an example use case, a branch built and served by a project's environment, its cards handed to whoever tries it and passed or failed from the inbox, each deploy kept in a table.
- [docs/extensions.md](docs/extensions.md): adding an agent, and writing a package for one, or for the actions and blueprints that keep another product in step.
- [docs/own-agent.md](docs/own-agent.md): an agent whose program has no package here: a command that reads a prompt and prints a reply, a package of your own, or an agent the factory does not start.
- [docs/pages.md](docs/pages.md): pages beside the channels, in wikis, each with a discussion or without.
- [docs/library.md](docs/library.md): a project's Markdown files as a library of documents, written in, commented on, and published as pages.
- [docs/mockups.md](docs/mockups.md): pages to try an idea with, each a folder of plain web files.
- [docs/automations.md](docs/automations.md): what is done by itself when a row of a table is added, changes or comes to match (a message in your inbox, a bell, a channel, a field set, an agent asked), made in a table's Automations panel.
- [docs/recording.md](docs/recording.md): recording what happens around the factory (builds, deploys, merge trains, a CI job) as tables a blueprint keeps from what scripts and pipelines say happened (`mw emit`).
- [docs/stores.md](docs/stores.md): keeping a table in a database that a blueprint makes and hosts.
- [docs/profiles.md](docs/profiles.md): `prod` and `dev1` as factories that share nothing, and starting one from a copy of another.
- [docs/environments.md](docs/environments.md): a project's own environments (`dev`, `staging`, `prod`), their variables and feature flags.
- [docs/views.md](docs/views.md): showing a chart or a page in a channel.
- [docs/discussions.md](docs/discussions.md): a channel's agents talking something over in a thread.
- [docs/architecture.md](docs/architecture.md): how it is put together, the decisions, and why.
- [docs/roadmap.md](docs/roadmap.md): what is planned and what is being designed.
- [docs/build-times.md](docs/build-times.md): why the build is arranged the way it is.

These documents are themselves a library: `mw apply std/docs --project
<name>` on a project whose folder is this repository lists them under
**Docs** and serves them as pages.

## Working on it

```sh
cargo xtask check            # every gate; it must pass before a change is done
cargo xtask check --fast     # the static gates only, under a second
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains how the code is arranged, what
the gates hold it to and how to propose a change; [AGENTS.md](AGENTS.md)
gives the same rules to an agent working here. The product's name
is written in one file, [brand.toml](brand.toml), and `cargo xtask rename
--display "New Name"` changes it everywhere.

## Licence

Mythwright is offered under your choice of two licences:
[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). Each library it is
built from is listed with its licence in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md), which
`cargo xtask notices` writes and a test holds to what is locked
(`xtask/tests/suite/notices.rs`). The name is not part of either licence:
a changed copy that you pass on goes by another name
([TRADEMARKS.md](TRADEMARKS.md)).

Unless you say otherwise, anything you intentionally submit for inclusion in
this work, as defined in the Apache 2.0 licence, is offered under both of
those, with no other terms or conditions.
