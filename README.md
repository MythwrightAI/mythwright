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

Mythwright is a runtime for software factories, which you run yourself.
It ships no client: the daemon, its API and the command `mw` are the
product, and a client is a program of its own put beside it (the classic
client, a repository of its own, is the one it served until 0.6).
It is for small teams that build and maintain large projects with agents. People and agents
talk in channels and work from a board.

Two things say how work goes:

- **Settings** say what exists and who does what. They are rows of a
  project's tables, and also plain TOML files in its folder.
- **Blueprints** decide what happens next. The core of how a card is
  worked and reviewed is built in. The rest is short JavaScript you can
  read, replace while the factory runs, and race against the one that ships.

The agents are the ones you already use. Mythwright runs their own
programs, signed in as you, and adds the place where their work is handed
out, reviewed, measured and kept. It sends nothing anywhere by itself
([Before you start](#before-you-start)).

Setting it up with an agent? Point it at [AGENTS.md](AGENTS.md). Every
other document is listed in [docs/README.md](docs/README.md).

What you can do with it today, each covered in more detail below:

- Start it and it is yours: the first start makes you its owner, and `mw open` opens it in a browser, signed in.
- Have agents work your board: each card is taken, worked on a branch of its own, reviewed (by you, an agent or a council) and merged.
- Arrange the agents by editing rows in two tables (who is in the fleet, and what is done in each column), even while work is under way.
- Try two ways of working on real work, and compare the counts side by side ([one real run, two models on five of our own cards](docs/ab-run-opus-sol.md)).
- Change how work goes while it runs: a setting, or a blueprint of your own loaded live ([docs/blueprints.md](docs/blueprints.md)).
- Talk in channels, threads, private channels, conversations and pages with a discussion; anything that mentions you waits in your inbox.
- Keep a project's tables, documents and mockups, with comments, attachments, history and a Trash.
- Run a project's own pipelines by hand, or when a branch moves, a card reaches a column or a set time comes, under environments with feature flags and approvals.
- Read a project's repository on its Git page; with the GitHub package, open pull requests and keep issues in sync with cards (tried against one GitHub repository so far).
- Keep a board's cards in sync with a Jira project's issues or a Notion database's pages, or with a tracker of your own written from [an example](examples/tracker).
- Use it in a browser or in its own window, with a theme of your own.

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
(`mw apply greeter --project shop`). It makes sure of a `#general`
channel, and says there each time a card of that project reaches *done*.

Loading checks every action it may decide against those the program has.
Change the sentence, load and apply it again, and it says the new one from
then on, with nothing restarted. Each decision is kept as a step
(`mw runs`, `mw run <id>`).

## Before you start

- **Linux on x86_64 is the only system it is tested on.** Windows has
  been tried lightly, and macOS never run ([Known limitations](#known-limitations)).
- **Copy your data before you upgrade.** Nothing promises yet that data,
  or blueprints you write, carry over between versions ([Which build](#which-build)).
- **Agents run on your own accounts with their providers**, billed to you.
  Each card shows what it cost, as far as the agent's program reports it
  (`mw board cost <card>`).
- **It sends nothing anywhere on its own**: no telemetry and no update
  checks. The `offline` gate holds this on every change ([Product vision](#product-vision)).

[Known limitations](#known-limitations) lists the rest, and [Product
vision](#product-vision) describes where it is going.

## Blueprints, by example

A blueprint is JavaScript: one function, `next(view)`, that answers what
is to be done next ([docs/blueprints.md](docs/blueprints.md)). One of your
own is a file loaded while the daemon runs. The blueprints that ship are
written the same way, and yours can call them.

A test (`api`: `readme.rs`) loads every blueprint in this README, runs its
cases, and plays it as described here. Five longer use cases each follow
one piece of work from start to finish:

- [A/B testing a change to a service](docs/example-ab-service.md)
- [Choosing a model or a prompt on your real work](docs/example-choosing-models.md)
- [A repository that looks after itself overnight](docs/example-self-maintaining.md)
- [A team wiki kept current by agents](docs/example-team-wiki.md)
- [Every branch tried before it lands](docs/example-preview-pipeline.md)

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

The board's page shows the four columns. A board is a table underneath,
so the same cards can also be a table, a calendar or a gallery.

The project is created bare because the default fleet works the default
columns. With no blueprint of your own, `mw apply std/board --project blog
--param 'columns=["ideas","drafting","editing","published"]'` does the same.

![A board with the columns ideas, drafting, editing and published, a card in each](docs/readme/board.png)

### An event of your own

Anything can be sent as an event under a topic of your own, and a
blueprint can hear it. Here a shop's payments, which happen outside the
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
board, and a message in the channel says which card it is.

`outside: true` means something outside the factory sends the event, such
as a payment provider or a script. Another blueprint would send one with
an `emit` decision. The key can send `shop.paid` and nothing else, and
nobody can send the system's own topics.

Everything the client and `mw` do is the daemon's HTTP API. A service of
your own can use it as far as its key allows: [the API guide](docs/api.md)
says how, and lists every route with the scope it takes.

![The shop's board with a card to pack each order that was paid](docs/readme/event.png)

### The bot in a channel

Everything blueprints post in a channel is posted by one bot,
`conductor`. It has no model behind it. A message to it is one of the
command line's commands, run as whoever sent it and limited to what they
may do. In a project's channel, the project is assumed.

```text
@conductor board add Order more tape --label supplies
@conductor board move shop-1 doing
@conductor board
@conductor help
```

The bot answers each one in the channel: the card added, the card moved,
the board column by column, and for `help` every command it accepts
(`api`: `commanded.rs`). The client suggests its commands as you type.

![The shop's channel: the orders said by the bot, and the bot asked to add a card, move one and show the board](docs/readme/conductor.png)

### A rule that keeps time

A blueprint can wait for something, and stop waiting after a while. This
one says in the channel when a card has sat in review for a day. Each card
waits in a turn of its own (`turn`), so one waiting card holds up no other:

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

A wait survives a restart of the daemon, and still ends when it was due.
A blueprint can also be begun at a time of day (`hears: [{ at: "09:30
Europe/London" }]`). A project's pipelines run when a branch moves, a
card reaches a column or a set time comes ([docs/settings.md](docs/settings.md)).

### Reading it before it runs

```sh
mw blueprint show nudge                      # what it takes, hears, may do and ends with
mw blueprint try nudge --view view.json      # what it would decide for that view, with nothing done
```

In the client, a project's **Blueprints** page, under the project in the
side panel, lists what runs there: each blueprint with its version, its
settings and its runs. **Compare…** there splits real work between ways of
one, and counts what each comes to.

### Changed while it runs

Most changes need no restart:

- **A blueprint of your own**: load it again, and what begins after uses
  the new version. What already runs keeps the version it began with.
- **Extensions, agents, a fleet's rows, environments, secrets and
  settings** take effect at once. An open page picks up a new build of
  the client.
- **A new version of the program** needs a restart. So does a new version
  of the blueprints that ship, which are built into it.

## Known limitations

This is a preview, and these limits are the most likely to matter first.
[docs/status.md](docs/status.md) gives the evidence for each claim, and its
section *What is not held yet* has the full list.

- **Linux on x86_64 is the only system it is tested on**, on every change.
- **Windows** has been tried by hand on one machine. The product started,
  a fleet worked a card with stand-in agents, and its test suites ran.
  No gate runs anything on Windows, and no wall is held there.
- **macOS** is supported in the code but has never been run. A check from
  Linux shows it compiles, which says nothing of how it behaves.
- **The desktop window** has been looked at by a person on Linux, and run
  once on Windows onto a factory in WSL.
- **There is no installer and nothing is signed.** A package is a folder
  to unpack, and Windows and macOS each ask before they start a program
  from it.
- **Real agents at volume are still being tested.** The suites play the
  whole loop end to end on every change, with stand-ins for the agents'
  programs and the daemon stopped and started at every step.
- **The project's own work goes through a factory every day**, with an
  outside agent working its board and a person reviewing. Not shown yet:
  real agents left to run many cards unattended for a long stretch, or
  many agents at once at volume.
- **The GitHub package is tested with a stand-in for its program.** Keeping
  issues in sync with cards has been tried against GitHub, but not tested
  extensively.
- **The Jira and Notion packages are tested with stand-ins only**, written
  from those services' documentation, and never run against them.
- **Walls are held on Linux only.** There an agent's program, and every
  command run for a project, runs behind one: it sees its project's folder
  and the toolchains, and nothing of your home or the data folder.
- **Where no wall can be held** (Windows, macOS, a Linux without
  bubblewrap), your own commands run as you, and anybody else's only under
  `mw up --walls off`. Whatever is walled can still reach the network
  ([docs/protected.md](docs/protected.md), `mw help wall`).
- **The daemon does not encrypt** what the client and the command line
  send it. On an address other machines can reach, put it behind
  something that does.
- **Whoever holds the machine holds the factory.** Whoever can read the
  data folder can read everything in it, and so can anything that runs as
  you. Encrypting what each person keeps private is for hosted teams, later.
- **What each person and agent may do is set for the whole factory.**
  Which projects each opens is set by project and workspace (`mw help
  member`), but within those projects a scope holds everywhere.
- **Nothing is promised yet about carrying data**, or blueprints you
  write, from one version to the next.
- **Pages, the newest part, will change the most**, with many updates soon.

**Reporting a problem.** Open an issue at
<https://github.com/mythwrightai/mythwright/issues>. Say what you did,
what happened, what you expected, the version (`mw version`) and your
operating system. Report a security problem privately, as
[SECURITY.md](SECURITY.md) says.

**Sharing feedback.** Questions, ideas and things you made with it belong
in the project's discussions,
<https://github.com/mythwrightai/mythwright/discussions>. News is on X, at
[@MythwrightAI](https://x.com/MythwrightAI), which is happy to hear from
you too. If Mythwright is useful to you, you can support its work through
[GitHub Sponsors](https://github.com/sponsors/adamGrgic).

## Product vision

Here is where Mythwright is headed, and what will not change. Detailed
plans, and what is still being designed, are in [docs/roadmap.md](docs/roadmap.md).

**Paid services, and a product that stays free to run yourself.** Working
as a team across machines, and publishing to the web, will be paid,
hosted services. They are the cloud parts, and a convenience: most of what
makes it better for a team can be run on your own. Everything in this
repository stays free to run yourself:

- A free installation never contacts our services. The `offline` gate
  runs the whole product with the network cut off, and fails on a single
  packet sent outside.
- Nothing in the application depends on our services.
- Two machines of yours can be linked directly: one is the hub, and the
  other joins it with an invitation. What passes between them is encrypted ([docs/architecture.md](docs/architecture.md), *More
  than one device*). The application's side of every link is here, so
  what carries the traffic can be yours. The relay we host, for machines
  that cannot reach each other, is not open source.

**Working with git inside Mythwright is a high priority.** Most of what
people use GitHub or Azure DevOps for should be done well here, beside the
agents: reading a change and its diffs, reviewing and merging it, its
checks and pipelines, and its board. The hosting service stays where code
is shared; Mythwright is where the work on it happens.

**More done locally.** That includes standing up the infrastructure a
change needs on your own hardware to test it. It also includes research
(one architecture against another, one thread against many) before anything
reaches a cloud.

**Settings, and blueprints in JavaScript.** Settings are rows, mirrored by
TOML files anyone can diff. Blueprints are Rust for the core everyone uses
and JavaScript for the rest, loaded live, held in a sandbox, and raced
against what ships before they are trusted. Blueprints were once a
language of our own; [docs/archive/readme-history.md](docs/archive/readme-history.md)
says why that changed.

**Agents kept within their bounds, as safely as we can make it.** You
should be able to let agents work without watching them. Each agent holds
only the permissions it was given, and never widens them itself. Its
program works behind a wall, and anything more it asks for waits for a
person. Everything it does is recorded and credited to it.

**A person at review is the default, and you can change it.** It ships
with people reviewing cards and approving what waits for a go-ahead.
A line with no person in it can be built from what exists: a council of
agents for review (a row of `segments`), a passing review that merges,
and a pipeline that deploys when a branch moves.

Two things stay with a person by design. An agent never widens what it
may do, or changes its own settings. And the go-ahead a run waits for
(`approval.ask`) is given by a person.

**Bring your own agent.** If the agent you use has no package yet, have
your agent write one from [docs/own-agent.md](docs/own-agent.md). A
package can live anywhere (a `local/` folder of the checkout is ignored by
git), and `mw package add <folder>` checks it and copies it in.

**Extensions and connectors** will come from us and from other people. A
package runs its program as you, so install only packages you trust.

**Coming later:**

- Sharing blueprints and settings with other people.
- The blueprints that ship as JavaScript, versioned and released apart
  from the program, always free. They will install and update like an
  extension, with no restart, and a version you have will keep working.
- The interface in more languages.

**What to expect.** This is a preview made by a small team. Issues are
read, but there are no promised response times or release dates.

## Status

This is version 0.5.3, a preview. Every change passes the gate (`cargo
xtask check`): the static rules, every test suite, and a run of the whole
product with the network cut off.

The suites play whole journeys through the real daemon, with stand-ins for
the agents' programs: a card planned, worked, reviewed and merged by a
fleet, the daemon stopped and started at every step.

[docs/status.md](docs/status.md) lists what is tested on every change,
what is tried outside the gate, what is in the code but never run, and
what is not built. It names the test behind each claim.

## Install

**The package.** Each release has one for each system: a folder to
unpack and run, with nothing to build. Its own `README.md` says how to
start it, what it needs, where the data is kept and how to remove it all.
`FIRST-RUN.md` beside it is the longer walkthrough ([docs/first-run.md](docs/first-run.md)).

The packages for Windows and macOS are made on those systems by the same
workflow, and have been tried little or not at all. If a release has no
package for your system, `cargo xtask package` there builds the same
folder from source.

For Linux, the system it is tested on, download
`mythwright-<version>-linux-x86_64.tar.gz`, then:

```sh
tar -xzf mythwright-*-linux-x86_64.tar.gz
cd mythwright-*-linux-x86_64
./mythwright                    # the window; or `./mw up &` and `./mw open` for a browser
```

The window needs WebKitGTK 4.1 from the system.

### Windows

Download `mythwright-<version>-windows-x86_64.zip`, about 215 MB, in a
browser or with `curl.exe -L -o <file> <address>`. (Windows PowerShell
5.1's `Invoke-WebRequest` is very slow on a file this size.) It unpacks to
one folder. Once, in PowerShell, in the folder it unpacked to:

```powershell
cd mythwright-<version>-windows-x86_64
.\mw.exe install
```

That copies the folder to `%LOCALAPPDATA%\Programs\mythwright` and puts
`mw` on your own Path. Then, in any new PowerShell, `mw desktop` opens the
window, and `mw up` and `mw open` start a factory and open it in a browser.

- **Not signed**: Windows asks before it starts a program (**More info**,
  then **Run anyway**).
- **A fleet needs Git for Windows.**
- **No wall is held**: an agent's program works only with `--walls off` or
  `--no-wall`, and then sees the machine as you do. A command a blueprint
  runs for anybody but you needs `--walls off`.

### The window on Windows, onto a factory in WSL

A Windows browser draws the client faster than the window does from
inside WSL, which goes through WSLg's remoting. The window built for
Windows draws it as the browser does. With the factory running in WSL, in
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
  runtime. The package carries it; a window built from source finds it in
  its build folder (`build/webview2-com-sys-*/out/x64/`).

### macOS

For a Mac with Apple silicon, download
`mythwright-<version>-macos-aarch64.tar.gz`, unpack it and start it from
Terminal (`./mw up &`, `./mw open`). None of the product has been run on
macOS. Its programs are not signed or notarised (its `README.md` says how
to let them run), the window is a plain program, and no wall is held.

### From source

On any system (only Linux has been run), you need:

- Rust: the toolchain is pinned in `rust-toolchain.toml` and fetched by `rustup`.
- For a client, the classic client's repository beside this one
  (`../mythwright-classic-client`), with Node 22.18 or newer as built by
  nodejs.org and `npm install` done there once. Without it, `mw` does
  everything and the install says no client was installed.
- For the window, which is the classic client's too, the system's web
  view: WebKitGTK 4.1 on Linux, WebView2 on Windows, nothing extra on macOS.

```sh
cargo xtask install --desktop   # builds; puts a copy in ~/.local/lib/mythwright, with the classic client built beside, and `mw` and `mythwright` in ~/.local/bin
mw up                           # start the daemon; it keeps itself running
mw open                         # the client, in your browser, signed in
```

The installed program is a copy. Nothing you build or edit in the
checkout reaches it until you install again and restart it (`mw down`,
`mw up`). `cargo xtask package` makes the package for the system it runs on.

### Which build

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

[docs/upgrading.md](docs/upgrading.md) says how to move forward and back,
how to try a nightly beside the factory you use, and what becomes of what
an earlier program left.

## The first ten minutes

This is the shortest way to get an agent working on something. The client
does all of it with buttons, and its **Setup Guide** walks you through.
Here are the same steps as commands, with the daemon running:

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
`commanded.rs`) run each of those but `mw package add claude`, which needs
that program installed and signed in. The experiment below is also run
exactly as written.

### What a project starts with

A board, a fleet and a library of its documents, each a blueprint started
by whoever added the project.

- `mw project create shop --without docs` leaves one out. Leaving out
  `board` also leaves out the fleet, which works a board.
- `--bare` adds the project alone.
- Environments (`dev` and `prod`), feature flags and pipelines are off
  unless asked for (`--with environments`).
- A/B testing is turned on with `--with ab`, or in the board's Settings
  (the gear at the end of its head).
- How long each card took needs nothing turned on. It is in each card's
  Stages tab and on the board's Analytics (`mw board activity <project> --times`).
- Work bigger than a card is a card others are part of. Each card has a
  kind of the board's own (Feature, Task, Bug and Issue to begin with)
  (`mw help kinds`).
- The factory makes a folder for each project, unless its owner names one
  (`--path`, or **Folder** in the dialog).

**Workspaces.** Every project is in exactly one workspace, which lists the
projects that belong together and has channels of its own. It does not
decide who may read anything (`mw help workspace`). The first one is
called *Unnamed workspace* until its owner gives their name.

**The bot.** Everything the fleet's blueprints post comes from the bot
`conductor`, described in [The bot in a channel](#the-bot-in-a-channel)
(`mw help channel`).

### The fleet

The fleet belongs to the project, and is two of its tables: `agents`, who
is in it, and `stages`, what they do with a card. At first they make close
to the smallest fleet there can be: an architect to talk a change over
with in the project's channel, one worker, and you to review.

Change a row and the fleet follows, whether or not work is under way. In
the client, the tables are under **Tables** in the board's Settings, or
**Team** under the project in the side panel. From the terminal:

```sh
mw record list shop agents                   # a row for each kind of agent, and how many
mw record set shop-agents-2 count=3          # three who work: three cards at once
mw record set shop-agents-3 count=1          # one who reviews: work is looked over, sent back or merged
```

Any table in the client can be sorted, filtered, grouped and frozen from a
column's header, and can take columns of your own. Its Settings export it
to a CSV file and import it back.

### Example fleet configurations

A fleet is nothing more than the rows of its two tables, so each of these
runs the same blueprints with different rows. The same rows are lines of
`mythwright/teams/shop.toml` and `mythwright/boards/shop.toml` (`mw help settings`).

| What you want | In `agents` | In `stages` |
|---|---|---|
| One agent works and you review | an architect to plan with, and one worker (what a project starts with) | cards are worked, then wait for you |
| Three cards worked at once | the worker's row with `count=3` | as it was |
| Work looked over before you see it | the reviewer's row with `count=1` | a card is passed or sent back with what is wrong; what passes is merged |
| A council on three models | three rows of the reviewer's role, each on its own model | a card passes when two approve |
| Tested after review | a row for a role that tests | another column and its row, and review told to send cards on there |

When you pass a card yourself by moving it to done, its branch is merged
where the stage's row says `merge`, as the review stage's does. A row that
says `by_hand: leave` leaves it on its branch for you.

Anything more done with a card is a row in a third table, `segments`. For
example, the project's tests can run once the work is kept and before the
card is handed on (`mw record add shop segments title=Tests stage=work
order=25 does=std/run command='cargo test'`). A card that fails them goes
back to its worker with what they printed. A project that names its test
command as the fleet's `tests` is given that row as a gate (`std/tests`):
no card goes on to review until its tests pass.

If the daemon is stopped while agents have cards, the work goes on once it
starts again. All of it is done by blueprints that ship, and one of your
own can stand in for any of them ([docs/fleet.md](docs/fleet.md),
[docs/blueprints.md](docs/blueprints.md)).

Without a real agent you can still walk through everything but the work
itself. The built-in assistant needs no model and no network, and given a
card it says what could do that work. A fleet set up before an agent
package was installed keeps the assistant until its rows say otherwise
(`mw record set shop-agents-2 adapter=claude`).

### Two ways, side by side

Next, try something two ways. The program comes with an example,
`research`: two blueprints that put questions to one of the project's
agents. How the agent is asked is a setting (`words`) with two ways,
`brief` and `careful`. Each question goes one way, and the results are
counted side by side:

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

A comparison only counts: which way did better depends on what you wanted
to find out. To have agents judge the work itself against what you tell
them to look for, give the card an A/B test with judges
([docs/ab-testing.md](docs/ab-testing.md)).

On the built-in assistant the comparison runs, but counts every question
as unanswered ([docs/first-run.md](docs/first-run.md), step 9). The
board's own cards are compared the same way, two rows of agents each given
every other card (`mw compare start workers --project shop --of
std/lane-round --per item --way usual --way careful --with
careful.role=careful`). The same step walks through it.

For a test on real work, read [a real A/B run, Claude Opus 5.5 against
GPT-5.6 Sol](docs/ab-run-opus-sol.md). Five cards from Mythwright's own
board were each worked by both and judged blind. Every figure is read back
from the factory that ran it.

Open the client (`mw open`) at any point to watch: the channel, the board,
and under **Activity** every process and run.
[docs/first-run.md](docs/first-run.md) is the longer walkthrough in the
client, with what to try next.

## What is protected, and what is not

Read [docs/protected.md](docs/protected.md) before running it anywhere
that matters. In short:

- **Every request needs a credential**, and a credential can do only what
  it grants. The daemon listens on this machine only unless told
  otherwise, and answers only requests addressed to it.
- **Something outside can send an event only with a key for that topic**,
  or with a signature you have described (`mw caller set`).
- **An agent has no key of yours.** It is handed only the secrets you give
  it, and a secret is kept out of every event, log and copy of the factory.
- **Part of a project can be kept private**, and so can a channel.
- **A project made from an existing folder is not trusted** until you say so.
- **An agent's program works behind a wall, on Linux**, and so does every
  command a blueprint runs for a project and every service it hosts.
- **What cannot be undone, or hands power on, asks the owner to confirm**
  it is them, and is held only a few minutes. A key or an agent never holds it.
- **The daemon does not encrypt**: on an address other machines can
  reach, put it behind something that does.
- **A device and its hub are sealed to each other**, on any network.

## Where things are

[docs/README.md](docs/README.md) lists every document: getting started,
the user guides, the examples, reference and the internal records.

These documents are themselves a library: `mw apply std/docs --project
<name>` on a project whose folder is this repository lists them under
**Docs** and serves them as pages.

## Working on it

```sh
cargo xtask check            # every gate; it must pass before a change is done
cargo xtask check --fast     # the static gates only, under a second
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains how the code is arranged, what
the gates hold it to, and how to propose a change. [AGENTS.md](AGENTS.md)
gives the same rules to an agent working here. The product's name is
written in one file, [brand.toml](brand.toml), and `cargo xtask rename
--display "New Name"` changes it everywhere.

## Licence

Mythwright is offered under your choice of two licences:
[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). Each library it is
built from is listed with its licence in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md), which `cargo xtask
notices` writes and a test holds to what is locked
(`xtask/tests/suite/notices.rs`). The name is not part of either licence:
a changed copy you pass on goes by another name ([TRADEMARKS.md](TRADEMARKS.md)).

Unless you say otherwise, anything you intentionally submit for inclusion in
this work, as defined in the Apache 2.0 licence, is offered under both of
those, with no other terms or conditions.
